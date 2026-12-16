//! Every case of `spikes/vectors/capture/turns.json` through the crate: the
//! scripted sessions on MemLog and SqliteLog, record for record, the stored
//! parts, the screen counts, the pure batches, the copy groups and the
//! adaptation events (contract sections 2 to 8).

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use common::*;
use pneuma_capture::{
    build_batch, copy_groups, decode_body, encode_body, screen_streams, Act, ActKind, Acted,
    Applies, CaptureError, CapturePath, CaptureRule, Captured, Capturer, Card, Client, ClosedTurn,
    Flag, Gap, GapCause, Head, HookEvent, How, Label, Lineage, NewPrompt, NotGiven, Origin, Parent,
    Paste, Prior, PromptRef, Ref, Reply, ScreenCounts, SessionRef, Settings, Shown, Start,
    StoredPart, Stream, Switch, ToolKind, ToolPart, ToolUse, Turn,
};
use pneuma_match::Form;
use pneuma_place::PartKind;
use pneuma_profile::{
    seal, Actor, Content, Data, Kind, LogItem, Record, RecordId, Seq, Subject, SubjectType,
    Timestamp,
};
use pneuma_screen::Class;
use pneuma_store::{MemLog, ScriptClock, SqliteLog};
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
    pneuma_evidence::time::parse(s(v)).unwrap()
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
        prior: prior_of(&e["prior"]),
    }
}

/// What an event gives of the turn before: absent, not given; empty, the
/// session's first; else the turn before's id (contract section 11).
fn prior_of(v: &Value) -> Prior {
    match v.as_array().map(Vec::as_slice) {
        None => Prior::NotGiven,
        Some([]) => Prior::First,
        Some([id]) => Prior::Turn(s(id).as_bytes().to_vec()),
        Some(_) => panic!("prior {v}"),
    }
}

fn tool_part(v: &Value) -> ToolPart {
    ToolPart {
        form: form(&v["form"]),
        bytes: bytes(&v["text"]),
    }
}

/// A case's event as a hook delivers it; a tool named by the hook's tool
/// name is mapped to its kind first, which may refuse it (contract section
/// 9.4).
fn event(e: &Value) -> Result<HookEvent, CaptureError> {
    Ok(match s(&e["event"]) {
        "prompt" => HookEvent::PromptSubmitted(turn_of(e)),
        "stop" => HookEvent::ReplyStopped(turn_of(e)),
        "edit" => HookEvent::ReplyEdited(turn_of(e)),
        "display" => HookEvent::ReplyDisplayed(turn_of(e)),
        "tool" => HookEvent::ToolUsed(ToolUse {
            session: session_of(e),
            turn: s(&e["turn"]).as_bytes().to_vec(),
            kind: match e["hook"].as_str() {
                Some(hook) => ToolKind::of_hook(session_of(e).client, hook)?,
                None => ToolKind::from_name(s(&e["kind"])).unwrap(),
            },
            input: tool_part(&e["input"]),
            output: tool_part(&e["output"]),
        }),
        "end" => HookEvent::SessionEnded(session_of(e)),
        "start" => HookEvent::SessionStarted(Start {
            session: session_of(e),
            parent: e.get("parent").map(|p| Parent {
                id: s(&p["id"]).as_bytes().to_vec(),
                how: How::from_name(s(&p["how"])).unwrap(),
            }),
        }),
        "tick" => HookEvent::Tick(time(&e["time"])),
        "paste" => HookEvent::PasteReceived(Paste {
            session: session_of(e),
            id: s(&e["id"]).as_bytes().to_vec(),
            bytes: bytes(&e["text"]),
        }),
        "mode" => HookEvent::CaptureMode(session_of(e)),
        "switch" => HookEvent::CaptureSwitched(Switch {
            applies: match s(&e["applies-to"]) {
                "project" => Applies::Project(session_of(e).client),
                "chat" => Applies::Chat(session_of(e)),
                other => panic!("applies-to {other}"),
            },
            on: s(&e["capture"]) == "on",
        }),
        "card" => HookEvent::CardCalled(Card {
            session: session_of(e),
            bytes: bytes(&e["text"]),
        }),
        "shown" => HookEvent::CardShown(Shown {
            session: session_of(e),
            card: s(&e["card"]).parse().unwrap(),
            hash: s(&e["hash"]).to_string(),
        }),
        "act" => HookEvent::ActTaken(Act {
            session: session_of(e),
            event: s(&e["event_id"]).as_bytes().to_vec(),
            act: ActKind::from_name(s(&e["act"])).unwrap(),
            record: RecordId::parse(s(&e["record"])).unwrap(),
            with: e["with"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| RecordId::parse(s(id)).unwrap())
                .collect(),
        }),
        "flag" => HookEvent::TurnFlagged(Flag {
            session: session_of(e),
            record: RecordId::parse(s(&e["record"])).unwrap(),
        }),
        other => panic!("event {other}"),
    })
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

/// A scripted case's capturer, with the case's idle timeout and person.
fn capturer<'v, L: Ledger>(v: &'v mut pneuma_vault::Vault<L>, input: &Value) -> Capturer<'v, L> {
    Capturer::new(
        v,
        pneuma_decide::shipped().unwrap(),
        s(&input["scope"]),
        Box::new(SeededEntropy::new(&hex(s(&input["capture_seed"])))),
        Box::new(clock(&input["capture_clock"])),
    )
    .unwrap()
    .with_settings(Settings {
        idle_ms: input["idle_ms"].as_str().map(|n| n.parse().unwrap()),
        person: input["person"].as_str().map(str::to_string),
    })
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

