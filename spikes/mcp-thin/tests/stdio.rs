//! The server over stdio, as a client drives it: the binary started on a
//! throwaway vault folder, JSON-RPC lines in, protocol messages out. Every
//! text is scripted and synthetic.

mod common;

use std::fs;
use std::path::Path;

use common::{is_protocol_line, run, scratch, Server, ToolResult, REVISIONS};
use evidence_store::{Clock, SystemClock};
use pneuma_capture::{Capturer, HookEvent, Label, Origin, SessionRef, Turn};
use pneuma_mcp_thin::args::{default_keys, Paths};
use pneuma_mcp_thin::held::{open_vault, CLIENT, SCOPE};
use pneuma_profile::{
    deterministic_at, Actor, Content, Data, FactLog, Kind, Record, RecordId, Subject, SubjectType,
};
use pneuma_vault::OsEntropy;
use serde_json::{json, Value};

use crate::common::assert_decimal_codes;

const ANSWER: &str =
    "The harbour survey report lists four moorings to repaint before the spring tide.";
const WITNESSED: &str = "The lighthouse inspection is booked for the second week of the month.";

fn tools() -> Vec<String> {
    ["capture_answer", "get", "recall", "verify"]
        .map(str::to_string)
        .to_vec()
}

/// A capture's id, checked: a record id, its turn and score as decimal
/// strings, its codes decimal strings, and `session-unknown` among its
/// reasons, since no logged setting names the session.
fn captured(r: &ToolResult) -> String {
    assert!(!r.refused, "{:?}", r.body);
    let id = r.body["capture_id"].as_str().expect("a capture id");
    assert!(RecordId::parse(id).is_some(), "{id}");
    assert!(r.body["turn"]
        .as_str()
        .is_some_and(|t| t.parse::<u64>().is_ok()));
    assert_decimal_codes(&r.body["codes"]);
    assert!(
        r.why_not().contains(&"session-unknown".to_string()),
        "{:?}",
        r.body
    );
    assert!(r.body["why"].as_str().is_some_and(|w| !w.is_empty()));
    id.to_string()
}

fn passes(r: &ToolResult) {
    assert!(!r.refused, "{:?}", r.body);
    assert_eq!(r.body["report"]["passed"], json!(true), "{:?}", r.body);
    assert_eq!(r.body["report"]["findings"], json!([]));
    assert!(r.body.get("why_not").is_none());
}

#[test]
fn each_revision_lists_the_four_tools() {
    for rev in REVISIONS {
        let (_dir, vault) = scratch();
        let mut s = Server::start(&vault, "warn");
        s.connect(rev);
        assert_eq!(s.tools(), tools(), "{rev}");
        let done = s.finish();
        assert!(done.status.success(), "{rev}: {}", done.stderr);
    }
}

#[test]
fn a_capture_is_written_at_once_and_read_back_in_each_revision() {
    for rev in REVISIONS {
        let (_dir, vault) = scratch();
        let mut s = Server::start(&vault, "warn");
        s.connect(rev);
        let c = s.call(
            "capture_answer",
            json!({"session_id": "chat-1", "text": ANSWER}),
        );
        let id = captured(&c);
        // With no witness and no setting, the capturer's grade is
        // collapsed, which recall skips and says so.
        assert_eq!(c.body["grade"], json!("collapsed"), "{rev}");
        assert!(c.why_not().contains(&"collapsed".to_string()));

        let r = s.call("recall", json!({"query": "harbour moorings"}));
        assert!(!r.refused, "{rev}: {:?}", r.body);
        assert_eq!(r.body["hits"], json!([]));
        assert_eq!(r.body["inferred"], json!([]));
        assert_eq!(r.body["abstain"], json!("no-match"));
        assert_eq!(r.body["unknown"], json!("0"));
        assert!(
            r.why_not().contains(&"collapsed".to_string()),
            "{:?}",
            r.body
        );
        assert!(RecordId::parse(r.body["use"].as_str().expect("a use fact")).is_some());

        let g = s.call("get", json!({"record": id}));
        assert!(!g.refused, "{rev}: {:?}", g.body);
        assert_eq!(g.body["record"], json!(id));
        assert_eq!(g.body["kind"], json!("turn"));
        assert_eq!(g.body["parts"][0]["text"], json!(ANSWER));
        assert_eq!(g.body["codes"], c.body["codes"]);
        assert_eq!(g.why_not(), vec!["collapsed".to_string()]);

        passes(&s.call("verify", json!({})));
        let done = s.finish();
        assert!(done.status.success(), "{rev}: {}", done.stderr);
    }
}

