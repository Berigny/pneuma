//! Section 6's guard (docs/contracts/match.md): under the crate's own root
//! attributes and `clippy.toml`, clippy refuses each of std's Unicode
//! predicates and case maps, planted one per line in a fixture crate; with
//! an empty `clippy.toml` it passes them all, so the refusals are the file's.

// Reads the crate's settings and runs clippy on a fixture crate.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

/// Each refused method, as `clippy.toml` names it, and a line that calls
/// it. Some call it as a path, `char::is_whitespace(c)`, which clippy must
/// refuse as well.
const PLANTS: [(&str, &str); 21] = [
    (
        "char::is_alphabetic",
        "pub fn p1(c: char) -> bool { c.is_alphabetic() }",
    ),
    (
        "char::is_alphanumeric",
        "pub fn p2(c: char) -> bool { c.is_alphanumeric() }",
    ),
    (
        "char::is_control",
        "pub fn p3(c: char) -> bool { c.is_control() }",
    ),
    (
        "char::is_lowercase",
        "pub fn p4(c: char) -> bool { c.is_lowercase() }",
    ),
    (
        "char::is_numeric",
        "pub fn p5(c: char) -> bool { c.is_numeric() }",
    ),
    (
        "char::is_uppercase",
        "pub fn p6(c: char) -> bool { c.is_uppercase() }",
    ),
    (
        "char::is_whitespace",
        "pub fn p7(c: char) -> bool { c.is_whitespace() }",
    ),
    (
        "char::to_lowercase",
        "pub fn p8(c: char) -> usize { c.to_lowercase().count() }",
    ),
    (
        "char::to_uppercase",
        "pub fn p9(c: char) -> usize { c.to_uppercase().count() }",
    ),
    (
        "char::escape_debug",
        "pub fn p10(c: char) -> usize { c.escape_debug().count() }",
    ),
    (
        "str::to_lowercase",
        "pub fn p11(s: &str) -> String { s.to_lowercase() }",
    ),
    (
        "str::to_uppercase",
        "pub fn p12(s: &str) -> String { s.to_uppercase() }",
    ),
    (
        "str::split_whitespace",
        "pub fn p13(s: &str) -> usize { s.split_whitespace().count() }",
    ),
    ("str::trim", "pub fn p14(s: &str) -> &str { s.trim() }"),
    (
        "str::trim_start",
        "pub fn p15(s: &str) -> &str { s.trim_start() }",
    ),
    (
        "str::trim_end",
        "pub fn p16(s: &str) -> &str { s.trim_end() }",
    ),
    (
        "str::trim_left",
        "#[allow(deprecated)] pub fn p17(s: &str) -> &str { s.trim_left() }",
    ),
    (
        "str::trim_right",
        "#[allow(deprecated)] pub fn p18(s: &str) -> &str { s.trim_right() }",
    ),
    (
        "str::escape_debug",
        "pub fn p19(s: &str) -> usize { s.escape_debug().count() }",
    ),
    (
        "char::is_whitespace",
        "pub fn p20(c: char) -> bool { char::is_whitespace(c) }",
    ),
    ("str::trim", "pub fn p21(s: &str) -> &str { str::trim(s) }"),
];

/// What the crate may still use: ASCII predicates and trims over named
/// characters. None of these lines may be refused.
const ALLOWED: [&str; 3] = [
    "pub fn a1(c: char) -> bool { c.is_ascii_alphanumeric() || c.is_ascii_whitespace() }",
    "pub fn a2(s: &str) -> &str { s.trim_matches([' ', '\\n']) }",
    "pub fn a3(s: &str) -> String { s.to_ascii_lowercase() }",
];

fn crate_dir() -> PathBuf {
    common::root().join("crates/pneuma-match")
}

