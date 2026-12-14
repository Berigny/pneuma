//! What the spine's tests share: the scenario, a run of its steps on a
//! log, the plants of contract section 5, the binary in a fresh process,
//! and the canary search.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use evidence_store::LogRead;
use pneuma_profile::{FactLog, LogItem, RecordId, Seq};
use pneuma_synth::scenario::text;
use pneuma_synth::{Runner, Scenario, KEK, VAULT};
use pneuma_vault::{Ledger, STORE};
use serde_json::Value;

/// The three-turns scenario, its form checked.
pub fn scenario() -> Scenario {
    Scenario::parse(include_str!("../../scenarios/three-turns.json")).unwrap()
}

/// The steps before the plants branch, as the scenario's plants say.
pub fn after(s: &Scenario) -> usize {
    let n: Vec<usize> = s
        .plants()
        .iter()
        .map(|p| p["after"].as_str().unwrap().parse().unwrap())
        .collect();
    assert!(n.windows(2).all(|w| w[0] == w[1]));
    n[0]
}

/// The index of the first step at or after `from` of this kind.
pub fn find(s: &Scenario, from: usize, step: &str) -> usize {
    from + s.steps()[from..]
        .iter()
        .position(|x| x["step"] == step)
        .unwrap()
}

/// A record the scenario names: `a`, `b` or `c`.
pub fn id(s: &Scenario, name: &str) -> RecordId {
    RecordId::parse(s.name(name).unwrap()).unwrap()
}

/// A run on log `L` under a new folder, its first `n` steps played: each
/// outcome the Python reference's.
pub struct Played<L: Ledger> {
    pub dir: tempfile::TempDir,
    pub runner: Runner<L>,
    pub got: Vec<Value>,
}

pub fn play<L: Ledger>(s: &Scenario, n: usize) -> Played<L> {
    let dir = tempfile::tempdir().unwrap();
    let mut runner = Runner::<L>::new(s, &dir.path().join("run")).unwrap();
    let got = runner.play(&s.steps()[..n]).unwrap();
    Played { dir, runner, got }
}

/// Every fact of the run's vault, in log order.
pub fn facts<L: Ledger>(r: &Runner<L>) -> Vec<LogItem> {
    r.vault().unwrap().facts().upto(Seq(u64::MAX)).to_vec()
}

/// Every line of the run's log.
pub fn lines<L: Ledger>(r: &Runner<L>) -> Vec<(u64, String)> {
    r.vault().unwrap().log().lines(1, 10_000).unwrap()
}

/// A plant's steps.
pub fn plant_steps(s: &Scenario, plant: &str) -> Vec<Value> {
    let p = s.plants().iter().find(|p| p["plant"] == plant).unwrap();
    p["steps"].as_array().unwrap().clone()
}

/// Change one byte in the middle of a record's one blob file.
pub fn plant_blob_byte<L: Ledger>(r: &Runner<L>, record: &RecordId) {
    let path = r.blob_path(record).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    let at = bytes.len() / 2;
    bytes[at] ^= 0x01;
    fs::write(&path, bytes).unwrap();
}

/// A record's object bytes with one hex digit of its content hash
/// changed: what a hand edit of its row writes, the same length.
pub fn edited_object<L: Ledger>(r: &Runner<L>, record: &RecordId) -> (String, String) {
    let held = r
        .vault()
        .unwrap()
        .log()
        .object(record.as_str())
        .unwrap()
        .unwrap()
        .bytes;
    let at = held.find("\"hash\":\"sha256:").unwrap() + 15;
    let mut bytes = held.clone().into_bytes();
    bytes[at] = if bytes[at] == b'f' { b'0' } else { b'f' };
    (held, String::from_utf8(bytes).unwrap())
}

/// Copy a folder and everything under it.
pub fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            copy_dir(&path, &to.join(entry.file_name()));
        } else {
            fs::copy(&path, to.join(entry.file_name())).unwrap();
        }
    }
}

/// The SQLite file of a run's log under `root`.
pub fn log_db(root: &Path) -> PathBuf {
    root.join(VAULT).join(STORE).join("log.db")
}

/// The store folder under `root`.
pub fn store(root: &Path) -> PathBuf {
    root.join(VAULT).join(STORE)
}

