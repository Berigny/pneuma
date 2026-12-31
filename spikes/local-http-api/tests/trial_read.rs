#![cfg(feature = "trial-read")]

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use pneuma_local_http_api::{
    BridgeError, CaptureBridge, RecallRequest, RecordTurnRequest, TrialReadRequest,
    TrialReadResponse,
};
use pneuma_profile::RecordId;
use serde_json::{json, Value};
use tempfile::TempDir;

type Receipt = (String, String);

fn bridge(root: &TempDir) -> CaptureBridge {
    CaptureBridge::start(root.path().join("vault"), root.path().join("keys"))
        .expect("open a synthetic vault")
}

async fn capture(bridge: &CaptureBridge, session: &str, number: usize, prompt: &str) -> Receipt {
    let receipt = bridge
        .record_turn(RecordTurnRequest {
            session_id: session.into(),
            turn_id: format!("turn-{number}"),
            model: "offline".into(),
            prompt: prompt.into(),
            reply: format!("Recorded synthetic response {number}."),
        })
        .await
        .expect("record a complete turn");
    assert_eq!(receipt.written, "new");
    (
        receipt.prompt_id.expect("prompt receipt"),
        receipt.reply_id.expect("reply receipt"),
    )
}

async fn read(
    bridge: &CaptureBridge,
    receipts: &[Receipt],
    selected: &[&str],
) -> Result<TrialReadResponse, BridgeError> {
    bridge
        .trial_read(TrialReadRequest {
            receipts: receipts.to_vec(),
            restart_after: None,
            selected: selected.iter().map(|id| (*id).to_owned()).collect(),
        })
        .await
}

#[tokio::test]
async fn restart_needs_the_exact_actor_boundary_and_two_complete_segments() {
    let root = tempfile::tempdir().expect("temporary vault");
    let first = bridge(&root);
    let one = capture(&first, "trial", 1, "My label is Green.").await;
    let two = capture(&first, "trial", 2, "My cup is Blue.").await;
    let request = |pairs: &[Receipt], last: &str| TrialReadRequest {
        receipts: pairs.to_vec(),
        selected: pairs.iter().map(|pair| pair.0.clone()).collect(),
        restart_after: Some(last.to_owned()),
    };
    let mut pairs = vec![one.clone(), two.clone()];
    assert!(matches!(
        first.trial_read(request(&pairs, &one.1)).await,
        Err(BridgeError::TrialCut)
    ));
    first.shutdown().expect("close first process");
    let second = bridge(&root);
    pairs.push(capture(&second, "trial", 3, "My card is Red.").await);
    assert!(matches!(
        read(&second, &pairs, &[]).await,
        Err(BridgeError::TrialCut)
    ));
    let valid = second
        .trial_read(request(&pairs, &two.1))
        .await
        .expect("one verified restart");
    assert_eq!((valid.opened, valid.available), (3, 3));
    assert_eq!(valid.records[0].text, "My label is Green.");
    assert_eq!(valid.records[2].text, "My card is Red.");
    for last in [&one.1, &two.0, &pairs[2].1] {
        assert!(matches!(
            second.trial_read(request(&pairs, last)).await,
            Err(BridgeError::TrialCut)
        ));
    }
    assert!(matches!(
        second.trial_read(request(&pairs[1..], &two.1)).await,
        Err(BridgeError::TrialCut)
    ));
    pairs.push(capture(&second, "foreign", 4, "My code is Amber.").await);
    assert!(matches!(
        second.trial_read(request(&pairs, &two.1)).await,
        Err(BridgeError::TrialCut)
    ));
    second.shutdown().expect("close second process");
}

#[tokio::test]
async fn empty_and_cold_cuts_check_the_vault() {
    let root = tempfile::tempdir().expect("temporary vault");
    let bridge_a = bridge(&root);
    let empty = read(&bridge_a, &[], &[]).await.expect("empty cut");
    assert_eq!(
        (empty.records.len(), empty.opened, empty.available),
        (0, 0, 0)
    );

    let receipt = capture(&bridge_a, "synthetic", 1, "My tag holder is Oak.").await;
    let other = tempfile::tempdir().expect("second temporary vault");
    let bridge_b = bridge(&other);
    assert!(matches!(
        read(&bridge_b, std::slice::from_ref(&receipt), &[&receipt.0]).await,
        Err(BridgeError::TrialCut)
    ));
    bridge_b.shutdown().expect("stop cold vault");
    bridge_a.shutdown().expect("stop first vault");
}

