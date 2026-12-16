//! The app's own tests of the crate's surface (Epic 43, E43-T01): cases the
//! crate's own tests did not hold, so that cargo-mutants finds no mutant
//! here that a test misses. They read the store vectors under
//! `evidence/test-vectors/store/` where those hold the answer.
//!
//! The tests read the vectors from disk. The library may not (see
//! `clippy.toml`), so the purity lints are allowed here only.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;
use std::path::{Path, PathBuf};

use pneuma_evidence::json::{self, Value};
use pneuma_evidence::Code;
use pneuma_log::merkle::{self, Digest, MAX_SIZE};
use pneuma_log::{Checkpoint, Entry, FindingCode, Verifier, VerifyOptions};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence/test-vectors/store")
}

/// The first entry of the first segment of the records-and-checkpoint export.
fn first_entry() -> Vec<(String, Value)> {
    let path = root().join("exports/002-records-and-checkpoint/000001.jsonl");
    let text = fs::read_to_string(&path).expect("a segment");
    let line = json::parse(text.lines().next().expect("a line").as_bytes()).expect("JSON");
    match line.get("entry") {
        Some(Value::Object(members)) => members.clone(),
        _ => panic!("an entry"),
    }
}

#[test]
fn an_entry_with_a_member_twice_is_invalid() {
    let members = first_entry();
    assert!(Entry::from_value(&Value::Object(members.clone())).is_ok());
    // Every member once and one of them again: a value built in code can
    // hold that, though no strict JSON text can.
    for i in 0..members.len() {
        let mut twice = members.clone();
        twice.push(members[i].clone());
        assert_eq!(
            Entry::from_value(&Value::Object(twice)).err(),
            Some(FindingCode::EntryInvalid),
            "{}",
            members[i].0
        );
    }
}

/// The content of the first checkpoint in the records-and-checkpoint export.
fn checkpoint_content() -> Vec<(String, Value)> {
    let path = root().join("exports/002-records-and-checkpoint/000001.jsonl");
    let text = fs::read_to_string(&path).expect("a segment");
    for line in text.lines() {
        let line = json::parse(line.as_bytes()).expect("JSON");
        let inline = line
            .get("object")
            .and_then(|o| o.get("content"))
            .and_then(|c| c.get("inline"));
        if let Some(Value::Object(members)) = inline {
            if inline.and_then(|i| i.get("v")).and_then(Value::as_str) == Some("checkpoint/0") {
                return members.clone();
            }
        }
    }
    panic!("no checkpoint in {}", path.display());
}

#[test]
fn a_checkpoint_with_a_member_twice_is_invalid() {
    let members = checkpoint_content();
    assert!(Checkpoint::from_content(&Value::Object(members.clone())).is_ok());
    for i in 0..members.len() {
        let mut twice = members.clone();
        twice.push(members[i].clone());
        assert_eq!(
            Checkpoint::from_content(&Value::Object(twice)).err(),
            Some(FindingCode::CheckpointInvalid),
            "{}",
            members[i].0
        );
    }
}

/// Folds a leaf hash up through right-hand siblings only: the root of the
/// path from the first leaf, whose siblings are all on its right.
fn fold_right(leaf: Digest, siblings: &[Digest]) -> Digest {
    siblings.iter().fold(leaf, |acc, sibling| {
        let mut bytes = vec![1u8];
        bytes.extend_from_slice(&acc);
        bytes.extend_from_slice(sibling);
        sha256(&bytes)
    })
}

fn sha256(bytes: &[u8]) -> Digest {
    let text = pneuma_evidence::canon::sha256_hex(bytes);
    merkle::from_text(&text).expect("a digest")
}

#[test]
fn the_largest_tree_still_proves_its_first_leaf() {
    // A tree of 2^53 − 1 leaves is 53 levels deep, and the first leaf's
    // path holds one right-hand sibling at each level (RFC 9162, 2.1.3).
    let leaf = merkle::leaf_hash(b"first");
    let siblings: Vec<Digest> = (0..53u8).map(|i| merkle::leaf_hash(&[i])).collect();
    let root = fold_right(leaf, &siblings);
    assert!(merkle::verify_inclusion(
        &leaf, 0, MAX_SIZE, &siblings, &root
    ));
    assert!(!merkle::verify_inclusion(
        &leaf,
        0,
        MAX_SIZE + 1,
        &siblings,
        &root
    ));
    // The same path one level short proves the first leaf of 2^52 leaves.
    let short = fold_right(leaf, &siblings[..52]);
    assert!(merkle::verify_inclusion(
        &leaf,
        0,
        1 << 52,
        &siblings[..52],
        &short
    ));
}

#[test]
fn the_largest_tree_still_proves_it_extends_a_one_leaf_tree() {
    // From one leaf to 2^53 − 1: the old root is the first leaf's hash, a
    // complete subtree, so the proof omits it and holds the 53 right-hand
    // roots that build the new tree's root from it (RFC 9162, 2.1.4).
    let old_root = merkle::leaf_hash(b"first");
    let proof: Vec<Digest> = (0..53u8).map(|i| merkle::leaf_hash(&[i])).collect();
    let new_root = fold_right(old_root, &proof);
    assert!(merkle::verify_consistency(
        1, MAX_SIZE, &old_root, &new_root, &proof
    ));
    assert!(!merkle::verify_consistency(
        1,
        MAX_SIZE + 1,
        &old_root,
        &new_root,
        &proof
    ));
}

#[test]
fn findings_that_share_a_seq_and_a_code_keep_their_lines_order() {
    // The records-and-checkpoint export: line 2 creates a record at seq 3
    // and line 3 updates it at seq 4, naming it as its prev.
    let path = root().join("exports/002-records-and-checkpoint/000001.jsonl");
    let text = fs::read_to_string(&path).expect("a segment");
    let lines: Vec<&str> = text.lines().collect();
    // Line 2 again, claiming seq 4, with its record's key changed so that
    // its object no longer has its id: an invalid object, found at once.
    let changed = lines[2]
        .replacen("\"seq\":3", "\"seq\":4", 1)
        .replace("INS-TEST-000001", "INS-TEST-000002");
    assert_ne!(changed, lines[2]);
    // The update first, whose prev is never held, so step 6 decides it only
    // at the end; then the changed line.
    let mut verifier = Verifier::new(VerifyOptions::default());
    for line in [lines[0], lines[1], lines[3], changed.as_str()] {
        verifier.push_line(line.as_bytes());
    }
    let report = verifier.finish();
    let cores: Vec<Option<Code>> = report
        .findings
        .iter()
        .filter(|f| f.seq == Some(4) && f.code == FindingCode::ObjectInvalid)
        .map(|f| f.core)
        .collect();
    // The update's line comes first, though its finding was decided last.
    assert_eq!(cores, [Some(Code::PrevMissing), Some(Code::IdMismatch)]);
}

#[test]
fn the_verifier_reads_the_genesis_from_the_first_line() {
    let path = root().join("exports/002-records-and-checkpoint/000001.jsonl");
    let text = fs::read_to_string(&path).expect("a segment");
    let mut verifier = Verifier::new(VerifyOptions::default());
    assert!(verifier.genesis().is_none());
    verifier.push_line(text.lines().next().expect("a line").as_bytes());
    let genesis = verifier.genesis().expect("the genesis");
    assert_eq!(genesis.name, "cer-demo");
    assert_eq!(genesis.signer, "service:evidence-store/cer-demo");
}

mod bound;

/// Starts first, by its name: the time bound of tests/bound/mod.rs.
#[test]
fn a_bound_stops_a_run_that_hangs() {
    bound::start();
}
