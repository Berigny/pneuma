//! The runner's parts that the spine's outcomes do not reach (contract
//! sections 4 and 4.8): the caller's clock, a scenario event as the hook
//! delivers it, a report as an outcome, the watched log, the text source,
//! and the runner's refusals.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use evidence_store::{LogRead, LogWrite, MemLog, ScriptClock, SeedSigner, SqliteLog};
use pneuma_capture::{Client, HookEvent, Label, Origin};
use pneuma_match::Form;
use pneuma_profile::{FactLog, RecordId, Seq, Timestamp};
use pneuma_recall::TextSource;
use pneuma_synth::{
    advance, hook_event, report_outcome, RunError, Runner, Scenario, ScenarioError, VaultTexts,
    Watched,
};
use pneuma_vault::Ledger;
use pneuma_verify::{Finding, Found, Report};
use serde_json::{json, Value};

fn scenario() -> Scenario {
    Scenario::parse(include_str!("../scenarios/three-turns.json")).unwrap()
}

#[test]
fn the_caller_s_clock_carries_milliseconds_into_seconds() {
    let t = Timestamp {
        secs: 10,
        nanos: 999_000_000,
    };
    assert_eq!(advance(t, 1), Timestamp { secs: 11, nanos: 0 });
    assert_eq!(
        advance(t, 2_002),
        Timestamp {
            secs: 13,
            nanos: 1_000_000
        }
    );
    let t = Timestamp {
        secs: 10,
        nanos: 500_000_000,
    };
    assert_eq!(
        advance(t, 250),
        Timestamp {
            secs: 10,
            nanos: 750_000_000
        }
    );
    assert_eq!(advance(t, 0), t);
    assert_eq!(
        advance(t, 1_000),
        Timestamp {
            secs: 11,
            nanos: 500_000_000
        }
    );
}

#[test]
fn a_scenario_event_as_the_hook_delivers_it() {
    let e =
        hook_event(&json!({"event": "prompt", "session": "s", "turn": "t", "text": "hi"})).unwrap();
    let HookEvent::PromptSubmitted(t) = e else {
        panic!("prompt")
    };
    assert_eq!(t.session.client, Client::ClaudeCode);
    assert_eq!(t.session.id, b"s");
    assert_eq!(t.turn, b"t");
    assert_eq!(t.event, None);
    assert_eq!(t.bytes, b"hi");
    assert_eq!(t.labels, Label::ALL.into_iter().collect::<BTreeSet<_>>());
    assert_eq!(t.origin, Origin::Person);

    let e = hook_event(
        &json!({"event": "stop", "session": "s", "turn": "t", "text": "x",
        "client": "codex-cli", "event_id": "e1", "labels": ["actor"], "origin": "automated"}),
    )
    .unwrap();
    let HookEvent::ReplyStopped(t) = e else {
        panic!("stop")
    };
    assert_eq!(t.session.client, Client::CodexCli);
    assert_eq!(t.event.as_deref(), Some(&b"e1"[..]));
    assert_eq!(
        t.labels,
        BTreeSet::from([Label::from_name("actor").unwrap()])
    );
    assert_eq!(t.origin, Origin::Automated);

    assert!(matches!(
        hook_event(&json!({"event": "display", "session": "s", "turn": "t", "text": "x"})).unwrap(),
        HookEvent::ReplyDisplayed(_)
    ));
    assert!(matches!(
        hook_event(&json!({"event": "end", "session": "s"})).unwrap(),
        HookEvent::SessionEnded(_)
    ));
    let HookEvent::ToolUsed(u) = hook_event(&json!({"event": "tool", "session": "s", "turn": "t",
        "kind": "shell", "input": {"form": "json", "text": "{}"}, "output": {"form": "text", "text": "ok"}}))
    .unwrap() else {
        panic!("tool")
    };
    assert_eq!(u.kind.name(), "shell");
    assert_eq!(
        (u.input.form, u.input.bytes.as_slice()),
        (Form::Json, &b"{}"[..])
    );
    assert_eq!(
        (u.output.form, u.output.bytes.as_slice()),
        (Form::Text, &b"ok"[..])
    );

    for bad in [
        json!({"event": "prompt", "session": "s", "turn": "t", "text": "x", "client": "nobody"}),
        json!({"event": "prompt", "session": "s", "turn": "t", "text": "x", "labels": ["nobody"]}),
        json!({"event": "prompt", "session": "s", "turn": "t", "text": "x", "labels": "actor"}),
        json!({"event": "prompt", "session": "s", "turn": "t", "text": "x", "origin": "nobody"}),
        json!({"event": "wait", "session": "s", "turn": "t", "text": "x"}),
        json!({"event": "tool", "session": "s", "turn": "t", "kind": "shell",
            "input": {"form": "xml", "text": "{}"}, "output": {"form": "text", "text": "ok"}}),
        json!({"event": "prompt", "turn": "t", "text": "x"}),
    ] {
        assert_eq!(hook_event(&bad).unwrap_err().part, "scenario", "{bad}");
    }
}

