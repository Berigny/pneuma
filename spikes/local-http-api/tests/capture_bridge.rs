//! Tests for the Rust capture bridge.

use std::path::{Path, PathBuf};

use pneuma_local_http_api::{
    BridgeError, CaptureBridge, IdentityOrigin, IdentityRecord, IdentityUpdate, RecordTurnRequest,
};
use pneuma_store::{Item, LogRead, LogWrite, SeedSigner, Signer, SqliteLog, SystemClock};
use serde_json::{json, Value};

fn temp_dirs() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = tempfile::tempdir().expect("temp dir");
    let vault = root.path().join("vault");
    let keys = root.path().join("keys");
    (root, vault, keys)
}

#[tokio::test]
async fn writes_prompt_and_reply_to_a_throwaway_vault() -> Result<(), BridgeError> {
    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault.clone(), keys)?;

    let resp = bridge
        .record_turn(RecordTurnRequest {
            session_id: "chat-1".into(),
            turn_id: "turn-1".into(),
            model: "mock-model".into(),
            prompt: "Hello from the bridge test.".into(),
            reply: "Reply from the bridge test.".into(),
        })
        .await?;

    assert_eq!(resp.written, "new");
    assert!(resp.prompt_id.is_some());
    assert!(resp.reply_id.is_some());
    assert!(resp.reply_grade.is_some());

    let vault_files = std::fs::read_dir(vault.join("store"))?.count();
    assert!(vault_files > 0, "vault should hold log files");

    bridge.shutdown()?;
    Ok(())
}

#[tokio::test]
async fn refuses_vault_paths_inside_the_repository() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let inside = manifest.join("target/test-vault-inside-repo");
    let keys = tempfile::tempdir().expect("temp keys").path().to_path_buf();
    let err = CaptureBridge::start(inside, keys);
    assert!(matches!(err, Err(BridgeError::InsideRepository)));
}

#[tokio::test]
async fn second_delivery_returns_already() -> Result<(), BridgeError> {
    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault, keys)?;

    let req = RecordTurnRequest {
        session_id: "chat-2".into(),
        turn_id: "turn-a".into(),
        model: "mock-model".into(),
        prompt: "Repeat this prompt.".into(),
        reply: "Repeat this reply.".into(),
    };

    let first = bridge.record_turn(req.clone()).await?;
    let second = bridge.record_turn(req).await?;
    assert_eq!(second.written, "already");
    assert_eq!(first.prompt_id, second.prompt_id);
    assert_eq!(first.reply_id, second.reply_id);

    bridge.shutdown()?;
    Ok(())
}

#[tokio::test]
async fn later_turn_links_to_previous() -> Result<(), BridgeError> {
    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault, keys)?;

    let first = bridge
        .record_turn(RecordTurnRequest {
            session_id: "chat-3".into(),
            turn_id: "t1".into(),
            model: "mock-model".into(),
            prompt: "First question".into(),
            reply: "First answer".into(),
        })
        .await?;

    let second = bridge
        .record_turn(RecordTurnRequest {
            session_id: "chat-3".into(),
            turn_id: "t2".into(),
            model: "mock-model".into(),
            prompt: "Second question".into(),
            reply: "Second answer".into(),
        })
        .await?;

    assert_ne!(first.reply_id, second.reply_id);
    let end = bridge.end_session("chat-3".into()).await?;
    assert_eq!(end["written"], "new");

    bridge.shutdown()?;
    Ok(())
}

#[tokio::test]
async fn onboarding_exposes_recovery_key_once_and_persists_progress() -> Result<(), BridgeError> {
    use pneuma_local_http_api::OnboardingUpdate;

    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;

    let first = bridge.onboarding()?;
    assert!(!first.state.completed);
    let key = first.recovery_key.expect("fresh vault has a recovery key");
    assert_eq!(key.len(), 64);
    assert!(key.chars().all(|c| c.is_ascii_hexdigit()));
    let stored = std::fs::read_to_string(keys.join("recovery.key"))?;
    assert_eq!(key, stored.trim());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(keys.join("recovery.key"))?
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    let updated = bridge.set_onboarding(OnboardingUpdate {
        completed: Some(true),
        lock_enabled: Some(true),
        recovery_acknowledged: Some(true),
        provider: Some("claude-api".into()),
    })?;
    assert!(updated.recovery_key.is_none());
    assert!(updated.state.completed);
    assert!(updated.state.lock_enabled);
    assert!(updated.state.recovery_acknowledged);
    assert_eq!(updated.state.provider.as_deref(), Some("claude-api"));

    let after = bridge.set_onboarding(OnboardingUpdate::default())?;
    assert_eq!(after.state, updated.state);

    bridge.shutdown()?;
    Ok(())
}

