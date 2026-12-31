#![cfg(feature = "trial-read")]

use pneuma_local_http_api::{
    BridgeError, CaptureBridge, RecordTurnRequest, TrialSessionRequest, TrialSessionResponse,
    TrialSessionWrite,
};
use serde_json::json;
use tempfile::TempDir;

fn bridge(root: &TempDir) -> CaptureBridge {
    CaptureBridge::start(root.path().join("vault"), root.path().join("keys"))
        .expect("open synthetic vault")
}

async fn read(bridge: &CaptureBridge, session: &str) -> TrialSessionResponse {
    bridge
        .trial_session(TrialSessionRequest {
            session_id: session.into(),
        })
        .await
        .expect("checked session")
}

fn write(at: &TrialSessionResponse, session: &str) -> TrialSessionWrite {
    TrialSessionWrite {
        identity_id: at.identity_id.clone(),
        read_position: at.read_position.clone(),
        turn: RecordTurnRequest {
            session_id: session.into(),
            turn_id: at.next_turn.clone(),
            model: "fixture-worker".into(),
            prompt: "remember fact marker = Green".into(),
            reply: "Recorded.".into(),
        },
    }
}

#[tokio::test]
async fn read_position_is_bound_to_the_session_and_survives_an_unchanged_reopen() {
    let root = tempfile::tempdir().expect("temporary vault");
    let first = bridge(&root);
    first.identity().expect("initialise identity");
    let left = read(&first, "trial-left").await;
    let right = read(&first, "trial-right").await;
    assert_eq!(left.replay_version, "controlled-session/1");
    assert!(!left.read_position.is_empty());
    assert_eq!(left.identity_id, right.identity_id);
    assert_eq!(left.next_turn, right.next_turn);
    assert_ne!(left.read_position, right.read_position);
    assert!(matches!(
        first
            .record_trial_session(write(&left, "trial-right"))
            .await,
        Err(BridgeError::TrialCut)
    ));
    assert_eq!(
        read(&first, "trial-right").await.read_position,
        right.read_position
    );
    first.shutdown().expect("close first bridge");

    let reopened = bridge(&root);
    assert_eq!(
        read(&reopened, "trial-left").await.read_position,
        left.read_position
    );
    assert_eq!(
        reopened
            .record_trial_session(write(&left, "trial-left"))
            .await
            .expect("write at unchanged position")
            .written,
        "new"
    );
    let current = read(&reopened, "trial-left").await;
    assert_eq!(current.next_turn, "turn-2");
    assert_ne!(current.read_position, left.read_position);
    reopened.shutdown().expect("close reopened bridge");
}

#[test]
fn guarded_write_requires_read_position_in_json() {
    let mut body = json!({
        "identity_id": "fixture-identity",
        "turn": {
            "session_id": "trial-left", "turn_id": "turn-1", "model": "fixture-worker",
            "prompt": "recall open", "reply": "Recorded."
        }
    });
    assert!(serde_json::from_value::<TrialSessionWrite>(body.clone()).is_err());
    body["read_position"] = json!(null);
    assert!(serde_json::from_value::<TrialSessionWrite>(body.clone()).is_err());
    body["read_position"] = json!("fixture-position");
    assert!(serde_json::from_value::<TrialSessionWrite>(body).is_ok());
}
