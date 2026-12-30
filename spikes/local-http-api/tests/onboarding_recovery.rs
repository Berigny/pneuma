//! Recovery display and acknowledgment through the local bridge.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Barrier,
    thread,
    time::{Duration, Instant},
};

use pneuma_local_http_api::{BridgeError, CaptureBridge, OnboardingResponse, OnboardingUpdate};
use pneuma_store::{sqlite::lease::Lease, StoreError};
use pneuma_vault::{
    create_keys, restore, FileKeyStore, Key, OsEntropy, RecoverySecret, SyncDurable, STORE,
};

fn fresh_bridge() -> Result<(tempfile::TempDir, PathBuf, PathBuf, CaptureBridge), BridgeError> {
    let root = tempfile::tempdir()?;
    let vault = root.path().join("vault");
    let keys = root.path().join("keys");
    let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
    Ok((root, vault, keys, bridge))
}

fn assert_acknowledged(response: &OnboardingResponse) {
    assert!(response.state.recovery_acknowledged);
    assert!(
        response.recovery_key.is_none(),
        "acknowledged key must stay hidden"
    );
}

fn reopen(vault: &Path, keys: &Path) -> Result<CaptureBridge, BridgeError> {
    // Shutdown replies before the actor drops the writer lease.
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match Lease::acquire(&vault.join(STORE)) {
            Ok(lease) => {
                drop(lease);
                break;
            }
            Err(StoreError::Locked { .. }) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(err) => return Err(BridgeError::Io(err.to_string())),
        }
    }
    CaptureBridge::start(vault.to_path_buf(), keys.to_path_buf())
}

#[test]
fn acknowledgment_survives_stale_progress_loss_and_restart() -> Result<(), BridgeError> {
    let (_root, vault, keys, bridge) = fresh_bridge()?;
    let key_file = keys.join("recovery.key");
    let original_key = fs::read_to_string(&key_file)?;
    let fresh = bridge.onboarding()?;
    assert!(fresh.recovery_key.as_deref() == Some(original_key.trim()));
    assert!(!format!("{fresh:?}").contains(original_key.trim()));

    assert_acknowledged(&bridge.set_onboarding(OnboardingUpdate {
        recovery_acknowledged: Some(true),
        ..OnboardingUpdate::default()
    })?);
    let stale_delta = || OnboardingUpdate {
        recovery_acknowledged: Some(false),
        ..OnboardingUpdate::default()
    };
    assert_acknowledged(&bridge.set_onboarding(stale_delta())?);
    bridge.shutdown()?;

    let progress = vault.join("onboarding.json");
    fs::remove_file(&progress)?;
    let bridge = reopen(&vault, &keys)?;
    assert_acknowledged(&bridge.onboarding()?);

    fs::write(
        &progress,
        r#"{"lock_enabled":true,"recovery_acknowledged":false}"#,
    )?;
    let stale = bridge.onboarding()?;
    assert_acknowledged(&stale);
    assert!(stale.state.lock_enabled);
    assert_acknowledged(&bridge.set_onboarding(stale_delta())?);
    assert!(
        fs::read_to_string(key_file)? == original_key,
        "recovery custody changed"
    );
    bridge.shutdown()
}

#[test]
fn pending_display_resumes_after_restart() -> Result<(), BridgeError> {
    let (_root, vault, keys, bridge) = fresh_bridge()?;
    let pending = bridge.set_onboarding(OnboardingUpdate {
        lock_enabled: Some(true),
        ..OnboardingUpdate::default()
    })?;
    assert!(pending.recovery_key.is_some());
    bridge.shutdown()?;

    let bridge = reopen(&vault, &keys)?;
    let resumed = bridge.onboarding()?;
    assert!(resumed.state.lock_enabled);
    assert!(!resumed.state.recovery_acknowledged);
    assert!(resumed.recovery_key == pending.recovery_key);
    bridge.shutdown()
}

#[test]
fn concurrent_updates_cannot_overwrite_acknowledgment() -> Result<(), BridgeError> {
    let (_root, _vault, _keys, bridge) = fresh_bridge()?;
    let start = Barrier::new(2);
    thread::scope(|scope| -> Result<(), BridgeError> {
        let acknowledge = scope.spawn(|| {
            start.wait();
            bridge.set_onboarding(OnboardingUpdate {
                recovery_acknowledged: Some(true),
                provider: Some("reserve".into()),
                ..OnboardingUpdate::default()
            })
        });
        start.wait();
        let concurrent = bridge.set_onboarding(OnboardingUpdate {
            recovery_acknowledged: Some(false),
            lock_enabled: Some(true),
            ..OnboardingUpdate::default()
        })?;
        assert_acknowledged(&acknowledge.join().expect("acknowledgment thread")?);
        if concurrent.state.recovery_acknowledged {
            assert_acknowledged(&concurrent);
        }
        Ok(())
    })?;

    let state = bridge.onboarding()?;
    assert_acknowledged(&state);
    assert!(state.state.lock_enabled);
    assert!(state.state.provider.as_deref() == Some("reserve"));
    bridge.shutdown()
}

