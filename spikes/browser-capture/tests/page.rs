//! E50-T03: the synthetic chat page and the extension. The first two tests
//! read the files a browser would load. The third runs the page's scripts
//! and the extension's scripts in Node, with stand-ins for the browser
//! (`tests/node/`), against the built host on real pipes, and then opens
//! the host's vault again to read what was stored. No browser runs.

mod common;

use std::path::Path;
use std::process::Command;

use common::{id, lone_paste, of_kind, path, reopen, spike, stored, Scratch, HOST};
use pneuma_browser_capture::LIMIT;
use pneuma_match::witness_equal;
use pneuma_profile::Kind;
use serde_json::{json, Value};

/// The one match pattern: the spike's own page, as a local file.
const PAGE_PATTERN: &str = "file:///*/spikes/browser-capture/page/chat.html";

/// The host's name, in the background script and in the by-hand example.
const HOST_NAME: &str = "pneuma_page_capture_spike";

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn the_manifest_matches_the_local_page_alone_and_asks_for_native_messaging_alone() {
    let extension = spike().join("extension");
    let manifest: Value = serde_json::from_str(&text(&extension.join("manifest.json"))).unwrap();
    // Every key the manifest has. A host permission, an optional
    // permission, a page that can message the extension from outside or a
    // file the web can load would each be a key that is not here.
    let mut keys: Vec<&str> = manifest
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "background",
            "content_scripts",
            "description",
            "manifest_version",
            "name",
            "permissions",
            "version"
        ]
    );
    assert_eq!(manifest["manifest_version"], 3);
    // No history, cookies, web requests, tabs, storage or scripting.
    assert_eq!(manifest["permissions"], json!(["nativeMessaging"]));
    assert_eq!(
        manifest["background"],
        json!({"service_worker": "background.js"})
    );
    // The permitted live-site list is empty: each content script matches
    // the one local file and nothing else.
    let scripts = manifest["content_scripts"].as_array().unwrap();
    assert_eq!(scripts.len(), 2);
    let mut loaded = vec!["background.js".to_string(), "manifest.json".to_string()];
    for script in scripts {
        assert_eq!(script["matches"], json!([PAGE_PATTERN]));
        for key in script.as_object().unwrap().keys() {
            assert!(
                ["matches", "js", "run_at", "world"].contains(&key.as_str()),
                "{key}"
            );
        }
        for file in script["js"].as_array().unwrap() {
            loaded.push(file.as_str().unwrap().to_string());
        }
    }
    // The folder holds the manifest and the scripts it names, and no more.
    loaded.sort();
    assert_eq!(names(&extension), loaded);
    assert_eq!(
        names(&spike().join("page")),
        ["chat.html", "chat.js", "replies.js"]
    );

    // The by-hand example names the same host, on standard input and
    // output, for one extension id the person fills in.
    let example: Value =
        serde_json::from_str(&text(&spike().join("by-hand/native-host.example.json"))).unwrap();
    assert_eq!(example["name"], HOST_NAME);
    assert_eq!(example["type"], "stdio");
    assert_eq!(example["allowed_origins"].as_array().unwrap().len(), 1);
    assert!(text(&extension.join("background.js")).contains(&format!("\"{HOST_NAME}\"")));
}

#[test]
fn the_page_and_the_extension_name_no_site_and_call_nothing_that_connects() {
    // Read as text: no address of any site, nothing that opens a
    // connection, and none of the browser's stores or of the extension
    // calls the decision rules out.
    let refused = [
        "http:",
        "https:",
        "ws:",
        "wss:",
        "//",
        "fetch",
        "XMLHttpRequest",
        "WebSocket",
        "EventSource",
        "sendBeacon",
        "importScripts",
        "import(",
        "<img",
        "<iframe",
        "<link",
        "<form",
        "url(",
        "cookie",
        "localStorage",
        "sessionStorage",
        "indexedDB",
        "chrome.history",
        "chrome.webRequest",
        "chrome.tabs",
        "chrome.storage",
        "chrome.scripting",
        "chrome.debugger",
        "<all_urls>",
    ];
    for (folder, files) in [
        ("page", vec!["chat.html", "chat.js", "replies.js"]),
        (
            "extension",
            vec!["manifest.json", "background.js", "content.js", "tap.js"],
        ),
    ] {
        for file in files {
            // The manifest's own pattern and the background script's test
            // of a sender are the only addresses, both a local file's. They
            // are set aside first, so that no string left holds `//`.
            let mut source = text(&spike().join(folder).join(file))
                .replace(PAGE_PATTERN, "")
                .replace("\"file:///\"", "");
            if file.ends_with(".js") {
                // A script's comments say what it does not do; its code is
                // what is read.
                source = source
                    .lines()
                    .map(|line| line.split("//").next().unwrap())
                    .collect::<Vec<_>>()
                    .join("\n");
            }
            for word in refused {
                assert!(!source.contains(word), "{folder}/{file} holds {word}");
            }
        }
    }
    // The page's own scripts are the two files beside it, and the page
    // tells the browser to allow no connection.
    let html = text(&spike().join("page/chat.html"));
    assert_eq!(html.matches("<script").count(), 2);
    assert!(html.contains("<script src=\"replies.js\"></script>"));
    assert!(html.contains("<script src=\"chat.js\"></script>"));
    assert!(html.contains("connect-src 'none'"));
}

