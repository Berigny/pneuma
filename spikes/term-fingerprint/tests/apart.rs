//! The spike stands apart: whole numbers only, a dependency of nothing,
//! and read by no shipped crate.

use std::path::{Path, PathBuf};

fn spike() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn root() -> PathBuf {
    spike()
        .parent()
        .and_then(Path::parent)
        .expect("spikes/term-fingerprint lies two below the root")
        .to_path_buf()
}

/// Every file below `dir` with this extension or this name, skipping
/// build folders.
fn files(dir: &Path, wanted: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "target" && !name.starts_with('.') {
                files(&path, wanted, out);
            }
        } else if wanted(&path) {
            out.push(path);
        }
    }
}

fn rust(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "rs")
}

/// The float uses of a Rust source text: a float type, or a number with a
/// decimal point or an exponent.
fn floats(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        let bytes = code.as_bytes();
        let word = |at: usize, len: usize| {
            let before = at.checked_sub(1).map(|i| bytes[i]);
            let after = bytes.get(at + len);
            let part = |b: Option<&u8>| b.is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
            !before.is_some_and(|b| b.is_ascii_alphabetic() || b == b'_') && !part(after)
        };
        let typed = ["f32", "f64"]
            .iter()
            .any(|t| code.match_indices(t).any(|(at, _)| word(at, 3)));
        let pointed = bytes
            .windows(3)
            .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit());
        if typed || pointed {
            found.push(format!("{}: {}", n + 1, line.trim()));
        }
    }
    found
}

#[test]
fn the_spike_uses_no_float() {
    let mut sources = Vec::new();
    files(&spike().join("src"), &rust, &mut sources);
    assert_eq!(sources.len(), 4, "{sources:?}");
    for path in &sources {
        let text = std::fs::read_to_string(path).expect("a source file");
        assert_eq!(floats(&text), Vec::<String>::new(), "{}", path.display());
    }
    let lib = std::fs::read_to_string(spike().join("src/lib.rs")).expect("lib.rs");
    assert!(lib.contains("#![deny(clippy::float_arithmetic)]"));
    // The second implementation has none either: no float made, no true
    // division and no module that works in them.
    let reference =
        std::fs::read_to_string(spike().join("ref/fingerprint.py")).expect("the reference");
    for banned in [
        "float(",
        " / ",
        "import math",
        "import statistics",
        "import decimal",
        "round(",
    ] {
        assert!(!reference.contains(banned), "the reference uses {banned}");
    }
}

#[test]
fn the_scan_for_floats_finds_planted_ones() {
    assert_eq!(floats("let x: f64 = y;").len(), 1);
    assert_eq!(floats("let x = 0.5;").len(), 1);
    assert_eq!(floats("let x = y as f32;").len(), 1);
    assert_eq!(
        floats("let x = 1.max(2); // 0.5 in a comment"),
        Vec::<String>::new()
    );
    assert_eq!(
        floats("let buf32 = sums[0..8].len();"),
        Vec::<String>::new()
    );
}

/// The spike is a dependency of no manifest, and no Rust file outside it
/// names its crate: no hit, rule, grade or record tree can read a
/// fingerprint, since nothing that makes them can reach one.
#[test]
fn nothing_depends_on_the_spike() {
    let root = root();
    let own = spike();
    let mut readers = Vec::new();
    let mut manifests = Vec::new();
    files(
        &root,
        &|p: &Path| p.file_name().is_some_and(|n| n == "Cargo.toml"),
        &mut manifests,
    );
    assert!(
        manifests.len() > 20,
        "the workspace's manifests: {}",
        manifests.len()
    );
    assert!(manifests.contains(&own.join("Cargo.toml")));
    for path in &manifests {
        let text = std::fs::read_to_string(path).expect("a manifest");
        if !path.starts_with(&own) && text.contains("term-fingerprint") {
            readers.push(path.clone());
        }
    }
    let mut sources = Vec::new();
    files(&root, &rust, &mut sources);
    assert!(
        sources.len() > 200,
        "the repository's Rust files: {}",
        sources.len()
    );
    for path in &sources {
        let text = std::fs::read_to_string(path).expect("a source file");
        if !path.starts_with(&own) && text.contains("pneuma_term_fingerprint") {
            readers.push(path.clone());
        }
    }
    assert_eq!(readers, Vec::<PathBuf>::new());
    // The root workspace does not take it as a member.
    let workspace = std::fs::read_to_string(root.join("Cargo.toml")).expect("the root manifest");
    assert!(!workspace.contains("spikes/"));
}

/// The spike writes nothing: no file, no record and no log entry. Its
/// library opens no file at all, and its command writes standard output.
#[test]
fn the_spike_writes_no_file_and_no_record() {
    let mut sources = Vec::new();
    files(&spike().join("src"), &rust, &mut sources);
    for path in &sources {
        let text = std::fs::read_to_string(path).expect("a source file");
        for banned in [
            "std::fs",
            "File::",
            "OpenOptions",
            "pneuma_store",
            "pneuma_log",
            "Vault::",
        ] {
            assert!(!text.contains(banned), "{} names {banned}", path.display());
        }
    }
}
