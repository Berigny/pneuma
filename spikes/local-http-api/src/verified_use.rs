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

pub(super) fn in_vault<T>(dir: &TempDir, f: impl FnOnce(&mut Capturer<'_, SqliteLog>) -> T) -> T {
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

pub(super) fn seed(dir: &TempDir) -> RecordId {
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

fn erase_source(root: &TempDir, id: &RecordId) {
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
    let v = open_vault(&root.path().join("vault"), &root.path().join("keys")).expect("vault");
    let why = pneuma_vault::ErasureReason {
        by: DEFAULT_PERSON.into(),
        kept: None,
    };
    let removed = v.erase(id, &why, &TestSeal, &mut []);
    removed.result.expect("erased");
    drop(removed.vault);
}

#[test]
fn a_removed_source_cannot_earn_new_credit() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    erase_source(&root, &id);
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

fn citation(
    c: &mut Capturer<'_, SqliteLog>,
    source: &RecordId,
    session: &str,
    turn: &str,
    body: &str,
) -> RecordId {
    let hits = vec![(source.clone(), SOURCE.to_owned())];
    let r = record_turn_inner(c, request(session, turn, body), &hits).expect("write observation");
    RecordId::parse(&r.reply_id.expect("reply")).expect("id")
}

fn flag(c: &mut Capturer<'_, SqliteLog>, session: &str, id: &RecordId) {
    c.on_event(HookEvent::TurnFlagged(pneuma_capture::Flag {
        session: SessionRef {
            client: Client::Other,
            id: session.as_bytes().to_vec(),
        },
        record: id.clone(),
    }))
    .expect("flag own reply");
}

fn clear(c: &mut Capturer<'_, SqliteLog>, id: &RecordId, n: u8) {
    c.on_act(pneuma_capture::Act {
        session: SessionRef {
            client: Client::Other,
            id: b"person".to_vec(),
        },
        event: vec![n],
        act: pneuma_capture::ActKind::TaintCleared,
        record: id.clone(),
        with: vec![],
    })
    .expect("person cleared one record");
}

fn factors(c: &Capturer<'_, SqliteLog>, id: &RecordId) -> [u32; 4] {
    let view = c.view(id).expect("view");
    let n = view.counts;
    [n.linked, n.constraint, n.adaptation, u32::from(view.score)]
}

#[test]
fn historical_recount_at_every_cut_and_after_reopen() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    let (reply, head, flagged, cleared) = in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        citation(c, &id, "one", "1", QUOTE);
        citation(c, &id, "two", "2", QUOTE);
        let third = citation(c, &id, "three", "3", QUOTE);
        let head = c.state().head();
        assert_eq!(factors(c, &id), [6, 4, 5, 336]);
        assert_eq!(factors(c, &third)[1], 1);
        flag(c, "three", &third);
        let flagged = c.state().head();
        assert!(c.view(&third).expect("third").tainted);
        assert_eq!(factors(c, &id), [5, 3, 4, 192]);
        assert_eq!(factors(c, &third)[1], 0);
        clear(c, &third, 1);
        let cleared = c.state().head();
        assert_eq!(factors(c, &id), [6, 4, 5, 336]);
        assert_eq!(factors(c, &third)[1], 1);
        clear(c, &third, 1);
        assert_eq!(c.state().head(), cleared);
        (third, head, flagged, cleared)
    });
    in_vault(&root, |c| {
        // Earlier cuts cannot see the future flag or its clearance.
        let mut replay = pneuma_state::State::recounting(pneuma_decide::shipped().expect("rules"));
        let mut cuts = Vec::new();
        for item in c.vault().facts().items() {
            replay.apply(item).expect("fold prefix");
            if [head, flagged, cleared].contains(&item.seq) {
                cuts.push((
                    replay.record(&id).expect("source").score,
                    replay.record(&reply).expect("third").tainted,
                ));
            }
        }
        assert_eq!(cuts, [(336, false), (192, true), (336, false)]);
        c.set_use_recount(true).expect("cold replay");
        assert_eq!(&replay, c.state());
        assert_eq!(factors(c, &id), [6, 4, 5, 336]);
    });
}

