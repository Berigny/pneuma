//! Two different prompts under one client turn id (E24-T10). The capturer
//! keeps one prompt for a turn, so the drain sets the other aside and names
//! it. Every client, transcript and vault here is synthetic.

mod common;

use std::path::Path;

use common::{scratch, Chat, Server, REVISIONS};
use pneuma_capture::Client;
use pneuma_mcp_thin::spool::{client_spool, Entry, REJECTED};
use serde_json::{json, Value};

const CLIENT: &str = "codex-cli";
const PROMPT: &str = "Which synthetic depot should open first?";
const OTHER: &str = "Which synthetic depot should close first?";
const ANSWER: &str = "Open the Amberdock depot first.";

fn server(vault: &Path) -> Server {
    let mut server = Server::start_with(vault, "warn", &["--client", CLIENT]);
    server.connect(REVISIONS[3]);
    server
}

/// The prompts the drain moved aside, read back from the spool's
/// `rejected` folder.
fn aside(vault: &Path) -> Vec<String> {
    let dir = client_spool(vault, Client::CodexCli)
        .expect("a spool")
        .join(REJECTED);
    let Ok(files) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut texts: Vec<String> = files
        .filter_map(Result::ok)
        .map(|file| {
            let bytes = std::fs::read(file.path()).expect("an entry");
            match Entry::from_bytes(&bytes).expect("a hook entry") {
                Entry::Prompt { text, .. } => text,
                entry => panic!("{entry:?}"),
            }
        })
        .collect();
    texts.sort();
    texts
}

/// A verify call drains the spool without adding a use event, so the log
/// position compares across calls.
fn verify(server: &mut Server) -> Value {
    let result = server.call("verify", json!({}));
    assert!(!result.refused, "{:?}", result.body);
    assert_eq!(result.body["report"]["passed"], true, "{:?}", result.body);
    result.body
}

fn recalled(server: &mut Server) -> Vec<String> {
    let result = server.call("recall", json!({"query":"amberdock"}));
    assert!(!result.refused, "{:?}", result.body);
    let hits = result.body["hits"].as_array().expect("hits");
    hits.iter()
        .map(|hit| hit["record"].as_str().expect("record").to_string())
        .collect()
}

#[test]
fn a_second_different_prompt_in_one_turn_is_set_aside_and_named() {
    let (dir, vault) = scratch();
    let chat = Chat::new(dir.path(), &vault, CLIENT, "synthetic-two-prompts");
    let deliver = || {
        chat.prompt("t1", PROMPT);
        chat.prompt("t1", OTHER);
        chat.reply("t1", ANSWER);
        chat.end();
    };
    let drain = |server: &mut Server| {
        let body = verify(server);
        let spool = &body["spool"];
        assert_eq!(spool["fed"], "3", "{spool}");
        assert_eq!(spool["rejected"], "1", "{spool}");
        assert_eq!(spool["why_not"], json!(["second-prompt-in-turn"]));
        let codes = body["why_not"].as_array().expect("codes");
        assert!(codes.contains(&json!("spool-rejected")), "{codes:?}");
        body
    };

    deliver();
    let mut first = server(&vault);
    let initial = drain(&mut first);
    let records = initial["spool"]["records"].as_array().expect("records");
    assert_eq!(records.len(), 1, "{initial}");
    assert_eq!(aside(&vault), [OTHER]);
    assert!(first.finish().status.success());

    // The whole delivery again, from new hook calls: the first prompt and
    // the reply find their receipts, and the other prompt is named again.
    deliver();
    let mut second = server(&vault);
    let retry = drain(&mut second);
    assert_eq!(retry["spool"]["records"], json!([]), "{retry}");
    assert_eq!(retry["report"]["as_of"], initial["report"]["as_of"]);
    assert_eq!(recalled(&mut second), [records[0].as_str().expect("an id")]);
    assert_eq!(aside(&vault), [OTHER, OTHER]);
    assert!(second.finish().status.success());
}

#[test]
fn the_same_prompt_again_in_one_turn_is_a_retry_and_nothing_is_set_aside() {
    let (dir, vault) = scratch();
    let chat = Chat::new(dir.path(), &vault, CLIENT, "synthetic-same-prompt");
    chat.prompt("t1", PROMPT);
    chat.prompt("t1", PROMPT);
    chat.reply("t1", ANSWER);
    chat.end();
    let mut client = server(&vault);
    let body = verify(&mut client);
    let spool = &body["spool"];
    assert_eq!(spool["fed"], "4", "{spool}");
    assert_eq!(spool["rejected"], "0", "{spool}");
    assert_eq!(spool["why_not"], json!([]), "{spool}");
    assert_eq!(spool["records"].as_array().map(Vec::len), Some(1));
    assert!(aside(&vault).is_empty());
    assert!(client.finish().status.success());
}
