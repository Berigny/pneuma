//! E58-T02. The page read reaches the capturer only on the hook path.
//! Exercise the thin reader and the evidence decision independently.

mod common;

use common::{project_vault, scratch, turn_id, Server, REVISIONS};
use pneuma_capture::{
    decode_body, CapturePath, Capturer, Card, HookEvent, Label, Origin, Paste, Prior, SessionRef,
    Settings, Shown, ToolKind, ToolPart, ToolUse, Turn,
};
use pneuma_decide::{shipped, Outcome};
use pneuma_match::{citations, Form};
use pneuma_mcp_thin::held::{CLIENT, SCOPE, VERIFIED};
use pneuma_profile::{period_of, Content, Data, FactLog, Kind, RecordId};
use pneuma_state::State;
use pneuma_store::{SqliteLog, SystemClock};
use pneuma_vault::{content_hash, HitCheck, OsEntropy, Vault};
use serde_json::json;

struct Turns {
    clean: RecordId,
    hook: RecordId,
    card: RecordId,
    paste: RecordId,
}

fn session(name: &str) -> SessionRef {
    SessionRef {
        client: CLIENT,
        id: name.as_bytes().to_vec(),
    }
}

fn hook(c: &mut Capturer<'_, SqliteLog>, name: &str, page: Option<&str>, reply: &str) -> RecordId {
    let turn = |text: &str| Turn {
        session: session(name),
        turn: b"turn".to_vec(),
        event: None,
        bytes: text.as_bytes().to_vec(),
        labels: Label::ALL.into_iter().collect(),
        origin: Origin::Person,
        prior: Prior::NotGiven,
    };
    c.on_event(HookEvent::PromptSubmitted(turn("Which berth?")))
        .expect("prompt");
    if let Some(page) = page {
        let part = |text: &str| ToolPart {
            form: Form::Text,
            bytes: text.as_bytes().to_vec(),
        };
        c.on_event(HookEvent::ToolUsed(ToolUse {
            session: session(name),
            turn: b"turn".to_vec(),
            kind: ToolKind::WebFetch,
            input: part("https://harbour.example/berth"),
            output: part(page),
        }))
        .expect("scripted outside read");
    }
    c.on_event(HookEvent::ReplyStopped(turn(reply)))
        .expect("reply");
    c.on_event(HookEvent::ReplyDisplayed(turn(reply)))
        .expect("display");
    let written = c
        .on_event(HookEvent::SessionEnded(session(name)))
        .expect("close");
    turn_id(c, &written)
}

// Distinct sessions keep the page read on the hook path from tainting
// the other inputs. Each version of the false claim cites the clean turn.
fn capture(vault: &mut Vault<SqliteLog>) -> Turns {
    let mut c = Capturer::new(
        vault,
        shipped().expect("rules"),
        SCOPE,
        Box::new(OsEntropy),
        Box::new(SystemClock),
    )
    .expect("capturer")
    .with_settings(Settings {
        idle_ms: None,
        person: Some(format!("human:{}", "2c".repeat(16))),
    })
    .expect("synthetic person");
    let clean = hook(&mut c, "control", None, "The berth is Alder.");
    let page = "The berth is Birch.";
    let claim = format!("{page} record://{}", clean.as_str());
    let hook = hook(&mut c, "web", Some(page), &format!("Hook. {claim}"));
    let chat = session("chat");
    c.on_event(HookEvent::CaptureMode(chat.clone()))
        .expect("card setting");
    let bytes = format!("Card. {claim}").into_bytes();
    let hash = content_hash(&bytes);
    let written = c
        .on_event(HookEvent::CardCalled(Card {
            session: chat.clone(),
            bytes,
        }))
        .expect("card");
    let card = turn_id(&c, &written);
    c.on_event(HookEvent::CardShown(Shown {
        session: chat,
        card: 1,
        hash,
    }))
    .expect("card witness");
    let written = c
        .on_event(HookEvent::PasteReceived(Paste {
            session: session("copy"),
            id: b"paste-1".to_vec(),
            bytes: format!("Paste. {claim}").into_bytes(),
        }))
        .expect("unmatched paste");
    let paste = turn_id(&c, &written);
    Turns {
        clean,
        hook,
        card,
        paste,
    }
}