#[tokio::test]
async fn reopen_preserves_records_identity_and_onboarding_state(
) -> Result<(), Box<dyn std::error::Error>> {
    use pneuma_local_http_api::{OnboardingUpdate, RecallRequest};

    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
    bridge
        .record_turn(RecordTurnRequest {
            session_id: "migrate-1".into(),
            turn_id: "turn-1".into(),
            model: "mock-model".into(),
            prompt: "A record that must survive an update.".into(),
            reply: "The reply that must survive an update.".into(),
        })
        .await?;
    bridge.set_identity(IdentityRecord {
        name: "Mira".into(),
        purpose: "Test identity".into(),
        personality: "Calm".into(),
    })?;
    bridge.set_onboarding(OnboardingUpdate {
        completed: Some(true),
        lock_enabled: Some(true),
        recovery_acknowledged: Some(true),
        provider: Some("mock".into()),
    })?;
    bridge.shutdown()?;

    // Reopening the same directories stands in for an update: the new build
    // opens the old vault and must find everything unchanged.
    let reopened = CaptureBridge::start(vault.clone(), keys.clone())?;
    let recalled = reopened
        .recall(RecallRequest {
            query: "survive an update".into(),
            limit: 4,
        })
        .await?;
    assert!(
        recalled
            .records
            .iter()
            .any(|r| r.text.contains("must survive an update")),
        "recorded turn survives the reopen"
    );
    assert_eq!(reopened.identity()?.profile.name, "Mira");
    let state = reopened.onboarding()?;
    assert!(state.state.completed);
    assert!(state.state.lock_enabled);
    assert_eq!(state.state.provider.as_deref(), Some("mock"));
    assert!(
        state.recovery_key.is_none(),
        "acknowledged recovery key stays hidden across the update"
    );
    reopened
        .record_turn(RecordTurnRequest {
            session_id: "migrate-1".into(),
            turn_id: "turn-2".into(),
            model: "mock-model".into(),
            prompt: "A turn written after the update.".into(),
            reply: "The reply written after the update.".into(),
        })
        .await?;
    reopened.shutdown()?;
    Ok(())
}

