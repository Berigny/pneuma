//! The scenario `restore-after-erase` (E08-T07; contract section 6.4): a
//! backup made before the person's erasure, restored from the recovery
//! secret and opened with the anchor file written after it, then the same
//! backup restored and opened with none. Played on `SqliteLog`, since a
//! backup copies the vault folder, which a log in memory is not in. Every
//! step's outcome is compared with the one the Python reference wrote into
//! the scenario; the test then checks what no outcome holds: the restored
//! vault's files, its log and the verifier after it is opened again.

#![allow(clippy::unwrap_used)]
// Reads the run's files, as the canary does.
#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::{Path, PathBuf};

use evidence_store::{LogRead, MemLog, SqliteLog};
use pneuma_profile::{check_profile, Kind, RecordId, Seq};
use pneuma_synth::scenario::text;
use pneuma_synth::{Runner, Scenario, VAULT};
use pneuma_vault::{blob_folder, BlobState, RestoreCheck, STORE};
use pneuma_verify::verify_vault;

fn scenario() -> Scenario {
    Scenario::parse(include_str!("../scenarios/restore-after-erase.json")).unwrap()
}

fn id(s: &Scenario, name: &str) -> RecordId {
    RecordId::parse(s.name(name).unwrap()).unwrap()
}

/// The index of the first step of a kind.
fn first(s: &Scenario, step: &str) -> usize {
    s.steps().iter().position(|x| x["step"] == step).unwrap()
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The files under `root` that hold a needle, raw or as lowercase hex, or
/// whose path names it.
fn hits(root: &Path, needle: &[u8]) -> Vec<PathBuf> {
    let mut all = Vec::new();
    files(root, &mut all);
    let forms = [needle.to_vec(), hex(needle).into_bytes()];
    all.into_iter()
        .filter(|p| {
            let bytes = fs::read(p).unwrap();
            let name = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            forms.iter().any(|f| {
                let held = |hay: &[u8]| hay.windows(f.len()).any(|w| w == f.as_slice());
                held(&bytes) || held(name.as_bytes())
            })
        })
        .collect()
}

/// The steps up to and including the first restore, then the run stopped
/// there: the restored vault opened with the anchor file.
fn with_anchor_file(s: &Scenario) -> usize {
    first(s, "restore")
}

/// The log's records of a kind, each with its seq.
fn of_kind(log: &dyn LogRead, kind: Kind) -> Vec<(u64, RecordId)> {
    let mut out = Vec::new();
    for (seq, line) in log.lines(1, usize::MAX).unwrap() {
        let Ok(parsed) = evidence_log::parse_line(line.as_bytes()) else {
            continue;
        };
        let evidence_log::Body::Object(value) = &parsed.body else {
            continue;
        };
        if matches!(check_profile(value), Ok(r) if r.kind == kind) {
            out.push((seq, RecordId::parse(&parsed.entry.reference).unwrap()));
        }
    }
    out
}

#[test]
fn restore_after_erase_on_sqlite_log() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("run");
    let mut runner = Runner::<SqliteLog>::new(&s, &base).unwrap();
    let at = with_anchor_file(&s);
    let steps = s.steps();
    let (t1, tombstone, event) = (id(&s, "t1"), id(&s, "tombstone"), id(&s, "event"));

    // Up to the first restore: the vault restored and opened with the
    // anchor file, every outcome the reference's.
    runner.play(&steps[..=at]).unwrap();
    let restored = base.join("restore-1");
    assert_eq!(runner.root(), restored.as_path());
    let vault = runner.vault().unwrap();
    let RestoreCheck::Behind {
        verdict, reapplied, ..
    } = vault.restore_check()
    else {
        panic!("{:?}", vault.restore_check());
    };
    // The file's verdict stays a mismatch: the notice that the log was
    // rolled back.
    assert!(!verdict.holds());
    assert_eq!(reapplied.len(), 1);
    // One tombstone, the anchored one byte for byte, and one event naming
    // it, in one batch.
    assert_eq!(of_kind(vault.log(), Kind::Erasure).len(), 1);
    let events = of_kind(vault.log(), Kind::ErasureReapplied);
    assert_eq!(events.iter().map(|e| &e.1).collect::<Vec<_>>(), [&event]);
    assert_eq!(reapplied[0].tombstone, tombstone);
    assert_eq!(events[0].0, reapplied[0].seq + 1);
    assert!(vault.is_erased(&t1));
    assert_eq!(vault.open_blob(&t1).unwrap(), (BlobState::Erased, None));
    assert!(!blob_folder(vault.dir(), &t1).exists());

    // No file of the restored vault, its key store, the run's own vault or
    // the anchor file holds the canary text or a word of it, raw or as
    // hex, or names t1 in a path but the log's; the backup itself, the
    // person's copy, still holds t1's sealed blob.
    let canary = text(&steps[1]["event"]["text"], "text").unwrap();
    let mut needles = vec![canary.clone()];
    needles.extend(canary.split(|&b| b == b' ').map(<[u8]>::to_vec));
    for folder in [restored.clone(), base.join(VAULT)] {
        for n in &needles {
            let found = hits(&folder, n);
            assert!(found.is_empty(), "{found:?}");
        }
    }
    let digest = t1.as_str().strip_prefix("sha256:").unwrap();
    let found = hits(&restored, digest.as_bytes());
    assert!(
        found
            .iter()
            .all(|p| p.starts_with(restored.join(VAULT).join(STORE))),
        "{found:?}"
    );
    assert!(blob_folder(&base.join("backup-1"), &t1).exists());

    // The rest: recall never returns t1, the verifier lists it as erased;
    // then the same backup with no anchor file, which reads and gives t1
    // back.
    let got = runner.play(&steps[at + 1..]).unwrap();
    assert!(got[0]["hits"].as_array().unwrap().is_empty());
    assert_eq!(got[1]["erased"][0], t1.as_str());
    let vault = runner.vault().unwrap();
    assert_eq!(runner.root(), base.join("restore-2").as_path());
    assert!(!vault.restore_check().checked());
    assert_eq!(vault.open_blob(&t1).unwrap().0, BlobState::Live);
    assert!(of_kind(vault.log(), Kind::ErasureReapplied).is_empty());

    // Opened again with no file, the re-applied vault still holds the
    // erasure, and the verifier finds nothing.
    let mut again = Runner::<SqliteLog>::new(&s, &dir.path().join("again")).unwrap();
    again.play(&steps[..=at]).unwrap();
    again.reopen().unwrap();
    let vault = again.vault().unwrap();
    assert!(vault.is_erased(&t1));
    let head = Seq(again.head().unwrap());
    let r = verify_vault(vault, head).unwrap();
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert_eq!(r.erased, [t1]);
}

