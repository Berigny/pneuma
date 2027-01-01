//! Verified chat replay and the narrower controlled prompt trial.

#[cfg(feature = "trial-read")]
use pneuma_capture::{screen_streams, ScreenCounts, Stream};
use pneuma_match::Form;
use pneuma_profile::IdemParts;
use pneuma_store::{Head, LogRead};
use pneuma_vault::{content_hash, BlobState};

use super::*;

// A semantic change invalidates every prior read token, even at the same head.
#[cfg(feature = "trial-read")]
const REPLAY_VERSION: &str = "controlled-session/1";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrialSessionRequest {
    pub session_id: String,
}

#[derive(Debug, Serialize)]
pub struct TrialSessionTurn {
    pub turn_id: String,
    pub prompt_id: String,
    pub prompt: String,
}

#[derive(Debug, Serialize)]
pub struct TrialSessionResponse {
    pub replay_version: &'static str,
    pub instance_id: String,
    pub identity_id: String,
    /// Opaque position of this session read at the checked vault head.
    pub read_position: String,
    pub sponsor: String,
    pub session_id: String,
    pub next_turn: String,
    pub turns: Vec<TrialSessionTurn>,
}

/// Append at the identity version, position and next turn of a fresh snapshot.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrialSessionWrite {
    pub identity_id: String,
    pub read_position: String,
    pub turn: RecordTurnRequest,
}