/// Foundation 6.1, check 11, on `log.db` at `db`: CER's guard triggers
/// dropped, one object row set to `bytes`, the triggers created again,
/// all through rusqlite at CER's version. Gives the triggers' names.
pub fn edit_object_row(db: &Path, record: &RecordId, bytes: &str) -> Vec<String> {
    let c = rusqlite::Connection::open(db).unwrap();
    let triggers: Vec<(String, String)> = {
        let mut st = c
            .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger' ORDER BY name")
            .unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    // The update is refused while the triggers stand.
    assert!(c
        .execute(
            "UPDATE objects SET bytes = ?1 WHERE id = ?2",
            rusqlite::params![bytes, record.as_str()],
        )
        .is_err());
    for (name, _) in &triggers {
        c.execute_batch(&format!("DROP TRIGGER \"{name}\""))
            .unwrap();
    }
    let n = c
        .execute(
            "UPDATE objects SET bytes = ?1 WHERE id = ?2",
            rusqlite::params![bytes, record.as_str()],
        )
        .unwrap();
    assert_eq!(n, 1);
    for (_, sql) in &triggers {
        c.execute_batch(sql).unwrap();
    }
    triggers.into_iter().map(|(n, _)| n).collect()
}

/// `pneuma-verify-export`, built in this test's profile by cargo, which
/// names the file it wrote (contract reading 11).
pub fn verify_export_bin() -> &'static Path {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut cmd = Command::new(cargo);
        cmd.args([
            "build",
            "--locked",
            "--offline",
            "-q",
            "-p",
            "pneuma-verify",
            "--bin",
            "pneuma-verify-export",
            "--message-format=json",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"));
        if !cfg!(debug_assertions) {
            cmd.arg("--release");
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|m| m["reason"] == "compiler-artifact")
            .filter(|m| m["target"]["name"] == "pneuma-verify-export")
            .find_map(|m| m["executable"].as_str().map(PathBuf::from))
            .unwrap()
    })
}

/// What the binary gave over an export: its exit code and its report.
pub struct Checked {
    pub code: i32,
    pub report: Value,
    pub stdout: String,
}

/// Copy `export` into a new folder and run `pneuma-verify-export` over it
/// in a fresh process: no variable from this one, HOME an empty folder
/// that is also its working folder, and no key store anywhere under it.
pub fn verify_in_fresh_process(export: &Path) -> Checked {
    let home = tempfile::tempdir().unwrap();
    let away = tempfile::tempdir().unwrap();
    let copy = away.path().join("export");
    copy_dir(export, &copy);
    assert!(!away.path().join(KEK).exists());
    let out = Command::new(verify_export_bin())
        .arg(&copy)
        .env_clear()
        .env("HOME", home.path())
        .current_dir(home.path())
        .output()
        .unwrap();
    assert!(
        fs::read_dir(home.path()).unwrap().next().is_none(),
        "HOME untouched"
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    Checked {
        code: out.status.code().unwrap(),
        report: serde_json::from_str(&stdout).unwrap_or(Value::Null),
        stdout,
    }
}

/// A report's findings as (finding, record, factor).
pub fn findings(report: &Value) -> Vec<(String, String, String)> {
    report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let s = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            (s("finding"), s("record"), s("factor"))
        })
        .collect()
}

/// Every file under a folder, with its bytes.
pub fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files_under(&path));
        } else {
            let bytes = fs::read(&path).unwrap();
            out.push((path, bytes));
        }
    }
    out
}

/// Whether `needle` occurs in `hay`.
pub fn contains(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Every text a capture step of the scenario delivers, as UTF-8.
pub fn texts(s: &Scenario) -> Vec<String> {
    let mut out = Vec::new();
    for step in s.steps().iter().filter(|x| x["step"] == "capture") {
        let e = &step["event"];
        let mut specs = vec![&e["text"]];
        specs.extend([&e["input"]["text"], &e["output"]["text"]]);
        for spec in specs.into_iter().filter(|v| !v.is_null()) {
            out.push(String::from_utf8(text(spec, "$").unwrap()).unwrap());
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The canary search (foundation 6.1, check 10): every captured text, its
/// hex, its first twelve bytes, and every word of six letters or more,
/// looked for in every file; the places it was found.
pub fn canaries(s: &Scenario, dir: &Path) -> Vec<String> {
    let files = files_under(dir);
    let mut needles: Vec<Vec<u8>> = Vec::new();
    for t in texts(s) {
        let hex: String = t.bytes().map(|b| format!("{b:02x}")).collect();
        needles.push(hex.into_bytes());
        if t.len() >= 12 {
            needles.push(t.as_bytes()[..12].to_vec());
        }
        needles.extend(
            t.split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|w| w.len() >= 6)
                .map(|w| w.as_bytes().to_vec()),
        );
        needles.push(t.into_bytes());
    }
    let mut found = Vec::new();
    for needle in &needles {
        for (path, bytes) in &files {
            if contains(bytes, needle) {
                found.push(format!(
                    "{} in {}",
                    String::from_utf8_lossy(needle),
                    path.display()
                ));
            }
        }
    }
    found
}
