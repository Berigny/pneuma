//! Tests for the Rust capture bridge.

use std::path::{Path, PathBuf};

use pneuma_local_http_api::{BridgeError, CaptureBridge, RecordTurnRequest};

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