#[test]
fn a_late_flag_without_clearance_survives_restart_and_rechecks_bound_recall() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    in_vault(&root, |c| {
        citation(c, &id, "first", "q", QUOTE);
        let reply = citation(c, &id, "next", "q", QUOTE);
        flag(c, "next", &reply);
        assert_eq!(factors(c, &id)[3], 192); // original fold
    });
    in_vault(&root, |c| {
        c.set_use_recount(true).expect("trial");
        let got = recall_inner(
            c,
            RecallRequest {
                query: "Beacon-one".into(),
                limit: 1,
            },
            true,
        )
        .expect("replayed");
        assert_eq!(got.records[0].id, id.as_str());
        assert_eq!(got.records[0].score.as_deref(), Some("120"));
        assert_eq!(factors(c, &id), [4, 2, 3, 120]);
    });
}

#[test]
fn match_observed_while_tainted_needs_its_own_clearance() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        let first = citation(c, &id, "reader", "a", "Unrelated.");
        flag(c, "reader", &first);
        let second = citation(c, &id, "reader", "b", QUOTE);
        let third = citation(c, &id, "reader", "c", &format!("record://{}", id.as_str()));
        assert_eq!(factors(c, &id), [3, 1, 2, 120]);
        clear(c, &first, 1);
        assert_eq!(factors(c, &id), [3, 1, 2, 120]);
        assert!(c.view(&second).expect("tainted").tainted);
        clear(c, &third, 2);
        assert_eq!(factors(c, &id), [4, 1, 2, 120]);
        assert_eq!(factors(c, &second)[1], 0);
        // The earlier quote now wins this family's one source credit.
        clear(c, &second, 3);
        assert_eq!(factors(c, &id), [4, 2, 3, 120]);
        assert_eq!(factors(c, &second)[1], 1);
        assert_eq!(factors(c, &third)[1], 0);
    });
    in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        assert_eq!(factors(c, &id), [4, 2, 3, 120]);
    });
}

#[test]
fn no_new_items_from_clearance_after_erasure() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    let reply = in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        citation(c, &id, "retained", "a", QUOTE);
        let later = citation(c, &id, "later", "b", QUOTE);
        flag(c, "later", &later);
        assert_eq!(factors(c, &id), [4, 2, 3, 120]);
        later
    });
    erase_source(&root, &id);
    in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        clear(c, &reply, 5);
        assert_eq!(factors(c, &reply)[1], 0);
        assert_eq!(factors(c, &id), [4, 2, 3, 120]);
        assert!(c.view(&id).expect("source").erased);
    });
}

async fn reserved(b: &CaptureBridge, session: &str, prompt: &str) -> (RecordTurnRequest, String) {
    let res = b
        .recall_next(
            RecallRequest {
                query: prompt.into(),
                limit: 1,
            },
            session.into(),
        )
        .await
        .expect("reserve");
    let mut req = request(session, &res.next_turn.expect("turn number"), QUOTE);
    req.prompt = prompt.to_owned();
    (req, res.receipt.expect("bound receipt"))
}

#[tokio::test]
async fn numbered_continuation_reuses_the_session_after_cold_opens() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    let mut ids = Vec::new();
    for (number, word) in ["Beacon-one", "Beacon-two", "Beacon-three"]
        .iter()
        .enumerate()
    {
        let b = start(&root);
        let (req, receipt) = reserved(&b, "reader", word).await;
        assert_eq!(req.turn_id, format!("turn-{}", number + 1));
        let row = b.record_bound(req, Some(receipt)).await.expect("capture");
        let grade = row.reply_grade.expect("graded");
        assert_eq!(grade["linked"], if number == 0 { "3" } else { "4" });
        assert_eq!(grade["constraint"], "1");
        ids.push(RecordId::parse(&row.reply_id.expect("reply")).expect("id"));
        b.shutdown().expect("closed");
        assert_eq!(&inspect(&root, &id)[..3], &[4, 2, 3]);
    }
    in_vault(&root, |c| {
        let key = &c.view(&ids[0]).expect("first").session;
        for rid in &ids {
            assert_eq!(&c.view(rid).expect("stored").session, key);
        }
        assert_eq!(
            c.vault()
                .facts()
                .items()
                .iter()
                .filter(|item| item.record.kind == Kind::Session)
                .count(),
            2
        );
    });
    let b = start(&root);
    let (req, receipt) = reserved(&b, "different", "Beacon-four").await;
    assert_eq!(req.turn_id, "turn-1");
    b.record_bound(req, Some(receipt)).await.expect("distinct");
    b.shutdown().expect("closed");
    // The original quote is now common. No extra credit.
    assert_eq!(&inspect(&root, &id)[..3], &[4, 2, 3]);
}