/// An act's step: `step`'s, with a withdrawal's copies.
fn acted(got: Result<Acted, CaptureError>) -> Value {
    match got {
        Err(e) => step(Err(e)),
        Ok(Acted { written, copies }) => {
            let mut out = step(Ok(written));
            if let Some(copies) = copies {
                out["copies"] = copies.iter().map(|id| id.as_str()).collect();
            }
            out
        }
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
    let r = Rig::new();
    let mut v = rig::<L>(&r, input);
    let mut c = capturer(&mut v, input);
    assert!(scripted(&mut c, case, true), "{name}");
}

/// Whether a scripted case's events through `c` give its steps, turns and
/// head; with `check`, assert each instead.
fn scripted<L: Ledger>(c: &mut Capturer<'_, L>, case: &Value, check: bool) -> bool {
    let name = s(&case["name"]);
    let input = &case["input"];
    let expect = &case["expect"];
    let steps: Vec<Value> = input["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| match event(e) {
            // The person's act, with a withdrawal's matching copies
            // (reading 58).
            Ok(HookEvent::ActTaken(a)) => acted(c.on_act(a)),
            e => step(e.and_then(|e| c.on_event(e))),
        })
        .collect();
    let steps = Value::from(steps);
    if check {
        assert_eq!(steps, expect["steps"], "{name}: steps");
    }
    let mut turns = Vec::new();
    for item in c.vault().facts().items() {
        if item.record.kind != Kind::Turn {
            continue;
        }
        let view = c.view(&item.id).unwrap();
        let place = view.place.as_ref().unwrap();
        let flags: Vec<&str> = match item.record.data.get("flags") {
            Some(Data::List(l)) => l.iter().map(|d| d.as_text().unwrap()).collect(),
            _ => panic!("{name}: flags"),
        };
        let mut turn = serde_json::json!({
            "id": item.id.as_str(),
            "path": item.record.data.get("path").and_then(|d| d.as_text()).unwrap(),
            "actor": match item.record.actor {
                Actor::Human { .. } => "human",
                _ => "service",
            },
            "flags": flags,
            "grade": view.graded.grade.name(),
            "score": view.score.to_string(),
            "counts": counts_json(&view.counts),
            "place": place.place,
            "also": place.also,
            "screen": screen_of(&item.record.data),
            "tainted": view.tainted,
            "withdrawn": view.withdrawn,
        });
        if let Some(matched) = view.matched {
            turn["matched"] = Value::from(matched);
        }
        turns.push(turn);
    }
    let head = c.vault().facts().items().last().unwrap().seq.0.to_string();
    if check {
        for (got, want) in turns.iter().zip(expect["turns"].as_array().unwrap()) {
            assert_eq!(got, want, "{name}: turn");
        }
        assert_eq!(
            turns.len(),
            expect["turns"].as_array().unwrap().len(),
            "{name}"
        );
        assert_eq!(head, s(&expect["head"]), "{name}: head");
    }
    steps == expect["steps"] && Value::from(turns) == expect["turns"] && head == s(&expect["head"])
}

