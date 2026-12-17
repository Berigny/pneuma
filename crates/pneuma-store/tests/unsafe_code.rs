//! `unsafe_code` is denied in this crate's manifest and allowed, with its
//! reason, only on the five blocks that call libc: `geteuid` twice in the
//! store, `mkfifo` three times in unit tests (Epic 43, E43-T03). The deny
//! makes any other unsafe block fail to build; this test fails if the deny
//! goes, if unsafe_code is allowed anywhere else, or if an allowed block
//! holds more than its one call.

use std::fs;
use std::path::{Path, PathBuf};

/// This file, which names what it looks for.
const SELF: &str = "tests/unsafe_code.rs";

/// The words that start unsafe code.
const UNSAFE: [&str; 5] = [
    "unsafe {",
    "unsafe fn",
    "unsafe impl",
    "unsafe extern",
    "unsafe trait",
];

/// The attribute each of the five blocks carries.
const ALLOW: &str = "#[allow(unsafe_code, reason = \"";

/// The most lines from an attribute to its block's `unsafe`.
const REACH: usize = 4;

/// Every `.rs` file under `dir`.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn unsafe_code_is_allowed_only_on_the_five_libc_blocks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(
        manifest.contains("[lints.rust]\nunsafe_code = \"deny\"\n"),
        "the manifest denies unsafe_code"
    );

    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    sources(&root.join("tests"), &mut files);
    files.sort();

    // (file, line) of each attribute that allows unsafe code, and of each
    // line that starts unsafe code, outside comments.
    let mut allows = Vec::new();
    let mut blocks = Vec::new();
    for path in &files {
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if name == SELF {
            continue;
        }
        let text = fs::read_to_string(path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains("unsafe_code") {
                assert!(
                    code.trim_start().starts_with(ALLOW),
                    "{name}:{}: unsafe_code named other than by the attribute",
                    i + 1
                );
                allows.push((name.clone(), i + 1));
            }
            let starts = UNSAFE.iter().filter(|w| code.contains(*w)).count();
            assert!(starts <= 1, "{name}:{}: two unsafe starts", i + 1);
            if starts == 1 {
                blocks.push((name.clone(), i + 1));
            }
        }
    }

    let per_file = |found: &[(String, usize)]| {
        let mut names: Vec<&str> = found.iter().map(|(f, _)| f.as_str()).collect();
        names.dedup();
        names
            .into_iter()
            .map(|f| (f.to_owned(), found.iter().filter(|(g, _)| g == f).count()))
            .collect::<Vec<_>>()
    };
    let expected = vec![
        ("src/export.rs".to_owned(), 1),
        ("src/files.rs".to_owned(), 1),
        ("src/sqlite/lease.rs".to_owned(), 1),
        ("src/sqlite/mod.rs".to_owned(), 2),
    ];
    assert_eq!(per_file(&allows), expected, "the attributes: {allows:?}");
    assert_eq!(per_file(&blocks), expected, "the unsafe blocks: {blocks:?}");
    for ((file, at), (block_file, line)) in allows.iter().zip(&blocks) {
        assert_eq!(file, block_file);
        assert!(
            line > at && line - at <= REACH,
            "{file}:{at}: the attribute is not on the block at line {line}"
        );
    }
}