#[tokio::test]
async fn abandoned_reservations_and_concurrent_reads_cannot_bind_old_turns() {
    let root = TempDir::new().expect("temporary");
    let b = start(&root);
    let (req, receipt) = reserved(&b, "reader", "no match").await;
    b.shutdown().expect("closed");
    let b = start(&root);
    assert!(b.record_bound(req, Some(receipt)).await.is_err());
    let (req, receipt) = reserved(&b, "reader", "no match").await;
    let _ = reserved(&b, "reader", "changed request").await;
    assert!(b
        .chat_at_reservation("reader".into(), None, Some(receipt.clone()))
        .is_err());
    assert!(b.record_bound(req, Some(receipt)).await.is_err());
    let (req, receipt) = reserved(&b, "reader", "third").await;
    assert_eq!(req.turn_id, "turn-1");
    b.record_bound(req, Some(receipt))
        .await
        .expect("one valid capture");
    let (next, _) = reserved(&b, "reader", "fourth").await;
    assert_eq!(next.turn_id, "turn-2");
    b.shutdown().expect("closed");
}

#[tokio::test]
async fn erased_or_gapped_history_refuses_resume() {
    for hazard in ["gap", "split", "erased"] {
        let root = TempDir::new().expect("temporary");
        let b = start(&root);
        let rid = b
            .record_turn(request("reader", "turn-1", "First"))
            .await
            .expect("first")
            .reply_id
            .expect("reply");
        let b = if hazard == "split" {
            b.shutdown().expect("cold open");
            start(&root)
        } else {
            b
        };
        if hazard != "erased" {
            b.record_turn(request("reader", "turn-3", "Third"))
                .await
                .expect("third");
        }
        b.shutdown().expect("closed");
        if hazard == "erased" {
            erase_source(&root, &RecordId::parse(&rid).expect("id"));
        }
        let b = start(&root);
        assert!(
            b.recall_next(
                RecallRequest {
                    query: "test".into(),
                    limit: 1
                },
                "reader".into()
            )
            .await
            .is_err(),
            "{hazard}"
        );
        b.shutdown().expect("closed");
    }
}

#[test]
fn losing_quote_never_inherits_an_erased_sources_credit() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    let first = in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        let first = citation(
            c,
            &id,
            "reader",
            "turn-1",
            &format!("record://{}", id.as_str()),
        );
        let second = citation(c, &id, "reader", "turn-2", QUOTE);
        flag(c, "reader", &second);
        clear(c, &second, 1);
        assert_eq!(factors(c, &id), [4, 1, 2, 120]);
        first
    });
    erase_source(&root, &id);
    in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        let session = SessionRef {
            client: Client::Other,
            id: b"reader".to_vec(),
        };
        assert_eq!(c.next_numbered_turn(&session).expect("continued"), 3);
        flag(c, "reader", &first);
        assert_eq!(factors(c, &id), [4, 1, 2, 120]);
    });
    in_vault(&root, |c| {
        c.set_use_recount(true).expect("replay");
        assert_eq!(factors(c, &id), [4, 1, 2, 120]);
    });
}

