//! Production bridge custody, ordinary conversation and suppression on disk.
use pneuma_local_http_api::{
    erase_payload, AnchorRequest, CaptureBridge, ChatSnapshot, IdentityRecord, Operation,
    RecallRequest, RecordTurnRequest,
};
use pneuma_store::{LogRead, SqliteLog, SystemClock};
use serde_json::Value;
use std::{fs, path::Path};
type Test = Result<(), Box<dyn std::error::Error>>;

const PROFILE: &str = "CobaltCanary781";
const FIRST: &str = "MauveCanary724";
const NEXT: &str = "TopazCanary318";
const SESSION: &str = "fixture-sail";
fn clean(dir: &Path) -> Test {
    for item in fs::read_dir(dir)? {
        let path = item?.path();
        if path.is_dir() {
            clean(&path)?;
            continue;
        }
        let bytes = fs::read(&path)?;
        for text in [PROFILE, FIRST, NEXT, "private-ink"] {
            assert!(
                !bytes.windows(text.len()).any(|w| w == text.as_bytes()),
                "plaintext in {path:?}"
            );
        }
    }
    Ok(())
}

fn declaration(s: &ChatSnapshot, operation: Operation, value: Option<&str>) -> AnchorRequest {
    AnchorRequest {
        session_id: s.session_id.clone(),
        read_position: s.read_position.clone(),
        operation,
        kind: "preference".into(),
        key: "private-ink".into(),
        value: value.map(str::to_owned),
    }
}

#[tokio::test]
async fn sealed_declarations_and_identity_never_enter_search_or_revive_after_erasure() -> Test {
    let root = tempfile::tempdir()?;
    let vault = root.path().join("vault");
    let keys = root.path().join("keys");
    let start = || CaptureBridge::start(vault.clone(), keys.clone());
    let b = start()?;
    let first = b.identity()?;
    let current = b.update_identity(
        IdentityRecord {
            name: PROFILE.into(),
            purpose: PROFILE.into(),
            personality: PROFILE.into(),
        }
        .into(),
    )?;
    let empty = b.chat_session(SESSION.into())?;
    b.change_declaration(declaration(&empty, Operation::Remember, Some(FIRST)))?;
    assert!(b
        .change_declaration(declaration(&empty, Operation::Correct, Some(NEXT)))
        .is_err());
    let prior = b.chat_session(SESSION.into())?;
    assert_eq!(prior.anchors.len(), 1);
    b.change_declaration(declaration(&prior, Operation::Correct, Some(NEXT)))?;
    let after = b.chat_session(SESSION.into())?;
    assert_eq!(after.anchors.len(), 1);
    assert_ne!(prior.anchors[0].record_id, after.anchors[0].record_id);
    assert!(b.chat_session("elsewhere".into())?.anchors.is_empty());
    for (session, query, expected) in [
        (SESSION, FIRST, vec![]),
        ("elsewhere", NEXT, vec![]),
        (SESSION, NEXT, vec![after.anchors[0].record_id.clone()]),
    ] {
        let focused = b.chat_focus(session.into(), Some(query.into()))?;
        assert_eq!(focused.focus, Some(expected));
        assert_eq!(focused.next_turn, "turn-1");
    }
    for text in [PROFILE, FIRST, NEXT] {
        let lookup = || RecallRequest {
            query: text.into(),
            limit: 10,
        };
        assert!(b.search(lookup()).await?.records.is_empty());
        assert!(b.recall(lookup()).await?.records.is_empty());
    }
    let wal = fs::read(vault.join("store/log.db-wal"))?;
    for text in [PROFILE, FIRST, NEXT, "private-ink"] {
        assert!(!wal.windows(text.len()).any(|w| w == text.as_bytes()));
    }
    b.shutdown()?;
    clean(root.path())?;
    let id = &after.anchors[0].record_id;
    {
        let log = SqliteLog::open(&vault.join("store"), Box::new(SystemClock))?;
        for descriptor in [&current.record_id, id] {
            let row = log.object(descriptor)?.expect("attested");
            let object: Value = serde_json::from_str(&row.bytes)?;
            let payload = &object["content"]["inline"]["change"]["payload"];
            assert!(payload["source"].is_string() && payload["digest"].is_string());
            assert_eq!(log.attestations(descriptor)?.len(), 1);
        }
    }
    use pneuma_local_http_api::restore::{read_position, save_position};
    let witness = root.path().join("position");
    save_position(&vault, &keys, &witness)?;
    assert!(save_position(&vault, &keys, &witness).is_err());
    let restored =
        CaptureBridge::start_restored(vault.clone(), keys.clone(), read_position(&witness)?)?;
    assert_eq!(
        restored.chat_session(SESSION.into())?.anchors[0].record_id,
        *id
    );
    restored.shutdown()?;
    assert!(erase_payload(&vault, &keys, &after.anchors[0].source_id).is_err());
    erase_payload(&vault, &keys, id)?;
    erase_payload(&vault, &keys, id)?;
    assert!(
        CaptureBridge::start_restored(vault.clone(), keys.clone(), read_position(&witness)?)
            .is_err()
    );
    erase_payload(&vault, &keys, &first.record_id)?;
    let b = start()?;
    assert_eq!(b.identity()?, current);
    assert!(b.chat_session(SESSION.into())?.anchors.is_empty());
    b.shutdown()?;
    erase_payload(&vault, &keys, &current.record_id)?;
    let b = start()?;
    assert!(b.identity().is_err());
    assert!(b.chat_session(SESSION.into()).is_err());
    let edited = b.update_identity(IdentityRecord::default().into())?;
    assert_eq!(edited.supersedes, Some(current.record_id));
    assert_eq!(edited.instance_id, first.instance_id);
    b.shutdown()?;
    clean(root.path())
}

