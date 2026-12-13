//! Every case of `spikes/vectors/capture/turns.json` through the crate: the
//! scripted sessions on MemLog and SqliteLog, record for record, the stored
//! parts, the screen counts and the pure batches (contract sections 2 to 5).

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use common::*;
use evidence_store::{MemLog, ScriptClock, SqliteLog};
use pneuma_capture::{
    build_batch, decode_body, encode_body, screen_streams, Act, CaptureError, CapturePath,
    Captured, Capturer, Card, Client, ClosedTurn, Display, Head, HookEvent, Label, NewPrompt,
    Origin, Paste, PromptRef, Reply, ScreenCounts, SessionRef, StoredPart, Stream, ToolPart,
    ToolUse, Turn,
};
use pneuma_match::Form;
use pneuma_place::PartKind;
use pneuma_profile::{seal, Kind, RecordId, Seq, Timestamp};
use pneuma_screen::Class;
use pneuma_vault::{Ledger, SeededEntropy, Written};
use serde_json::Value;

fn cases() -> Vec<Value> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spikes/vectors/capture/turns.json");
    let text = std::fs::read_to_string(path).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(file["contract"], "capture");
    file["cases"].as_array().unwrap().clone()
}

fn named(prefix: &str) -> Vec<Value> {
    let out: Vec<Value> = cases()
        .into_iter()
        .filter(|c| c["name"].as_str().unwrap().starts_with(prefix))
        .collect();
    assert!(!out.is_empty(), "no {prefix} case");
    out
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("{v} is not a string"))
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

/// A text member, or a utf8_hex carrier.
fn bytes(v: &Value) -> Vec<u8> {
    match v {
        Value::String(t) => t.as_bytes().to_vec(),
        _ => hex(s(&v["utf8_hex"])),
    }
}

fn time(v: &Value) -> Timestamp {
    evidence_core::time::parse(s(v)).unwrap()
}

fn form(v: &Value) -> Form {
    match s(v) {
        "text" => Form::Text,
        "json" => Form::Json,
        other => panic!("form {other}"),
    }
}

fn part_kind(v: &Value) -> PartKind {
    match s(v) {
        "text" => PartKind::Text,
        "tool-use" => PartKind::ToolUse,
        "tool-result" => PartKind::ToolResult,
        other => panic!("part kind {other}"),
    }
}

fn session_of(e: &Value) -> SessionRef {
    SessionRef {
        client: Client::from_name(e["client"].as_str().unwrap_or("claude-code")).unwrap(),
        id: s(&e["session"]).as_bytes().to_vec(),
    }
}

fn labels(v: &Value) -> BTreeSet<Label> {
    match v.as_array() {
        Some(list) => list
            .iter()
            .map(|l| Label::from_name(s(l)).unwrap())
            .collect(),
        None => Label::ALL.into_iter().collect(),
    }
}

fn turn_of(e: &Value) -> Turn {
    Turn {
        session: session_of(e),
        turn: s(&e["turn"]).as_bytes().to_vec(),
        event: e["event_id"].as_str().map(|x| x.as_bytes().to_vec()),
        bytes: bytes(&e["text"]),
        labels: labels(&e["labels"]),
        origin: Origin::from_name(e["origin"].as_str().unwrap_or("person")).unwrap(),
    }
}

fn tool_part(v: &Value) -> ToolPart {
    ToolPart {
        form: form(&v["form"]),
        bytes: bytes(&v["text"]),
    }
}

fn event(e: &Value) -> HookEvent {
    match s(&e["event"]) {
        "prompt" => HookEvent::PromptSubmitted(turn_of(e)),
        "stop" => HookEvent::ReplyStopped(turn_of(e)),
        "display" => HookEvent::ReplyDisplayed(turn_of(e)),
        "tool" => HookEvent::ToolUsed(ToolUse {
            session: session_of(e),
            turn: s(&e["turn"]).as_bytes().to_vec(),
            kind: s(&e["kind"]).to_string(),
            input: tool_part(&e["input"]),
            output: tool_part(&e["output"]),
        }),
        "end" => HookEvent::SessionEnded(session_of(e)),
        "tick" => HookEvent::Tick(time(&e["time"])),
        "paste" => HookEvent::PasteReceived(Paste {
            session: session_of(e),
            bytes: bytes(&e["text"]),
        }),
        "card" => HookEvent::CardCalled(Card {
            session: session_of(e),
            bytes: bytes(&e["text"]),
        }),
        "act" => HookEvent::ActTaken(Act {
            session: session_of(e),
            act: s(&e["act"]).to_string(),
            record: RecordId::parse(s(&e["record"])).unwrap(),
        }),
        other => panic!("event {other}"),
    }
}

fn clock(v: &Value) -> ScriptClock {
    ScriptClock::from_timestamps(v.as_array().unwrap().iter().map(time))
}

