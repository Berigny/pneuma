//! A finished reply retried through another hook process, with a new spool
//! file each time. Every client, transcript and vault here is synthetic.

mod common;

use std::path::Path;

use common::{person_act, scratch, Chat, Server, REVISIONS};
use pneuma_capture::{ActKind, Client, HookEvent};
use pneuma_mcp_thin::spool::{client_spool, Entry, Turns, REJECTED};
use pneuma_profile::{Kind, RecordId};
use serde_json::{json, Value};

const CLIENT: &str = "codex-cli";
const PROMPT: &str = "Which synthetic depot should open first?";
const ANSWER: &str = "Open the Amberdock depot first.";

fn server(vault: &Path, client: &str, shared: bool) -> Server {
    let mut args = vec!["--client", client];
    if shared {
        args.push("--shared");
    }
    let mut server = Server::start_with(vault, "warn", &args);
    server.connect(REVISIONS[3]);
    server
}

/// A verify call drains the spool without adding a use event. Compare
/// the log position as well as the ids so a hidden duplicate fails too.
fn verify(server: &mut Server) -> Value {
    let result = server.call("verify", json!({}));
    assert!(!result.refused, "{:?}", result.body);
    assert_eq!(result.body["report"]["passed"], true, "{:?}", result.body);
    assert!(result.body["report"]["as_of"].is_string());
    if let Some(spool) = result.body.get("spool") {
        assert_eq!(spool["rejected"], "0", "{spool}");
        assert_eq!(spool["why_not"], json!([]), "{spool}");
    }
    result.body
}

fn one_new_turn(report: &Value) -> RecordId {
    let ids = report["spool"]["records"].as_array().expect("new records");
    assert_eq!(ids.len(), 1, "{report}");
    RecordId::parse(ids[0].as_str().expect("record id")).expect("a record")
}

fn recalled(server: &mut Server) -> Vec<String> {
    let result = server.call("recall", json!({"query":"amberdock"}));
    assert!(!result.refused, "{:?}", result.body);
    result.body["hits"]
        .as_array()
        .expect("hits")
        .iter()
        .map(|hit| {
            assert_eq!(hit["client"], CLIENT);
            hit["record"].as_str().expect("record").to_string()
        })
        .collect()
}

#[test]
fn a_retry_after_restart_neither_duplicates_nor_revives_a_turn() {
    let (dir, vault) = scratch();
    let chat = Chat::new(dir.path(), &vault, CLIENT, "synthetic-session");
    let deliver = || {
        chat.prompt("t1", PROMPT);
        chat.reply("t1", ANSWER);
        chat.end();
    };
    deliver();
    let mut first = server(&vault, CLIENT, false);
    let initial = verify(&mut first);
    let original = one_new_turn(&initial);
    assert!(first.finish().status.success());

    deliver();
    let mut second = server(&vault, CLIENT, false);
    let retry = verify(&mut second);
    assert_eq!(retry["spool"]["fed"], "3");
    assert_eq!(retry["spool"]["records"], json!([]), "{retry}");
    assert_eq!(retry["report"]["as_of"], initial["report"]["as_of"]);
    assert_eq!(recalled(&mut second), [original.as_str()]);
    let args = json!({"record": original.as_str()});
    let read = second.call("get", args.clone());
    assert!(!read.refused);
    assert_eq!(read.body["parts"][0]["text"], ANSWER);
    assert!(!second.call("handover", args.clone()).refused);
    assert!(second.finish().status.success());

    let mut other = server(&vault, "claude-code", false);
    assert!(recalled(&mut other).is_empty());
    let refused = other.call("get", args.clone());
    assert!(refused.refused);
    assert_eq!(refused.why_not(), ["unknown-record"]);
    assert!(other.finish().status.success());

    let mut shared = server(&vault, "claude-code", true);
    assert_eq!(recalled(&mut shared), [original.as_str()]);
    let refused = shared.call("handover", args.clone());
    assert!(refused.refused);
    assert_eq!(refused.why_not(), ["another-clients"]);
    assert!(shared.finish().status.success());

    // A person's act in the vault, unavailable to an MCP caller.
    assert_eq!(
        person_act(
            &vault,
            Client::CodexCli,
            "withdraw",
            ActKind::Withdraw,
            &original
        ),
        [Kind::Act]
    );
    deliver();
    let mut reopened = server(&vault, CLIENT, false);
    let after = verify(&mut reopened);
    assert_eq!(after["spool"]["records"], json!([]), "{after}");
    assert!(recalled(&mut reopened).is_empty());
    for tool in ["get", "why", "handover"] {
        let result = reopened.call(tool, args.clone());
        assert!(result.refused, "{tool}");
        assert_eq!(result.why_not(), ["withdrawn"], "{tool}");
        assert!(!result.body.to_string().contains(ANSWER));
    }
    assert!(reopened.finish().status.success());
}

