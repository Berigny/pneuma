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
use pneuma_vault::STORE;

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
    fs::remove_file(keys.join("recovery-display"))?;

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