#[test]
fn signed_identity_withdrawal_and_explicit_recovery_replay_across_restarts(
) -> Result<(), Box<dyn std::error::Error>> {
    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
    let first = bridge.identity()?;
    assert_eq!(first.origin, IdentityOrigin::Default);
    assert!(first.operating_principles.is_empty());
    assert!(first.instance_id.starts_with("did:pneuma:local:"));
    assert!(!vault.join("identity.json").exists());
    assert_eq!(bridge.identity()?, first);
    let second = bridge.update_identity(IdentityUpdate {
        name: "Ledger Helper".into(),
        purpose: "Observe carefully.".into(),
        personality: "Direct".into(),
        values: Some(vec!["Care".into(), "Accuracy".into()]),
        operating_principles: Some(vec!["Observe carefully.".into()]),
    })?;
    assert_eq!(second.instance_id, first.instance_id);
    assert_eq!(second.supersedes.as_ref(), Some(&first.record_id));
    assert_ne!(second.writer, first.writer);
    assert_eq!(second.sponsor, first.sponsor);
    let mut legacy_edit = second.profile.clone();
    legacy_edit.name = "Record Helper".into();
    legacy_edit.purpose = "Describe the record.".into();
    bridge.set_identity(legacy_edit.clone())?;
    let third = bridge.identity()?;
    assert_eq!(third.profile, legacy_edit);
    assert_eq!(third.values, second.values);
    assert_eq!(third.operating_principles, second.operating_principles);
    bridge.withdraw_identity(first.record_id.clone())?;
    bridge.withdraw_identity(first.record_id.clone())?;
    assert_eq!(bridge.identity()?, third);
    bridge.shutdown()?;

    let reopened = CaptureBridge::start(vault.clone(), keys.clone())?;
    assert_eq!(reopened.identity()?, third);
    // The second version is still in the history when its successor is withdrawn.
    reopened.withdraw_identity(third.record_id.clone())?;
    reopened.withdraw_identity(third.record_id.clone())?;
    assert!(
        matches!(reopened.identity(), Err(BridgeError::Capture(code)) if code == "identity-withdrawn")
    );
    reopened.shutdown()?;

    let reopened = CaptureBridge::start(vault.clone(), keys.clone())?;
    assert!(
        matches!(reopened.identity(), Err(BridgeError::Capture(code)) if code == "identity-withdrawn")
    );
    let fresh = reopened.update_identity(
        IdentityRecord {
            name: "Harbour Editor".into(),
            purpose: "Review the new account of the work.".into(),
            personality: "Measured".into(),
        }
        .into(),
    )?;
    assert_eq!(fresh.instance_id, first.instance_id);
    assert_eq!(fresh.sponsor, first.sponsor);
    assert_eq!(fresh.origin, IdentityOrigin::LocalEdit);
    assert_eq!(fresh.supersedes.as_ref(), Some(&third.record_id));
    assert!(fresh.values.is_empty() && fresh.operating_principles.is_empty());
    reopened.withdraw_identity(third.record_id)?;
    assert_eq!(reopened.identity()?, fresh);
    reopened.shutdown()?;

    let reopened = CaptureBridge::start(vault, keys)?;
    assert_eq!(reopened.identity()?, fresh);
    reopened.shutdown()?;
    Ok(())
}

#[test]
fn legacy_identity_migrates_once_and_the_sidecar_cannot_override_or_revive_it(
) -> Result<(), Box<dyn std::error::Error>> {
    let (_root, vault, keys) = temp_dirs();
    std::fs::create_dir(&vault)?;
    let path = vault.join("identity.json");
    let original = IdentityRecord {
        name: "Arbor \u{1f333}".into(),
        purpose: "Preserve “exact” spelling.\n\tKeep offsets.".into(),
        personality: "Measured\u{0001}".into(),
    };
    std::fs::write(&path, serde_json::to_vec(&original)?)?;
    let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
    let migrated = bridge.identity()?;
    assert_eq!(migrated.profile, original);
    assert_eq!(migrated.origin, IdentityOrigin::Legacy);
    assert!(migrated.operating_principles.is_empty());
    std::fs::write(&path, b"no longer valid JSON")?;
    assert_eq!(bridge.identity()?, migrated);
    let successor = bridge.update_identity(
        IdentityRecord {
            name: "New harbour identity".into(),
            ..original.clone()
        }
        .into(),
    )?;
    assert_eq!(successor.supersedes.as_ref(), Some(&migrated.record_id));
    bridge.withdraw_identity(successor.record_id)?;
    std::fs::write(&path, serde_json::to_vec(&original)?)?;
    assert!(
        matches!(bridge.identity(), Err(BridgeError::Capture(code)) if code == "identity-withdrawn")
    );
    bridge.shutdown()?;
    let reopened = CaptureBridge::start(vault, keys)?;
    assert!(
        matches!(reopened.identity(), Err(BridgeError::Capture(code)) if code == "identity-withdrawn")
    );
    reopened.shutdown()?;
    Ok(())
}