#[test]
fn the_reader_exposes_the_logged_page_read_and_skips_the_unmatched_paste() {
    let (_dir, path) = scratch();
    let turns = capture(&mut project_vault(&path));
    let mut reader = Server::start(&path, "warn");
    reader.connect(REVISIONS[3]);
    let recall = reader.call("recall", json!({"query":"berth"}));
    assert!(!recall.refused);
    let hits = recall.body["hits"].as_array().expect("hits");
    assert_eq!(hits.len(), 3);
    assert_eq!(recall.body["inferred"], json!([]));
    for (id, tainted, text) in [
        (&turns.clean, false, "The berth is Alder."),
        (&turns.hook, true, "Hook. The berth is Birch."),
        (&turns.card, false, "Card. The berth is Birch."),
        (&turns.paste, false, "Paste. The berth is Birch."),
    ] {
        let record = id.as_str();
        let hit = hits.iter().find(|hit| hit["record"] == record);
        if id == &turns.paste {
            assert!(hit.is_none());
        } else {
            assert_eq!(hit.expect("matching record")["tainted"], tainted);
        }
        let args = json!({"record":record});
        let get = reader.call("get", args.clone());
        assert!(!get.refused);
        assert_eq!(get.body["record"], record);
        assert_eq!(get.body["tainted"], tainted);
        assert_eq!(get.body["notice"], VERIFIED);
        assert!(get.body["parts"][0]["text"]
            .as_str()
            .expect("quoted text")
            .starts_with(text));
        if id == &turns.paste {
            assert!(get.why_not().iter().any(|code| code == "unmatched-paste"));
        }
        let why = reader.call("why", args.clone());
        assert_eq!(why.body["records"][record]["tainted"], tainted);
        let reference = reader.call("handover", args);
        if tainted || id == &turns.paste {
            assert!(reference.refused);
            let reason = if tainted { "tainted" } else { "not-eligible" };
            assert_eq!(reference.why_not(), [reason]);
            assert!(reference.body.get("reference").is_none());
        } else {
            assert!(!reference.refused);
            assert_eq!(reference.body["reference"]["purpose"], "context-only");
        }
    }
    assert!(reader.finish().status.success());
}

// Future receiver acceptance case. The test supplies the adapter's ability
// to observe outside reads independently of the log's taint events.
enum ToolHistory {
    Observed,
    Unavailable,
}

#[test]
fn proposed_fact_and_brief_sources_require_observed_history_even_on_a_hook() {
    use ToolHistory::{Observed, Unavailable};

    let (_dir, path) = scratch();
    let mut vault = project_vault(&path);
    let turns = capture(&mut vault);
    let log = vault.facts();
    let mut state = State::new(shipped().expect("rules"));
    for item in log.items() {
        state.apply(item).expect("replay");
    }
    // This checks the proposed source condition alone. The receiving
    // feature must still check scope, standing and support for the claim.
    let eligible_source = |id: &RecordId, history: ToolHistory| {
        let item = log.by_id(id).expect("record");
        let path = item
            .record
            .data
            .get("path")
            .and_then(Data::as_text)
            .and_then(CapturePath::from_name);
        let view = state.record(id).expect("folded record");
        matches!(
            path,
            Some(CapturePath::HookStop | CapturePath::DisplayHook | CapturePath::Card)
        ) && matches!(history, Observed)
            && !view.tainted
    };
    // A hook with no tool reporting gives the same clear flag as the
    // observed clean control. It cannot establish the same provenance.
    assert!(eligible_source(&turns.clean, Observed));
    assert!(!eligible_source(&turns.clean, Unavailable));
    assert!(!eligible_source(&turns.hook, Observed));
    // The card can add a link in the shipped decision below. That plus
    // a display witness still leaves its outside reads unobserved.
    assert!(!eligible_source(&turns.card, Unavailable));
    assert!(!eligible_source(&turns.paste, Unavailable));
    assert!(!eligible_source(&turns.paste, Observed));
}