/// A vault holding one turn a hook path would write: a project setting
/// that turns capture on, then a prompt, its reply and the reply's
/// displayed copy as its witness, closed by the session's end. Returns
/// the turn's id.
fn witnessed_turn(vault: &Path) -> RecordId {
    let paths = Paths {
        vault: vault.to_path_buf(),
        keys: default_keys(vault).expect("keys beside the vault"),
    };
    let mut v = open_vault(&paths).expect("the vault opens");
    let shipped = pneuma_decide::shipped().expect("the shipped sets");
    let setting = Record {
        kind: Kind::Setting,
        subject: Subject {
            kind: SubjectType::Scope,
            key: SCOPE.to_string(),
        },
        actor: Actor::Service,
        at: deterministic_at(SystemClock.now(), &[]),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("client", Data::text(CLIENT.name())),
            ("applies-to", Data::text("project")),
            ("capture", Data::text("on")),
            ("session", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    };
    v.append_events(&[setting]).expect("the setting");
    let mut c = Capturer::new(
        &mut v,
        shipped,
        SCOPE,
        Box::new(OsEntropy),
        Box::new(SystemClock),
    )
    .expect("a capturer");
    let session = SessionRef {
        client: CLIENT,
        id: b"hook-session".to_vec(),
    };
    let turn = |bytes: &str| Turn {
        session: session.clone(),
        turn: b"turn-1".to_vec(),
        event: None,
        bytes: bytes.as_bytes().to_vec(),
        labels: Label::ALL.into_iter().collect(),
        origin: Origin::Person,
    };
    c.on_event(HookEvent::PromptSubmitted(turn(
        "When is the lighthouse inspection?",
    )))
    .expect("the prompt");
    c.on_event(HookEvent::ReplyStopped(turn(WITNESSED)))
        .expect("the reply");
    c.on_event(HookEvent::ReplyDisplayed(turn(WITNESSED)))
        .expect("its copy");
    let written = c
        .on_event(HookEvent::SessionEnded(session.clone()))
        .expect("the end");
    let id = written
        .receipts()
        .iter()
        .filter_map(|r| RecordId::parse(&r.reference))
        .find(|id| {
            c.vault()
                .facts()
                .by_id(id)
                .is_some_and(|i| i.record.kind == Kind::Turn)
        })
        .expect("a turn");
    let grade = c.view(&id).expect("graded").graded.grade.name();
    assert_ne!(grade, "collapsed");
    id
}

#[test]
fn a_witnessed_turn_is_a_hit_with_its_codes_as_decimal_strings_in_each_revision() {
    for rev in REVISIONS {
        let (_dir, vault) = scratch();
        let id = witnessed_turn(&vault);
        let mut s = Server::start(&vault, "warn");
        s.connect(rev);
        let r = s.call(
            "recall",
            json!({"query": "lighthouse inspection", "limit": 5}),
        );
        assert!(!r.refused, "{rev}: {:?}", r.body);
        assert_eq!(r.body["abstain"], Value::Null, "{rev}: {:?}", r.body);
        let hits = r.body["hits"].as_array().expect("hits");
        assert_eq!(hits.len(), 1, "{:?}", r.body);
        assert_eq!(hits[0]["record"], json!(id.as_str()));
        assert!(hits[0]["why"]
            .as_str()
            .is_some_and(|w| w.contains("terms 2 of 2")));
        assert_decimal_codes(&hits[0]["codes"]);
        // The place's code of an uncited turn in Text that passed both
        // centre passes: 5 2 3 13 41 31 37 (design 3).
        assert_eq!(
            hits[0]["codes"]["place"],
            json!("18340530"),
            "{:?}",
            hits[0]
        );

        let under = s.call("recall", json!({"query": "lighthouse", "place": "b2"}));
        assert_eq!(under.body["abstain"], json!("no-match"), "{:?}", under.body);

        let g = s.call("get", json!({"record": id.as_str()}));
        assert_eq!(g.body["parts"][0]["text"], json!(WITNESSED));
        assert!(g.body.get("why_not").is_none(), "{:?}", g.body);
        passes(&s.call("verify", json!({})));
        assert!(s.finish().status.success());
    }
}

#[test]
fn refusals_are_tool_results_with_their_codes() {
    let (_dir, vault) = scratch();
    let mut s = Server::start(&vault, "warn");
    s.connect(REVISIONS[3]);
    let unknown = format!("sha256:{}", "0".repeat(64));
    for (tool, args, code) in [
        ("recall", json!({"query": "tide", "limit": 0}), "limit-zero"),
        (
            "recall",
            json!({"query": "tide", "limit": 21}),
            "limit-above-20",
        ),
        (
            "recall",
            json!({"query": "tide", "limit": 4294967296u64}),
            "limit-above-20",
        ),
        (
            "recall",
            json!({"query": "tide", "cites": "two"}),
            "bad-cites",
        ),
        (
            "recall",
            json!({"query": "tide", "cites": "17"}),
            "cites-above-16",
        ),
        ("get", json!({"record": "not-an-id"}), "bad-record-id"),
        ("get", json!({"record": unknown}), "unknown-record"),
        (
            "capture_answer",
            json!({"session_id": "", "text": "x"}),
            "empty-session-id",
        ),
    ] {
        let r = s.call(tool, args);
        assert!(r.refused, "{tool}: {:?}", r.body);
        assert_eq!(r.why_not(), vec![code.to_string()], "{tool}");
        assert!(r.body["why"].as_str().is_some_and(|w| !w.is_empty()));
    }
    // A refused recall writes no use fact, and the vault still passes.
    passes(&s.call("verify", json!({})));
    assert!(s.finish().status.success());
}

#[test]
fn a_reopened_vault_keeps_the_record() {
    let (_dir, vault) = scratch();
    let mut first = Server::start(&vault, "warn");
    first.connect(REVISIONS[2]);
    let id = captured(&first.call(
        "capture_answer",
        json!({"session_id": "chat-2", "text": ANSWER}),
    ));
    assert!(first.finish().status.success());

    let mut again = Server::start(&vault, "warn");
    again.connect(REVISIONS[3]);
    let g = again.call("get", json!({"record": id}));
    assert!(!g.refused, "{:?}", g.body);
    assert_eq!(g.body["parts"][0]["text"], json!(ANSWER));
    // The turn number is the log's next seq: one past the head the
    // verifier reads.
    let before = again.call("verify", json!({}));
    passes(&before);
    let head: u64 = before.body["report"]["as_of"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .expect("a head");
    let c = again.call(
        "capture_answer",
        json!({"session_id": "chat-2", "text": WITNESSED}),
    );
    let next = captured(&c);
    assert_ne!(next, id);
    assert_eq!(c.body["turn"], json!((head + 1).to_string()));
    passes(&again.call("verify", json!({})));
    assert!(again.finish().status.success());
}

#[test]
fn a_second_server_on_the_same_folder_is_refused() {
    let (_dir, vault) = scratch();
    let mut first = Server::start(&vault, "warn");
    first.connect(REVISIONS[3]);
    let v = vault.to_str().expect("a path");
    let (status, stdout, stderr) = run(&["--vault", v]);
    assert_eq!(status.code(), Some(1), "{stderr}");
    assert!(stdout.is_empty(), "{stdout}");
    assert!(stderr.contains("S_LOCKED"), "{stderr}");
    assert!(first.finish().status.success());
    // The lease went with the first server.
    let mut after = Server::start(&vault, "warn");
    after.connect(REVISIONS[3]);
    assert_eq!(after.tools(), tools());
    assert!(after.finish().status.success());
}

#[test]
fn stdout_holds_only_protocol_messages_at_the_most_verbose_level() {
    for rev in REVISIONS {
        let (_dir, vault) = scratch();
        let mut s = Server::start(&vault, "trace");
        s.connect(rev);
        s.tools();
        let id = captured(&s.call(
            "capture_answer",
            json!({"session_id": "chat-3", "text": ANSWER}),
        ));
        s.call("recall", json!({"query": "harbour"}));
        s.call("recall", json!({"query": "harbour", "limit": 0}));
        s.call("get", json!({"record": id}));
        s.call("get", json!({"record": "nothing"}));
        s.call("verify", json!({}));
        let done = s.finish();
        assert!(done.status.success(), "{rev}");
        assert!(!done.stdout.is_empty());
        for line in &done.stdout {
            assert!(
                is_protocol_line(line),
                "{rev}: not a protocol message on stdout: {line}"
            );
        }
        // The library's and the server's events went to standard error.
        assert!(
            done.stderr.contains("TRACE "),
            "{rev}: no trace event on stderr"
        );
        assert!(done.stderr.contains("tool=\"capture_answer\""), "{rev}");
    }
}

#[test]
fn the_canary_refuses_what_is_not_a_protocol_message() {
    assert!(is_protocol_line(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#));
    assert!(is_protocol_line(
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
    ));
    for line in [
        "",
        "INFO vault open",
        r#"{"jsonrpc":"1.0","id":1,"result":{}}"#,
        r#"{"jsonrpc":"2.0","id":1}"#,
        r#"[{"jsonrpc":"2.0","id":1,"result":{}}]"#,
    ] {
        assert!(!is_protocol_line(line), "{line}");
    }
}

#[test]
fn the_command_line_and_the_folders_are_checked_before_anything_is_written() {
    let (status, stdout, stderr) = run(&[]);
    assert_eq!(status.code(), Some(2));
    assert!(stdout.is_empty() && stderr.contains("--vault DIR is required"));

    let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/never-a-vault");
    let (status, stdout, stderr) = run(&["--vault", inside.to_str().expect("a path")]);
    assert_eq!(status.code(), Some(1));
    assert!(
        stdout.is_empty() && stderr.contains("inside-repository"),
        "{stderr}"
    );
    assert!(!inside.exists());

    // The repository around the spike, when the tests run in it: a vault
    // or a key folder there is refused.
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if repo.join("AGENTS.md").is_file() {
        let (_tmp, outside) = scratch();
        let docs = repo.join("docs/never-a-vault");
        let keys = repo.join("never-keys");
        let (d, o, k) = (
            docs.to_str().expect("a path"),
            outside.to_str().expect("a path"),
            keys.to_str().expect("a path"),
        );
        for args in [vec!["--vault", d], vec!["--vault", o, "--keys", k]] {
            let (status, _, stderr) = run(&args);
            assert_eq!(status.code(), Some(1), "{stderr}");
            assert!(stderr.contains("inside-repository"), "{stderr}");
        }
        assert!(!docs.exists() && !keys.exists() && !outside.exists());
    }

    let (dir, vault) = scratch();
    let v = vault.to_str().expect("a path");
    let keys = vault.join("keys-folder");
    let (status, _, stderr) = run(&["--vault", v, "--keys", keys.to_str().expect("a path")]);
    assert_eq!(status.code(), Some(1));
    assert!(stderr.contains("under-backup"), "{stderr}");

    let full = dir.path().join("documents");
    fs::create_dir_all(&full).expect("a folder");
    fs::write(full.join("notes.txt"), "synthetic").expect("a file");
    let (status, _, stderr) = run(&["--vault", full.to_str().expect("a path")]);
    assert_eq!(status.code(), Some(1));
    assert!(stderr.contains("folder-not-empty"), "{stderr}");
    assert_eq!(fs::read_dir(&full).expect("the folder").count(), 1);
}