#[test]
fn a_report_as_an_outcome() {
    let b = RecordId::parse(&format!("sha256:{}", "b".repeat(64))).unwrap();
    let a = RecordId::parse(&format!("sha256:{}", "a".repeat(64))).unwrap();
    let mut r = Report {
        as_of: Seq(7),
        findings: Vec::new(),
        erased: Vec::new(),
        unsigned_tail: 0,
        records: 0,
        events: 0,
        codes: 0,
        grades: vec![
            (b.clone(), "thin".into()),
            (a.clone(), "established".into()),
        ],
        deferred: Vec::new(),
    };
    assert_eq!(
        report_outcome(&r),
        json!({"passed": true, "as_of": "7", "findings": [], "erased": [], "grades": [
            {"record": a.as_str(), "grade": "established"},
            {"record": b.as_str(), "grade": "thin"}]})
    );
    // An erased record is listed apart from the findings, and passes.
    r.erased = vec![a.clone(), b.clone()];
    assert_eq!(
        report_outcome(&r)["erased"],
        json!([a.as_str(), b.as_str()])
    );
    assert_eq!(report_outcome(&r)["passed"], true);
    r.findings = vec![
        Found {
            finding: Finding::LogInvalid,
            seq: None,
            record: None,
            factor: "S_PROJECTION_DRIFT".into(),
        },
        Found {
            finding: Finding::BlobAltered,
            seq: Some(Seq(3)),
            record: Some(b.to_string()),
            factor: "x".into(),
        },
    ];
    assert_eq!(
        report_outcome(&r)["findings"],
        json!([{"finding": "log-invalid"}, {"finding": "blob-altered", "record": b.as_str()}])
    );
    assert_eq!(report_outcome(&r)["passed"], false);
}

#[test]
fn errors_read_as_their_part_and_code() {
    let e = ScenarioError::new("bad-text", "$.x");
    assert_eq!(e.to_string(), "bad-text: $.x");
    let r = RunError::from(e);
    assert_eq!(r.part, "scenario");
    assert_eq!(r.code, "bad-text: $.x");
    assert_eq!(r.to_string(), "scenario: bad-text: $.x");
    assert_eq!(RunError::run("closed").to_string(), "run: closed");
    assert_eq!(
        RunError::from(pneuma_recall::RecallError::Texts).to_string(),
        "recall: texts"
    );
    assert_eq!(
        RunError::from(pneuma_vault::VaultError::UnknownRecord).to_string(),
        "vault: unknown-record"
    );
    let io = std::io::Error::from(std::io::ErrorKind::NotFound);
    assert_eq!(RunError::from(io).to_string(), "run: io: NotFound");
    assert_eq!(ScenarioError::CODES.len(), 7);
}