#[test]
fn malformed_progress_refuses_reads_and_updates() -> Result<(), BridgeError> {
    let (_root, vault, _keys, bridge) = fresh_bridge()?;
    let progress = vault.join("onboarding.json");
    for after_ack in [false, true] {
        if after_ack {
            fs::remove_file(&progress)?;
            assert_acknowledged(&bridge.set_onboarding(OnboardingUpdate {
                recovery_acknowledged: Some(true),
                ..OnboardingUpdate::default()
            })?);
        }
        for malformed in [
            "{",
            "{}",
            "[false,false,false,null]",
            r#"{"recovery_acknowledged":"invalid"}"#,
        ] {
            fs::write(&progress, malformed)?;
            assert!(matches!(bridge.onboarding(), Err(BridgeError::Capture(_))));
            assert!(matches!(
                bridge.set_onboarding(OnboardingUpdate::default()),
                Err(BridgeError::Capture(_))
            ));
            assert!(
                fs::read_to_string(&progress)? == malformed,
                "malformed progress changed"
            );
        }
    }
    bridge.shutdown()
}

#[test]
fn acknowledgment_is_kept_if_saving_other_progress_fails() -> Result<(), BridgeError> {
    let (_root, vault, _keys, bridge) = fresh_bridge()?;
    fs::create_dir(vault.join(".onboarding.json.tmp"))?;
    let save = bridge.set_onboarding(OnboardingUpdate {
        recovery_acknowledged: Some(true),
        lock_enabled: Some(true),
        ..OnboardingUpdate::default()
    });
    assert!(matches!(save, Err(BridgeError::Io(_))));

    let state = bridge.onboarding()?;
    assert_acknowledged(&state);
    assert!(!state.state.lock_enabled);
    bridge.shutdown()
}

#[test]
fn legacy_custody_without_display_history_keeps_key_private() -> Result<(), BridgeError> {
    let (_root, vault, keys, bridge) = fresh_bridge()?;
    bridge.shutdown()?;
    fs::remove_file(vault.join("recovery-binding.json"))?;
    fs::write(keys.join("recovery-display"), "pending\n")?;

    let bridge = reopen(&vault, &keys)?;
    assert!(keys.join("recovery.key").is_file());
    assert!(bridge.onboarding()?.recovery_key.is_none());
    let saved = bridge.set_onboarding(OnboardingUpdate {
        recovery_acknowledged: Some(false),
        lock_enabled: Some(true),
        ..OnboardingUpdate::default()
    })?;
    assert!(saved.state.lock_enabled);
    assert!(saved.recovery_key.is_none());
    bridge.shutdown()
}

fn recovery_secret_from_display(display: &str) -> Result<RecoverySecret, BridgeError> {
    let invalid = || BridgeError::Capture("test recovery key is invalid".into());
    let bytes: Result<Vec<_>, _> = display
        .as_bytes()
        .chunks(2)
        .map(|chunk| {
            let text = std::str::from_utf8(chunk).map_err(|_| invalid())?;
            u8::from_str_radix(text, 16).map_err(|_| invalid())
        })
        .collect();
    Ok(RecoverySecret::new(&bytes?)?)
}

fn start_together(
    first: &Path,
    second: &Path,
    keys: &Path,
) -> (
    Result<CaptureBridge, BridgeError>,
    Result<CaptureBridge, BridgeError>,
) {
    let ready = Barrier::new(2);
    thread::scope(|scope| {
        let contender = scope.spawn(|| {
            ready.wait();
            CaptureBridge::start(first.to_path_buf(), keys.to_path_buf())
        });
        ready.wait();
        let second = CaptureBridge::start(second.to_path_buf(), keys.to_path_buf());
        (contender.join().expect("creation thread"), second)
    })
}