/// A scripted case's capturer over a new vault on log `L`, the setting
/// written.
fn rig<L: Ledger>(rig: &Rig, input: &Value) -> pneuma_vault::Vault<L> {
    let mut v = rig.init::<L>(clock(&input["vault_clock"]), &hex(s(&input["vault_seed"])));
    v.append_events(&[setting(s(&input["setting_at"]))])
        .unwrap();
    v
}

fn capturer<'v, L: Ledger>(v: &'v mut pneuma_vault::Vault<L>, input: &Value) -> Capturer<'v, L> {
    Capturer::new(
        v,
        pneuma_decide::shipped().unwrap(),
        s(&input["scope"]),
        Box::new(SeededEntropy::new(&hex(s(&input["capture_seed"])))),
        Box::new(clock(&input["capture_clock"])),
    )
    .unwrap()
}

fn step(got: Result<Written, CaptureError>) -> Value {
    match got {
        Err(e) => serde_json::json!({ "error": e.code() }),
        Ok(Written::New(r)) if r.is_empty() => serde_json::json!({ "outcome": "none" }),
        Ok(w) => serde_json::json!({
            "outcome": if matches!(w, Written::New(_)) { "new" } else { "already" },
            "records": ids(&w),
        }),
    }
}

fn counts_json(c: &pneuma_grade::Counts) -> Value {
    serde_json::json!({
        "intact": c.intact.to_string(),
        "linked": c.linked.to_string(),
        "constraint": c.constraint.to_string(),
        "adaptation": c.adaptation.to_string(),
    })
}

fn script<L: Ledger>(case: &Value) {
    let name = s(&case["name"]);
    let input = &case["input"];
    let expect = &case["expect"];
    let r = Rig::new();
    let mut v = rig::<L>(&r, input);
    let mut c = capturer(&mut v, input);
    let steps: Vec<Value> = input["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| step(c.on_event(event(e))))
        .collect();
    assert_eq!(Value::from(steps), expect["steps"], "{name}: steps");
    let mut turns = Vec::new();
    for item in c.vault().facts().items() {
        if item.record.kind != Kind::Turn {
            continue;
        }
        let view = c.view(&item.id).unwrap();
        let place = view.place.as_ref().unwrap();
        turns.push(serde_json::json!({
            "id": item.id.as_str(),
            "path": item.record.data.get("path").and_then(|d| d.as_text()).unwrap(),
            "grade": view.graded.grade.name(),
            "score": view.score.to_string(),
            "counts": counts_json(&view.counts),
            "place": place.place,
            "also": place.also,
            "screen": screen_of(&item.record.data),
        }));
    }
    for (got, want) in turns.iter().zip(expect["turns"].as_array().unwrap()) {
        assert_eq!(got, want, "{name}: turn");
    }
    assert_eq!(
        turns.len(),
        expect["turns"].as_array().unwrap().len(),
        "{name}"
    );
    assert_eq!(
        c.vault().facts().items().last().unwrap().seq.0.to_string(),
        s(&expect["head"]),
        "{name}: head"
    );
}

fn screen_of(data: &pneuma_profile::Data) -> Value {
    let screen = data.get("screen").unwrap();
    let by = |m: &str| {
        let counts = screen.get(m).unwrap();
        Value::Object(
            Class::ALL
                .iter()
                .map(|c| {
                    let n = counts.get(c.name()).and_then(|d| d.as_text()).unwrap();
                    (c.name().to_string(), Value::from(n))
                })
                .collect(),
        )
    };
    serde_json::json!({
        "version": screen.get("version").and_then(|d| d.as_text()).unwrap(),
        "redacted": by("redacted"),
        "leftovers": by("leftovers"),
    })
}

#[test]
fn scripted_sessions_on_mem_log() {
    for case in named("W") {
        script::<MemLog>(&case);
    }
}

#[test]
fn scripted_sessions_on_sqlite_log() {
    for case in named("W") {
        script::<SqliteLog>(&case);
    }
}

#[test]
fn refusals_change_nothing() {
    for case in named("R") {
        let name = s(&case["name"]);
        let input = &case["input"];
        let r = Rig::new();
        let mut v = rig::<MemLog>(&r, input);
        let head = head(&v);
        let mut c = capturer(&mut v, input);
        let events = input["events"].as_array().unwrap();
        let (last, before) = events.split_last().unwrap();
        for e in before {
            c.on_event(event(e)).unwrap();
        }
        let err = c.on_event(event(last)).unwrap_err();
        assert_eq!(err.code(), s(&case["error"]), "{name}");
        assert!(err.to_string().starts_with(err.code()), "{name}");
        drop(c);
        assert_eq!(head, common::head(&v), "{name}: nothing written");
    }
}

fn parts_of(v: &Value) -> Vec<StoredPart> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|p| StoredPart {
            kind: part_kind(&p["kind"]),
            form: form(&p["form"]),
            bytes: hex(s(&p["bytes"])),
        })
        .collect()
}

