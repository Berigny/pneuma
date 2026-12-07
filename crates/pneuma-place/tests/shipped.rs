//! Section 7 of docs/contracts/place.md: in the foundation every shipped
//! call passes `Open::none()` (foundation 3.3). No shipped code calls the
//! crate yet, so the guard reads the sources: no file under `crates/*/src/`
//! builds an `Open` other than by `Open::none()`, so whatever open set a
//! shipped call passes is `Open::none()` or a copy of it. `Open`'s own
//! definition is exempt. Tests build other open sets.

// Reads the workspace's sources from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

/// The file that defines `Open`, from the repository's root.
const DEFINITION: &str = "crates/pneuma-walks/src/check.rs";

/// `Open`'s associated items that build nothing, or build the one open set
/// shipped code may pass.
const ALLOWED: [&str; 3] = ["none", "is_open", "always_open"];

/// Each `Open::<item>` in a file's text whose item is not allowed, with its
/// line number: `Open::new`, `Open::parse`, `Open::default` and any later
/// constructor alike.
fn builders(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let mut rest = line;
        while let Some(at) = rest.find("Open::") {
            let before = rest[..at].chars().next_back();
            let item: String = rest[at + 6..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let whole_word = before.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
            if whole_word && !ALLOWED.contains(&item.as_str()) {
                out.push((i + 1, format!("Open::{item}")));
            }
            rest = &rest[at + 6..];
        }
        if line.contains("<Open as") {
            out.push((i + 1, "<Open as ...>".to_string()));
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn shipped_code_builds_open_only_by_none() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for krate in std::fs::read_dir(root.join("crates")).unwrap() {
        let src = krate.unwrap().path().join("src");
        if src.is_dir() {
            rust_files(&src, &mut files);
        }
    }
    files.sort();
    let place = Path::new("crates/pneuma-place/src/lib.rs");
    assert!(
        files.iter().any(|f| f.ends_with(place)),
        "the guard reads this crate"
    );
    let mut found = Vec::new();
    for file in &files {
        if file.ends_with(DEFINITION) {
            continue;
        }
        let text = std::fs::read_to_string(file).unwrap();
        for (line, what) in builders(&text) {
            found.push(format!("{}:{line}: {what}", file.display()));
        }
    }
    assert!(
        found.is_empty(),
        "shipped code builds an open set:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_guard_finds_a_planted_open_set() {
    let planted = "let a = Open::none();\n\
                   let b = pneuma_walks::Open::new([c]);\n\
                   let d = Open::parse([\"b12\"]).unwrap_or_default();\n\
                   if Open::always_open(c) && a.is_open(c) {}\n\
                   let e = Open::default(); let f = MyOpen::new();\n\
                   let g = <Open as Default>::default();\n";
    let got = builders(planted);
    assert_eq!(
        got,
        [
            (2, "Open::new".to_string()),
            (3, "Open::parse".to_string()),
            (5, "Open::default".to_string()),
            (6, "<Open as ...>".to_string()),
        ]
    );
    assert!(builders("let a = Open::none();\nOpen::is_open(&a, c);\n").is_empty());
}

#[test]
fn the_definition_is_where_the_guard_says() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(DEFINITION)).unwrap();
    assert!(text.contains("pub struct Open("));
    assert!(text.contains("pub fn none() -> Open"));
}
