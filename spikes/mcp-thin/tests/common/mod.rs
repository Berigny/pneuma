//! A client for the tests: the server's binary started on a throwaway
//! vault folder, driven over stdio with JSON-RPC lines, every stdout line
//! kept for the canary and standard error kept apart.

#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde_json::{json, Value};

/// The protocol revisions from 2024-11-05 to 2026-07-28 that rmcp 3.12.1
/// offers (`ProtocolVersion::KNOWN_VERSIONS`): all five in the range.
pub const REVISIONS: [&str; 5] = [
    "2024-11-05",
    "2025-03-26",
    "2025-06-18",
    "2025-11-25",
    "2026-07-28",
];

/// The first revision with no `initialize` handshake: its requests carry
/// the protocol version, client and capabilities in `_meta`.
pub const NO_INITIALIZE: &str = "2026-07-28";

/// How long a test waits for one answer.
const WAIT: Duration = Duration::from_secs(120);

/// The binary under test.
pub fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_pneuma-mcp-thin")
}

/// A throwaway folder, outside the repository, holding the vault folder
/// and its default key folder beside it.
pub fn scratch() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let vault = dir.path().join("vault");
    (dir, vault)
}

/// A run of the binary with its arguments, to its end, with nothing on
/// its standard input: its exit status, standard output and standard error.
pub fn run(args: &[&str]) -> (ExitStatus, String, String) {
    let out = Command::new(binary())
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("the binary runs");
    (
        out.status,
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A run of `hook` with its arguments and these bytes on its standard
/// input, to its end: its exit status, standard output and standard error.
pub fn hook_with(args: &[&str], input: &[u8]) -> (ExitStatus, String, String) {
    let mut child = Command::new(binary())
        .arg("hook")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the hook runs");
    let mut stdin = child.stdin.take().expect("stdin");
    stdin.write_all(input).expect("the input");
    drop(stdin);
    let out = child.wait_with_output().expect("the hook ends");
    (
        out.status,
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// One hook call for `vault` with a hook input: it must exit 0 and write
/// nothing on standard output.
pub fn hook(vault: &Path, input: &Value) {
    let v = vault.to_str().expect("a path");
    let (status, stdout, stderr) = hook_with(&["--vault", v], input.to_string().as_bytes());
    assert_eq!(status.code(), Some(0), "{stderr}");
    assert!(stdout.is_empty(), "{stdout}");
}

/// The spool folder beside a vault folder.
pub fn spool(vault: &Path) -> PathBuf {
    pneuma_mcp_thin::spool::spool_of(vault).expect("a spool")
}

/// The entries waiting in a spool: its files, not its folders.
pub fn waiting(vault: &Path) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(spool(vault)) else {
        return Vec::new();
    };
    dir.filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .collect()
}

/// A scripted Claude Code transcript: lines appended as the chat goes on.
pub struct Transcript {
    /// Its path.
    pub path: PathBuf,
}

impl Transcript {
    /// An empty transcript in `dir`.
    pub fn new(dir: &Path) -> Transcript {
        let path = dir.join("transcript.jsonl");
        std::fs::write(&path, b"").expect("a transcript");
        Transcript { path }
    }

    fn append(&self, v: Value) {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&self.path)
            .expect("the transcript");
        writeln!(f, "{v}").expect("a line");
    }

    /// The person's prompt, under its prompt id.
    pub fn prompt(&self, prompt_id: &str, text: &str) {
        self.append(json!({"type": "user", "promptId": prompt_id,
            "message": {"role": "user", "content": text}}));
    }

    /// The final assistant message of a turn, under its message id.
    pub fn reply(&self, message_id: &str, text: &str) {
        self.append(json!({"type": "assistant", "message": {
            "id": message_id, "model": "synthetic-model", "role": "assistant",
            "stop_reason": "end_turn", "content": [{"type": "text", "text": text}]}}));
    }

    /// A hook input of `event` in `session`, with this transcript's path.
    pub fn input(&self, event: &str, session: &str, prompt_id: Option<&str>) -> Value {
        let mut v = json!({
            "session_id": session,
            "transcript_path": self.path.to_str().expect("a path"),
            "cwd": "/synthetic/project",
            "permission_mode": "default",
            "hook_event_name": event,
        });
        if let Some(p) = prompt_id {
            v["prompt_id"] = json!(p);
        }
        v
    }
}

/// Whether a line of standard output is one JSON-RPC 2.0 message: an
/// object with `jsonrpc` "2.0" and a `method`, or an `id` with a `result`
/// or an `error`.
pub fn is_protocol_line(line: &str) -> bool {
    let Ok(Value::Object(m)) = serde_json::from_str::<Value>(line) else {
        return false;
    };
    m.get("jsonrpc") == Some(&json!("2.0"))
        && (m.contains_key("method")
            || (m.contains_key("id") && (m.contains_key("result") || m.contains_key("error"))))
}

/// Fails on any JSON number in `v`: every code, count and seq in a tool's
/// result is a decimal string.
pub fn assert_no_numbers(v: &Value, at: &str) {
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

/// Fails unless every value of a codes object is a canonical decimal
/// string: digits only, no leading zero.
pub fn assert_decimal_codes(codes: &Value) {
    let o = codes.as_object().expect("codes are an object");
    assert!(!o.is_empty(), "no code");
    for (name, c) in o {
        let s = c
            .as_str()
            .unwrap_or_else(|| panic!("code {name} is not a string"));
        assert!(
            !s.is_empty()
                && s.bytes().all(|b| b.is_ascii_digit())
                && (s == "0" || !s.starts_with('0')),
            "code {name} is not a decimal string: {s}"
        );
    }
}

/// A tool's result: whether it is a refusal, and its value.
#[derive(Debug)]
pub struct ToolResult {
    /// `isError`.
    pub refused: bool,
    /// The value its text carries, equal to its structured content where
    /// the revision has one.
    pub body: Value,
}

impl ToolResult {
    /// The result's `why_not` codes.
    pub fn why_not(&self) -> Vec<String> {
        self.body["why_not"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// A running server and what it has written.
pub struct Server {
    child: Child,
    stdin: Option<ChildStdin>,
    answers: Receiver<Value>,
    stdout: Arc<Mutex<Vec<String>>>,
    stderr: Option<JoinHandle<String>>,
    reader: Option<JoinHandle<()>>,
    revision: &'static str,
    next: u64,
}

/// What a server left when its client closed the channel.
pub struct Finished {
    /// Its exit status.
    pub status: ExitStatus,
    /// Every line it wrote on standard output.
    pub stdout: Vec<String>,
    /// What it wrote on standard error.
    pub stderr: String,
}

impl Server {
    /// Start the server on `vault` with its default key folder at `level`.
    pub fn start(vault: &Path, level: &str) -> Server {
        Server::start_with(vault, level, &[])
    }

    /// Start the server as the Code tab's: `--client claude-code`.
    pub fn code(vault: &Path) -> Server {
        Server::start_with(vault, "warn", &["--client", "claude-code"])
    }

    /// Start the server on `vault` at `level`, with more arguments.
    pub fn start_with(vault: &Path, level: &str, more: &[&str]) -> Server {
        let mut child = Command::new(binary())
            .arg("--vault")
            .arg(vault)
            .args(["--log", level])
            .args(more)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the server starts");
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
        Server {
            child,
            stdin,
            answers,
            stdout,
            stderr: Some(stderr),
            reader: Some(reader),
            revision: REVISIONS[3],
            next: 1,
        }
    }

    fn send(&mut self, m: &Value) {
        let stdin = self.stdin.as_mut().expect("the channel is open");
        writeln!(stdin, "{m}").expect("a line to the server");
        stdin.flush().expect("flushed");
    }

    /// Open the session in `revision`: the `initialize` handshake and its
    /// notification up to 2025-11-25, which must answer with the same
    /// revision; nothing for 2026-07-28, whose requests carry it.
    pub fn connect(&mut self, revision: &'static str) -> Value {
        self.revision = revision;
        if revision == NO_INITIALIZE {
            let found = self.request("server/discover", json!({}));
            let versions = &found["result"]["supportedVersions"];
            assert!(
                versions
                    .as_array()
                    .is_some_and(|v| v.contains(&json!(NO_INITIALIZE))),
                "{found}"
            );
            return found;
        }
        let init = self.request(
            "initialize",
            json!({
                "protocolVersion": revision,
                "capabilities": {},
                "clientInfo": {"name": "pneuma-test-client", "version": "0"},
            }),
        );
        assert_eq!(init["result"]["protocolVersion"], json!(revision), "{init}");
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        init
    }

    /// One request, and the message that answers it.
    pub fn request(&mut self, method: &str, mut params: Value) -> Value {
        if self.revision == NO_INITIALIZE {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": NO_INITIALIZE,
                "io.modelcontextprotocol/clientInfo": {"name": "pneuma-test-client", "version": "0"},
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
    pub fn tools(&mut self) -> Vec<String> {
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
    pub fn call(&mut self, name: &str, args: Value) -> ToolResult {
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
            body,
        }
    }

    /// Close the channel and wait for the server to end.
    pub fn finish(mut self) -> Finished {
        drop(self.stdin.take());
        let status = self.child.wait().expect("the server ends");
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

impl Drop for Server {
    fn drop(&mut self) {
        if self.stdin.is_some() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