#[test]
fn a_retried_stop_stays_one_and_a_deliberate_repeat_in_another_turn_survives() {
    let (dir, vault) = scratch();
    let chat = Chat::new(dir.path(), &vault, CLIENT, "synthetic-open");
    chat.prompt("a", PROMPT);
    chat.reply("a", ANSWER);
    let mut first = server(&vault, CLIENT, true);
    let initial = verify(&mut first);
    let a = one_new_turn(&initial);
    assert!(first.finish().status.success());

    // Retain the first prompt and stop in the shared spool, then deliver
    // the stop again under another filename before ending the chat.
    chat.reply("a", ANSWER);
    let mut second = server(&vault, CLIENT, true);
    let retry = verify(&mut second);
    assert_eq!(retry["report"]["as_of"], initial["report"]["as_of"]);
    chat.prompt("b", PROMPT);
    chat.reply("b", ANSWER);
    chat.end();
    let next = verify(&mut second);
    assert_eq!(next["spool"]["fed"], "6", "{next}");
    let b = one_new_turn(&next);
    assert_ne!(a, b);
    let hits = recalled(&mut second);
    assert_eq!(hits.len(), 2);
    for id in [a, b] {
        assert!(hits.iter().any(|hit| hit == id.as_str()));
        let get = second.call("get", json!({"record":id.as_str()}));
        assert_eq!(get.body["parts"][0]["text"], ANSWER);
    }
    assert!(second.finish().status.success());
}

#[test]
fn a_changed_answer_in_the_same_turn_keeps_both_versions() {
    let (dir, vault) = scratch();
    let chat = Chat::new(dir.path(), &vault, CLIENT, "synthetic-edit");
    let changed = "Open the Tealport depot first.";
    chat.prompt("one", PROMPT);
    chat.reply("one", ANSWER);
    chat.reply("one", changed);
    chat.end();
    let mut client = server(&vault, CLIENT, false);
    let result = verify(&mut client);
    let ids = result["spool"]["records"].as_array().expect("a batch");
    assert_eq!(ids.len(), 2, "{result}");
    assert_ne!(ids[0], ids[1]);
    for (id, expected) in ids.iter().zip([ANSWER, changed]) {
        let get = client.call("get", json!({"record":id}));
        assert_eq!(get.body["parts"][0]["text"], expected);
    }
    assert!(client.finish().status.success());
}