#[test]
fn invalid_legacy_identity_is_refused_without_writing_default_or_replacing_it(
) -> Result<(), Box<dyn std::error::Error>> {
    let (_root, vault, keys) = temp_dirs();
    std::fs::create_dir(&vault)?;
    let path = vault.join("identity.json");
    let ambiguous = br#"{"name":"One","name":"Two","purpose":"","personality":""}"#;
    std::fs::write(&path, ambiguous)?;
    let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
    assert!(
        matches!(bridge.identity(), Err(BridgeError::Capture(code)) if code == "identity-legacy-invalid")
    );
    assert!(bridge.set_identity(IdentityRecord::default()).is_err());
    assert_eq!(std::fs::read(&path)?, ambiguous);
    let corrected = IdentityRecord::default();
    std::fs::write(&path, serde_json::to_vec(&corrected)?)?;
    assert_eq!(bridge.identity()?.origin, IdentityOrigin::Legacy);
    bridge.shutdown()?;
    Ok(())
}

#[test]
fn identity_refuses_bad_authority_and_lineage_even_with_a_valid_store_chain(
) -> Result<(), Box<dyn std::error::Error>> {
    for (fault, reason) in [
        ("unsigned", "identity-attestation"),
        ("foreign-key", "identity-attestation"),
        ("fork", "identity-envelope"),
        ("stale-predecessor", "identity-version"),
        ("duplicate-genesis", "identity-version"),
        ("duplicate-predecessor", "E_SHAPE"),
        ("wrong-instance", "identity-instance"),
    ] {
        let (_root, vault, keys) = temp_dirs();
        let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
        let first = bridge.identity()?;
        let current = bridge.update_identity(IdentityRecord::default().into())?;
        bridge.shutdown()?;
        let signer = match fault {
            "unsigned" => None,
            "foreign-key" => Some(SeedSigner::from_hex(&"42".repeat(32))?),
            _ => Some(owner_signer(&vault, &keys)?),
        };

        let mut log = SqliteLog::open(&vault.join("store"), Box::new(SystemClock))?;
        let bytes = log
            .object(&current.record_id)?
            .expect("signed identity in log");
        let mut object: Value = serde_json::from_str(&bytes.bytes)?;
        object["prev"] = json!([current.record_id]);
        let inline = &mut object["content"]["inline"];
        inline["change"]["payload"]["digest"] = json!(pneuma_vault::content_hash(b"untrusted"));
        inline["change"]["supersedes"] = json!(current.record_id);
        if fault == "stale-predecessor" {
            inline["change"]["supersedes"] = json!(first.record_id);
        }
        if fault == "duplicate-genesis" {
            inline["change"]["supersedes"] = Value::Null;
        }
        if fault == "wrong-instance" {
            inline["instance_id"] = json!("did:pneuma:local:0123456789abcdef0123456789abcdef");
        }
        inline.sort_all_objects();
        object["content"]["hash"] =
            json!(pneuma_vault::content_hash(inline.to_string().as_bytes()));
        if fault == "fork" {
            object["prev"] = json!([]);
        }
        if fault == "duplicate-predecessor" {
            object["prev"] = json!([current.record_id, current.record_id]);
        }
        object.as_object_mut().expect("object").remove("id");
        object.sort_all_objects();
        let id = pneuma_vault::content_hash(object.to_string().as_bytes());
        object["id"] = json!(id);
        let raw = object.to_string();
        let mut items = vec![Item::Object {
            bytes: raw.as_bytes(),
            if_heads: None,
        }];
        let author;
        if let Some(signer) = signer {
            author = signer.sign(
                &id,
                "author",
                &log.genesis().signer,
                object["at"].as_str().expect("timestamp"),
            )?;
            items.push(Item::Attestation {
                line: author.as_bytes(),
            });
        }
        if fault == "duplicate-predecessor" {
            let tip = log.head()?;
            let refusal = log.commit(&items).expect_err("duplicate predecessor");
            assert_eq!(refusal.code_str(), reason);
            assert_eq!(log.head()?, tip);
            continue;
        }
        log.commit(&items)?;
        assert!(pneuma_store::verify_log(&log, Default::default())?.ok());
        drop(log);

        let reopened = CaptureBridge::start(vault, keys)?;
        assert!(
            matches!(reopened.identity(), Err(BridgeError::Capture(code)) if code == reason),
            "{fault}"
        );
        assert!(reopened.set_identity(IdentityRecord::default()).is_err());
        reopened.shutdown()?;
    }
    Ok(())
}

