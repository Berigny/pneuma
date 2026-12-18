//! The server over stdio, as a client drives it: the binary started on a
//! throwaway vault folder, JSON-RPC lines in, protocol messages out. Every
//! text is scripted and synthetic.

mod common;

use std::fs;
use std::path::Path;

use common::{
    hook, hook_with, is_protocol_line, run, scratch, spool, waiting, Server, ToolResult,
    Transcript, REVISIONS,
};
use pneuma_capture::{
    Act, ActKind, Capturer, HookEvent, Label, Origin, Prior, SessionRef, Settings, Turn,
};
use pneuma_mcp_thin::args::{default_keys, Paths};
use pneuma_mcp_thin::held::{open_vault, CLIENT, SCOPE};
use pneuma_profile::{
    deterministic_at, Actor, Content, Data, FactLog, Kind, Record, RecordId, Subject, SubjectType,
};
use pneuma_store::{Clock, SystemClock};
use pneuma_vault::{OsEntropy, Written};
use serde_json::{json, Value};

use crate::common::assert_decimal_codes;

const ANSWER: &str =
    "The harbour survey report lists four moorings to repaint before the spring tide.";
const WITNESSED: &str = "The lighthouse inspection is booked for the second week of the month.";

fn tools() -> Vec<String> {
    [
        "capture_answer",
        "get",
        "handover",
        "recall",
        "reconcile",
        "verify",
        "why",
    ]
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
fn each_revision_lists_the_tools() {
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
    witnessed_fixture(vault, false)
}

fn witnessed_fixture(vault: &Path, flagged: bool) -> RecordId {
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
        prior: Prior::NotGiven,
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
    if flagged {
        c.on_event(HookEvent::TurnFlagged(pneuma_capture::Flag {
            session,
            record: id.clone(),
        }))
        .expect("flag a synthetic turn");
    }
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

/// The person's id for the acts the viewer would send: a made-up one.
const PERSON: &str = "human:7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e";

/// The person's withdrawal or restore of a record, as the viewer would
/// send it: through a capturer with the person's id set, into the vault
/// while no server holds it. Returns the kinds of the records it wrote.
fn person_act(vault: &Path, event: &str, act: ActKind, record: &RecordId) -> Vec<Kind> {
    let paths = Paths {
        vault: vault.to_path_buf(),
        keys: default_keys(vault).expect("keys beside the vault"),
    };
    let mut v = open_vault(&paths).expect("the vault opens");
    let shipped = pneuma_decide::shipped().expect("the shipped sets");
    let mut c = Capturer::new(
        &mut v,
        shipped,
        SCOPE,
        Box::new(OsEntropy),
        Box::new(SystemClock),
    )
    .expect("a capturer")
    .with_settings(Settings {
        idle_ms: None,
        person: Some(PERSON.to_string()),
    })
    .expect("the person's id");
    let written = c
        .on_event(HookEvent::ActTaken(Act {
            session: SessionRef {
                client: CLIENT,
                id: b"viewer".to_vec(),
            },
            event: event.as_bytes().to_vec(),
            act,
            record: record.clone(),
            with: Vec::new(),
        }))
        .expect("the person's act");
    assert!(matches!(written, Written::New(_)), "{written:?}");
    written
        .receipts()
        .iter()
        .filter_map(|r| RecordId::parse(&r.reference))
        .map(|id| c.vault().facts().by_id(&id).expect("written").record.kind)
        .collect()
}

/// Every file under a folder, by its path, with its bytes.
fn files(dir: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in fs::read_dir(&d).expect("a folder") {
            let p = e.expect("an entry").path();
            if p.is_dir() {
                todo.push(p);
            } else {
                let bytes = fs::read(&p).expect("a file");
                out.push((p, bytes));
            }
        }
    }
    out.sort();
    out
}

/// What a recall of the witnessed turn's words and a `get` of it give, as
/// a server started on the vault folds its log from the start: the hits,
/// abstain reason and reasons, and the `get`'s refusal and reasons.
fn served(vault: &Path, id: &RecordId) -> (Value, Value, Vec<String>, bool, Vec<String>) {
    let mut s = Server::start(vault, "warn");
    s.connect(REVISIONS[3]);
    let r = s.call("recall", json!({"query": "lighthouse inspection"}));
    assert!(!r.refused, "{:?}", r.body);
    let g = s.call("get", json!({"record": id.as_str()}));
    passes(&s.call("verify", json!({})));
    assert!(s.finish().status.success());
    let hits: Vec<Value> = r.body["hits"]
        .as_array()
        .expect("hits")
        .iter()
        .map(|h| h["record"].clone())
        .collect();
    (
        Value::Array(hits),
        r.body["abstain"].clone(),
        r.why_not(),
        g.refused,
        g.why_not(),
    )
}

/// Design 6, "Withdrawal and erasure": the person withdraws a record and
/// recall and `get` skip it, saying `withdrawn`, from the next read; the
/// withdrawal is one appended act that changes no blob; the vault still
/// verifies; a server folding the log again serves the same; the spike has
/// no tool to withdraw or restore, so a model can do neither; and the
/// person's restore serves the record again from the next read.
#[test]
fn a_withdrawn_record_is_skipped_by_recall_and_get_until_the_person_restores_it() {
    let (_dir, vault) = scratch();
    let id = witnessed_turn(&vault);
    let hit = served(&vault, &id);
    assert_eq!(hit.0, json!([id.as_str()]));
    assert_eq!(hit.1, Value::Null);
    assert!(!hit.3, "get returns the record");

    let blobs = files(&vault.join("blobs"));
    assert!(!blobs.is_empty());
    assert_eq!(
        person_act(&vault, "w1", ActKind::Withdraw, &id),
        [Kind::Act]
    );
    assert_eq!(
        files(&vault.join("blobs")),
        blobs,
        "a withdrawal changes no blob"
    );
    let skipped = served(&vault, &id);
    assert_eq!(
        skipped,
        (
            json!([]),
            json!("no-match"),
            vec!["no-match".to_string(), "withdrawn".to_string()],
            true,
            vec!["withdrawn".to_string()],
        )
    );
    // A second server, folding the same log from the start, serves the
    // same.
    assert_eq!(served(&vault, &id), skipped);

    // No tool withdraws or restores: a model's call is a protocol error,
    // and the log does not grow.
    let mut s = Server::start(&vault, "warn");
    s.connect(REVISIONS[3]);
    assert_eq!(s.tools(), tools());
    let head = s.call("verify", json!({})).body["report"]["as_of"].clone();
    for name in ["withdraw", "restore"] {
        let m = s.request(
            "tools/call",
            json!({"name": name, "arguments": {"record": id.as_str()}}),
        );
        assert!(m.get("error").is_some(), "{name}: {m}");
    }
    let after = s.call("verify", json!({}));
    passes(&after);
    assert_eq!(after.body["report"]["as_of"], head);
    assert!(s.finish().status.success());

    assert_eq!(person_act(&vault, "r1", ActKind::Restore, &id), [Kind::Act]);
    assert_eq!(files(&vault.join("blobs")), blobs);
    assert_eq!(served(&vault, &id), hit);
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

const ASKED: &str = "When does the ferry timetable change this spring?";
const REPLIED: &str =
    "The ferry timetable changes on the first Monday of March, with two extra crossings.";
const THANKED: &str = "Thanks, that settles the crossing plan.";

/// One Code tab turn through the hooks: the prompt, the transcript's
/// lines as the chat goes on, and the stop with the hook's own copy of
/// the reply beside the transcript's.
fn code_turn(vault: &Path, t: &Transcript, session: &str, prompt_id: &str) {
    let mut prompt = t.input("UserPromptSubmit", session, Some(prompt_id));
    prompt["prompt"] = json!(ASKED);
    hook(vault, &prompt);
    t.prompt(prompt_id, ASKED);
    t.reply(&format!("msg-{prompt_id}"), REPLIED);
    let mut stop = t.input("Stop", session, Some(prompt_id));
    stop["stop_hook_active"] = json!(false);
    stop["last_assistant_message"] = json!(REPLIED);
    hook(vault, &stop);
}

/// The spool's report in a result: its counts and the turn records the
/// drain wrote.
fn spooled(r: &ToolResult) -> (String, String, Vec<String>) {
    let s = &r.body["spool"];
    let records = s["records"]
        .as_array()
        .expect("records")
        .iter()
        .map(|x| x.as_str().expect("an id").to_string())
        .collect();
    (
        s["fed"].as_str().expect("fed").to_string(),
        s["rejected"].as_str().expect("rejected").to_string(),
        records,
    )
}

/// A recall that finds the Code tab turn, and the turn read back by id
/// above the lowest grade.
fn recalled(s: &mut Server, rev: &str) -> ToolResult {
    let r = s.call("recall", json!({"query": "ferry timetable", "limit": 5}));
    assert!(!r.refused, "{rev}: {:?}", r.body);
    assert_eq!(r.body["abstain"], Value::Null, "{rev}: {:?}", r.body);
    let hits = r.body["hits"].as_array().expect("hits");
    assert_eq!(hits.len(), 1, "{rev}: {:?}", r.body);
    assert_decimal_codes(&hits[0]["codes"]);
    let id = hits[0]["record"].as_str().expect("an id").to_string();
    let g = s.call("get", json!({"record": id}));
    assert!(!g.refused, "{rev}: {:?}", g.body);
    assert_eq!(g.body["kind"], json!("turn"));
    assert_eq!(g.body["parts"][0]["text"], json!(REPLIED));
    assert_eq!(g.body["grade"], json!("thin"), "{rev}: {:?}", g.body);
    assert_decimal_codes(&g.body["codes"]);
    r
}

#[test]
fn a_code_tab_turn_closed_by_the_next_prompt_comes_back_from_recall_in_each_revision() {
    for rev in REVISIONS {
        let (dir, vault) = scratch();
        let t = Transcript::new(dir.path());
        code_turn(&vault, &t, "code-session-1", "prompt-1");
        let mut next = t.input("UserPromptSubmit", "code-session-1", Some("prompt-2"));
        next["prompt"] = json!(THANKED);
        hook(&vault, &next);
        assert_eq!(waiting(&vault).len(), 3, "{rev}");

        // The server drains the spool as it starts, and says so in the
        // first result.
        let mut s = Server::code(&vault);
        s.connect(rev);
        let r = recalled(&mut s, rev);
        let (fed, rejected, records) = spooled(&r);
        assert_eq!((fed.as_str(), rejected.as_str()), ("3", "0"), "{rev}");
        assert_eq!(
            records,
            vec![r.body["hits"][0]["record"].as_str().expect("id")]
        );
        assert!(!r.why_not().contains(&"spool-rejected".to_string()));
        assert!(waiting(&vault).is_empty(), "{rev}");
        passes(&s.call("verify", json!({})));
        assert!(s.finish().status.success(), "{rev}");
    }
}

#[test]
fn a_code_tab_turn_closed_by_the_session_end_while_the_server_runs_comes_back_from_recall() {
    let (dir, vault) = scratch();
    let t = Transcript::new(dir.path());
    let mut s = Server::code(&vault);
    s.connect(REVISIONS[3]);
    assert_eq!(s.tools(), tools());
    // The hooks write while the server holds the vault: they never open it.
    code_turn(&vault, &t, "code-session-2", "prompt-1");
    let mut end = t.input("SessionEnd", "code-session-2", None);
    end["reason"] = json!("prompt_input_exit");
    hook(&vault, &end);
    let r = recalled(&mut s, REVISIONS[3]);
    assert_eq!(spooled(&r).0, "3");
    assert!(waiting(&vault).is_empty());
    passes(&s.call("verify", json!({})));
    assert!(s.finish().status.success());
}

#[test]
fn a_malformed_spool_entry_is_moved_aside_and_reported() {
    let (dir, vault) = scratch();
    let t = Transcript::new(dir.path());
    code_turn(&vault, &t, "code-session-3", "prompt-1");
    // Oldest first: a torn file that sorts before the hooks' entries.
    let torn = spool(&vault).join("00000000000000000000-torn.json");
    fs::write(&torn, b"{\"spool\": \"pneuma-hook/0\", \"event\":").expect("a torn entry");
    let mut s = Server::code(&vault);
    s.connect(REVISIONS[3]);
    let v = s.call("verify", json!({}));
    assert!(!v.refused, "{:?}", v.body);
    assert_eq!(v.body["report"]["passed"], json!(true));
    assert_eq!(v.why_not(), vec!["spool-rejected".to_string()]);
    let (fed, rejected, _) = spooled(&v);
    assert_eq!((fed.as_str(), rejected.as_str()), ("2", "1"));
    assert!(v.body["spool"]["why_not"]
        .as_array()
        .is_some_and(|a| a.contains(&json!("not-json"))));
    assert!(spool(&vault)
        .join("rejected/00000000000000000000-torn.json")
        .is_file());
    assert!(!torn.exists());
    assert!(waiting(&vault).is_empty());
    // Said once: the next result has no spool report.
    let again = s.call("verify", json!({}));
    passes(&again);
    assert!(again.body.get("spool").is_none());
    assert!(s.finish().status.success());
}

#[test]
fn a_stop_with_no_separate_display_source_gets_no_witness() {
    let (dir, vault) = scratch();
    let t = Transcript::new(dir.path());
    // The transcript is the only copy: Stop gives no message of its own,
    // so its text is the version, and nothing witnesses it.
    let mut prompt = t.input("UserPromptSubmit", "code-session-4", Some("prompt-1"));
    prompt["prompt"] = json!(ASKED);
    hook(&vault, &prompt);
    t.prompt("prompt-1", ASKED);
    t.reply("msg-1", REPLIED);
    hook(&vault, &t.input("Stop", "code-session-4", Some("prompt-1")));
    hook(&vault, &t.input("SessionEnd", "code-session-4", None));
    // Stop's own copy, with a transcript that never shows the reply: no
    // second source, so no witness.
    let mut prompt = t.input("UserPromptSubmit", "code-session-5", Some("prompt-2"));
    prompt["prompt"] = json!(ASKED);
    hook(&vault, &prompt);
    t.prompt("prompt-2", ASKED);
    let mut stop = t.input("Stop", "code-session-5", Some("prompt-2"));
    stop["last_assistant_message"] = json!(REPLIED);
    hook(&vault, &stop);
    hook(&vault, &t.input("SessionEnd", "code-session-5", None));

    let mut s = Server::code(&vault);
    s.connect(REVISIONS[3]);
    let r = s.call("recall", json!({"query": "ferry timetable"}));
    assert_eq!(r.body["hits"], json!([]), "{:?}", r.body);
    assert_eq!(r.body["abstain"], json!("no-match"));
    assert!(
        r.why_not().contains(&"collapsed".to_string()),
        "{:?}",
        r.body
    );
    let (fed, _, records) = spooled(&r);
    assert_eq!(fed, "6");
    assert_eq!(records.len(), 2, "{:?}", r.body);
    assert!(r.body["spool"]["why_not"]
        .as_array()
        .is_some_and(|a| a.contains(&json!("transcript-behind"))));
    for id in records {
        let g = s.call("get", json!({"record": id}));
        assert_eq!(g.body["grade"], json!("collapsed"), "{:?}", g.body);
        assert_eq!(g.body["parts"][0]["text"], json!(REPLIED));
    }
    passes(&s.call("verify", json!({})));
    assert!(s.finish().status.success());
}

#[test]
fn the_hook_writes_nothing_on_stdout_and_never_exits_2() {
    let (dir, vault) = scratch();
    let v = vault.to_str().expect("a path");
    let t = Transcript::new(dir.path());
    let mut prompt = t.input("UserPromptSubmit", "code-session-6", Some("prompt-1"));
    prompt["prompt"] = json!(ASKED);
    let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/never-a-vault");
    let unread = t.input("Stop", "code-session-6", Some("prompt-1"));
    let mut gone = unread.clone();
    gone["transcript_path"] = json!(dir.path().join("none.jsonl").to_str().expect("a path"));
    let other = t.input("PreToolUse", "code-session-6", None);
    let cases: Vec<(Vec<&str>, Vec<u8>, i32)> = vec![
        (vec!["--vault", v], prompt.to_string().into_bytes(), 0),
        (vec!["--vault", v], gone.to_string().into_bytes(), 0),
        (vec!["--vault", v], b"not json".to_vec(), 1),
        (vec!["--vault", v], Vec::new(), 1),
        (vec!["--vault", v], other.to_string().into_bytes(), 1),
        (vec!["--vault", v], b"{\"session_id\": \"s\"}".to_vec(), 1),
        (vec![], prompt.to_string().into_bytes(), 1),
        (vec!["--vault"], prompt.to_string().into_bytes(), 1),
        (
            vec!["--vault", inside.to_str().expect("a path")],
            prompt.to_string().into_bytes(),
            1,
        ),
    ];
    for (args, input, code) in cases {
        let (status, stdout, stderr) = hook_with(&args, &input);
        assert_eq!(status.code(), Some(code), "{args:?}: {stderr}");
        assert!(stdout.is_empty(), "{args:?}: {stdout}");
        if code == 1 {
            assert!(stderr.starts_with("pneuma-mcp-thin hook: "), "{stderr}");
        }
    }
    assert!(!inside.exists());
    assert!(!vault.exists(), "the hook made the vault folder");
    let entries = waiting(&vault);
    assert_eq!(entries.len(), 2);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| fs::metadata(p).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode(&spool(&vault)), 0o700);
        for e in &entries {
            assert_eq!(mode(e), 0o600, "{}", e.display());
        }
    }
    // The stop whose transcript could not be read says why in its entry.
    let stop = entries
        .iter()
        .map(|e| fs::read_to_string(e).expect("an entry"))
        .find(|e| e.contains("\"Stop\""))
        .expect("the stop's entry");
    assert!(stop.contains("transcript-unread"), "{stop}");
}

