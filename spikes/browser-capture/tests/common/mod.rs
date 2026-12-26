//! What the page host's tests share (E50-T03): native message frames, a
//! run of the built host on real pipes with a vault in a throwaway folder,
//! and that vault opened again afterwards, so each test reads what the
//! host stored with its own calls and not the host's word for it.

#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use pneuma_browser_capture::read;
use pneuma_capture::decode_body;
use pneuma_profile::{Data, Kind, LogItem, RecordId, Seq, Timestamp};
use pneuma_store::{SqliteLog, SystemClock};
use pneuma_vault::{BlobState, FileKeyStore, NoFaults, OsEntropy, Seams, SyncDurable, Vault};
use serde_json::{json, Value};

/// The built host.
pub const HOST: &str = env!("CARGO_BIN_EXE_pneuma-page-host");

/// A throwaway folder, outside the repository, for a vault and its keys.
pub struct Scratch {
    _dir: tempfile::TempDir,
    pub vault: PathBuf,
    pub keys: PathBuf,
}

impl Scratch {
    pub fn new() -> Scratch {
        let dir = tempfile::tempdir().unwrap();
        // The folder's real path: the host places a folder by its
        // resolved path, and a temporary folder is often behind a link.
        let root = dir.path().canonicalize().unwrap();
        Scratch {
            vault: root.join("vault"),
            keys: root.join("keys"),
            _dir: dir,
        }
    }

    /// The host's arguments for this vault.
    pub fn args(&self) -> Vec<String> {
        vec![
            "--vault".into(),
            self.vault.to_str().unwrap().into(),
            "--keys".into(),
            self.keys.to_str().unwrap().into(),
        ]
    }
}

/// One native message: a four-byte native-endian length, then the bytes.
pub fn frame(bytes: &[u8]) -> Vec<u8> {
    [&(bytes.len() as u32).to_ne_bytes()[..], bytes].concat()
}

/// A reply's message, as the extension's background script writes it.
pub fn reply(chat: &str, turn: &str, response: &str, rendered: &str) -> Value {
    json!({
        "kind": "reply",
        "page": "synthetic-chat",
        "chat": chat,
        "turn": turn,
        "response": response,
        "rendered": rendered,
    })
}

/// The frames of these messages, one after another.
pub fn frames(messages: &[Value]) -> Vec<u8> {
    messages
        .iter()
        .flat_map(|m| frame(m.to_string().as_bytes()))
        .collect()
}

/// A run of the host with these arguments and these bytes on its standard
/// input, to its end.
pub fn run(args: &[String], input: &[u8]) -> Output {
    let mut child = Command::new(HOST)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A host that ends early closes its end of the pipe: the rest of the
    // input is then not written, and the test reads how the host ended.
    let _ = child.stdin.take().unwrap().write_all(input);
    child.wait_with_output().unwrap()
}

/// The host's answers: every frame of its standard output, read with the
/// spike's own reader.
pub fn answers(stdout: &[u8]) -> Vec<Value> {
    let mut rest = stdout;
    let mut out = Vec::new();
    while let Some(frame) = read(&mut rest).unwrap() {
        out.push(serde_json::from_slice(&frame).unwrap());
    }
    out
}

/// The vault the host wrote, opened again with its key folder.
pub fn reopen(scratch: &Scratch) -> Vault<SqliteLog> {
    let shipped = pneuma_decide::shipped().unwrap();
    let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
    let seams = Seams {
        keys: Box::new(FileKeyStore::open(&scratch.keys, &[&scratch.vault], SyncDurable).unwrap()),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    Vault::open(&scratch.vault, seams, Box::new(SystemClock), &rules).unwrap()
}

/// A record id an answer names.
pub fn id(answer: &Value, field: &str) -> RecordId {
    RecordId::parse(answer[field].as_str().unwrap()).unwrap()
}

/// The text the vault holds for a record: its blob's one stored part.
pub fn stored(vault: &Vault<SqliteLog>, id: &RecordId) -> String {
    let (state, bytes) = vault.open_blob(id).unwrap();
    assert_eq!(state, BlobState::Live);
    let mut parts = decode_body(&bytes.unwrap()).unwrap();
    assert_eq!(parts.len(), 1);
    String::from_utf8(parts.remove(0).bytes).unwrap()
}

/// Every item of a kind the log holds.
pub fn of_kind(vault: &Vault<SqliteLog>, kind: Kind) -> Vec<&LogItem> {
    vault
        .facts()
        .items()
        .iter()
        .filter(|item| item.record.kind == kind)
        .collect()
}

/// A turn's capture path, as its record names it.
pub fn path(item: &LogItem) -> &str {
    item.record
        .data
        .get("path")
        .and_then(Data::as_text)
        .unwrap()
}

/// The standing every copy must have: what the fold gives one paste that
/// nothing matches.
pub fn lone_paste() -> Value {
    json!({
        "path": "paste",
        "grade": "collapsed",
        "intact": "5",
        "linked": "0",
        "constraint": "0",
        "adaptation": "0",
        "matched": false,
    })
}

/// The spike's folder.
pub fn spike() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