/// Whether a scripted case on `MemLog`, with `cause` left out, gives its
/// expected steps, turns and head.
fn holds_without(case: &Value, cause: pneuma_capture::CloseCause) -> bool {
    let input = &case["input"];
    let r = Rig::new();
    let mut v = rig::<MemLog>(&r, input);
    let mut c = capturer(&mut v, input).without(cause);
    scripted(&mut c, case, false)
}

/// Whether a scripted case on `MemLog`, with `rule` left out, gives its
/// expected steps, turns and head.
fn holds_without_rule(case: &Value, rule: CaptureRule) -> bool {
    let input = &case["input"];
    let r = Rig::new();
    let mut v = rig::<MemLog>(&r, input);
    let mut c = capturer(&mut v, input).without_rule(rule);
    scripted(&mut c, case, false)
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
        let mut c = capturer(&mut v, input);
        let events = input["events"].as_array().unwrap();
        let (last, before) = events.split_last().unwrap();
        for e in before {
            c.on_event(event(e).unwrap()).unwrap();
        }
        let head = head(c.vault());
        let err = event(last).and_then(|e| c.on_event(e)).unwrap_err();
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
        late: v["late"].as_bool().unwrap(),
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
        person: v["person"].as_str().map(str::to_string),
    }
}

fn ref_of(v: &Value) -> Ref {
    match (v.get("in"), v.get("held")) {
        (Some(i), None) => Ref::In(usize::try_from(i.as_u64().unwrap()).unwrap()),
        (None, Some(id)) => Ref::Held(RecordId::parse(s(id)).unwrap()),
        _ => panic!("ref {v}"),
    }
}

fn replies(v: &Value) -> Vec<Reply> {
    v.as_array().unwrap().iter().map(reply_of).collect()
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
            versions: replies(&t["versions"]),
            copies: replies(&t["copies"]),
            witnesses: t["witnesses"]
                .as_array()
                .unwrap()
                .iter()
                .map(|w| (ref_of(&w[0]), ref_of(&w[1])))
                .collect(),
            carried: (!t["carried"].is_null()).then(|| ref_of(&t["carried"])),
            previous: t["previous"]
                .as_str()
                .map(|id| RecordId::parse(id).unwrap()),
            closing: prompt_ref(&t["closing"]),
            lineage: t.get("lineage").map(|l| Lineage {
                how: How::from_name(s(&l["how"])),
                parent: l["parent"]
                    .as_array()
                    .unwrap()
                    .first()
                    .map(|p| s(p).to_string()),
                why_not: l["why-not"]
                    .as_array()
                    .unwrap()
                    .first()
                    .map(|w| NotGiven::from_name(s(w)).unwrap()),
                gaps: match s(&l["gaps"]) {
                    "visible" => true,
                    "hidden" => false,
                    other => panic!("gaps {other}"),
                },
            }),
            gap: t.get("gap").filter(|g| !g.is_null()).map(|g| Gap {
                cause: GapCause::from_name(s(&g["cause"])).unwrap(),
                after: g["after"]
                    .as_array()
                    .unwrap()
                    .first()
                    .map(|a| s(a).to_string()),
                before: s(&g["before"]).to_string(),
            }),
        };
        let got = build_batch(&closed, pneuma_decide::shipped().unwrap());
        if let Some(code) = case["error"].as_str() {
            assert_eq!(got.unwrap_err().code(), code, "{name}");
            continue;
        }
        let records = got.unwrap();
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
            ["W", "R", "P", "S", "T", "N", "K"]
                .iter()
                .any(|p| n.starts_with(p)),
            "{n} is read by no test"
        );
    }
}