#[tokio::test]
async fn ordered_subset_reports_open_attempts_and_keeps_ordinary_recall() {
    let root = tempfile::tempdir().expect("temporary vault");
    let bridge = bridge(&root);
    let prompts = [
        "My label is Épi.",
        "My tray colour is Amber.",
        "My badge shade is Teal.",
    ];
    let mut receipts = Vec::new();
    for (i, text) in prompts.into_iter().enumerate() {
        receipts.push(capture(&bridge, "synthetic", i, text).await);
    }
    let partial = read(&bridge, &receipts, &[&receipts[0].0, &receipts[2].0])
        .await
        .expect("select a non-contiguous subset");
    assert_eq!((partial.opened, partial.available), (2, 3));
    let actual: Vec<_> = partial
        .records
        .iter()
        .map(|r| (r.id.as_str(), r.text.as_str()))
        .collect();
    assert_eq!(
        actual,
        [
            (receipts[0].0.as_str(), prompts[0]),
            (receipts[2].0.as_str(), prompts[2])
        ]
    );

    let all = read(
        &bridge,
        &receipts,
        &[&receipts[0].0, &receipts[1].0, &receipts[2].0],
    )
    .await
    .expect("select all prompt bodies");
    assert_eq!((all.records.len(), all.opened, all.available), (3, 3, 3));
    assert_eq!(all.records[1].text, prompts[1]);
    let no_bodies = read(&bridge, &receipts, &[])
        .await
        .expect("validate metadata only");
    assert_eq!(
        (
            no_bodies.records.len(),
            no_bodies.opened,
            no_bodies.available
        ),
        (0, 0, 3)
    );

    let ordinary = bridge
        .recall(RecallRequest {
            query: String::new(),
            limit: 6,
        })
        .await
        .expect("ordinary recall");
    assert_eq!(ordinary.records.len(), 6);
    assert!(ordinary
        .records
        .iter()
        .any(|r| r.kind == "turn" && r.id == receipts[1].1));
    assert!(ordinary
        .records
        .iter()
        .any(|r| r.kind == "prompt" && r.text == prompts[1]));
    bridge.shutdown().expect("stop vault");
}

#[tokio::test]
async fn cut_rejects_stale_incomplete_reordered_duplicate_and_mispaired_receipts() {
    let root = tempfile::tempdir().expect("temporary vault");
    let bridge = bridge(&root);
    let first = capture(&bridge, "synthetic", 1, "My tag holder is Oak.").await;
    let second = capture(&bridge, "synthetic", 2, "My badge colour is Teal.").await;
    let third = capture(&bridge, "synthetic", 3, "My chalk size is Short.").await;
    let swapped_kind = (first.1.clone(), first.0.clone());
    let swapped_reply = (first.0.clone(), second.1.clone());
    for bad in [
        vec![],
        vec![first.clone(), second.clone()],
        vec![first.clone(), third.clone()],
        vec![second.clone(), first.clone(), third.clone()],
        vec![first.clone(), first.clone(), third.clone()],
        vec![swapped_kind, second.clone(), third.clone()],
        vec![swapped_reply, second.clone(), third.clone()],
    ] {
        assert!(matches!(
            read(&bridge, &bad, &[]).await,
            Err(BridgeError::TrialCut)
        ));
    }
    let valid = read(&bridge, &[first, second, third], &[])
        .await
        .expect("complete cut");
    assert_eq!((valid.opened, valid.available), (0, 3));
    bridge.shutdown().expect("stop vault");
}