#[test]
fn stored_parts() {
    for case in named("P") {
        let name = s(&case["name"]);
        let input = &case["input"];
        if let Some(code) = case["error"].as_str() {
            let err = decode_body(&hex(s(&input["body"]))).unwrap_err();
            assert_eq!(err.code(), code, "{name}");
            continue;
        }
        let parts = parts_of(&input["parts"]);
        let body = encode_body(&parts).unwrap();
        assert_eq!(body, hex(s(&case["expect"]["body"])), "{name}");
        assert_eq!(decode_body(&body).unwrap(), parts, "{name}");
    }
}

#[test]
fn screened_streams() {
    for case in named("S") {
        let name = s(&case["name"]);
        let raw: Vec<(PartKind, Form, Vec<u8>)> = case["input"]["streams"]
            .as_array()
            .unwrap()
            .iter()
            .map(|st| {
                (
                    part_kind(&st["kind"]),
                    form(&st["form"]),
                    bytes(&st["bytes"]),
                )
            })
            .collect();
        let streams: Vec<Stream<'_>> = raw
            .iter()
            .map(|(kind, form, b)| Stream {
                kind: *kind,
                form: *form,
                bytes: b,
            })
            .collect();
        let (parts, counts) = screen_streams(&streams);
        assert_eq!(parts, parts_of(&case["expect"]["parts"]), "{name}");
        let data = pneuma_profile::Data::map([("screen", counts.data())]);
        assert_eq!(screen_of(&data), case["expect"]["screen"], "{name}");
    }
}

fn captured(v: &Value) -> Captured {
    let zero = ScreenCounts::default();
    let c = Captured {
        key: s(&v["key"]).to_string(),
        hash: s(&v["hash"]).to_string(),
        turn: s(&v["turn"]).to_string(),
        labels: labels(&v["labels"]),
        screen: zero,
    };
    assert_eq!(
        screen_of(&pneuma_profile::Data::map([("screen", c.screen.data())])),
        v["screen"]
    );
    c
}

fn prompt_ref(v: &Value) -> Option<PromptRef> {
    if v.is_null() {
        return None;
    }
    Some(match v.get("held") {
        Some(id) => PromptRef::Held(RecordId::parse(s(id)).unwrap()),
        None => PromptRef::New(NewPrompt {
            captured: captured(&v["new"]),
            origin: Origin::from_name(s(&v["origin"])).unwrap(),
        }),
    })
}

fn reply_of(v: &Value) -> Reply {
    Reply {
        captured: captured(v),
        path: CapturePath::from_name(s(&v["path"])).unwrap(),
        parts: v["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(part_kind)
            .collect(),
    }
}

#[test]
fn pure_batches() {
    for case in named("T") {
        let name = s(&case["name"]);
        let t = &case["input"]["turn"];
        let closed = ClosedTurn {
            client: Client::from_name(s(&t["client"])).unwrap(),
            scope: s(&t["scope"]).to_string(),
            session: s(&t["session"]).to_string(),
            at: s(&t["at"]).to_string(),
            head: Head {
                seq: Seq(s(&t["head"]["seq"]).parse().unwrap()),
                received_at: time(&t["head"]["received_at"]),
            },
            prompt: prompt_ref(&t["prompt"]),
            reply: (!t["reply"].is_null()).then(|| reply_of(&t["reply"])),
            display: match &t["display"] {
                Value::String(x) if x == "none" => Display::None,
                Value::String(x) if x == "witness" => Display::Witness,
                other => Display::Differs(reply_of(&other["differs"])),
            },
            previous: t["previous"]
                .as_str()
                .map(|id| RecordId::parse(id).unwrap()),
            closing: prompt_ref(&t["closing"]),
        };
        let records = build_batch(&closed, pneuma_decide::shipped().unwrap()).unwrap();
        let ids: Vec<Value> = records
            .iter()
            .map(|r| Value::from(seal(r).unwrap().0.as_str()))
            .collect();
        assert_eq!(Value::from(ids), case["expect"]["ids"], "{name}");
        let kinds: Vec<&str> = records.iter().map(|r| r.kind.name()).collect();
        let want: Vec<&str> = case["expect"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| s(&r["kind"]))
            .collect();
        assert_eq!(kinds, want, "{name}");
    }
}

#[test]
fn every_case_is_read() {
    let names: Vec<String> = cases().iter().map(|c| s(&c["name"]).to_string()).collect();
    for n in &names {
        assert!(
            ["W", "R", "P", "S", "T"].iter().any(|p| n.starts_with(p)),
            "{n} is read by no test"
        );
    }
}
