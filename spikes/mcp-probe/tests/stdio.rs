//! The probe over stdio, as a client drives it: the binary started at a
//! log level, JSON-RPC lines in, every stdout line kept for the canary and
//! standard error kept apart. Run in each protocol revision from
//! 2024-11-05 to 2026-07-28 that rmcp offers.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rmcp::model::ProtocolVersion;
use serde_json::{json, Value};

/// The protocol revisions from 2024-11-05 to 2026-07-28 that rmcp 3.12.1
/// offers (`ProtocolVersion::KNOWN_VERSIONS`): all five in the range.
/// `the_library_offers_each_revision_in_the_range` keeps this list honest.
const REVISIONS: [&str; 5] = [
    "2024-11-05",
    "2025-03-26",
    "2025-06-18",
    "2025-11-25",
    "2026-07-28",
];

/// The range the ticket asks for, both ends included.
const FIRST: &str = "2024-11-05";
const LAST: &str = "2026-07-28";

/// The first revision with no `initialize` handshake: its requests carry
/// the protocol version, client and capabilities in `_meta`.
const NO_INITIALIZE: &str = "2026-07-28";

/// The most verbose log level.
const MOST_VERBOSE: &str = "trace";

/// How long a test waits for one answer.
const WAIT: Duration = Duration::from_secs(60);

/// The vector, read from the checkout when the test runs, not from the
/// probe's built-in copy.
fn vector() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../vectors/round-trip.json");
    let text = std::fs::read_to_string(path).expect("the round-trip vector");
    serde_json::from_str(&text).expect("the vector is JSON")
}

/// Whether a line of standard output is one JSON-RPC 2.0 message: an
/// object with `jsonrpc` "2.0" and a `method`, or an `id` with a `result`
/// or an `error`.
fn is_protocol_line(line: &str) -> bool {
    let Ok(Value::Object(m)) = serde_json::from_str::<Value>(line) else {
        return false;
    };
    m.get("jsonrpc") == Some(&json!("2.0"))
        && (m.contains_key("method")
            || (m.contains_key("id") && (m.contains_key("result") || m.contains_key("error"))))
}

/// Fails on any JSON number in `v`.
fn assert_no_numbers(v: &Value, at: &str) {
    match v {
        Value::Number(n) => panic!("a JSON number {n} at {at}"),
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                assert_no_numbers(x, &format!("{at}[{i}]"));
            }
        }
        Value::Object(o) => {
            for (k, x) in o {
                assert_no_numbers(x, &format!("{at}.{k}"));
            }
        }
        _ => {}
    }
}

/// A tool's answer: the whole message, whether it is a refusal, and the
/// value its text carries.
struct ToolResult {
    message: Value,
    refused: bool,
    body: Value,
}

/// A running probe and what it has written.
struct Probe {
    child: Child,
    stdin: Option<ChildStdin>,
    answers: Receiver<Value>,
    stdout: Arc<Mutex<Vec<String>>>,
    stderr: Option<JoinHandle<String>>,
    reader: Option<JoinHandle<()>>,
    revision: &'static str,
    next: u64,
}

/// What a probe left when its client closed the channel.
struct Finished {
    status: ExitStatus,
    stdout: Vec<String>,
    stderr: String,
}

