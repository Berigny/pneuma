//! E50-T04: the by-hand run of the page spike in a real browser. CI runs
//! no browser. The first test reads the by-hand script as text. The second
//! holds the report of a run recorded on 2026-12-26 against a run of the
//! Node stand-ins and the built host here: the same outcome for each
//! scripted reply, and a frame of the same size from the browser as from
//! the stand-in.

mod common;

use std::process::Command;

use common::{lone_paste, spike, Scratch, HOST};
use pneuma_browser_capture::LIMIT;
use serde_json::{json, Value};

fn text(name: &str) -> String {
    std::fs::read_to_string(spike().join(name)).unwrap()
}

fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

#[test]
fn the_by_hand_script_opens_no_port_and_keeps_to_a_folder_of_its_own() {
    let script = text("by-hand/real-browser.mjs");
    // How the browser is started: driven over a pipe, in a profile of its
    // own, with every host name unresolvable, its background calls off and
    // the stand-in keychain.
    for flag in [
        "\"--remote-debugging-pipe\"",
        "`--user-data-dir=${profile}`",
        "\"--host-resolver-rules=MAP * ~NOTFOUND\"",
        "\"--disable-background-networking\"",
        "\"--disable-component-update\"",
        "\"--disable-sync\"",
        "\"--use-mock-keychain\"",
        "`--disable-extensions-except=${extension}`",
    ] {
        assert!(script.contains(flag), "{flag}");
    }
    // Nothing that listens, connects or names a site, in code or comment.
    for word in [
        "remote-debugging-port",
        "remote-debugging-address",
        "http:",
        "https:",
        "ws:",
        "wss:",
        "createServer",
        ".listen(",
        "fetch(",
        "node:net",
        "node:http",
        "node:https",
        "node:http2",
        "node:tls",
        "node:dgram",
        "node:dns",
        "localhost",
        "127.0.0.1",
    ] {
        assert!(!script.contains(word), "the script holds {word}");
    }
    // The only addresses are the local page, the extension's own origin
    // and a blank tab.
    assert_eq!(script.matches("://").count(), 3);
    assert_eq!(script.matches("\"file://\"").count(), 1);
    assert_eq!(script.matches("chrome-extension://${id}/").count(), 2);
    assert_eq!(script.matches("about:blank").count(), 2);
    // Its modules are Node's own, and none of them opens a connection.
    let imports: Vec<&str> = script
        .lines()
        .filter(|line| line.starts_with("import "))
        .map(|line| line.rsplit(" from ").next().unwrap())
        .collect();
    assert_eq!(
        imports,
        [
            "\"node:child_process\";",
            "\"node:crypto\";",
            "\"node:fs\";",
            "\"node:os\";",
            "\"node:path\";",
            "\"node:url\";"
        ]
    );
    // The work folder is new and outside the repository, and the host it
    // starts is the spike's, by the name the background script asks for.
    assert!(script.contains("the work folder must not exist yet"));
    assert!(script.contains("the work folder must be outside the repository"));
    assert!(script.contains("const HOST_NAME = \"pneuma_page_capture_spike\";"));
    assert!(text("extension/background.js").contains("\"pneuma_page_capture_spike\""));
}

/// Node, or nothing where it is missing and `PNEUMA_SKIP_NODE` is set, as
/// `tests/page.rs` has it. CI never sets it.
fn node() -> Option<String> {
    let node = std::env::var("NODE").unwrap_or_else(|_| "node".to_string());
    if Command::new(&node).arg("--version").output().is_err() {
        assert!(
            std::env::var_os("PNEUMA_SKIP_NODE").is_some(),
            "node not found: install Node 22, set NODE, or set PNEUMA_SKIP_NODE=1 to skip"
        );
        return None;
    }
    Some(node)
}

