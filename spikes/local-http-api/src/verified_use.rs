//! Scripted hook inputs and an actual vault. The bridge never manufactures
//! display, setting or next-prompt evidence for an ordinary chat.
use super::*;
use pneuma_capture::{Applies, Switch};
use tempfile::TempDir;

const QUOTE: &str = "Amber panels travel through the southern gate after every second quiet bell";
const SOURCE: &str = "Beacon-one Beacon-two Beacon-three Beacon-four Beacon-a Beacon-b Beacon-c Beacon-1 Beacon-2 Beacon-3. Amber panels travel through the southern gate after every second quiet bell.";
fn query(session: &str, turn: &str) -> String {
    format!("Beacon-{}", if turn == "q" { session } else { turn })
}

fn in_vault<T>(dir: &TempDir, f: impl FnOnce(&mut Capturer<'_, SqliteLog>) -> T) -> T {
    let mut vault = open_vault(&dir.path().join("vault"), &dir.path().join("keys")).expect("vault");
    let mut c = Capturer::new(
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
    f(&mut c)
}

fn seed(dir: &TempDir) -> RecordId {
    in_vault(dir, |c| {
        let part = |turn: u8, text: &str| Turn {
            session: SessionRef {
                client: Client::Other,
                id: b"origin".to_vec(),
            },
            turn: vec![turn],
            event: None,
            bytes: text.as_bytes().to_vec(),
            labels: Label::ALL.into_iter().collect(),
            origin: Origin::Person,
            prior: Prior::NotGiven,
        };
        for event in [
            HookEvent::CaptureSwitched(Switch {
                applies: Applies::Project(Client::Other),
                on: false,
            }),
            HookEvent::CaptureSwitched(Switch {
                applies: Applies::Project(Client::Other),
                on: true,
            }),
            HookEvent::PromptSubmitted(part(0, "Begin.")),
            HookEvent::ReplyStopped(part(0, "Ready.")),
            HookEvent::PromptSubmitted(part(1, "Describe the panels.")),
            HookEvent::ReplyStopped(part(1, SOURCE)),
            HookEvent::ReplyDisplayed(part(1, SOURCE)),
            HookEvent::PromptSubmitted(part(2, "Carry on.")),
        ] {
            c.on_event(event).expect("observed event");
        }
        c.vault()
            .facts()
            .items()
            .iter()
            .rev()
            .find(|e| e.record.kind == Kind::Turn)
            .expect("source")
            .id
            .clone()
    })
}

fn inspect(dir: &TempDir, id: &RecordId) -> [u32; 5] {
    in_vault(dir, |c| {
        let v = c.view(id).expect("replayed");
        let n = v.counts;
        assert_eq!(n.intact, 6);
        [
            n.linked,
            n.constraint,
            n.adaptation,
            u32::from(v.score),
            c.vault()
                .facts()
                .items()
                .iter()
                .filter(|e| e.record.kind == Kind::Check)
                .count() as u32,
        ]
    })
}

fn start(dir: &TempDir) -> CaptureBridge {
    CaptureBridge::start(dir.path().join("vault"), dir.path().join("keys")).expect("bridge")
}

fn request(session: &str, turn: &str, reply: &str) -> RecordTurnRequest {
    RecordTurnRequest {
        session_id: session.into(),
        turn_id: turn.into(),
        model: "offline".into(),
        prompt: query(session, turn),
        reply: reply.into(),
    }
}

async fn observe(b: &CaptureBridge, session: &str, turn: &str) -> String {
    let observed = b
        .recall_bound(
            RecallRequest {
                query: query(session, turn),
                limit: 1,
            },
            Some(TurnBinding {
                session_id: session.into(),
                turn_id: turn.into(),
            }),
        )
        .await
        .expect("recall");
    assert_eq!(observed.records[0].text, SOURCE);
    observed.receipt.expect("receipt")
}

#[tokio::test]
async fn quotes_persist_and_mature_across_real_reopens() {
    let dir = TempDir::new().expect("temporary");
    let id = seed(&dir);
    assert_eq!(inspect(&dir, &id), [3, 1, 2, 120, 0]);
    for (session, expected) in [
        ("one", [4, 2, 3, 120, 2]),
        ("two", [5, 3, 4, 192, 4]),
        ("three", [6, 4, 5, 336, 6]),
    ] {
        let b = start(&dir);
        let token = observe(&b, session, "q").await;
        let reply = b
            .record_bound(request(session, "q", QUOTE), Some(token))
            .await
            .expect("record");
        assert!(reply.reply_id.is_some());
        b.shutdown().expect("closed");
        assert_eq!(inspect(&dir, &id), expected);
    }
    // Three previous quoting replies now make the span common.
    let b = start(&dir);
    let token = observe(&b, "four", "q").await;
    b.record_bound(request("four", "q", QUOTE), Some(token))
        .await
        .expect("record");
    b.shutdown().expect("closed");
    assert_eq!(inspect(&dir, &id), [6, 4, 5, 336, 6]);
}

#[tokio::test]
async fn one_session_and_id_only_credit() {
    let dir = TempDir::new().expect("temporary");
    let id = seed(&dir);
    let b = start(&dir);
    for turn in ["a", "b"] {
        let token = observe(&b, "repeat", turn).await;
        b.record_bound(request("repeat", turn, QUOTE), Some(token))
            .await
            .expect("repeat");
    }
    let token = observe(&b, "id", "c").await;
    let cite = format!("record://{}", id.as_str());
    b.record_bound(request("id", "c", &cite), Some(token))
        .await
        .expect("cite");
    b.shutdown().expect("closed");
    assert_eq!(inspect(&dir, &id), [5, 2, 3, 120, 6]);
}

#[tokio::test]
async fn stale_wrong_and_short_returns_do_not_upgrade() {
    let dir = TempDir::new().expect("temporary");
    let id = seed(&dir);
    let b = start(&dir);
    let expired = observe(&b, "s", "1").await;
    b.shutdown().expect("closed");
    let b = start(&dir);
    b.record_bound(request("s", "1", QUOTE), Some(expired))
        .await
        .expect("cold");
    let mismatch = observe(&b, "s", "2").await;
    b.record_bound(request("other", "2", QUOTE), Some(mismatch))
        .await
        .expect("other");
    let short = observe(&b, "s", "3").await;
    b.record_bound(request("s", "3", "Amber panels"), Some(short))
        .await
        .expect("short");
    b.shutdown().expect("closed");
    assert_eq!(inspect(&dir, &id), [3, 1, 2, 120, 0]);
}

#[test]
fn changed_body_withdrawal_and_taint_refuse_credit() {
    use pneuma_capture::{Act, ActKind, Flag};
    for hazard in [
        "changed",
        "withdrawn",
        "tainted",
        "duplicate",
        "wrong scope",
    ] {
        let root = TempDir::new().expect("temporary");
        let id = seed(&root);
        in_vault(&root, |c| {
            let session = SessionRef {
                client: Client::Other,
                id: b"reader".to_vec(),
            };
            if hazard == "withdrawn" {
                c.on_event(HookEvent::ActTaken(Act {
                    session: session.clone(),
                    event: vec![7],
                    act: ActKind::Withdraw,
                    record: id.clone(),
                    with: Vec::new(),
                }))
                .expect("withdraw");
            }
            if hazard == "tainted" {
                let before = record_turn_inner(c, request("reader", "previous", "First."), &[])
                    .expect("turn")
                    .reply_id
                    .expect("reply");
                c.on_event(HookEvent::TurnFlagged(Flag {
                    session,
                    record: RecordId::parse(&before).expect("identifier"),
                }))
                .expect("flag");
            }
            let mut hits = vec![(id.clone(), SOURCE.to_owned())];
            match hazard {
                "changed" => hits[0].1.push('!'),
                "duplicate" => hits.push(hits[0].clone()),
                "wrong scope" => {
                    let other = TempDir::new().expect("other vault");
                    hits[0].0 = seed(&other);
                }
                _ => {}
            }
            let rec =
                record_turn_inner(c, request("reader", "later", QUOTE), &hits).expect("written");
            assert!(rec.reply_id.is_some());
        });
        assert_eq!(inspect(&root, &id)[4], 0, "{hazard}");
    }
}

#[test]
fn bound_context_excludes_other_projects_in_the_same_vault() {
    let dir = TempDir::new().expect("temporary");
    let id = seed(&dir);
    {
        let mut vault =
            open_vault(&dir.path().join("vault"), &dir.path().join("keys")).expect("vault");
        let mut other = Capturer::new(
            &mut vault,
            pneuma_decide::shipped().expect("rules"),
            "abababababababababababababababab",
            Box::new(OsEntropy),
            Box::new(SystemClock),
        )
        .expect("other project")
        .with_settings(Settings {
            idle_ms: Some(0),
            person: Some(DEFAULT_PERSON.into()),
        })
        .expect("settings");
        record_turn_inner(
            &mut other,
            request("outside", "a", "Beacon-a from another project"),
            &[],
        )
        .expect("foreign turn");
    }
    in_vault(&dir, |c| {
        let response = recall_inner(
            c,
            RecallRequest {
                query: query("here", "a"),
                limit: 6,
            },
            true,
        )
        .expect("scoped");
        assert_eq!(response.records.len(), 1);
        assert_eq!(response.records[0].id, id.as_str());
        let hits = vec![(id, SOURCE.to_owned())];
        let response =
            record_turn_inner(c, request("here", "a", QUOTE), &hits).expect("same scope");
        assert_eq!(response.reply_grade.expect("graded")["constraint"], "1");
    });
}

#[test]
fn returned_prompt_can_defeat_a_quote_but_never_earn_credit() {
    let dir = TempDir::new().expect("temporary");
    let id = seed(&dir);
    in_vault(&dir, |c| {
        let mut echo = request("echo", "one", "Acknowledged.");
        echo.prompt = QUOTE.to_owned();
        let rec = record_turn_inner(c, echo, &[]).expect("prompt");
        let prompt = RecordId::parse(&rec.prompt_id.expect("prompt id")).expect("valid");
        let hits = vec![(id.clone(), SOURCE.to_owned()), (prompt, QUOTE.to_owned())];
        record_turn_inner(c, request("reader", "two", QUOTE), &hits).expect("record");
    });
    assert_eq!(inspect(&dir, &id)[4], 0);
}

#[tokio::test]
async fn forged_or_consumed_receipts_cannot_be_used() {
    let dir = TempDir::new().expect("temporary");
    let id = seed(&dir);
    let b = start(&dir);
    let original = observe(&b, "s", "1").await;
    b.record_bound(request("s", "1", QUOTE), Some("invented".into()))
        .await
        .expect("forged");
    b.record_bound(request("s", "1", QUOTE), Some(original))
        .await
        .expect("late");
    let mut wrong = request("s", "2", QUOTE);
    let receipt = observe(&b, "s", "2").await;
    wrong.prompt = "Different prompt".into();
    b.record_bound(wrong, Some(receipt)).await.expect("swapped");
    b.shutdown().expect("closed");
    assert_eq!(inspect(&dir, &id)[4], 0);
}

#[test]
fn a_removed_source_cannot_earn_new_credit() {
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
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    let v = open_vault(&root.path().join("vault"), &root.path().join("keys")).expect("vault");
    let why = pneuma_vault::ErasureReason {
        by: DEFAULT_PERSON.into(),
        kept: None,
    };
    let removed = v.erase(&id, &why, &TestSeal, &mut []);
    removed.result.expect("erased");
    drop(removed.vault);
    in_vault(&root, |c| {
        let hits = vec![(id.clone(), SOURCE.to_owned())];
        let rec = record_turn_inner(c, request("reader", "later", QUOTE), &hits).expect("written");
        assert!(rec.reply_id.is_some());
        assert!(c
            .vault()
            .facts()
            .items()
            .iter()
            .all(|item| item.record.kind != Kind::Check));
    });
}