/// The capturer keeps one prompt for a turn, so without this a second,
/// different prompt under the same turn id would be consumed with nothing
/// written and nothing said. The drain sets it aside and names it.
#[test]
fn a_second_different_prompt_in_one_turn_is_set_aside_and_named() {
    let (dir, vault) = scratch();
    let chat = Chat::new(dir.path(), &vault, CLIENT, "synthetic-two-prompts");
    let other = "Which synthetic depot should close first?";
    let deliver = || {
        chat.prompt("t1", PROMPT);
        chat.prompt("t1", other);
        chat.reply("t1", ANSWER);
        chat.end();
    };
    let aside = || {
        let dir = client_spool(&vault, Client::CodexCli)
            .expect("a spool")
            .join(REJECTED);
        let mut texts: Vec<String> = std::fs::read_dir(dir)
            .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
            .unwrap_or_else(|_| Vec::<std::path::PathBuf>::new())
            .iter()
            .map(|path| {
                let bytes = std::fs::read(path).expect("an entry");
                match Entry::from_bytes(&bytes).expect("a hook entry") {
                    Entry::Prompt { text, .. } => text,
                    entry => panic!("{entry:?}"),
                }
            })
            .collect();
        texts.sort();
        texts
    };
    let drain = |server: &mut Server| {
        let result = server.call("verify", json!({}));
        assert!(!result.refused, "{:?}", result.body);
        assert_eq!(result.body["report"]["passed"], true, "{:?}", result.body);
        let spool = &result.body["spool"];
        assert_eq!(spool["fed"], "3", "{spool}");
        assert_eq!(spool["rejected"], "1", "{spool}");
        assert_eq!(spool["why_not"], json!(["second-prompt-in-turn"]));
        let codes = result.body["why_not"].as_array().expect("codes");
        assert!(codes.contains(&json!("spool-rejected")), "{codes:?}");
        result.body
    };

    deliver();
    let mut first = server(&vault, CLIENT, false);
    let initial = drain(&mut first);
    let original = one_new_turn(&initial);
    assert_eq!(aside(), [other]);
    assert!(first.finish().status.success());

    // The whole delivery again, from new hook calls: the first prompt and
    // the reply find their receipts, and the other prompt is named again.
    deliver();
    let mut second = server(&vault, CLIENT, false);
    let retry = drain(&mut second);
    assert_eq!(retry["spool"]["records"], json!([]), "{retry}");
    assert_eq!(retry["report"]["as_of"], initial["report"]["as_of"]);
    assert_eq!(recalled(&mut second), [original.as_str()]);
    assert_eq!(aside(), [other, other]);
    assert!(second.finish().status.success());
}

#[test]
fn earlier_spool_entries_keep_their_original_delivery_keys() {
    // An open chat may be replayed after an upgrade. These entries were
    // already fed by an older binary, which keyed each by its filename.
    let mut turns = Turns::default();
    for kind in ["UserPromptSubmit", "Stop"] {
        let mut row = json!({"spool":"pneuma-hook/0","event":kind,"session_id":"synthetic",
            "prompt_id":"t1","prompt":PROMPT,"message":ANSWER,"transcript":{"text":ANSWER}});
        let old = Entry::from_bytes(row.to_string().as_bytes()).expect("legacy entry");
        let events = turns
            .events_for(Client::CodexCli, &old, "old.json")
            .expect("old events");
        match events.as_slice() {
            [HookEvent::PromptSubmitted(prompt)] => {
                assert_eq!(prompt.event.as_deref(), Some(b"old.json".as_slice()))
            }
            [HookEvent::ReplyStopped(stop), HookEvent::ReplyDisplayed(copy)] => {
                assert_eq!(stop.event.as_deref(), Some(b"old.json".as_slice()));
                assert_eq!(
                    copy.event.as_deref(),
                    Some(b"old.json#transcript".as_slice())
                );
            }
            _ => panic!("unexpected legacy events: {events:?}"),
        }
        row["delivery"] = json!("turn");
        let stable = Entry::from_bytes(row.to_string().as_bytes()).expect("stable entry");
        let encoded = stable.to_json();
        assert_eq!(
            Entry::from_bytes(encoded.to_string().as_bytes()),
            Ok(stable.clone())
        );
        assert!(turns
            .events_for(Client::ClaudeCode, &stable, "other.json")
            .is_err());
        row["prompt_id"] = Value::Null;
        assert_eq!(
            Entry::from_bytes(row.to_string().as_bytes()),
            Err("bad-entry")
        );
    }
}