#[tokio::test]
async fn selection_rejects_reply_foreign_duplicate_and_reordered_ids() {
    let root = tempfile::tempdir().expect("temporary vault");
    let bridge = bridge(&root);
    let first = capture(&bridge, "synthetic", 1, "My tag holder is Oak.").await;
    let second = capture(&bridge, "synthetic", 2, "My badge colour is Teal.").await;
    let receipts = [first, second];
    for bad in [
        vec![receipts[0].1.as_str()],
        vec!["unknown-id"],
        vec![receipts[0].0.as_str(), receipts[0].0.as_str()],
        vec![receipts[1].0.as_str(), receipts[0].0.as_str()],
    ] {
        assert!(matches!(
            read(&bridge, &receipts, &bad).await,
            Err(BridgeError::TrialSelection)
        ));
    }
    bridge.shutdown().expect("stop vault");
}

#[tokio::test]
async fn complete_cut_across_two_capture_sessions_is_refused() {
    let root = tempfile::tempdir().expect("temporary vault");
    let bridge = bridge(&root);
    let first = capture(&bridge, "synthetic-a", 1, "My tag holder is Oak.").await;
    let second = capture(&bridge, "synthetic-b", 2, "My badge colour is Teal.").await;
    assert!(matches!(
        read(&bridge, &[first, second], &[]).await,
        Err(BridgeError::TrialCut)
    ));
    bridge.shutdown().expect("stop vault");
}