fn watched_on<L: Ledger>() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Runner::<L>::new(&s, dir.path()).unwrap();
    // The shipped sets' batch and the setting's are counted.
    assert_eq!(r.watch().commits(), 2);
    r.run(&s.steps()[..4]).unwrap();
    assert_eq!(r.watch().commits(), 3);
    let a = RecordId::parse(s.steps()[3]["expect"]["turn"]["record"].as_str().unwrap()).unwrap();
    let log = r.vault().unwrap().log();
    let held = log.object(a.as_str()).unwrap().unwrap().bytes;
    let lines = log.lines(1, 100).unwrap();
    let marker = "\"op\":\"assert\"";
    assert!(held.contains(marker));
    r.watch().edit(marker, "\"op\":\"zzzzzz\"");
    let log = r.vault().unwrap().log();
    let edited = log.object(a.as_str()).unwrap().unwrap().bytes;
    assert_eq!(edited, held.replace(marker, "\"op\":\"zzzzzz\""));
    let now = log.lines(1, 100).unwrap();
    assert_eq!(now.len(), lines.len());
    assert!(now
        .iter()
        .zip(&lines)
        .any(|((_, n), (_, l))| n != l && n.contains("zzzzzz")));
    // Every other read is the log's own.
    assert!(log.log_id().starts_with("sha256:"));
    assert_eq!(log.genesis().name, s.setup()["name"].as_str().unwrap());
    assert!(log.head().unwrap().seq >= 15);
    assert!(log.checkpoints().unwrap().is_empty());
    assert_eq!(log.leaf_hashes(3).unwrap().len(), 3);
    assert!(!log.head_rows().unwrap().is_empty());
    assert!(log.attestations(a.as_str()).unwrap().is_empty());
}

#[test]
fn the_watched_log_counts_commits_and_edits_reads() {
    watched_on::<MemLog>();
    watched_on::<SqliteLog>();
}

#[test]
fn the_text_source_gives_a_live_blob_s_parts_and_none_otherwise() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Runner::<MemLog>::new(&s, dir.path()).unwrap();
    r.run(&s.steps()[..11]).unwrap();
    let c = RecordId::parse(s.name("c").unwrap()).unwrap();
    let texts = VaultTexts(r.vault().unwrap());
    let parts = texts.parts(&c).unwrap().unwrap();
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].0, Form::Text);
    let reply = pneuma_synth::scenario::text(&s.steps()[8]["event"]["text"], "$").unwrap();
    assert_eq!(parts[0].1.as_bytes(), reply);
    // A record of no blob, and one the log does not hold.
    let setting = r.vault().unwrap().facts().upto(Seq(u64::MAX))[0].id.clone();
    assert!(texts.parts(&setting).is_err());
    let none = RecordId::parse(&format!("sha256:{}", "0".repeat(64))).unwrap();
    assert!(texts.parts(&none).is_err());
    // An altered blob gives no parts.
    let path = r.blob_path(&c).unwrap();
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[40] ^= 1;
    std::fs::write(&path, bytes).unwrap();
    assert_eq!(VaultTexts(r.vault().unwrap()).parts(&c).unwrap(), None);
}

#[test]
fn the_runner_s_refusals() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Runner::<MemLog>::new(&s, dir.path()).unwrap();
    assert_eq!(r.root(), dir.path());
    // A verify of an export before any export.
    let e = r
        .run(&[json!({"step": "verify", "of": "export"})])
        .unwrap_err();
    assert_eq!(e, RunError::run("no-export"));
    // A step the runner does not take.
    let e = r.run(&[json!({"step": "card"})]).unwrap_err();
    assert_eq!(e.part, "scenario");
    // An expectation that differs names the step.
    let mut step = json!({"step": "clock", "advance": "1"});
    step["expect"] = json!({"now": "x"});
    let e = r.play(&[step]).unwrap_err();
    assert!(e.code.starts_with("step 0 (\"clock\")"), "{e}");
    // A closed vault.
    r.close();
    assert_eq!(r.vault().err(), Some(RunError::run("closed")));
    assert_eq!(r.reopen().unwrap_err(), RunError::run("closed"));
    assert!(r.run(&[json!({"step": "export"})]).is_err());
}