#[tokio::test]
async fn numbered_recount_does_not_change_ordinary_read_scores() {
    let dir = TempDir::new().expect("temporary");
    let id = seed(&dir);
    in_vault(&dir, |c| {
        citation(c, &id, "first", "q", QUOTE);
        let second = citation(c, &id, "next", "q", QUOTE);
        flag(c, "next", &second);
    });
    let b = start(&dir);
    let request = RecallRequest {
        query: "Beacon-one".into(),
        limit: 1,
    };
    for _ in 0..2 {
        let verified = b
            .recall_next(request.clone(), "new".into())
            .await
            .expect("trial read");
        assert_eq!(verified.records[0].score.as_deref(), Some("120"));
        let original = b.recall(request.clone()).await.expect("ordinary read");
        assert_eq!(original.records[0].score.as_deref(), Some("192"));
    }
    b.shutdown().expect("closed");
}

#[tokio::test]
async fn missing_first_numbered_turn_blocks_a_cold_resume() {
    for number in [3, 47, 2048] {
        let dir = TempDir::new().expect("temporary");
        let b = start(&dir);
        b.record_turn(request("reader", &format!("turn-{number}"), "Only."))
            .await
            .expect("record");
        b.shutdown().expect("closed");
        let b = start(&dir);
        assert!(b
            .recall_next(
                RecallRequest {
                    query: "test".into(),
                    limit: 1
                },
                "reader".into()
            )
            .await
            .is_err());
        b.shutdown().expect("closed");
    }
}

#[tokio::test]
async fn read_only_search_leaves_a_reserved_turn_intact() {
    let root = TempDir::new().expect("temporary");
    let source = seed(&root);
    let bridge = start(&root);
    let (write, receipt) = reserved(&bridge, "reader", "Beacon-one").await;
    let search = bridge
        .search(RecallRequest {
            query: "Beacon".into(),
            limit: 6,
        })
        .await
        .expect("read-only search");
    assert!(search.receipt.is_none() && search.next_turn.is_none());
    assert!(search.records.iter().any(|r| r.id == source.as_str()));
    bridge
        .record_bound(write, Some(receipt))
        .await
        .expect("same reservation");
    let (next, _) = reserved(&bridge, "reader", "Beacon-two").await;
    assert_eq!(next.turn_id, "turn-2");
    bridge.shutdown().expect("closed");
}

#[test]
fn search_shows_a_late_match_after_unicode_case_expansion() {
    let text = format!("{}Northbound route", "İ界".repeat(1400));
    let snippet = search_excerpt(&text, &BTreeSet::from(["northbound".into()]));
    assert!(snippet.contains("Northbound"));
    assert!(snippet.chars().count() <= 1500);
}

#[test]
fn warm_projection_rechecks_scope_walks_and_withdrawal() {
    use pneuma_capture::{Act, ActKind};
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    in_vault(&root, |c| {
        let mut reader = foundation::Cache::default();
        let request = || RecallRequest {
            query: "panels travel".into(),
            limit: 1,
        };
        let cold = reader.read(c, request(), true, false).expect("first");
        let scanned = reader.last_sources;
        let warm = reader.read(c, request(), true, false).expect("second");
        assert!(reader.last_sources < scanned);
        assert_eq!(reader.last_sources, 2);
        assert_eq!(warm.records[0].id, id.as_str());
        assert_eq!(warm.records[0].id, cold.records[0].id);
        assert_eq!(warm.records[0].score, cold.records[0].score);
        c.on_event(HookEvent::ActTaken(Act {
            session: SessionRef {
                client: Client::Other,
                id: b"reader".to_vec(),
            },
            event: vec![9],
            act: ActKind::Withdraw,
            record: id.clone(),
            with: Vec::new(),
        }))
        .expect("withdraw");
        let fresh = reader
            .read(c, request(), true, false)
            .expect("after withdrawal");
        assert!(fresh.records.iter().all(|r| r.id != id.as_str()));
    });
}

