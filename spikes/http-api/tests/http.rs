//! The binary on a throwaway vault, driven over a real loopback socket.
//! Every text is scripted and synthetic.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

use serde_json::{json, Value};

const ANSWER: &str =
    "The harbour survey report lists four moorings to repaint before the spring tide.";

struct Server {
    child: Child,
    at: String,
    token: String,
    dir: tempfile::TempDir,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start() -> Server {
    let dir = tempfile::tempdir().expect("a folder");
    let token_file = dir.path().join("secret");
    let mut child = Command::new(env!("CARGO_BIN_EXE_pneuma-http-api"))
        .arg("--vault")
        .arg(dir.path().join("vault"))
        .arg("--token-file")
        .arg(&token_file)
        .args(["--port", "0"])
        .stderr(Stdio::piped())
        .spawn()
        .expect("the server");
    let mut lines = BufReader::new(child.stderr.take().expect("stderr")).lines();
    let at = loop {
        let line = lines.next().expect("a start line").expect("text");
        if let Some(at) = line.strip_prefix("listening on http://") {
            break at.to_string();
        }
    };
    let token = fs::read_to_string(token_file).expect("the secret");
    Server {
        child,
        at,
        token: token.trim().to_string(),
        dir,
    }
}

impl Server {
    fn raw(&self, request: &str) -> (u16, Value) {
        let mut stream = TcpStream::connect(&self.at).expect("connect");
        stream.write_all(request.as_bytes()).expect("send");
        let mut got = String::new();
        stream.read_to_string(&mut got).expect("an answer");
        let status = got[9..12].parse().expect("a status");
        let body = got.split_once("\r\n\r\n").expect("a body").1;
        (status, serde_json::from_str(body).expect("JSON"))
    }

    fn send(&self, method: &str, path: &str, extra: &str, body: &str) -> (u16, Value) {
        self.raw(&format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\n{extra}Content-Length: {}\r\n\r\n{body}",
            self.at,
            body.len()
        ))
    }

    fn get(&self, path: &str) -> (u16, Value) {
        let auth = format!("Authorization: Bearer {}\r\n", self.token);
        self.send("GET", path, &auth, "")
    }

    fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let head = format!(
            "Authorization: Bearer {}\r\nContent-Type: application/json\r\n",
            self.token
        );
        self.send("POST", path, &head, &body.to_string())
    }
}

#[test]
fn a_capture_is_read_back_and_recall_abstains_without_a_witness() {
    let s = start();
    let (status, made) = s.post("/v1/captures", json!({"session_id": "t1", "text": ANSWER}));
    assert_eq!(status, 200, "{made}");
    let id = made["capture_id"].as_str().expect("an id").to_string();

    let (status, got) = s.get(&format!("/v1/records/{id}"));
    assert_eq!(status, 200, "{got}");
    assert!(got.to_string().contains("four moorings"), "{got}");

    let (status, why) = s.get(&format!("/v1/records/{id}/why"));
    assert_eq!(status, 200, "{why}");

    let (status, found) = s.post("/v1/recall", json!({"query": "harbour moorings"}));
    assert_eq!(status, 200, "{found}");
    assert_eq!(found["hits"], json!([]), "{found}");
    assert!(!found["abstain"].is_null(), "{found}");

    let (status, report) = s.get("/v1/verify");
    assert_eq!(status, 200, "{report}");
    assert!(s.dir.path().join("vault").is_dir());
}

#[test]
fn only_a_local_client_with_this_launchs_secret_is_served() {
    let s = start();
    let auth = format!("Authorization: Bearer {}\r\n", s.token);
    assert_eq!(s.get("/v1/health").0, 200);
    assert_eq!(s.send("GET", "/v1/verify", "", "").0, 401);
    let wrong = "Authorization: Bearer 00000000000000000000000000000000\r\n";
    assert_eq!(s.send("GET", "/v1/verify", wrong, "").0, 401);
    let page = format!("{auth}Origin: https://example.com\r\n");
    assert_eq!(s.send("GET", "/v1/verify", &page, "").0, 403);
    let rebound = format!("GET /v1/verify HTTP/1.1\r\nHost: example.com\r\n{auth}\r\n");
    assert_eq!(s.raw(&rebound).0, 403);
}

#[test]
fn a_malformed_request_is_refused_and_the_server_stays_up() {
    let s = start();
    let auth = format!("Authorization: Bearer {}\r\n", s.token);
    assert_eq!(s.send("POST", "/v1/recall", &auth, "{}").0, 415);
    assert_eq!(
        s.post("/v1/recall", json!({"query": "a", "extra": 1})).0,
        400
    );
    assert_eq!(s.get("/v1/captures").0, 405);
    assert_eq!(s.get("/v1/nothing").0, 404);
    let big = format!(
        "POST /v1/captures HTTP/1.1\r\nHost: {}\r\n{auth}Content-Type: application/json\r\nContent-Length: 2000000\r\n\r\n",
        s.at
    );
    assert_eq!(s.raw(&big).0, 413);
    let chunked = format!(
        "POST /v1/recall HTTP/1.1\r\nHost: {}\r\n{auth}Content-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n",
        s.at
    );
    assert_eq!(s.raw(&chunked).0, 400);
    let (status, refused) = s.get("/v1/records/sha256:00");
    assert_eq!(status, 422, "{refused}");
    assert!(refused["why_not"].is_array(), "{refused}");
    assert_eq!(s.get("/v1/health").0, 200);
}