#[test]
fn a_reopened_runner_keeps_its_fold_and_index() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Runner::<SqliteLog>::new(&s, &dir.path().join("run")).unwrap();
    r.run(&s.steps()[..11]).unwrap();
    let head = r.head().unwrap();
    let ix = r.index().bytes();
    r.reopen().unwrap();
    assert_eq!(r.head().unwrap(), head);
    assert_eq!(r.index().bytes(), ix);
    assert_eq!(r.state().head().0, head);
    let got: Vec<Value> = r.run(&s.steps()[11..22]).unwrap();
    assert_eq!(got.iter().filter(|o| o["outcome"] == "already").count(), 3);
}

fn clock() -> Box<ScriptClock> {
    Box::new(ScriptClock::new(&[
        "2026-12-05T09:00:00.000Z",
        "2026-12-05T09:01:00.000Z",
        "2026-12-05T09:02:00.000Z",
        "2026-12-05T09:03:00.000Z",
        "2026-12-05T09:04:00.000Z",
        "2026-12-05T09:05:00.000Z",
    ]))
}

/// The reads and writes the vault's own use of the log does not reach:
/// a checkpoint, attestations, the epoch after a reopen, the write-ahead
/// log.
#[test]
fn the_watched_log_forwards_every_read_and_write() {
    let dir = tempfile::tempdir().unwrap();
    let signer = SeedSigner::from_hex(&"5e".repeat(32)).unwrap();
    let store = dir.path().join("store");
    let mut log = Watched::<SqliteLog>::create(&store, "watched", &signer, clock()).unwrap();
    assert_eq!(log.wal(), Some(store.join("log.db-wal")));
    let genesis = log.lines(1, 1).unwrap()[0].1.clone();
    let id = genesis
        .split("\"ref\":\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_string();
    assert!(!log.attestations(&id).unwrap().is_empty());
    let info = log.checkpoint(&signer).unwrap();
    assert_eq!(log.checkpoints().unwrap(), vec![info]);
    assert_eq!(log.watch().commits(), 0);
    let first = log.epoch();
    let log = log.reopen(&store, clock()).unwrap();
    assert!(log.epoch() > first, "{first}");
    let head = log.head().unwrap().seq;
    assert_eq!(log.leaf_hashes(head).unwrap().len(), head as usize);
    drop(log);
    let log = Watched::<SqliteLog>::open(&store, clock()).unwrap();
    assert_eq!(log.head().unwrap().seq, head);
    let mem = Watched::<MemLog>::create(&store, "watched", &signer, clock()).unwrap();
    assert_eq!(mem.wal(), None);
    assert!(Watched::<MemLog>::open(&store, clock()).is_err());
}

/// A step's trace: the head, the commits and the blob files around it.
#[test]
fn each_step_is_traced() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let mut r = Runner::<MemLog>::new(&s, dir.path()).unwrap();
    r.run(&s.steps()[..22]).unwrap();
    let head = r.head().unwrap();
    let mut files = 0;
    let mut stack = vec![dir
        .path()
        .join(pneuma_synth::VAULT)
        .join(pneuma_vault::BLOBS)];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                files += 1;
            }
        }
    }
    assert!(files > 1);
    let got = r
        .run(&[
            json!({"step": "idle"}),
            json!({"step": "recall", "query": {"text": "zz", "limit": "1"}}),
            json!({"step": "expect"}),
        ])
        .unwrap();
    assert_eq!(got[1]["abstain"], "unknown-terms");
    let t = &r.traces()[22..];
    assert_eq!(t.len(), 3);
    assert_eq!(t[0].head.0, head);
    assert_eq!(t[0].head.1, head + 3);
    assert_eq!(t[0].commits, 1);
    assert_eq!(t[0].blobs, (files, files));
    assert_eq!(t[0].index_same, None);
    assert_eq!(t[1].commits, 1);
    assert_eq!(t[1].index_same, Some(true));
    assert_eq!(t[2].commits, 0);
    assert_eq!(t[2].head.0, t[2].head.1);
}
