//! The evidence store's data from CER is kept byte for byte (Epic 43,
//! E43-T01): every file under `evidence/` but its README is listed in
//! `evidence/SHA256SUMS` with the SHA-256 its bytes had in CER at commit
//! 015d60cd, and every listed file is there with those bytes.
//!
//! The crates' own tests read these files; this test is what shows that
//! the copy changed none of them.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use pneuma_evidence::canon::sha256_hex;

/// The folder, `evidence/` at the repository root.
fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence")
}

/// The files this folder holds that did not come from CER.
const OWN: [&str; 2] = ["README.md", "SHA256SUMS"];

/// `SHA256SUMS`, as `shasum -a 256` writes it: a digest, two spaces, a
/// path relative to the folder, one per line.
fn listed(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let (digest, path) = line
            .split_once("  ")
            .unwrap_or_else(|| panic!("SHA256SUMS line {}: no two spaces", n + 1));
        assert!(
            digest.len() == 64
                && digest
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "SHA256SUMS line {}: not a digest",
            n + 1
        );
        let earlier = out.insert(path.to_owned(), digest.to_owned());
        assert!(earlier.is_none(), "SHA256SUMS lists {path} twice");
    }
    out
}

/// Every file under `dir`, relative to `root`, with `/` separators.
fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(dir).expect("a readable folder") {
        let path = entry.expect("a folder entry").path();
        if path.is_dir() {
            walk(root, &path, out);
        } else {
            let rel = path.strip_prefix(root).expect("under the folder");
            let parts: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            out.push(parts.join("/"));
        }
    }
}

#[test]
fn every_file_from_cer_is_kept_byte_for_byte() {
    let root = folder();
    let sums = fs::read_to_string(root.join("SHA256SUMS")).expect("evidence/SHA256SUMS");
    let listed = listed(&sums);
    // CER's test-vectors/ at that commit held 320 files, and the copy takes
    // two of its schemas and two files of its JavaScript reference beside
    // them.
    assert_eq!(listed.len(), 324);
    for (path, digest) in &listed {
        let bytes = fs::read(root.join(path)).unwrap_or_else(|_| panic!("{path} is missing"));
        assert_eq!(
            sha256_hex(&bytes),
            format!("sha256:{digest}"),
            "{path} differs from CER's"
        );
    }
    let mut found = Vec::new();
    walk(&root, &root, &mut found);
    found.retain(|p| !OWN.contains(&p.as_str()));
    found.sort();
    let want: Vec<&String> = listed.keys().collect();
    assert_eq!(
        found.iter().collect::<Vec<_>>(),
        want,
        "evidence/ holds a file SHA256SUMS does not list"
    );
}

mod bound;

/// Starts first, by its name: the time bound of tests/bound/mod.rs.
#[test]
fn a_bound_stops_a_run_that_hangs() {
    bound::start();
}