impl Probe {
    /// Start the probe at `level`.
    fn start(level: &str) -> Probe {
        let mut child = Command::new(env!("CARGO_BIN_EXE_pneuma-mcp-probe"))
            .args(["--log", level])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the probe starts");
        let stdin = child.stdin.take();
        let out = child.stdout.take().expect("stdout");
        let mut err = child.stderr.take().expect("stderr");
        let stdout = Arc::new(Mutex::new(Vec::new()));
        let kept = stdout.clone();
        let (tx, answers) = mpsc::channel();
        let reader = thread::spawn(move || {
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                kept.lock().expect("lines").push(line.clone());
                if let Ok(v) = serde_json::from_str::<Value>(&line) {
                    let _ = tx.send(v);
                }
            }
        });
        let stderr = thread::spawn(move || {
            let mut s = String::new();
            let _ = err.read_to_string(&mut s);
            s
        });
        Probe {
            child,
            stdin,
            answers,
            stdout,
            stderr: Some(stderr),
            reader: Some(reader),
            revision: FIRST,
            next: 1,
        }
    }

    fn send(&mut self, m: &Value) {
        let stdin = self.stdin.as_mut().expect("the channel is open");
        writeln!(stdin, "{m}").expect("a line to the probe");
        stdin.flush().expect("flushed");
    }

    /// Open the session in `revision`: the `initialize` handshake and its
    /// notification up to 2025-11-25, which must answer with the same
    /// revision; `server/discover` for 2026-07-28, whose requests carry it.
    fn connect(&mut self, revision: &'static str) -> Value {
        self.revision = revision;
        if revision == NO_INITIALIZE {
            return self.request("server/discover", json!({}));
        }
        let init = self.request(
            "initialize",
            json!({
                "protocolVersion": revision,
                "capabilities": {},
                "clientInfo": {"name": "pneuma-probe-test-client", "version": "0"},
            }),
        );
        assert_eq!(init["result"]["protocolVersion"], json!(revision), "{init}");
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        init
    }

    /// One request, and the message that answers it.
    fn request(&mut self, method: &str, mut params: Value) -> Value {
        if self.revision == NO_INITIALIZE {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": NO_INITIALIZE,
                "io.modelcontextprotocol/clientInfo": {"name": "pneuma-probe-test-client", "version": "0"},
                "io.modelcontextprotocol/clientCapabilities": {},
            });
        }
        let id = self.next;
        self.next += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let m = self.answers.recv_timeout(WAIT).expect("an answer in time");
            if m.get("id") == Some(&json!(id)) {
                return m;
            }
        }
    }

    /// The names of the tools `tools/list` gives, sorted.
    fn tools(&mut self) -> Vec<String> {
        let m = self.request("tools/list", json!({}));
        let mut names: Vec<String> = m["result"]["tools"]
            .as_array()
            .expect("a list of tools")
            .iter()
            .map(|t| {
                assert_eq!(t["inputSchema"]["type"], json!("object"), "{t}");
                t["name"].as_str().expect("a name").to_string()
            })
            .collect();
        names.sort();
        names
    }

    /// Call a tool. Its answer must be a result, never a protocol error;
    /// its text content is the value, equal to its structured content when
    /// there is one, and holds no JSON number.
    fn call(&mut self, name: &str, args: Value) -> ToolResult {
        let m = self.request("tools/call", json!({"name": name, "arguments": args}));
        assert!(m.get("error").is_none(), "a protocol error: {m}");
        let r = &m["result"];
        let text = r["content"][0]["text"].as_str().expect("text content");
        let body: Value = serde_json::from_str(text).expect("the text is JSON");
        if let Some(s) = r.get("structuredContent") {
            assert_eq!(s, &body, "structured content and text differ");
        }
        assert_no_numbers(&body, name);
        ToolResult {
            refused: r["isError"] == json!(true),
            message: m.clone(),
            body,
        }
    }

    /// Close the channel and wait for the probe to end.
    fn finish(mut self) -> Finished {
        drop(self.stdin.take());
        let status = self.child.wait().expect("the probe ends");
        if let Some(r) = self.reader.take() {
            r.join().expect("the reader");
        }
        let stderr = self
            .stderr
            .take()
            .map(|h| h.join().expect("the stderr reader"))
            .unwrap_or_default();
        let stdout = self.stdout.lock().expect("lines").clone();
        Finished {
            status,
            stdout,
            stderr,
        }
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        if self.stdin.is_some() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// The library's own list of the revisions it knows, cut to the range.
fn offered_in_range() -> Vec<String> {
    ProtocolVersion::KNOWN_VERSIONS
        .iter()
        .map(|v| v.as_str().to_string())
        .filter(|v| v.as_str() >= FIRST && v.as_str() <= LAST)
        .collect()
}

#[test]
fn the_library_offers_each_revision_in_the_range() {
    assert_eq!(offered_in_range(), REVISIONS.map(str::to_string).to_vec());
    // What the probe itself says it supports, over the wire, in the
    // revision that has no handshake.
    let mut p = Probe::start("warn");
    let found = p.connect(NO_INITIALIZE);
    let supported: Vec<String> = found["result"]["supportedVersions"]
        .as_array()
        .expect("supported versions")
        .iter()
        .map(|v| v.as_str().expect("a version string").to_string())
        .filter(|v| v.as_str() >= FIRST && v.as_str() <= LAST)
        .collect();
    assert_eq!(supported, REVISIONS.map(str::to_string).to_vec(), "{found}");
    // rmcp 3.12.1 answers server/discover before its session starts, and
    // the session starts with the first other request.
    assert_eq!(p.tools(), ["refuse", "round_trip_code"]);
    assert!(p.finish().status.success());
}

#[test]
fn a_client_that_only_discovers_ends_the_probe_with_status_1() {
    // A reading of rmcp 3.12.1, kept so a new release shows a change: a
    // channel closed after server/discover alone ends serve() with
    // "connection closed: initialize request". Stdout still holds only
    // the protocol.
    let mut p = Probe::start(MOST_VERBOSE);
    p.connect(NO_INITIALIZE);
    let done = p.finish();
    assert_eq!(done.status.code(), Some(1), "{}", done.stderr);
    assert!(done.stderr.contains("connection closed"), "{}", done.stderr);
    assert_eq!(done.stdout.len(), 1);
    assert!(done.stdout.iter().all(|l| is_protocol_line(l)));
}

#[test]
fn the_probe_passes_in_every_revision_at_the_most_verbose_level() {
    let v = vector();
    let code = v["code"].as_str().expect("the vector's code");
    let double = v["as_double"]["shortest"].as_str().expect("its double");
    for rev in REVISIONS {
        let mut p = Probe::start(MOST_VERBOSE);
        p.connect(rev);
        assert_eq!(p.tools(), ["refuse", "round_trip_code"], "{rev}");

        // The code: a decimal string equal to the vector's, in the text
        // and, where the revision has it, the structured content.
        let c = p.call("round_trip_code", json!({}));
        assert!(!c.refused, "{rev}: {}", c.message);
        assert_eq!(c.body["record"], v["record"], "{rev}");
        assert_eq!(c.body["code"], v["tagged"], "{rev}");
        assert_eq!(c.body["code"]["coordinate"].as_str(), Some(code), "{rev}");

        // The refusal: a result with isError, never a protocol error.
        let r = p.call("refuse", json!({"ask": "anything at all"}));
        assert!(r.refused, "{rev}: {}", r.message);
        assert!(r.message.get("result").is_some(), "{rev}");
        assert_eq!(r.body["why_not"], json!(["probe-always-refuses"]), "{rev}");

        let done = p.finish();
        assert!(done.status.success(), "{rev}: {}", done.stderr);

        // Stdout: protocol messages only, and the code never bare.
        assert!(!done.stdout.is_empty(), "{rev}");
        for line in &done.stdout {
            assert!(
                is_protocol_line(line),
                "{rev}: not a protocol message on stdout: {line}"
            );
            assert!(!line.contains(&format!(":{code}")), "{rev}: {line}");
            assert!(!line.contains(double), "{rev}: {line}");
        }
        let code_lines = done.stdout.iter().filter(|l| l.contains(code)).count();
        assert_eq!(code_lines, 1, "{rev}: the code is in one answer");

        // The library's and the probe's events went to standard error,
        // the most verbose among them.
        assert!(done.stderr.contains("TRACE "), "{rev}: no trace event");
        assert!(
            done.stderr.contains("TRACE rmcp"),
            "{rev}: no library trace"
        );
        assert!(
            done.stderr.contains("tool=\"round_trip_code\""),
            "{rev}: no probe event"
        );
    }
}

#[test]
fn a_refusal_is_a_tool_result_in_every_revision() {
    for rev in REVISIONS {
        let mut p = Probe::start("warn");
        p.connect(rev);
        for ask in ["", "the code", "{\"coordinate\":1}"] {
            let r = p.call("refuse", json!({ "ask": ask }));
            assert!(r.refused, "{rev}: {}", r.message);
            assert!(r.body["why"].as_str().is_some_and(|w| !w.is_empty()));
        }
        assert!(p.finish().status.success(), "{rev}");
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
        "TRACE rmcp::service: received",
        r#"{"jsonrpc":"1.0","id":1,"result":{}}"#,
        r#"{"jsonrpc":"2.0","id":1}"#,
        r#"[{"jsonrpc":"2.0","id":1,"result":{}}]"#,
    ] {
        assert!(!is_protocol_line(line), "{line}");
    }
}

#[test]
#[should_panic(expected = "a JSON number")]
fn the_code_as_a_json_number_is_caught() {
    let v = vector();
    let text = v["as_json_number"]["text"]
        .as_str()
        .expect("the number form");
    // serde_json without arbitrary precision reads the 59 digits as a
    // double, which is what a code must never become.
    let parsed: Value = serde_json::from_str(text).expect("JSON");
    assert_no_numbers(&parsed, "as_json_number");
}

#[test]
fn a_usage_error_writes_nothing_on_stdout() {
    let out = Command::new(env!("CARGO_BIN_EXE_pneuma-mcp-probe"))
        .args(["--log", "loud"])
        .stdin(Stdio::null())
        .output()
        .expect("the probe runs");
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown level"));
}