/// The crate root's inner attributes, `#![...]`, as written.
fn inner_attributes(root: &str) -> String {
    let mut out = String::new();
    let mut rest = root;
    while let Some(at) = rest.find("#![") {
        let mut depth = 0;
        let mut end = rest.len();
        for (i, c) in rest[at..].char_indices() {
            match c {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        end = at + i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        out.push_str(&rest[at..end]);
        out.push('\n');
        rest = &rest[end..];
    }
    out
}

/// A fixture crate in its own folder under the test's temporary folder.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(tag: &str) -> Fixture {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("match-lint-{tag}-{}", std::process::id()));
        if root.exists() {
            std::fs::remove_dir_all(&root).expect("an old fixture folder is removed");
        }
        std::fs::create_dir_all(root.join("src")).expect("a fixture folder");
        Fixture { root }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Clippy over the plants and the allowed lines under the crate's root
/// attributes, with `clippy_toml` beside them: whether it passed, the
/// lines it refused, and the first line of the plants.
fn clippy(tag: &str, clippy_toml: &str) -> (bool, Vec<usize>, usize) {
    let f = Fixture::new(tag);
    std::fs::write(
        f.root.join("Cargo.toml"),
        "[package]\nname = \"match-lint-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[workspace]\n",
    )
    .expect("the fixture's manifest");
    // Clippy reads the nearest clippy.toml, looking up from the crate, and
    // the fixture lies inside the repository: an empty one stands for none.
    std::fs::write(f.root.join("clippy.toml"), clippy_toml).expect("the fixture's clippy.toml");
    let lib = std::fs::read_to_string(crate_dir().join("src/lib.rs")).expect("the crate's root");
    let mut text = inner_attributes(&lib);
    let first = text.lines().count() + 1;
    for (_, line) in PLANTS {
        text.push_str(line);
        text.push('\n');
    }
    for line in ALLOWED {
        text.push_str(line);
        text.push('\n');
    }
    std::fs::write(f.root.join("src/lib.rs"), text).expect("the fixture's source");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "clippy",
            "--offline",
            "--quiet",
            "--message-format",
            "short",
            "--color",
            "never",
        ])
        .current_dir(&f.root)
        // Each fixture builds in its own folder, and only its own settings
        // decide.
        .env("CARGO_TARGET_DIR", f.root.join("target"))
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env_remove("CLIPPY_CONF_DIR")
        .output()
        .expect("cargo clippy runs: the lint test needs clippy");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let refused = stderr
        .lines()
        .filter_map(|l| l.strip_prefix("src/lib.rs:"))
        .filter(|l| l.contains(": error: "))
        .filter_map(|l| l.split(':').next()?.parse().ok())
        .collect();
    (out.status.success(), refused, first)
}

#[test]
fn clippy_refuses_each_unicode_predicate_under_the_crates_settings() {
    let toml =
        std::fs::read_to_string(crate_dir().join("clippy.toml")).expect("the crate's clippy.toml");
    // Every method planted is in the file, and every Unicode method the
    // file names is planted.
    for (method, _) in PLANTS {
        assert!(
            toml.contains(&format!("{{ path = \"{method}\", ")),
            "{method} is not in clippy.toml"
        );
    }
    let named = toml
        .lines()
        .filter(|l| l.contains("path = \"char::") || l.contains("path = \"str::"))
        .count();
    let distinct: std::collections::BTreeSet<&str> = PLANTS.iter().map(|(m, _)| *m).collect();
    assert_eq!(named, distinct.len());
    assert_eq!(distinct.len(), 19);

    let (passed, refused, first) = clippy("settings", &toml);
    assert!(!passed, "clippy passed the plants");
    for (k, (method, _)) in PLANTS.iter().enumerate() {
        assert!(refused.contains(&(first + k)), "the {method} plant passed");
    }
    for k in 0..ALLOWED.len() {
        assert!(
            !refused.contains(&(first + PLANTS.len() + k)),
            "allowed line {k} was refused"
        );
    }
}

#[test]
fn without_the_clippy_toml_the_plants_pass() {
    let (passed, refused, _) = clippy("empty", "");
    assert!(passed && refused.is_empty(), "refused {refused:?}");
}