#[test]
fn altered_body_does_not_leave_a_cached_absence_at_the_same_head() {
    let root = TempDir::new().expect("temporary");
    let id = seed(&root);
    in_vault(&root, |c| {
        let folder = pneuma_vault::blob_folder(&root.path().join("vault"), &id);
        let path = std::fs::read_dir(folder)
            .expect("fixture")
            .next()
            .expect("blob")
            .expect("entry")
            .path();
        let original = std::fs::read(&path).expect("synthetic bytes");
        std::fs::write(&path, b"damaged").expect("change synthetic blob");
        let mut reader = foundation::Cache::default();
        let request = || RecallRequest {
            query: "southern".into(),
            limit: 1,
        };
        assert!(reader
            .read(c, request(), true, false)
            .expect("withheld")
            .records
            .is_empty());
        std::fs::write(&path, original).expect("restore synthetic blob");
        let fresh = reader.read(c, request(), true, false).expect("retry");
        assert_eq!(fresh.records[0].id, id.as_str());
        std::fs::write(&path, b"damaged").expect("change after indexing");
        assert!(reader
            .read(c, request(), true, false)
            .expect("rechecked")
            .records
            .is_empty());
    });
}

mod application_scale;

#[tokio::test]
async fn only_the_current_local_reservation_can_release_the_checked_suffix() {
    let root = TempDir::new().expect("temporary");
    let b = start(&root);
    b.identity().expect("identity");
    let (req, receipt) = reserved(&b, "reader", "first").await;
    let check = |session: &str| b.chat_at_reservation(session.into(), None, Some(receipt.clone()));
    assert!(check("other").is_err());
    assert_eq!(check("reader").expect("current").next_turn, req.turn_id);
    let _ = reserved(&b, "reader", "changed").await;
    assert!(check("reader").is_err());
    b.shutdown().expect("closed");
}

#[test]
fn warm_search_matches_exhaustive_citations_without_opening_unrelated_bodies() {
    let root = TempDir::new().expect("temporary");
    in_vault(&root, |c| {
        let mut control = Vec::new();
        for (n, answer) in [
            "Café compass cobalt",
            "Compass badges",
            "Cobalt compass",
            "A bronze compass",
            "Irrelevant fixture",
            "Compass compass",
            "Red enamel",
            "Cobalt enamel",
            "Bronze clay",
            "Compass amber",
        ]
        .iter()
        .enumerate()
        {
            let mut turn = request("fixture", &format!("turn-{}", n + 1), answer);
            turn.prompt = "Describe this item".into();
            let record = record_turn_inner(c, turn, &[]).expect("turn");
            let id = record.reply_id.expect("reply");
            let score = c
                .view(&RecordId::parse(&id).expect("id"))
                .expect("state")
                .score;
            control.push((id, score, pneuma_recall::terms(answer)));
        }
        // This pair would outrank other hits if its private prompt were
        // missed. Neither half may be returned or earn use credit.
        let mut hidden = request("fixture", "turn-11", "Compass cobalt enamel");
        hidden.prompt = "remember fact compass = cobalt".into();
        record_turn_inner(c, hidden, &[]).expect("private pair");
        let mut reader = foundation::Cache::default();
        for query in [
            "compass",
            "compass COBALT compass",
            "enamel",
            "badge",
            "café",
            "absent",
        ] {
            let words: BTreeSet<_> = pneuma_recall::terms(query).into_iter().collect();
            let mut expected: Vec<_> = control
                .iter()
                .enumerate()
                .filter_map(|(seq, (id, score, body))| {
                    let hits = words.iter().filter(|word| body.contains(*word)).count();
                    (hits > 0).then_some((hits, *score, seq, id))
                })
                .collect();
            expected.sort_by(|a, b| b.cmp(a));
            for limit in [1, 3, 6] {
                let result = reader
                    .read(
                        c,
                        RecallRequest {
                            query: query.into(),
                            limit,
                        },
                        true,
                        true,
                    )
                    .expect("search");
                let ids: Vec<_> = result.records.iter().map(|r| &r.id).collect();
                assert_eq!(
                    ids,
                    expected.iter().take(limit).map(|r| r.3).collect::<Vec<_>>()
                );
                if query != "compass" || limit != 1 {
                    assert_eq!(reader.last_sources, 2 * ids.len());
                }
            }
        }
    });
}

#[cfg(test)]
mod erasure_scope;

mod replay_parity;