/// Node, or nothing where it is missing and `PNEUMA_SKIP_NODE` is set, as
/// the repository's other Node tests have it. CI never sets it.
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

/// A count an answer gives as a decimal string.
fn count(answer: &Value, field: &str) -> usize {
    answer[field].as_str().unwrap().parse().unwrap()
}

#[test]
fn the_page_and_the_extension_run_in_node_and_the_host_writes_both_copies() {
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
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();

    // What ran: the page's two scripts, the tap in the page's world, the
    // content script apart from it, and one host for the whole run, which
    // ended cleanly and wrote nothing to standard error.
    assert_eq!(report["page_scripts"], json!(["replies.js", "chat.js"]));
    assert_eq!(
        report["content_scripts"],
        json!({"main": ["tap.js"], "apart": ["content.js"]})
    );
    assert_eq!(
        report["host"],
        json!({"name": HOST_NAME, "started": 1, "exit": 0, "stderr_bytes": 0})
    );
    // Nothing tried to reach a network, and no script logged anything.
    assert_eq!(report["network_calls"], json!([]));
    assert_eq!(report["console"], json!([]));

    // Each scripted reply: its name, and whether the two copies agree.
    let expected = [
        ("plain", "agree"),
        ("multibyte", "agree"),
        ("crlf", "agree"),
        ("trailing", "agree"),
        ("spaces", "agree"),
        ("empty", "agree"),
        ("long", "agree"),
        ("marked-up", "differ"),
        ("tab", "differ"),
        ("inner-space", "differ"),
        ("too-long", "too-large"),
    ];
    let replies = report["replies"].as_array().unwrap();
    assert_eq!(replies.len(), expected.len());
    let vault = reopen(&scratch);
    let mut turns = 0;
    let mut framed = Vec::new();
    for (i, ((name, outcome), reply)) in expected.iter().zip(replies).enumerate() {
        assert_eq!(reply["name"], *name);
        assert_eq!(reply["mark"], *outcome, "{name}");
        let message = &reply["message"];
        let answer = &reply["answer"];
        let response = message["response"].as_str().unwrap();
        let rendered = message["rendered"].as_str().unwrap();
        // One message per reply, with both copies, for the page's chat.
        assert_eq!(message["kind"], "reply");
        assert_eq!(message["chat"], "scripted-chat-1");
        assert_eq!(message["turn"], (i + 1).to_string());
        // The response copy is the scripted response, byte for byte, read
        // from a stream whose pieces end inside characters.
        assert_eq!(response, reply["scripted"].as_str().unwrap(), "{name}");
        let size = message.to_string().len();
        if *outcome == "too-large" {
            // Held back by the extension: sizes only, and no frame.
            assert_eq!(
                answer,
                &json!({
                    "kind": "too-large",
                    "chat": "scripted-chat-1",
                    "turn": (i + 1).to_string(),
                    "response_bytes": response.len().to_string(),
                    "rendered_bytes": rendered.len().to_string(),
                    "frame_bytes": size.to_string(),
                    "frame_limit": LIMIT.to_string(),
                }),
            );
            assert!(size > LIMIT);
            continue;
        }
        framed.push(size);
        assert_eq!(answer["kind"], "result", "{name}");
        assert_eq!(answer["compare"], *outcome, "{name}");
        assert_eq!(
            witness_equal(response, rendered),
            *outcome == "agree",
            "{name}"
        );
        assert_eq!(count(answer, "response_bytes"), response.len());
        assert_eq!(count(answer, "rendered_bytes"), rendered.len());
        assert_eq!(count(answer, "frame_bytes"), size);
        assert_eq!(answer["written"], "new");
        assert_eq!(answer["standing"], lone_paste(), "{name}");
        assert_eq!(answer["copy_standing"], lone_paste(), "{name}");
        // Both copies, read back from the vault.
        assert_eq!(stored(&vault, &id(answer, "reply")), response, "{name}");
        assert_eq!(stored(&vault, &id(answer, "copy")), rendered, "{name}");
        turns += 2;
    }

    // What the page rendered, for the cases a reader can check by eye.
    let rendered = |name: &str| {
        let at = expected.iter().position(|(n, _)| *n == name).unwrap();
        replies[at]["message"]["rendered"].as_str().unwrap()
    };
    assert_eq!(rendered("plain"), "The ferry to Alder Quay leaves at nine.");
    assert_eq!(
        rendered("multibyte"),
        "Café Zoë serves crêpes, 東京 style, under the sign of the 🐦."
    );
    assert_eq!(
        rendered("crlf"),
        "Step one: fill the kettle.\n\nStep two: wait.\nStep three: pour."
    );
    assert_eq!(rendered("trailing"), "The tide turns at noon.");
    assert_eq!(rendered("spaces"), "Two miles by the shore path.");
    assert_eq!(rendered("empty"), "");
    assert_eq!(rendered("marked-up"), "The north gate is closed today.");
    assert_eq!(rendered("tab"), "Berth 7, by the crane.");
    assert_eq!(rendered("inner-space"), "Rope,\ntar and lamp oil.");
    assert_eq!(rendered("long").lines().count(), 7150);
    // The long reply's message is within a hundredth of the limit, and
    // fits.
    let long = framed[6];
    assert!(long <= LIMIT && long > LIMIT - LIMIT / 100, "{long}");

    // The limit, found from outside the background script: for a text of
    // one repeated character, the largest whose two copies fit one
    // message, written by the host from a frame of exactly the limit, and
    // one byte more, held back with no frame.
    assert_eq!(report["limit"].as_u64().unwrap() as usize, LIMIT);
    let overhead = report["overhead"].as_u64().unwrap() as usize;
    let probes = report["probes"].as_array().unwrap();
    let units = [
        ("plain", "x", 1),
        ("line-ends", "\n", 2),
        ("control", "\u{1}", 6),
    ];
    assert_eq!(probes.len(), units.len());
    for ((name, unit, cost), probe) in units.iter().zip(probes) {
        assert_eq!(probe["name"], *name);
        assert_eq!(probe["unit"], *unit);
        let fits = probe["fits_bytes"].as_u64().unwrap() as usize;
        let pad = probe["pad"].as_u64().unwrap() as usize;
        assert_eq!(fits, (LIMIT - overhead) / (2 * cost), "{name}");
        assert_eq!(overhead + 2 * cost * fits + pad, LIMIT, "{name}");
        let answer = &probe["answer"];
        assert_eq!(answer["kind"], "result", "{name}");
        assert_eq!(answer["compare"], "agree", "{name}");
        assert_eq!(count(answer, "frame_bytes"), LIMIT, "{name}");
        assert_eq!(count(answer, "response_bytes"), fits, "{name}");
        assert_eq!(count(answer, "rendered_bytes"), fits + pad, "{name}");
        assert_eq!(
            stored(&vault, &id(answer, "reply")),
            unit.repeat(fits),
            "{name}"
        );
        assert_eq!(
            stored(&vault, &id(answer, "copy")),
            format!("{}{}", unit.repeat(fits), " ".repeat(pad)),
            "{name}"
        );
        turns += 2;
        framed.push(LIMIT);
        let over = &probe["over_answer"];
        assert_eq!(over["kind"], "too-large", "{name}");
        assert_eq!(count(over, "frame_bytes"), LIMIT + 1, "{name}");
        assert_eq!(probe["over_framed"], 0, "{name}");
    }
    // A pair from any other sender is refused before the host hears of it.
    assert_eq!(
        report["stranger"],
        json!({"kind": "refused", "why": "unknown-sender"})
    );

    // Every frame the port wrote is one of the pairs above, in order, and
    // none is past the limit.
    let frames: Vec<usize> = report["frames"]
        .as_array()
        .unwrap()
        .iter()
        .map(|frame| frame["bytes"].as_u64().unwrap() as usize)
        .collect();
    assert_eq!(frames, framed);
    assert!(frames.iter().all(|bytes| *bytes <= LIMIT));

    // The vault holds those copies and no other record of a reply: each a
    // paste, with nothing naming one copy as the other's witness.
    let written = of_kind(&vault, Kind::Turn);
    assert_eq!(written.len(), turns);
    assert!(written.iter().all(|turn| path(turn) == "paste"));
    for kind in [Kind::Witness, Kind::Check, Kind::Prompt, Kind::Act] {
        assert!(of_kind(&vault, kind).is_empty(), "{}", kind.name());
    }
}