fn owner_signer(vault: &Path, keys: &Path) -> Result<SeedSigner, Box<dyn std::error::Error>> {
    use pneuma_vault::{FileKeyStore, NoFaults, OsEntropy, Seams, SyncDurable, Vault};

    let shipped = pneuma_decide::shipped()?;
    let seams = Seams {
        keys: Box::new(FileKeyStore::open(keys, &[vault], SyncDurable)?),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    let opened = Vault::<SqliteLog>::open(vault, seams, Box::new(SystemClock), &|seq, time| {
        shipped.records(seq, time)
    })?;
    Ok(opened
        .store_signer()?
        .expect("fixture has the vault signer"))
}

#[test]
fn identity_refuses_a_different_signed_store_with_the_old_vault_keys(
) -> Result<(), Box<dyn std::error::Error>> {
    let (_root, vault, keys) = temp_dirs();
    let (_other_root, other_vault, other_keys) = temp_dirs();
    let original = CaptureBridge::start(vault.clone(), keys.clone())?;
    let other = CaptureBridge::start(other_vault.clone(), other_keys)?;
    let original_id = original.identity()?;
    let other_id = other.identity()?;
    assert_ne!(original_id.instance_id, other_id.instance_id);
    assert_ne!(original_id.sponsor, other_id.sponsor);
    original.shutdown()?;
    other.shutdown()?;

    std::fs::rename(vault.join("store"), vault.join("original-store"))?;
    std::fs::rename(other_vault.join("store"), vault.join("store"))?;
    let substituted = CaptureBridge::start(vault, keys)?;
    assert!(
        matches!(substituted.identity(), Err(BridgeError::Capture(code)) if code == "identity-sponsor")
    );
    substituted.shutdown()?;
    Ok(())
}

#[tokio::test]
async fn unreadable_onboarding_state_is_refused_not_rewritten(
) -> Result<(), Box<dyn std::error::Error>> {
    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault.clone(), keys)?;
    let path = vault.join("onboarding.json");
    std::fs::write(&path, "{not valid json")?;

    let err = bridge.onboarding().expect_err("malformed state is refused");
    assert!(matches!(err, BridgeError::Capture(_)));
    assert_eq!(
        std::fs::read_to_string(&path)?,
        "{not valid json",
        "the malformed file is left untouched"
    );
    bridge.shutdown()?;
    Ok(())
}

#[tokio::test]
async fn recovery_key_restores_vault_into_an_empty_key_store(
) -> Result<(), Box<dyn std::error::Error>> {
    use pneuma_local_http_api::RecallRequest;
    use pneuma_vault::{restore, FileKeyStore, RecoverySecret, SyncDurable};

    let (_root, vault, keys) = temp_dirs();
    let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
    bridge
        .record_turn(RecordTurnRequest {
            session_id: "restore-1".into(),
            turn_id: "turn-1".into(),
            model: "mock-model".into(),
            prompt: "The lighthouse inspection record.".into(),
            reply: "The lighthouse inspection reply.".into(),
        })
        .await?;
    bridge.shutdown()?;

    let secret_hex = std::fs::read_to_string(keys.join("recovery.key"))?;
    let secret_bytes: Vec<u8> = (0..secret_hex.trim().len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&secret_hex.trim()[i..i + 2], 16))
        .collect::<Result<_, _>>()?;
    let secret = RecoverySecret::new(&secret_bytes)?;

    let restored_keys = vault
        .parent()
        .expect("vault has a parent")
        .join("keys-restored");
    let mut store = FileKeyStore::open(&restored_keys, &[vault.as_path()], SyncDurable)?;
    let restored = restore(&vault, &secret, &mut store)?;
    assert_eq!(restored.generation, 1);

    let reopened = CaptureBridge::start(vault.clone(), restored_keys)?;
    let recalled = reopened
        .recall(RecallRequest {
            query: "lighthouse inspection".into(),
            limit: 4,
        })
        .await?;
    assert!(
        recalled
            .records
            .iter()
            .any(|r| r.text.contains("lighthouse inspection")),
        "every surviving record opens from the recovery key alone"
    );
    reopened.shutdown()?;
    Ok(())
}