#[test]
fn a_backup_of_a_log_in_memory_is_refused() {
    let s = scenario();
    let dir = tempfile::tempdir().unwrap();
    let mut runner = Runner::<MemLog>::new(&s, &dir.path().join("run")).unwrap();
    let at = first(&s, "backup");
    runner.play(&s.steps()[..at]).unwrap();
    let err = runner.run(&s.steps()[at..=at]).unwrap_err();
    assert_eq!((err.part, err.code.as_str()), ("run", "in-memory"));
}

#[test]
fn a_restore_needs_a_backup_and_with_last_an_anchor_file() {
    let s = scenario();
    let restore = s.steps()[first(&s, "restore")].clone();
    let mut bare = restore.clone();
    bare.as_object_mut().unwrap().remove("expect");
    let dir = tempfile::tempdir().unwrap();
    let mut runner = Runner::<SqliteLog>::new(&s, &dir.path().join("run")).unwrap();
    let err = runner.run(std::slice::from_ref(&bare)).unwrap_err();
    assert_eq!((err.part, err.code.as_str()), ("run", "no-backup"));
    let mut runner = Runner::<SqliteLog>::new(&s, &dir.path().join("again")).unwrap();
    let backup = serde_json::json!({"step": "backup"});
    let err = runner.run(&[backup, bare]).unwrap_err();
    assert_eq!((err.part, err.code.as_str()), ("run", "no-anchor"));
}