fn trial_turn(vault: &Path, session: &str, reply: &str, copy: &str) {
    let path = vault.with_extension("jsonl");
    let rows = [
        json!({"type":"session_meta","payload":{"id":session}}),
        json!({"type":"turn_context","payload":{"turn_id":"turn-a"}}),
        json!({"type":"response_item","payload":{"type":"message","role":"assistant",
            "phase":"final_answer","content":[{"type":"output_text","text":copy}]}}),
    ];
    fs::write(
        &path,
        rows.iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .expect("fixture");
    for event in ["UserPromptSubmit", "Stop", "SessionEnd"] {
        let input = json!({"hook_event_name":event,"session_id":session,"turn_id":"turn-a",
            "prompt":"When is the inspection?","last_assistant_message":reply,"transcript_path":path});
        let (status, out, err) = hook_with(
            &[
                "--client",
                "codex-cli",
                "--vault",
                vault.to_str().expect("path"),
            ],
            input.to_string().as_bytes(),
        );
        assert!(status.success() && out.is_empty(), "{err}");
    }
}

#[test]
fn desktop_replays_witnesses_and_explains_eligibility() {
    let (_dir, vault) = scratch();
    trial_turn(&vault, "session-a", WITNESSED, WITNESSED);
    trial_turn(
        &vault,
        "session-b",
        ANSWER,
        "The harbour survey has no date yet.",
    );
    let start = || {
        let mut s = Server::start_with(&vault, "warn", &["--client", "codex-cli"]);
        s.connect(REVISIONS[3]);
        s
    };
    let mut first = start();
    let result = first.call("verify", json!({}));
    assert_eq!(result.body["report"]["passed"], true, "{:?}", result.body);
    let (_, rejected, ids) = spooled(&result);
    assert_eq!(rejected, "0", "{:?}", result.body);
    assert_eq!(ids.len(), 2, "{:?}", result.body);
    assert!(result.body.to_string().contains("transcript-mismatch"));
    assert!(first.finish().status.success());
    let mut s = start();
    let hits = s.call("recall", json!({"query":"lighthouse inspection"}));
    assert_eq!(hits.body["hits"][0]["record"], ids[0], "{:?}", hits.body);
    let why = s.call("why", json!({"record":ids[0]}));
    assert_eq!(
        why.body["records"][&ids[0]]["eligibility"], "eligible",
        "{:?}",
        why.body
    );
    assert!(!why.body.to_string().contains(WITNESSED));
    assert!(why.body["rules"]
        .as_array()
        .expect("rules")
        .contains(&json!("eligible")));
    let pair = s.call("reconcile", json!({"left":ids[1],"right":ids[0]}));
    assert_eq!(pair.body["selected_for_recall"], ids[0], "{:?}", pair.body);
    assert_eq!(pair.body["records"][&ids[1]]["grade"], "collapsed");
    assert!(!pair.body["overturns"]
        .as_array()
        .expect("overturns")
        .is_empty());
    assert!(
        s.call("reconcile", json!({"left":ids[0],"right":ids[0]}))
            .refused
    );
    assert!(s.call("why", json!({"record":"invalid"})).refused);
    trial_turn(&vault, "session-c", ANSWER, ANSWER);
    let other = s.call("recall", json!({"query":"harbour survey"}));
    let id = &other.body["hits"][0]["record"];
    let tie = s.call("reconcile", json!({"left":ids[0],"right":id}));
    assert_eq!(tie.body["abstain"], "multiple-eligible", "{:?}", tie.body);
    assert!(tie.body["selected_for_recall"].is_null());
    passes(&s.call("verify", json!({})));
    assert!(s.finish().status.success());
    let mut other = Server::start(&vault, "warn");
    other.connect(REVISIONS[3]);
    for name in ["get", "why", "handover"] {
        assert!(other.call(name, json!({"record":ids[0]})).refused);
    }
    assert!(other.finish().status.success());
}

#[test]
fn discovery_cannot_take_the_trial_lease_or_race_key_creation() {
    let (_dir, vault) = scratch();
    let start = || {
        let mut s = Server::start_with(&vault, "warn", &["--client", "codex-cli"]);
        s.connect(REVISIONS[3]);
        assert_eq!(s.tools(), tools());
        s
    };
    let mut probe = start();
    let mut active = start();
    assert!(!vault.join("keys").exists());
    let lock = vault.with_extension("init-lock");
    let file = fs::File::create_new(lock).expect("init lock");
    file.try_lock().expect("exclusive");
    assert!(probe.call("verify", json!({})).refused);
    assert!(!vault.join("keys").exists());
    drop(file);
    passes(&active.call("verify", json!({})));
    assert!(probe.call("verify", json!({})).refused);
    assert!(active.finish().status.success());
    passes(&probe.call("verify", json!({})));
    assert!(probe.finish().status.success());
}

#[test]
fn handover_rechecks_scope_head_and_withdrawal_without_writing_or_quoting() {
    let (_dir, vault) = scratch();
    let id = witnessed_turn(&vault);
    let start = || {
        let mut s = Server::start(&vault, "warn");
        s.connect(REVISIONS[3]);
        s
    };
    let mut s = start();
    let before = s.call("verify", json!({})).body["report"]["as_of"].clone();
    let reference = s.call("handover", json!({"record":id.as_str()}));
    assert!(!reference.refused, "{:?}", reference.body);
    assert_eq!(reference.body["reference"]["read_seq"], before);
    assert_eq!(reference.body["reference"]["purpose"], "context-only");
    assert_eq!(reference.body["rechecked"], false);
    assert!(!reference.body.to_string().contains(WITNESSED));
    let pin = &reference.body["pin"];
    assert_eq!(
        *pin,
        json!(pneuma_evidence::canon::digest(
            &pneuma_evidence::json::parse(reference.body["reference"].to_string().as_bytes())
                .expect("reference")
        ))
    );
    let args = json!({"record":id.as_str(),"expected_pin":pin});
    let bad = s.call(
        "handover",
        json!({"record":id.as_str(),"expected_pin":"changed"}),
    );
    assert!(bad.refused && bad.body.get("reference").is_none());
    let injected = s.request(
        "tools/call",
        json!({"name":"handover","arguments":{"record":id.as_str(),"scope":"other"}}),
    );
    assert!(
        injected.get("error").is_some() || injected["result"]["isError"] == true,
        "{injected}"
    );
    assert!(injected["result"]["structuredContent"]
        .get("reference")
        .is_none());
    assert!(s.finish().status.success());
    let mut s = start();
    let checked = s.call("handover", args.clone());
    assert_eq!(checked.body["rechecked"], true);
    assert_eq!(checked.body["reference"], reference.body["reference"]);
    assert_eq!(s.call("verify", json!({})).body["report"]["as_of"], before);
    let saved = s.call(
        "capture_answer",
        json!({"session_id":"trial","text":ANSWER}),
    );
    assert_eq!(
        s.call("handover", json!({"record":captured(&saved)}))
            .why_not(),
        ["not-eligible"]
    );
    assert_eq!(
        s.call("handover", args.clone()).why_not(),
        ["handover-changed"]
    );
    assert!(s.finish().status.success());
    person_act(&vault, "withdraw-handover", ActKind::Withdraw, &id);
    let mut s = start();
    assert_eq!(s.call("handover", args).why_not(), ["withdrawn"]);
    assert!(s.finish().status.success());
}

#[test]
fn tainted_turns_are_labelled_and_never_handed_over() {
    let (_dir, vault) = scratch();
    let id = witnessed_fixture(&vault, true);
    let mut s = Server::start(&vault, "warn");
    s.connect(REVISIONS[3]);
    let hit = s.call("recall", json!({"query":"lighthouse inspection"}));
    assert_eq!(hit.body["hits"][0]["tainted"], true);
    assert_eq!(
        s.call("get", json!({"record":id.as_str()})).body["tainted"],
        true
    );
    let handover = s.call("handover", json!({"record":id.as_str()}));
    assert!(handover.refused);
    assert_eq!(handover.why_not(), ["tainted"]);
    assert!(handover.body.get("reference").is_none());
    assert!(s.finish().status.success());
}
