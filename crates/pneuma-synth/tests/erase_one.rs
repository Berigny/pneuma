//! The scenario `erase-one` (foundation 6.2; contract section 6.3): the
//! person's erasure of a recalled record with a paste copy, played on
//! `MemLog` and on `SqliteLog`. Every step's outcome is compared with the
//! one the Python reference wrote into the scenario; the test then checks
//! what no outcome holds: the vault's files, the paste, and the verifier
//! after the vault is opened again.

#![allow(clippy::unwrap_used)]
// Reads the run's files, as the canary does.
#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::{Path, PathBuf};

use evidence_store::{MemLog, SqliteLog};
use pneuma_profile::{RecordId, Seq};
use pneuma_synth::scenario::text;
use pneuma_synth::{Runner, Scenario, VAULT};
use pneuma_vault::{blob_folder, BlobState, HitCheck, Ledger, STORE};
use pneuma_verify::verify_vault;
use serde_json::Value;

fn scenario() -> Scenario {
    Scenario::parse(include_str!("../scenarios/erase-one.json")).unwrap()
}

fn id(s: &Scenario, name: &str) -> RecordId {
    RecordId::parse(s.name(name).unwrap()).unwrap()
}

/// The index of the scenario's one erase step.
fn erase_step(s: &Scenario) -> usize {
    s.steps().iter().position(|x| x["step"] == "erase").unwrap()
}

/// Every file under a folder.
fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn holds(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The files under `root` that hold a needle, raw or as lowercase hex, and
/// the paths whose names hold it.
fn hits(root: &Path, needle: &[u8]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut all = Vec::new();
    files(root, &mut all);
    let forms = [needle.to_vec(), hex(needle).into_bytes()];
    let held = all
        .iter()
        .filter(|p| {
            let bytes = fs::read(p).unwrap();
            forms.iter().any(|f| holds(&bytes, f))
        })
        .cloned()
        .collect();
    let named = all
        .iter()
        .filter(|p| {
            let name = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            forms.iter().any(|f| holds(name.as_bytes(), f))
        })
        .cloned()
        .collect();
    (held, named)
}

/// The scenario on log `L`, then the traces it leaves.
fn erase_one<L: Ledger>() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("run");
    let mut runner = Runner::<L>::new(&s, &root).unwrap();
    let got = runner.play(s.steps()).unwrap();
    let (x1, t1, t2) = (id(&s, "x1"), id(&s, "t1"), id(&s, "t2"));
    let at = erase_step(&s);
    let erased = &got[at];
    // The result names the paste as the record's one copy, and lists what
    // remains of it.
    assert_eq!(erased["record"], t1.as_str());
    assert_eq!(erased["copies"], Value::from(vec![x1.as_str()]));
    let remains: Vec<&str> = erased["remains"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    assert_eq!(
        remains,
        [
            "checkpoints",
            "copies",
            "entry",
            "events",
            "exports",
            "object"
        ]
    );
    // Recall returned t1 before the erasure and never after it.
    let hits_of = |o: &Value| -> Vec<String> {
        o["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h["record"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(hits_of(&got[at - 3]), [t1.to_string()]);
    assert!(!hits_of(&got[at + 1]).contains(&t1.to_string()));
    let vault = runner.vault().unwrap();
    assert!(vault.is_erased(&t1));
    assert!(!blob_folder(vault.dir(), &t1).exists());
    assert_eq!(vault.open_blob(&t1).unwrap().0, BlobState::Erased);
    // The paste stays, opens to the canary text and verifies; t2 too.
    let canary = text(&s.steps()[0]["text"], "text").unwrap();
    let (state, bytes) = vault.open_blob(&x1).unwrap();
    assert_eq!(state, BlobState::Live);
    let parts = pneuma_capture::decode_body(&bytes.unwrap()).unwrap();
    assert_eq!(parts[0].bytes, canary);
    for live in [&x1, &t2] {
        assert_eq!(vault.verify_hit(live).unwrap(), HitCheck::Verified);
    }
    assert_ne!(vault.verify_hit(&t1).unwrap(), HitCheck::Verified);
    // No file under the run's folder holds the canary text or any word of
    // it, raw or as hex; no path names the erased record; and every file
    // that holds its id is the log's, which holds its entry, its object,
    // the checkpoint over it and the events that name it, or an export,
    // each a class the tombstone lists.
    let mut needles = vec![canary.clone()];
    needles.extend(canary.split(|&b| b == b' ').map(<[u8]>::to_vec));
    for n in &needles {
        let (held, named) = hits(&root, n);
        assert!(held.is_empty() && named.is_empty(), "{held:?} {named:?}");
    }
    let digest = t1.as_str().strip_prefix("sha256:").unwrap();
    let (held, named) = hits(&root, digest.as_bytes());
    assert!(named.is_empty(), "{named:?}");
    let store = root.join(VAULT).join(STORE);
    let on_disk = runner.vault().unwrap().log().wal().is_some();
    assert_eq!(held.iter().any(|p| p.starts_with(&store)), on_disk);
    for p in &held {
        let in_export = p
            .strip_prefix(&root)
            .unwrap()
            .components()
            .next()
            .is_some_and(|c| c.as_os_str().to_string_lossy().starts_with("export-"));
        assert!(p.starts_with(&store) || in_export, "{p:?}");
    }
    // The verifier lists t1 as erased and finds nothing, at the head; on
    // disk, the same once the vault is opened again.
    let head = Seq(runner.head().unwrap());
    let r = verify_vault(runner.vault().unwrap(), head).unwrap();
    assert!(
        r.findings.is_empty() && r.deferred.is_empty(),
        "{:?}",
        r.findings
    );
    assert_eq!(r.erased, std::slice::from_ref(&t1));
    if on_disk {
        runner.reopen().unwrap();
        let vault = runner.vault().unwrap();
        assert!(vault.is_erased(&t1));
        let r = verify_vault(vault, head).unwrap();
        assert!(r.findings.is_empty(), "{:?}", r.findings);
        assert_eq!(r.erased, [t1]);
    }
}

#[test]
fn erase_one_on_mem_log() {
    erase_one::<MemLog>();
}

#[test]
fn erase_one_on_sqlite_log() {
    erase_one::<SqliteLog>();
}