#[tokio::test]
async fn transcript_is_bounded_and_competing_turns_cannot_both_publish() -> Test {
    let root = tempfile::tempdir()?;
    let b = CaptureBridge::start(root.path().join("vault"), root.path().join("keys"))?;
    b.identity()?;
    for i in 1..=7 {
        let cut = b.chat_session(SESSION.into())?;
        let turn = RecordTurnRequest {
            session_id: SESSION.into(),
            turn_id: cut.next_turn,
            model: "worker".into(),
            prompt: format!("Question {i}\nSecond line"),
            reply: format!("Answer {i}"),
        };
        b.capture_at(turn.clone(), None, Some(cut.read_position.clone()))
            .await?;
        assert!(b
            .capture_at(turn, None, Some(cut.read_position))
            .await
            .is_err());
    }
    let cut = b.chat_session(SESSION.into())?;
    assert_eq!(cut.next_turn, "turn-8");
    assert_eq!(cut.recent.len(), 6);
    assert_eq!(cut.recent[0].prompt, "Question 2\nSecond line");
    assert_eq!(cut.recent[5].reply, "Answer 7");
    b.shutdown()?;
    Ok(())
}

#[tokio::test]
async fn legacy_private_pairs_never_reenter_the_checked_suffix() -> Test {
    let root = tempfile::tempdir()?;
    let start = || CaptureBridge::start(root.path().join("vault"), root.path().join("keys"));
    let b = start()?;
    b.identity()?;
    b.record_turn(RecordTurnRequest {
        session_id: SESSION.into(),
        turn_id: "turn-1".into(),
        model: "fixture".into(),
        prompt: format!("Remember preference private-ink = {FIRST}"),
        reply: FIRST.into(),
    })
    .await?;
    b.shutdown()?;
    let b = start()?;
    b.change_declaration(declaration(
        &b.chat_session(SESSION.into())?,
        Operation::Remember,
        Some(FIRST),
    ))?;
    b.change_declaration(declaration(
        &b.chat_session(SESSION.into())?,
        Operation::Withdraw,
        None,
    ))?;
    let s = b.chat_session(SESSION.into())?;
    assert_eq!(s.next_turn, "turn-2");
    assert_eq!(s.withheld_pairs, 1);
    let query = || RecallRequest {
        query: FIRST.into(),
        limit: 6,
    };
    assert!(b.search(query()).await?.records.is_empty());
    assert!(b.recall(query()).await?.records.is_empty());
    assert!(s.anchors.is_empty() && s.recent.is_empty());
    assert!(!serde_json::to_string(&s)?.contains(FIRST));
    b.shutdown()?;
    Ok(())
}