#[tokio::test]
async fn skipped_body_damage_does_not_trigger_an_open_or_allow_a_partial_response() {
    let root = tempfile::tempdir().expect("temporary vault");
    let bridge = bridge(&root);
    let first = capture(&bridge, "synthetic", 1, "My tag holder is Oak.").await;
    let second = capture(&bridge, "synthetic", 2, "My badge colour is Teal.").await;
    for id in [&second.0, &second.1] {
        let id = RecordId::parse(id).expect("captured record ID");
        let folder = pneuma_vault::blob_folder(&root.path().join("vault"), &id);
        let mut files = fs::read_dir(folder).expect("record body directory");
        let file = files.next().expect("captured body").expect("body file");
        assert!(files.next().is_none(), "one blob per captured record");
        fs::write(file.path(), b"synthetic damaged body").expect("damage a fixture blob");
    }
    let receipts = [first, second];
    let only_first = read(&bridge, &receipts, &[&receipts[0].0])
        .await
        .expect("validate unavailable skipped metadata without opening its bodies");
    assert_eq!(
        (
            only_first.records.len(),
            only_first.opened,
            only_first.available
        ),
        (1, 1, 2)
    );
    assert!(matches!(
        read(&bridge, &receipts, &[&receipts[0].0, &receipts[1].0]).await,
        Err(BridgeError::TrialBody)
    ));
    assert!(matches!(
        read(&bridge, &receipts, &[&receipts[1].0, "unknown-id"]).await,
        Err(BridgeError::TrialSelection)
    ));
    bridge.shutdown().expect("stop vault");
}

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn post(address: SocketAddr, route: &str, body: Value) -> (u16, Value) {
    let mut conn = TcpStream::connect_timeout(&address, Duration::from_secs(15))
        .expect("connect to local bridge");
    conn.set_read_timeout(Some(Duration::from_secs(15)))
        .expect("request deadline");
    let body = body.to_string();
    write!(conn,
        "POST {route} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()).expect("send local HTTP request");
    let mut response = String::new();
    conn.read_to_string(&mut response)
        .expect("read local HTTP response");
    let (headers, body) = response.split_once("\r\n\r\n").expect("HTTP response");
    let status = headers
        .split_whitespace()
        .nth(1)
        .expect("HTTP status")
        .parse()
        .expect("numeric status");
    let value = serde_json::from_str(body).unwrap_or_else(|err| {
        panic!("{route} returned HTTP {status} with an invalid JSON body: {err}")
    });
    (status, value)
}

fn start_server(root: &TempDir) -> (Server, SocketAddr) {
    let mut child = Server(
        Command::new(env!("CARGO_BIN_EXE_pneuma-local-http-api"))
            .arg("--vault")
            .arg(root.path().join("vault"))
            .arg("--keys")
            .arg(root.path().join("keys"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start local bridge"),
    );
    let stderr = child.0.stderr.take().expect("startup pipe");
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut log = BufReader::new(stderr);
        let mut line = String::new();
        let result = log.read_line(&mut line).map(|_| line);
        let _ = send.send(result);
        let _ = std::io::copy(&mut log, &mut std::io::sink());
    });
    let address: SocketAddr = receive
        .recv_timeout(Duration::from_secs(30))
        .expect("startup deadline")
        .expect("startup line")
        .trim()
        .strip_prefix("bridge listening at http://")
        .expect("local address")
        .parse()
        .expect("socket address");
    assert!(address.ip().is_loopback());
    (child, address)
}

#[test]
fn trial_route_delivers_selected_payload_and_refuses_mismatch_without_fallback() {
    let root = tempfile::tempdir().expect("temporary vault");
    let (_server, address) = start_server(&root);
    let (status, cut) = post(address, "/trial/read", json!({"receipts":[],"selected":[]}));
    assert_eq!(
        (status, cut),
        (200, json!({"records":[],"available":0,"opened":0}))
    );
    let (status, receipt) = post(
        address,
        "/record-turn",
        json!({
            "session_id": "synthetic", "turn_id": "one", "model": "offline",
            "prompt": "My badge colour is Teal.", "reply": "Recorded."
        }),
    );
    assert_eq!(status, 200);
    let prompt = &receipt["prompt_id"];
    let reply = &receipt["reply_id"];
    let (status, cut) = post(
        address,
        "/trial/read",
        json!({
            "receipts": [[prompt, reply]], "selected": [prompt]
        }),
    );
    assert_eq!(
        (status, cut),
        (
            200,
            json!({
                "records": [{"id": prompt, "text": "My badge colour is Teal."}],
                "available": 1, "opened": 1
            })
        )
    );
    let (status, rejected) = post(
        address,
        "/trial/read",
        json!({"receipts":[],"selected":[prompt]}),
    );
    assert_eq!(status, 400);
    assert_eq!(
        rejected,
        json!({"error":"trial receipts do not match the capture cut"})
    );
}

#[test]
fn session_routes_refuse_a_stale_position_even_when_identity_and_ordinal_stay_current() {
    let root = tempfile::tempdir().expect("temporary vault");
    let (_server, address) = start_server(&root);
    assert_eq!(
        post(
            address,
            "/identity",
            json!({"name": "Fixture", "purpose": "Synthetic session", "personality": "Direct"}),
        )
        .0,
        200
    );
    let read = || {
        post(
            address,
            "/trial/session",
            json!({"session_id": "memory-trial"}),
        )
    };
    let (status, older) = read();
    assert_eq!(status, 200);
    assert!(older["read_position"]
        .as_str()
        .is_some_and(|s| !s.is_empty()));
    assert_eq!(older["turns"], json!([]));
    assert_eq!(
        post(
            address,
            "/record-turn",
            json!({
                "session_id": "other-trial", "turn_id": "turn-1", "model": "offline",
                "prompt": "remember fact relay = Green", "reply": "Recorded."
            }),
        )
        .0,
        200
    );

    let (status, current) = read();
    assert_eq!(status, 200);
    assert_eq!(older["identity_id"], current["identity_id"]);
    assert_eq!(older["next_turn"], current["next_turn"]);
    assert_eq!(older["turns"], current["turns"]);
    assert_ne!(older["read_position"], current["read_position"]);

    let append = |snapshot: &Value| {
        post(
            address,
            "/trial/session/turn",
            json!({
                "identity_id": snapshot["identity_id"],
                "read_position": snapshot["read_position"],
                "turn": {
                    "session_id": "memory-trial", "turn_id": snapshot["next_turn"], "model": "offline",
                    "prompt": "remember fact relay = Blue", "reply": "Recorded."
                }
            }),
        )
    };
    assert_eq!(append(&older).0, 400);
    assert_eq!(read(), (200, current.clone()));
    let (status, saved) = append(&current);
    assert_eq!(status, 200);
    let (status, after) = read();
    assert_eq!(status, 200);
    assert_eq!(after["next_turn"], "turn-2");
    assert_ne!(after["read_position"], current["read_position"]);
    assert_eq!(
        after["turns"],
        json!([{
            "turn_id": "turn-1", "prompt_id": saved["prompt_id"], "prompt": "remember fact relay = Blue"
        }])
    );
}