/// An N case's entries as log items: a turn by its path, a witness by its
/// subject and copy, an erasure by its subject. Their ids are the entries'
/// own, not the records' seals: `copy_groups` reads ids, kinds, subjects,
/// copies and paths only.
fn entries(v: &Value) -> Vec<LogItem> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let id = s(&e["id"]);
            let mut data = Vec::new();
            if let Some(path) = e["path"].as_str() {
                data.push(("path", Data::text(path)));
            }
            let content = match e["copy"].as_str() {
                Some(copy) => Content::Inline(Data::map([("copy", Data::text(copy))])),
                None => Content::Inline(Data::Map(Default::default())),
            };
            LogItem {
                seq: Seq(s(&e["seq"]).parse().unwrap()),
                received_at: Timestamp { secs: 0, nanos: 0 },
                id: RecordId::parse(id).unwrap(),
                record: Record {
                    kind: Kind::from_name(s(&e["kind"])).unwrap(),
                    subject: Subject {
                        kind: SubjectType::Record,
                        key: e["subject"].as_str().unwrap_or(id).to_string(),
                    },
                    actor: Actor::Service,
                    at: String::new(),
                    prev: Vec::new(),
                    content,
                    data: Data::map(data),
                },
            }
        })
        .collect()
}

#[test]
fn copy_groups_of_a_batch() {
    for case in named("N") {
        let name = s(&case["name"]);
        let items = entries(&case["input"]["entries"]);
        let batch: Vec<RecordId> = case["input"]["batch"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| RecordId::parse(s(id)).unwrap())
            .collect();
        let got = copy_groups(&items, &batch);
        if let Some(code) = case["error"].as_str() {
            assert_eq!(got.unwrap_err().code(), code, "{name}");
            continue;
        }
        let got: Vec<Vec<String>> = got
            .unwrap()
            .iter()
            .map(|g| g.iter().map(|id| id.as_str().to_string()).collect())
            .collect();
        assert_eq!(serde_json::json!(got), case["expect"]["groups"], "{name}");
    }
}

/// K: each client's hook tool names, each with its kind or
/// `unknown-tool` (contract section 9.4).
#[test]
fn hook_tool_names() {
    for case in named("K") {
        let name = s(&case["name"]);
        let client = Client::from_name(s(&case["input"]["client"])).unwrap();
        let got: Vec<Value> = case["input"]["names"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| match ToolKind::of_hook(client, s(n)) {
                Ok(kind) => Value::from(kind.name()),
                Err(e) => serde_json::json!({ "error": e.code() }),
            })
            .collect();
        assert_eq!(Value::from(got), case["expect"]["kinds"], "{name}");
    }
}

/// Foundation 2.5's removal test (contract section 4.7).
#[test]
fn leaving_out_any_close_cause_fails_a_vector() {
    let ws = named("W");
    for cause in pneuma_capture::CloseCause::ALL {
        assert!(
            ws.iter().any(|case| !holds_without(case, cause)),
            "leaving out {} changes no vector",
            cause.name()
        );
    }
}

/// Foundation 2.5's removal test over the adaptation events (contract
/// section 8.7).
#[test]
fn leaving_out_any_capture_rule_fails_a_vector() {
    // The cases each rule's removal must change, as the generator checks:
    // one for each path of the paste match, a paste after its capture (W25)
    // and a capture after its pastes (W26).
    let must = |rule: CaptureRule| -> &'static [&'static str] {
        match rule {
            CaptureRule::Automated => &["W23-"],
            CaptureRule::PasteMatch => &["W25-", "W26-"],
            CaptureRule::PasteRepeat => &["W26-"],
            CaptureRule::CardChain | CaptureRule::CardWitness => &["W27-"],
            CaptureRule::Lineage => &["W24-", "W28-"],
            CaptureRule::TaintRead => &["W31-"],
            CaptureRule::Flag => &["W33-"],
            CaptureRule::Clear => &["W34-"],
            CaptureRule::Parent => &["W36-"],
            CaptureRule::Gap => &["W40-", "W41-"],
            CaptureRule::CaptureOff => &["W40-"],
        }
    };
    let ws = named("W");
    for rule in CaptureRule::ALL {
        for prefix in must(rule) {
            let case = ws
                .iter()
                .find(|c| c["name"].as_str().unwrap().starts_with(prefix))
                .unwrap();
            assert!(
                !holds_without_rule(case, rule),
                "leaving out {} leaves {prefix} as it is",
                rule.name()
            );
        }
    }
}