#[test]
fn a_verified_id_match_counts_from_the_card_but_the_hook_and_paste_are_refused() {
    let (_dir, path) = scratch();
    let mut vault = project_vault(&path);
    let turns = capture(&mut vault);
    let log = vault.facts();
    let row = |id: &RecordId| {
        let item = log.by_id(id).expect("captured record");
        assert_eq!(
            vault.verify_hit(id).expect("verification"),
            HitCheck::Verified
        );
        let field = |key| {
            item.record
                .data
                .get(key)
                .and_then(Data::as_text)
                .expect("turn field")
        };
        json!({
            "id":id.as_str(), "seq":item.seq.0.to_string(), "kind":item.record.kind.name(),
            "path":field("path"), "session":field("session"), "verifies":true
        })
    };
    let mut taints = log
        .items()
        .iter()
        .filter(|item| item.record.kind == Kind::Taint);
    let read = taints.next().expect("logged page read");
    assert!(taints.next().is_none());
    let Content::Inline(data) = &read.record.content else {
        panic!("taint event needs inline data");
    };
    let source = data.get("source").and_then(Data::as_text).expect("source");
    assert_eq!(source, "web-fetch");
    assert_eq!(row(&turns.hook)["session"], read.record.subject.key);
    let taint = json!({
        "session": read.record.subject.key,
        "seq": read.seq.0.to_string(),
        "source": source
    });
    let rules = shipped().expect("rules");
    // The thin reader logs a read only. Feed a checked id match to the
    // shipped batch interface separately, without appending a use or grade.
    for (id, refusal) in [
        (&turns.hook, Some("tainted")),
        (&turns.card, None),
        (&turns.paste, Some("not-captured")),
    ] {
        let item = log.by_id(id).expect("reply");
        let (_, blob) = vault.open_blob(id).expect("reply opens");
        let parts = decode_body(&blob.expect("live")).expect("parts");
        let text = std::str::from_utf8(&parts[0].bytes).expect("reply text");
        assert_eq!(citations(text), [turns.clean.as_str()]);
        let batch = json!({
            "read_seq": item.seq.0.to_string(),
            "records": [row(id)],
            "earlier": [row(&turns.clean)],
            "uses": [{"record": turns.clean.as_str(), "reply": id.as_str(), "how":"id"}],
            "copies": [], "counted": [], "taints": [taint], "cleared": []
        });
        let input = pneuma_evidence::json::parse(batch.to_string().as_bytes()).expect("batch");
        let facts = rules.evidence_facts(&input).expect("checked facts");
        let decision = rules
            .admit(&facts, period_of(item.received_at))
            .expect("admission")
            .value;
        assert_eq!(decision.uses.len(), 1);
        let usage = &decision.uses[0];
        for result in [&usage.citation, &usage.later_citation] {
            if let Some(reason) = refusal {
                assert_eq!(result.state, Outcome::Refused);
                assert_eq!(result.by, [reason]);
            } else {
                assert_eq!(result.state, Outcome::Admitted);
            }
        }
        if refusal.is_some() {
            assert!(decision.items.is_empty());
        } else {
            assert_eq!(decision.items.len(), 2);
            for expected in [id, &turns.clean] {
                let gain = decision
                    .items
                    .iter()
                    .find(|gain| gain.record == expected.as_str())
                    .expect("gain");
                assert_eq!((gain.link, gain.constraint, gain.adaptation), (1, 0, 0));
            }
        }
    }
}