fn single_line(text: &str) -> bool {
    !text.is_empty()
        && text.trim() == text
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

fn open_text(vault: &Vault<SqliteLog>, id: &RecordId) -> Result<String, BridgeError> {
    let Ok((BlobState::Live, Some(bytes))) = vault.open_blob(id) else {
        return Err(BridgeError::TrialBody);
    };
    let parts = decode_body(&bytes).map_err(|_| BridgeError::TrialBody)?;
    let [part] = parts.as_slice() else {
        return Err(BridgeError::TrialBody);
    };
    if part.kind != PartKind::Text || part.form != Form::Text {
        return Err(BridgeError::TrialBody);
    }
    let text = std::str::from_utf8(&part.bytes).map_err(|_| BridgeError::TrialBody)?;
    Ok(text.to_owned())
}

#[cfg(feature = "trial-read")]
fn open_prompt(vault: &Vault<SqliteLog>, id: &RecordId) -> Result<String, BridgeError> {
    let text = open_text(vault, id)?;
    if !single_line(&text) {
        return Err(BridgeError::TrialBody);
    }
    Ok(text)
}

pub(super) fn checked_head(vault: &Vault<SqliteLog>) -> Result<Head, BridgeError> {
    let head = vault
        .log()
        .head()
        .map_err(|e| BridgeError::Capture(e.code_str().into()))?;
    // The vault checks the persisted tip against the log it read into memory.
    vault.check_index_log()?;
    Ok(head)
}

/// A verified transcript is conversational context, never a fact witness.
#[derive(Debug, Serialize)]
pub struct ChatSnapshot {
    pub profile: VerifiedIdentity,
    pub withheld_pairs: usize,
    pub replay_version: &'static str,
    pub session_id: String,
    pub identity_id: String,
    pub read_position: String,
    pub next_turn: String,
    pub recent: Vec<ChatPair>,
    pub anchors: Vec<AnchorView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct ChatPair {
    pub prompt_id: String,
    pub reply_id: String,
    pub prompt: String,
    pub reply: String,
}

const CHAT_VERSION: &str = "chat-session/2";

// Older builds captured private instructions as ordinary chat. A reply
// can quote the very value that a later declaration withdraws.
pub(crate) fn private_instruction(text: &str) -> bool {
    if text
        .trim_start()
        .to_ascii_lowercase()
        .starts_with("find memory")
    {
        return true;
    }
    let mut words = text.split_whitespace().peekable();
    if words
        .peek()
        .is_some_and(|w| w.eq_ignore_ascii_case("please"))
    {
        words.next();
    }
    let action = words
        .next()
        .unwrap_or("")
        .trim_end_matches(':')
        .to_ascii_lowercase();
    let kind = words.next().unwrap_or("").to_ascii_lowercase();
    matches!(
        action.as_str(),
        "remember" | "correct" | "withdraw" | "complete" | "recall" | "summarise" | "draft"
    ) && (matches!(
        kind.as_str(),
        "fact" | "preference" | "relationship" | "work" | "commitment" | "open"
    ) || (action == "remember" && kind == "that"))
}
pub(crate) fn chat_position(
    vault: &Vault<SqliteLog>,
    id: &VerifiedIdentity,
    session_id: &str,
) -> Result<String, BridgeError> {
    let head = checked_head(vault)?;
    Ok(content_hash(
        json!([
            CHAT_VERSION,
            vault.log().log_id(),
            head.seq.to_string(),
            head.entry_hash,
            id.instance_id,
            id.record_id,
            id.sponsor,
            DEFAULT_PERSON,
            SCOPE,
            Client::Other.name(),
            session_id
        ])
        .to_string()
        .as_bytes(),
    ))
}

pub(super) fn chat(
    c: &mut Capturer<'_, SqliteLog>,
    session_id: String,
    query: Option<&str>,
) -> Result<ChatSnapshot, BridgeError> {
    if !single_line(&session_id) || session_id.len() > 512 {
        return Err(BridgeError::TrialCut);
    }
    let head = checked_head(c.vault())?;
    let (identity, anchors) = identity::anchors::session(c.vault(), &session_id)?;
    let session = SessionRef {
        client: Client::Other,
        id: session_id.as_bytes().to_vec(),
    };
    let next = c
        .next_numbered_turn(&session)
        .map_err(|_| BridgeError::TrialCut)?;
    let vault = c.vault();
    let mut recent = Vec::new();
    let mut withheld_pairs = 0;
    if next > 1 {
        let first = vault.idem_key(&IdemParts::Prompt {
            client: session.client.name(),
            session: &session.id,
            prompt: b"turn-1",
        })?;
        let id = vault.holder(&first).ok_or(BridgeError::TrialCut)?;
        let key = vault
            .facts()
            .by_id(&id)
            .and_then(|i| trial_field(&i.record.data, "session"))
            .ok_or(BridgeError::TrialCut)?;
        let mut prompt = None;
        let mut n = 0;
        for item in vault.facts().items() {
            let record = &item.record;
            if record.kind == Kind::NotCaptured && record.subject.key == key {
                return Err(BridgeError::TrialCut);
            }
            if trial_field(&record.data, "session") != Some(key) {
                continue;
            }
            match record.kind {
                Kind::Prompt => prompt = Some(&item.id),
                Kind::Turn => {
                    let source = prompt.take().ok_or(BridgeError::TrialCut)?;
                    if c.view(&item.id)
                        .is_none_or(|v| v.erased || v.withdrawn || v.tainted)
                    {
                        return Err(BridgeError::TrialCut);
                    }
                    n += 1;
                    // The complete chain is checked above. Only the bounded suffix is released.
                    if next - n <= 6 {
                        let prompt = open_text(vault, source)?;
                        if private_instruction(&prompt) {
                            withheld_pairs += 1;
                            continue;
                        }
                        recent.push(ChatPair {
                            prompt_id: source.to_string(),
                            reply_id: item.id.to_string(),
                            prompt,
                            reply: open_text(vault, &item.id)?,
                        });
                    }
                }
                _ => {}
            }
        }
        if n + 1 != next || prompt.is_some() {
            return Err(BridgeError::TrialCut);
        }
    }
    let read_position = chat_position(vault, &identity, &session_id)?;
    let focus = query
        .map(|q| {
            let turns = recent.iter().flat_map(|pair| {
                [
                    (
                        pair.prompt_id.as_str(),
                        pair.prompt_id.as_str(),
                        pair.prompt.clone(),
                    ),
                    (
                        pair.reply_id.as_str(),
                        pair.reply_id.as_str(),
                        pair.reply.clone(),
                    ),
                ]
            });
            let declarations = anchors.iter().map(|a| {
                (
                    a.source_id.as_str(),
                    a.record_id.as_str(),
                    format!("{} {} {}", a.body.kind, a.body.key, a.body.value),
                )
            });
            foundation::focus(vault, &read_position, q, turns.chain(declarations))
        })
        .transpose()?;
    if checked_head(vault)? != head {
        return Err(BridgeError::TrialCut);
    }
    Ok(ChatSnapshot {
        focus,
        replay_version: CHAT_VERSION,
        session_id,
        identity_id: identity.record_id.clone(),
        profile: identity,
        withheld_pairs,
        read_position,
        next_turn: format!("turn-{next}"),
        recent,
        anchors,
    })
}

pub(super) fn check_append(
    c: &mut Capturer<'_, SqliteLog>,
    r: &RecordTurnRequest,
    position: &str,
) -> Result<(), BridgeError> {
    let snap = chat(c, r.session_id.clone(), None)?;
    if snap.read_position != position
        || snap.next_turn != r.turn_id
        || snap.next_turn == "turn-2048"
        || r.prompt.trim().is_empty()
        || r.reply.trim().is_empty()
    {
        return Err(BridgeError::TrialCut);
    }
    Ok(())
}

#[cfg(feature = "trial-read")]
pub(super) fn snapshot(
    capturer: &mut Capturer<'_, SqliteLog>,
    session_id: String,
) -> Result<TrialSessionResponse, BridgeError> {
    if !single_line(&session_id) {
        return Err(BridgeError::TrialCut);
    }
    let head = checked_head(capturer.vault())?;
    // The ordinary identity read can propose bootstrap. The snapshot requires
    // an already signed identity and leaves bootstrap to the identity endpoint.
    let Some(id) = identity::current(capturer.vault())? else {
        return Err(BridgeError::Capture("trial identity unavailable".into()));
    };
    let session = SessionRef {
        client: Client::Other,
        id: session_id.as_bytes().to_vec(),
    };
    // This checks the contiguous numbering, scope, person origin, integrity,
    // complete pairs, previous-reply edges and competing numbered suffixes.
    let next = capturer
        .next_numbered_turn(&session)
        .map_err(|_| BridgeError::TrialCut)?;
    let turns = if next == 1 {
        Vec::new()
    } else {
        prompt_rows(capturer, &session, next - 1)?
    };
    let vault = capturer.vault();
    if checked_head(vault)? != head {
        return Err(BridgeError::TrialCut);
    }
    let position = json!([
        "trial-session-position/0",
        REPLAY_VERSION,
        vault.log().log_id(),
        head.seq.to_string(),
        head.entry_hash,
        id.instance_id,
        id.record_id,
        id.sponsor,
        DEFAULT_PERSON,
        SCOPE,
        session.client.name(),
        session_id,
    ]);
    Ok(TrialSessionResponse {
        replay_version: REPLAY_VERSION,
        instance_id: id.instance_id,
        identity_id: id.record_id,
        read_position: content_hash(position.to_string().as_bytes()),
        sponsor: id.sponsor,
        session_id,
        next_turn: format!("turn-{next}"),
        turns,
    })
}

#[cfg(feature = "trial-read")]
fn prompt_rows(
    capturer: &Capturer<'_, SqliteLog>,
    session: &SessionRef,
    count: usize,
) -> Result<Vec<TrialSessionTurn>, BridgeError> {
    let vault = capturer.vault();
    let first = vault.idem_key(&IdemParts::Prompt {
        client: session.client.name(),
        session: &session.id,
        prompt: b"turn-1",
    })?;
    let anchor = vault.holder(&first).ok_or(BridgeError::TrialCut)?;
    let key = vault
        .facts()
        .by_id(&anchor)
        .and_then(|item| trial_field(&item.record.data, "session"))
        .ok_or(BridgeError::TrialCut)?;

    let clean_screen = ScreenCounts::default().data();
    let mut prompts = Vec::with_capacity(count);
    for item in vault.facts().items() {
        let record = &item.record;
        if record.kind == Kind::NotCaptured && record.subject.key == key {
            return Err(BridgeError::TrialCut);
        }
        if trial_field(&record.data, "session") != Some(key) {
            continue;
        }
        match record.kind {
            Kind::Turn
                if capturer
                    .view(&item.id)
                    .is_none_or(|view| view.erased || view.tainted || view.withdrawn) =>
            {
                return Err(BridgeError::TrialCut);
            }
            Kind::Prompt if record.data.get("screen") == Some(&clean_screen) => {
                prompts.push(&item.id);
            }
            Kind::Prompt => return Err(BridgeError::TrialBody),
            _ => {}
        }
    }
    if prompts.len() != count {
        return Err(BridgeError::TrialCut);
    }

    prompts
        .into_iter()
        .enumerate()
        .map(|(index, id)| {
            Ok(TrialSessionTurn {
                turn_id: format!("turn-{}", index + 1),
                prompt_id: id.as_str().to_owned(),
                prompt: open_prompt(vault, id)?,
            })
        })
        .collect()
}

#[cfg(feature = "trial-read")]
pub(super) fn append(
    capturer: &mut Capturer<'_, SqliteLog>,
    req: TrialSessionWrite,
) -> Result<RecordTurnResponse, BridgeError> {
    if !single_line(&req.turn.prompt) {
        return Err(BridgeError::TrialBody);
    }
    let (_, screen) = screen_streams(&[Stream {
        kind: PartKind::Text,
        form: Form::Text,
        bytes: req.turn.prompt.as_bytes(),
    }]);
    if screen != ScreenCounts::default() {
        return Err(BridgeError::TrialBody);
    }
    let before = snapshot(capturer, req.turn.session_id.clone())?;
    if before.identity_id != req.identity_id
        || before.read_position != req.read_position
        || before.next_turn != req.turn.turn_id
    {
        return Err(BridgeError::TrialCut);
    }
    // The continuity reader reserves up through turn-2048. Leave its final
    // ordinal available so the full prefix remains readable after an append.
    if before.next_turn == "turn-2048" {
        return Err(BridgeError::TrialCut);
    }
    capturer.set_use_recount(false)?;
    let saved = record_turn_inner(capturer, req.turn, &[])?;
    if saved.written != "new" || saved.prompt_id.is_none() || saved.reply_id.is_none() {
        return Err(BridgeError::TrialCut);
    }
    Ok(saved)
}

#[cfg(all(test, feature = "trial-read"))]
mod tests {
    use super::*;
    use pneuma_capture::{Act, ActKind, Flag};
    use tempfile::TempDir;

    const SESSION: &str = "memory-trial";
    const FIRST: &str = "remember fact pigment = Copper";
    const SECOND: &str = "correct fact pigment = Zinc";
    const ACK: &str = "Scripted reply body";

    fn start(root: &TempDir) -> CaptureBridge {
        CaptureBridge::start(root.path().join("vault"), root.path().join("keys")).expect("bridge")
    }

    fn open(root: &TempDir) -> Vault<SqliteLog> {
        open_vault(&root.path().join("vault"), &root.path().join("keys")).expect("vault")
    }

    fn turn(session: &str, number: usize, prompt: &str) -> RecordTurnRequest {
        RecordTurnRequest {
            session_id: session.into(),
            turn_id: format!("turn-{number}"),
            model: "fixture-worker".into(),
            prompt: prompt.into(),
            reply: ACK.into(),
        }
    }

    async fn read(
        bridge: &CaptureBridge,
        session: &str,
    ) -> Result<TrialSessionResponse, BridgeError> {
        bridge
            .trial_session(TrialSessionRequest {
                session_id: session.into(),
            })
            .await
    }

    fn write(at: &TrialSessionResponse, prompt: &str) -> TrialSessionWrite {
        TrialSessionWrite {
            identity_id: at.identity_id.clone(),
            read_position: at.read_position.clone(),
            turn: RecordTurnRequest {
                session_id: at.session_id.clone(),
                turn_id: at.next_turn.clone(),
                model: "fixture-worker".into(),
                prompt: prompt.into(),
                reply: ACK.into(),
            },
        }
    }

    #[tokio::test]
    async fn cold_snapshot_replays_only_the_selected_sessions_exact_prompts() {
        let root = TempDir::new().expect("temporary vault");
        let bridge = start(&root);
        assert!(read(&bridge, SESSION).await.is_err());
        let identity = bridge.identity().expect("initialise identity");
        let empty = read(&bridge, SESSION).await.expect("empty session");
        assert_eq!(empty.next_turn, "turn-1");
        assert!(empty.turns.is_empty());
        let first = bridge
            .record_trial_session(write(&empty, FIRST))
            .await
            .expect("first write");
        bridge
            .record_turn(turn("other-trial", 1, "remember fact pigment = Cobalt"))
            .await
            .expect("other session");
        let second = bridge
            .record_trial_session(write(
                &read(&bridge, SESSION).await.expect("first cut"),
                SECOND,
            ))
            .await
            .expect("second write");
        bridge.shutdown().expect("closed");

        let bridge = start(&root);
        let resumed = read(&bridge, SESSION).await.expect("cold cut");
        assert_eq!(
            serde_json::to_value(&resumed).expect("wire response"),
            json!({
                "instance_id": identity.instance_id,
                "identity_id": identity.record_id,
                "replay_version": "controlled-session/1",
                "read_position": resumed.read_position,
                "sponsor": identity.sponsor,
                "session_id": SESSION,
                "next_turn": "turn-3",
                "turns": [
                    { "turn_id": "turn-1", "prompt_id": first.prompt_id, "prompt": FIRST },
                    { "turn_id": "turn-2", "prompt_id": second.prompt_id, "prompt": SECOND },
                ],
            })
        );
        bridge
            .record_trial_session(write(&resumed, "recall fact pigment"))
            .await
            .expect("append after cold read");
        assert_eq!(
            read(&bridge, SESSION).await.expect("new cut").next_turn,
            "turn-4"
        );
        bridge.shutdown().expect("closed");
    }

    #[tokio::test]
    async fn guarded_write_rejects_stale_identity_and_competing_number() {
        let root = TempDir::new().expect("temporary vault");
        let bridge = start(&root);
        bridge.identity().expect("initialise identity");
        let old = read(&bridge, SESSION).await.expect("before edit");
        let changed = bridge
            .update_identity(
                IdentityRecord {
                    name: "Fixture identity".into(),
                    ..IdentityRecord::default()
                }
                .into(),
            )
            .expect("new version");
        assert!(bridge
            .record_trial_session(write(&old, FIRST))
            .await
            .is_err());
        let head = read(&bridge, SESSION).await.expect("after edit");
        assert_eq!(head.identity_id, changed.record_id);
        assert!(head.turns.is_empty());
        let (a, b) = tokio::join!(
            bridge.record_trial_session(write(&head, FIRST)),
            bridge.record_trial_session(write(&head, "remember fact pigment = Ochre")),
        );
        assert_ne!(a.is_ok(), b.is_ok());
        let saved = a.or(b).expect("one append");
        let head = read(&bridge, SESSION).await.expect("current cut");
        assert_eq!(head.turns.len(), 1);
        assert_eq!(Some(&head.turns[0].prompt_id), saved.prompt_id.as_ref());
        bridge
            .withdraw_identity(changed.record_id)
            .expect("withdraw current identity");
        assert!(bridge
            .record_trial_session(write(&head, SECOND))
            .await
            .is_err());
        bridge.shutdown().expect("closed");
    }

    #[tokio::test]
    async fn invalid_and_split_numbered_histories_hold() {
        for (first, last) in [(2, None), (1, Some(2)), (1, Some(3))] {
            let root = TempDir::new().expect("temporary vault");
            let bridge = start(&root);
            bridge.identity().expect("initialise identity");
            bridge
                .record_turn(turn(SESSION, first, FIRST))
                .await
                .expect("seed");
            bridge.shutdown().expect("closed");
            // An ordinary cold write can put the suffix under a different stored key.
            let bridge = start(&root);
            if let Some(last) = last {
                bridge
                    .record_turn(turn(SESSION, last, SECOND))
                    .await
                    .expect("split suffix");
            }
            assert!(read(&bridge, SESSION).await.is_err(), "{first}, {last:?}");
            bridge.shutdown().expect("closed");
        }
    }

    #[tokio::test]
    async fn lines_must_be_safe_and_a_duplicate_reply_breaks_the_pair() {
        let root = TempDir::new().expect("temporary vault");
        let bridge = start(&root);
        bridge.identity().expect("initialise identity");
        assert!(read(&bridge, "bad\nsession").await.is_err());
        let head = read(&bridge, SESSION).await.expect("initial cut");
        assert!(bridge
            .record_trial_session(write(&head, "first\nsecond"))
            .await
            .is_err());
        bridge
            .record_turn(turn("unsafe-line", 1, "first\nsecond"))
            .await
            .expect("ordinary capture can store multiline text");
        assert!(read(&bridge, "unsafe-line").await.is_err());

        let head = read(&bridge, SESSION)
            .await
            .expect("after other session write");
        bridge
            .record_trial_session(write(&head, FIRST))
            .await
            .expect("first write");
        let mut duplicate = turn(SESSION, 1, FIRST);
        duplicate.model = "different-worker".into();
        duplicate.reply = "Different reply body".into();
        let extra = bridge
            .record_turn(duplicate)
            .await
            .expect("ordinary late delivery");
        assert_eq!(extra.written, "new");
        assert!(read(&bridge, SESSION).await.is_err());
        bridge.shutdown().expect("closed");
    }

    #[tokio::test]
    async fn tainted_or_withdrawn_reply_refuses_the_whole_session() {
        for withdraw in [false, true] {
            let root = TempDir::new().expect("temporary vault");
            let bridge = start(&root);
            bridge.identity().expect("initialise identity");
            let saved = bridge
                .record_turn(turn(SESSION, 1, FIRST))
                .await
                .expect("source");
            bridge.shutdown().expect("closed");
            let id = RecordId::parse(&saved.reply_id.expect("reply id")).expect("record id");
            let session = SessionRef {
                client: Client::Other,
                id: SESSION.as_bytes().to_vec(),
            };
            {
                let mut vault = open(&root);
                let mut capturer = Capturer::new(
                    &mut vault,
                    pneuma_decide::shipped().expect("rules"),
                    SCOPE,
                    Box::new(OsEntropy),
                    Box::new(SystemClock),
                )
                .expect("capturer")
                .with_settings(Settings {
                    idle_ms: Some(0),
                    person: Some(DEFAULT_PERSON.into()),
                })
                .expect("settings");
                capturer
                    .next_numbered_turn(&session)
                    .expect("reattach source session");
                if withdraw {
                    capturer
                        .on_act(Act {
                            session,
                            event: b"withdrawal".to_vec(),
                            act: ActKind::Withdraw,
                            record: id,
                            with: Vec::new(),
                        })
                        .expect("withdrawal");
                } else {
                    capturer
                        .on_event(HookEvent::TurnFlagged(Flag {
                            session,
                            record: id,
                        }))
                        .expect("flag");
                }
            }
            let bridge = start(&root);
            assert!(read(&bridge, SESSION).await.is_err());
            assert!(bridge.chat_session(SESSION.into()).is_err());
            bridge.shutdown().expect("closed");
        }
    }

    #[tokio::test]
    async fn erased_correction_refuses_the_entire_prefix() {
        struct TestSeal;
        impl pneuma_vault::RecoverySeal for TestSeal {
            fn seal(
                &self,
                generation: u64,
                _: &Key,
                _: &[u8; pneuma_vault::RECOVERY_LEN],
                _: &mut dyn Entropy,
            ) -> Result<Vec<u8>, pneuma_vault::VaultError> {
                Ok(generation.to_be_bytes().to_vec())
            }
        }

        let root = TempDir::new().expect("temporary vault");
        let bridge = start(&root);
        bridge.identity().expect("initialise identity");
        bridge
            .record_turn(turn(SESSION, 1, FIRST))
            .await
            .expect("first");
        let prior = read(&bridge, SESSION).await.expect("first cut");
        let correction = bridge
            .record_trial_session(write(&prior, SECOND))
            .await
            .expect("correction");
        bridge.shutdown().expect("closed");

        let id = RecordId::parse(&correction.prompt_id.expect("prompt id")).expect("record id");
        let reason = pneuma_vault::ErasureReason {
            by: DEFAULT_PERSON.into(),
            kept: None,
        };
        let removed = open(&root).erase(&id, &reason, &TestSeal, &mut []);
        removed.result.expect("erase correction");
        drop(removed.vault);
        let bridge = start(&root);
        bridge.identity().expect("identity still available");
        assert!(bridge.chat_session(SESSION.into()).is_err());
        assert!(read(&bridge, SESSION).await.is_err());
        assert!(bridge
            .record_trial_session(write(&prior, "recall fact pigment"))
            .await
            .is_err());
        bridge.shutdown().expect("closed");
    }
}