#[test]
fn concurrent_starts_keep_one_key_that_restores_into_empty_custody() -> Result<(), BridgeError> {
    let root = tempfile::tempdir()?;
    let vault = root.path().join("vault");
    let keys = root.path().join("keys");
    let (first, second) = start_together(&vault, &vault, &keys);
    let bridge = match (first, second) {
        (Ok(bridge), Err(_)) | (Err(_), Ok(bridge)) => bridge,
        _ => panic!("expected one vault initializer"),
    };
    let displayed = bridge
        .onboarding()?
        .recovery_key
        .ok_or_else(|| BridgeError::Capture("recovery display is unavailable".into()))?;
    assert!(fs::read_to_string(keys.join("recovery.key"))?.trim() == displayed);
    let secret = recovery_secret_from_display(&displayed)?;
    let restored_keys = root.path().join("restored");
    let mut restored_store = FileKeyStore::open(&restored_keys, &[&vault], SyncDurable)?;
    assert_eq!(restore(&vault, &secret, &mut restored_store)?.generation, 1);

    bridge.shutdown()?;
    let restored = reopen(&vault, &restored_keys)?;
    assert!(restored.onboarding()?.recovery_key.is_none());
    restored.shutdown()
}

#[test]
fn simultaneous_vaults_cannot_share_a_key_directory() -> Result<(), BridgeError> {
    let root = tempfile::tempdir()?;
    let left = root.path().join("left");
    let right = root.path().join("right");
    let keys = root.path().join("keys");
    let (winner, unused) = match start_together(&left, &right, &keys) {
        (Ok(bridge), Err(_)) => (bridge, right),
        (Err(_), Ok(bridge)) => (bridge, left),
        _ => panic!("expected one claim on the private directory"),
    };
    let before = fs::read(keys.join("recovery.key"))?;
    assert!(matches!(
        CaptureBridge::start(unused, keys.clone()),
        Err(BridgeError::Capture(_))
    ));
    assert!(fs::read(keys.join("recovery.key"))? == before);
    assert!(winner.onboarding()?.recovery_key.is_some());
    winner.shutdown()
}

#[test]
fn interrupted_setup_resumes_its_bound_secret_before_the_log_exists() -> Result<(), BridgeError> {
    let id = [13_u8; 32];
    let seed = [27_u8; 32];
    let secret = RecoverySecret::new(&seed)?;
    let key_text: String = seed.iter().map(|byte| format!("{byte:02x}")).collect();
    let claim: String = id.iter().map(|byte| format!("{byte:02x}")).collect();

    // These are durable cuts after custody is written, after display is bound,
    // and after the vault has prepared its initial encrypted key generation.
    for stage in 0..3 {
        let root = tempfile::tempdir()?;
        let vault = root.path().join("vault");
        let keys = root.path().join("keys");
        fs::create_dir(&vault)?;
        let mut store = FileKeyStore::open(&keys, &[&vault], SyncDurable)?;
        let public = (stage != 0).then(|| secret.public());
        let binding = serde_json::json!({
            "id": id,
            "public": public,
            "acknowledged": false,
        });
        fs::write(vault.join("recovery-binding.json"), binding.to_string())?;
        fs::write(keys.join("recovery-display"), &claim)?;
        fs::write(keys.join("recovery.key"), &key_text)?;
        if stage == 2 {
            let signer = Key::draw(&mut OsEntropy)?;
            create_keys(
                &vault,
                &mut store,
                &mut OsEntropy,
                &SyncDurable,
                secret.public(),
                &signer,
            )?;
            assert!(CaptureBridge::start(vault.clone(), root.path().join("other-keys")).is_err());
        }

        let bridge = CaptureBridge::start(vault, keys)?;
        assert!(bridge.onboarding()?.recovery_key.as_deref() == Some(key_text.as_str()));
        bridge.shutdown()?;
    }
    Ok(())
}

#[test]
fn mismatched_or_stale_private_files_cannot_reopen_display() -> Result<(), BridgeError> {
    let (root, vault, keys, bridge) = fresh_bridge()?;
    let stale_keys = root.path().join("stale-keys");
    fs::create_dir(&stale_keys)?;
    for name in ["kek-1", "recovery-display", "recovery.key"] {
        fs::copy(keys.join(name), stale_keys.join(name))?;
    }

    fs::write(keys.join("recovery-display"), "unrelated")?;
    assert!(bridge.onboarding()?.recovery_key.is_none());
    fs::copy(
        stale_keys.join("recovery-display"),
        keys.join("recovery-display"),
    )?;
    fs::write(keys.join("recovery.key"), "75".repeat(32))?;
    assert!(bridge.onboarding()?.recovery_key.is_none());
    fs::copy(stale_keys.join("recovery.key"), keys.join("recovery.key"))?;
    assert!(bridge.onboarding()?.recovery_key.is_some());

    assert_acknowledged(&bridge.set_onboarding(OnboardingUpdate {
        recovery_acknowledged: Some(true),
        ..OnboardingUpdate::default()
    })?);
    bridge.shutdown()?;
    fs::remove_file(vault.join("onboarding.json"))?;
    let bridge = reopen(&vault, &stale_keys)?;
    assert_acknowledged(&bridge.onboarding()?);
    bridge.shutdown()
}