#[test]
fn the_recorded_browser_run_gives_what_the_stand_ins_give() {
    let recorded: Value =
        serde_json::from_str(&text("by-hand/recorded/20261226/report.json")).unwrap();

    // What the record holds: outcomes, counts and sizes. No reply text, no
    // record id and no path has a key to be under.
    assert_eq!(
        keys(&recorded),
        [
            "answers",
            "browser",
            "extension_workers",
            "frames",
            "host_stderr_bytes",
            "loaded",
            "requests",
            "shown",
            "turns"
        ]
    );
    // A browser ran it: one build, named by product and version alone.
    let browser = recorded["browser"].as_str().unwrap();
    let version = browser.strip_prefix("Chrome/").unwrap();
    assert!(version.bytes().all(|b| b.is_ascii_digit() || b == b'.'));
    // It loaded the extension as one background worker, opened the page as
    // a local file with the tap in place, and the page's tab asked for its
    // own three files and nothing else. The host wrote no error.
    assert_eq!(recorded["extension_workers"], 1);
    assert_eq!(
        recorded["loaded"],
        json!({"replies": 11, "tapped": true, "local_file": true})
    );
    assert_eq!(recorded["requests"], json!({"local_files": 3, "other": 0}));
    assert_eq!(recorded["host_stderr_bytes"], 0);

    // The same scripts in Node with stand-ins, against the built host.
    let Some(node) = node() else {
        return;
    };
    let scratch = Scratch::new();
    let out = Command::new(node)
        .arg(spike().join("tests/node/drive.mjs"))
        .arg(spike())
        .arg(HOST)
        .args([&scratch.vault, &scratch.keys])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "the driver failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stood_in: Value = serde_json::from_slice(&out.stdout).unwrap();
    let replies = stood_in["replies"].as_array().unwrap();

    // Each reply's mark on the page is the stand-in's mark, and the page
    // rendered as many lines as the stand-in's rendered copy has.
    let turns = recorded["turns"].as_array().unwrap();
    assert_eq!(turns.len(), replies.len());
    let mut framed = Vec::new();
    for (i, (turn, reply)) in turns.iter().zip(replies).enumerate() {
        assert_eq!(keys(turn), ["capture", "lines", "state", "turn"]);
        assert_eq!(turn["turn"], (i + 1).to_string());
        assert_eq!(turn["state"], "done");
        assert_eq!(turn["capture"], reply["mark"], "turn {}", i + 1);
        if reply["mark"] != "too-large" {
            framed.push((i + 1, reply));
        }
    }
    assert_eq!(turns.len() - framed.len(), 1);

    // Each frame the browser wrote has the size of the stand-in's frame
    // for that reply, with copies of the same sizes: the browser's JSON
    // escaped nothing the extension's own count had not. None is past the
    // limit, and the pair held back by the extension has no frame.
    let frames = recorded["frames"].as_array().unwrap();
    let answers = recorded["answers"].as_array().unwrap();
    assert_eq!(frames.len(), framed.len());
    assert_eq!(answers.len(), framed.len());
    for (((turn, reply), frame), answer) in framed.iter().zip(frames).zip(answers) {
        let message = &reply["message"];
        let response = message["response"].as_str().unwrap().len();
        let rendered = message["rendered"].as_str().unwrap().len();
        let size = message.to_string().len();
        assert_eq!(
            keys(frame),
            ["frame_bytes", "rendered_bytes", "response_bytes", "turn"]
        );
        assert_eq!(
            frame,
            &json!({
                "turn": turn.to_string(),
                "frame_bytes": size,
                "response_bytes": response,
                "rendered_bytes": rendered,
            }),
            "turn {turn}"
        );
        assert!(size <= LIMIT);
        // The host's answer to the browser's frame is its answer to the
        // stand-in's: the same comparison, the same sizes by its own
        // count, and for each copy the standing of one paste and no more.
        let theirs = &reply["answer"];
        assert_eq!(
            answer,
            &json!({
                "turn": turn.to_string(),
                "kind": "result",
                "compare": theirs["compare"],
                "written": "new",
                "frame_bytes": size.to_string(),
                "response_bytes": response.to_string(),
                "rendered_bytes": rendered.to_string(),
                "standing": lone_paste(),
                "copy_standing": lone_paste(),
            }),
            "turn {turn}"
        );
    }
}
