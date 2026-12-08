//! Shared by the scan's tests: the repository's own configuration, and
//! throwaway repository folders under Cargo's test scratch folder.
//!
//! Fixture text never spells an internal term or a model name: terms come
//! from the design at run time, and model names are synthetic words whose
//! digests a test lists itself, so the repository's own scan stays clean.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

use pneuma_scan::{section_two, Config, Finding, ALLOW, DESIGN, NAMES, ORDINARY};

/// The repository root.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

/// A file of the repository, as text.
pub fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).expect("a repository file")
}

/// The repository's configuration, loaded once per test binary.
pub fn config() -> &'static Config {
    static C: OnceLock<Config> = OnceLock::new();
    C.get_or_init(|| Config::load(&root()).expect("the repository's configuration loads"))
}

/// The terms of the repository's lexicon, and whether each is ordinary.
pub fn terms() -> Vec<(String, bool)> {
    let c = config();
    c.lexicon
        .terms()
        .iter()
        .map(|t| (t.text().to_owned(), c.ordinary.contains(t.text())))
        .collect()
}

/// What each finding found.
pub fn what(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.what.clone()).collect()
}

/// A design whose section 2 table holds `rows`, each `| term | alias | meaning |`.
pub fn design(rows: &[(&str, &str)]) -> String {
    let mut out = String::from("# A design\n\n## 1. One\n\nText.\n\n## 2. Words we use\n\n");
    out.push_str("| Internal term | Plain alias | Meaning |\n|---|---|---|\n");
    for (term, alias) in rows {
        out.push_str(&format!("| {term} | {alias} | A meaning |\n"));
    }
    out.push_str("\nAfter the table.\n\n## 3. Three\n\nMore text.\n");
    out
}

/// A throwaway repository folder, removed when dropped.
pub struct Fixture {
    pub root: PathBuf,
}

impl Fixture {
    /// An empty folder.
    pub fn empty() -> Fixture {
        static N: AtomicUsize = AtomicUsize::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let root =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("scan-{}-{n}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).expect("an old fixture folder is removed");
        }
        fs::create_dir_all(&root).expect("a fixture folder");
        Fixture { root }
    }

    /// A folder holding the repository's lists, with the given allow list
    /// in place of the repository's, and a design that is only the real
    /// design's section 2, so the lexicon is the repository's own.
    pub fn with_lists(allow: &str) -> Fixture {
        let f = Fixture::empty();
        let design = read(DESIGN);
        let section = section_two(&design).expect("the design's section 2");
        f.write(
            DESIGN,
            format!("# Design\n\n{}", &design[section]).as_bytes(),
        );
        for path in [ORDINARY, NAMES] {
            f.write(path, read(path).as_bytes());
        }
        f.write(ALLOW, allow.as_bytes());
        f
    }

    /// Writes a file, making its folders.
    pub fn write(&self, path: &str, bytes: &[u8]) {
        let full = self.root.join(path);
        fs::create_dir_all(full.parent().expect("a parent folder")).expect("folders");
        fs::write(full, bytes).expect("a fixture file");
    }

    /// Makes the folder a Cargo workspace. Each member is a crate under
    /// `crates/<name>/` with an empty library and the given manifest
    /// sections after its `[package]` table. Each stand-in is a crate under
    /// `vendor/<name>/`, outside the workspace, at the given version and
    /// with the given sections: members name it by path, so Cargo needs no
    /// registry and no network.
    pub fn workspace(&self, members: &[(&str, &str)], stand_ins: &[(&str, &str, &str)]) {
        let list: Vec<String> = members
            .iter()
            .map(|(name, _)| format!("\"crates/{name}\""))
            .collect();
        self.write(
            "Cargo.toml",
            format!(
                "[workspace]\nresolver = \"3\"\nmembers = [{}]\nexclude = [\"vendor\"]\n",
                list.join(", ")
            )
            .as_bytes(),
        );
        for (name, sections) in members {
            self.write(
                &format!("crates/{name}/Cargo.toml"),
                package(name, "0.1.0", sections).as_bytes(),
            );
            self.write(&format!("crates/{name}/src/lib.rs"), b"");
        }
        for (name, version, sections) in stand_ins {
            self.write(
                &format!("vendor/{name}/Cargo.toml"),
                package(name, version, sections).as_bytes(),
            );
            self.write(&format!("vendor/{name}/src/lib.rs"), b"");
        }
    }
}

/// A crate's manifest, under the repository's licence (scan contract,
/// section 9.2).
fn package(name: &str, version: &str, sections: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\npublish = false\nlicense = \"Apache-2.0\"\n\n{sections}\n"
    )
}

/// How a member names another member, `name`, by path.
pub fn member(name: &str) -> String {
    format!("{name} = {{ path = \"../{name}\" }}")
}

/// How a member names a stand-in crate, `name`, by path, with more keys.
pub fn stand_in(name: &str, keys: &str) -> String {
    let keys = if keys.is_empty() {
        String::new()
    } else {
        format!(", {keys}")
    };
    format!("{name} = {{ path = \"../../vendor/{name}\"{keys} }}")
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
