//! The checks design sections 2, 3 and 10 ask CI to make, as one library
//! and binary so local runs match CI. See `docs/contracts/scan.md` and
//! foundation section 3.3.
//!
//! - **Leak.** The internal terms of design section 2, read from the design
//!   at run time, in every file outside section 2 and code spans that
//!   name a file or an id. Terms
//!   that are also ordinary words (`scan/ordinary.toml`) are refused only
//!   where pneuma names something. Lines in `scan/allow.toml` pass, each
//!   with a reason, and so do the names and encoding of the files
//!   `scan/kept.toml` keeps byte for byte.
//! - **Names.** Model names, matched by the SHA-256 of each lowercased word,
//!   its start up to each place its pieces meet, and each pair of adjacent
//!   words against `scan/names.toml`, which holds only the hashes.
//! - **Commits.** Both, over commit messages, without their attribution
//!   trailer.
//! - **Primes.** No JSON, TOML or CSV file outside the lattice's own data
//!   maps words to lattice primes.
//! - **Deps.** Foundation section 3.2's dependency rules, over `cargo
//!   metadata`.
//! - **Purity.** Pure crates name no file, network, process, thread or
//!   clock item, deny the lints their `clippy.toml` feeds, and pull none of
//!   the crates that reach those, as `cargo tree -e normal` lists them.
//!   Every other crate's root denies the float lint, but `pneuma-synth`'s.
//! - **Deletes.** Only the vault's erasure module and its orphan sweep
//!   remove files; elsewhere, outside tests, a removal is marked
//!   `DELETE-OK(<reason>)` on its line.
//! - **Rules.** Every rule set under `rules/` loads, passes
//!   `pneuma_rules::check`, is named for its file, and has the hash
//!   `pneuma-decide` compiles in.
//!
//! A finding gives a path, a line and what was found, never the line's
//! text.

#![deny(clippy::float_arithmetic)]

mod cargo;
mod commits;
mod data;
mod declared;
mod deletes;
mod deps;
mod files;
mod lexicon;
mod lists;
mod matcher;
mod names;
mod primes;
mod purity;
mod rules;
mod rust;

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::ops::Range;
use std::path::Path;

pub use cargo::{Cargo, CargoCommand};
pub use commits::ATTRIBUTION;
pub use deletes::{deletes, MARK, OWNERS, REMOVALS};
pub use deps::{deps, DepPolicy, Sqlite};
pub use files::files;
pub use lexicon::{lexicon, section_two, Lexicon, Term, DESIGN};
pub use lists::{
    allow, kept, names, ordinary, Allow, AllowEntry, Kept, KeptEntry, Names, Ordinary, ALLOW, KEPT,
    NAMES, ORDINARY,
};
pub use names::digest;
pub use primes::{
    lattice_primes, primes, slots, LATTICE_PRIMES, PRIMES_EXEMPT, ROW_CELLS, TABLE_WORDS,
};
pub use purity::{
    crate_root, levels, source, tree, Levels, ADAPTER, FLOAT_GROUPS, FLOAT_LINT, FLOAT_LITERAL,
    FLOAT_TYPES, IMPURE_NAMES, LOOSENING, PURE_GROUPS, PURE_LINTS,
};
pub use rules::{rule_set_name, rules, RULES_DIR};

use matcher::{mask_code_spans, Matcher};
use sha2::{Digest, Sha256};

/// The checks of this crate, each one part a run can leave out
/// (`run_without`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Check {
    /// Internal terms in the repository's files.
    Leak,
    /// Model names in the repository's files.
    Names,
    /// Internal terms and model names in commit messages.
    Commits,
    /// Data files that map words to lattice primes.
    Primes,
    /// The dependency rules, over `cargo metadata`.
    Deps,
    /// Pure crates' sources, roots and normal trees.
    Purity,
    /// File removals outside the modules that own them.
    Deletes,
    /// The shipped rule sets, through the rule engine's checker.
    Rules,
}

impl Check {
    /// Every check, in the order a run makes them.
    pub const ALL: [Check; 8] = [
        Check::Leak,
        Check::Names,
        Check::Commits,
        Check::Primes,
        Check::Deps,
        Check::Purity,
        Check::Deletes,
        Check::Rules,
    ];

    /// The check's fixed kebab-case code.
    pub fn code(self) -> &'static str {
        match self {
            Check::Leak => "leak",
            Check::Names => "names",
            Check::Commits => "commits",
            Check::Primes => "primes",
            Check::Deps => "deps",
            Check::Purity => "purity",
            Check::Deletes => "deletes",
            Check::Rules => "rules",
        }
    }
}

impl fmt::Display for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// One finding: where, and what was found. Never the line's text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// A repository-relative path, or `commit <id>` for a commit message.
    pub path: String,
    /// The 1-based line, or 0 for the path itself.
    pub line: u32,
    /// The internal term; `model name` and the start of its digest; or what
    /// else failed, such as `not UTF-8`, `unused allow entry` or `tokio as
    /// a dependency`.
    pub what: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.path, self.line, self.what)
    }
}

/// Why a run could not be made. Each has a fixed kebab-case code, and
/// none carries the text of a file.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ScanError {
    /// Design section 2 has no table of internal terms, or it gives none.
    #[error("empty-lexicon: design section 2 gives no internal term")]
    EmptyLexicon,
    /// A row of section 2's table without two cells.
    #[error("design-table: {DESIGN} line {line} is a row without two cells")]
    DesignTable { line: u32 },
    /// A list that TOML cannot read, or with a field it does not know.
    #[error("not-readable: {file} line {line}")]
    NotReadable { file: &'static str, line: u32 },
    /// An entry without a field it needs.
    #[error("missing-field: {file} line {line} has no {field}")]
    MissingField {
        file: &'static str,
        line: u32,
        field: &'static str,
    },
    /// An allow or ordinary entry without a reason, or with a blank one.
    #[error("missing-reason: {file} line {line} gives no reason")]
    MissingReason { file: &'static str, line: u32 },
    /// An ordinary word that is not a term of the lexicon.
    #[error("not-a-term: {ORDINARY} line {line} is not a term of design section 2")]
    NotATerm { line: u32 },
    /// An entry listed twice.
    #[error("listed-twice: {file} line {line}")]
    ListedTwice { file: &'static str, line: u32 },
    /// A names or kept entry that is not 64 lowercase hex digits.
    #[error("not-a-digest: {file} line {line}")]
    NotADigest { file: &'static str, line: u32 },
    /// A names list with no digest.
    #[error("empty-names: {NAMES} lists no digest")]
    EmptyNames,
    /// A file or folder that could not be read.
    #[error("read: {path}")]
    Read { path: String },
    /// Git could not list the checkout's files.
    #[error("git: could not list the checkout's files")]
    Git,
    /// Cargo could not answer, or its answer could not be read.
    #[error("cargo: cargo {command} failed or gave output the scan cannot read")]
    Cargo { command: &'static str },
}

impl ScanError {
    /// The fixed kebab-case code.
    pub fn code(&self) -> &'static str {
        match self {
            ScanError::EmptyLexicon => "empty-lexicon",
            ScanError::DesignTable { .. } => "design-table",
            ScanError::NotReadable { .. } => "not-readable",
            ScanError::MissingField { .. } => "missing-field",
            ScanError::MissingReason { .. } => "missing-reason",
            ScanError::NotATerm { .. } => "not-a-term",
            ScanError::ListedTwice { .. } => "listed-twice",
            ScanError::NotADigest { .. } => "not-a-digest",
            ScanError::EmptyNames => "empty-names",
            ScanError::Read { .. } => "read",
            ScanError::Git => "git",
            ScanError::Cargo { .. } => "cargo",
        }
    }
}

/// What every check reads: the lexicon from the design and the three lists.
#[derive(Clone, Debug)]
pub struct Config {
    /// Design section 2's terms.
    pub lexicon: Lexicon,
    /// Terms refused only where pneuma names something.
    pub ordinary: Ordinary,
    /// Lines that may hold a term.
    pub allow: Allow,
    /// Hashed model names.
    pub names: Names,
    matcher: Matcher,
}

impl Config {
    /// The configuration from the text of the design and the three lists.
    pub fn parse(
        design: &str,
        ordinary: &str,
        allow: &str,
        names: &str,
    ) -> Result<Config, ScanError> {
        let lexicon = lexicon::lexicon(design)?;
        let ordinary = lists::ordinary(ordinary, &lexicon)?;
        let allow = lists::allow(allow)?;
        let names = lists::names(names)?;
        let matcher = Matcher::new(&lexicon);
        Ok(Config {
            lexicon,
            ordinary,
            allow,
            names,
            matcher,
        })
    }

    /// The configuration of the repository at `root`.
    pub fn load(root: &Path) -> Result<Config, ScanError> {
        let read = |path: &str| {
            fs::read_to_string(root.join(path)).map_err(|_| ScanError::Read {
                path: path.to_owned(),
            })
        };
        Config::parse(
            &read(DESIGN)?,
            &read(ORDINARY)?,
            &read(ALLOW)?,
            &read(NAMES)?,
        )
    }
}

/// The leak scan of one file: its findings, and the allow entries (by
/// index) that passed a hit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scanned {
    /// What the file holds that it may not.
    pub findings: Vec<Finding>,
    /// The allow entries used.
    pub used: BTreeSet<usize>,
}

/// The leak scan of the file at `path` holding `bytes`. Its path is a
/// name pneuma declares, so every term in it is a finding at line 0. Its
/// text, outside code spans that name a file or an id and, in the design,
/// outside section 2, is
/// scanned for every term; an ordinary word counts only inside a declared
/// name. A file that is not UTF-8 is a finding.
pub fn leak(config: &Config, path: &str, bytes: &[u8]) -> Scanned {
    let mut out = Scanned::default();
    for hit in config.matcher.hits(path) {
        out.findings.push(finding(path, 0, hit.term.text()));
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        out.findings.push(finding(path, 0, "not UTF-8"));
        return out;
    };
    let mut masked = mask_code_spans(text);
    if path == DESIGN {
        if let Some(section) = section_two(text) {
            let mut blanked = String::with_capacity(masked.len());
            blanked.push_str(&masked[..section.start]);
            matcher::blank(&mut blanked, &masked[section.clone()]);
            blanked.push_str(&masked[section.end..]);
            masked = blanked;
        }
    }
    let declared = declared::spans(path, text);
    for hit in config.matcher.hits(&masked) {
        let term = hit.term.text();
        let named = declared
            .iter()
            .any(|d| d.start <= hit.span.start && hit.span.end <= d.end);
        if config.ordinary.contains(term) && !named {
            continue;
        }
        let line_start = text[..hit.span.start].rfind('\n').map_or(0, |i| i + 1);
        let line_end = text[hit.span.start..]
            .find('\n')
            .map_or(text.len(), |i| hit.span.start + i);
        if let Some(k) = config.allow.find(path, &text[line_start..line_end]) {
            out.used.insert(k);
            continue;
        }
        let line = lexicon::line_of(text, hit.span.start);
        out.findings.push(finding(path, line, term));
    }
    out
}

/// The model-name scan of the file at `path` holding `bytes`: its path at
/// line 0, then its text. A file that is not UTF-8 is a finding.
pub fn names_in(config: &Config, path: &str, bytes: &[u8]) -> Vec<Finding> {
    let mut out: Vec<Finding> = names::scan(&config.names, path, path)
        .into_iter()
        .map(|f| Finding { line: 0, ..f })
        .collect();
    match std::str::from_utf8(bytes) {
        Ok(text) => out.extend(names::scan(&config.names, path, text)),
        Err(_) => out.push(finding(path, 0, "not UTF-8")),
    }
    out
}

/// The commit scan: every message on `input` (as `git log
/// --format='%H%n%B%x00'` writes them), without its attribution trailer
/// (`ATTRIBUTION`), through the
/// leak scan as prose and the model-name scan. A finding's path is
/// `commit <id>`, or `commit <n>` for the n-th message when the input
/// names no id; its line counts from the message's first line. Findings
/// come in message order, then by line.
pub fn commits(config: &Config, input: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for (k, message) in commits::messages(input).iter().enumerate() {
        let path = match &message.id {
            Some(id) => format!("commit {id}"),
            None => format!("commit {}", k + 1),
        };
        let masked = mask_code_spans(&message.text);
        let mut found = names::scan(&config.names, &path, &message.text);
        for hit in config.matcher.hits(&masked) {
            if !config.ordinary.contains(hit.term.text()) {
                let line = lexicon::line_of(&message.text, hit.span.start);
                found.push(finding(&path, line, hit.term.text()));
            }
        }
        found.sort();
        out.extend(found);
    }
    out
}

/// The byte ranges of the names that `text`, at `path`, declares: where an
/// ordinary word is refused. Markdown headings; Rust items, fields and
/// variants; TOML and JSON keys. Other files declare none in their text.
pub fn declared(path: &str, text: &str) -> Vec<Range<usize>> {
    declared::spans(path, text)
}

pub(crate) fn finding(path: &str, line: u32, what: &str) -> Finding {
    Finding {
        path: path.to_owned(),
        line,
        what: what.to_owned(),
    }
}

/// What a run reads: the repository at `root`, commit messages for the
/// commit check, and Cargo for the checks that read the workspace's
/// dependencies.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// The repository root.
    pub root: &'a Path,
    /// Commit messages, as `commits` reads them; none skips that check.
    pub messages: Option<&'a str>,
    /// Cargo, run in the workspace; none skips the dependency check and
    /// the purity check's reading of `cargo tree`.
    pub cargo: Option<&'a dyn Cargo>,
}

/// Every check in `Check::ALL`.
pub fn run(input: Input<'_>) -> Result<Vec<Finding>, ScanError> {
    run_checks(&Check::ALL, input)
}

/// Every check but `check`: the removal seam (foundation 2.5).
pub fn run_without(check: Check, input: Input<'_>) -> Result<Vec<Finding>, ScanError> {
    let checks: Vec<Check> = Check::ALL.into_iter().filter(|&c| c != check).collect();
    run_checks(&checks, input)
}

/// What a kept file's matching bytes pass in the word-to-prime check: the
/// findings that it does not read as text or as its format.
const UNREAD: [&str; 3] = ["not UTF-8", "not JSON", "not TOML"];

/// The kept list of the repository at `root`: `scan/kept.toml`, or none
/// kept where the file is absent.
fn kept_list(root: &Path) -> Result<Kept, ScanError> {
    match fs::read(root.join(KEPT)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Kept::default()),
        Err(_) => Err(ScanError::Read {
            path: KEPT.to_owned(),
        }),
        Ok(bytes) => {
            let text = String::from_utf8(bytes).map_err(|_| ScanError::Read {
                path: KEPT.to_owned(),
            })?;
            lists::kept(&text)
        }
    }
}

/// The workspace's crates under `crates/`, by folder name: those the
/// files list with a `crates/<name>/Cargo.toml`.
fn crate_names(paths: &[String]) -> Vec<&str> {
    paths
        .iter()
        .filter_map(|p| p.strip_prefix("crates/")?.strip_suffix("/Cargo.toml"))
        .filter(|name| !name.contains('/'))
        .collect()
}

/// The purity findings of the file at `path`, holding `text`, in one of
/// `crates`: for a pure crate's source, the names it may not hold; for a
/// pure crate's root, the lints it must deny; for any other crate's root,
/// the float lint, unless `policy` lets that crate use floats; and for
/// every source, the lint levels that would loosen those. A root is
/// `src/lib.rs` or `src/main.rs`.
fn purity_of(crates: &[&str], policy: &DepPolicy, path: &str, text: &str) -> Vec<Finding> {
    let Some((name, rest)) = path.strip_prefix("crates/").and_then(|p| p.split_once('/')) else {
        return Vec::new();
    };
    if !crates.contains(&name) || !path.ends_with(".rs") {
        return Vec::new();
    }
    let pure = policy.pure.contains(&name);
    let mut out = Vec::new();
    if pure && rest.starts_with("src/") && !purity::in_adapter(path) {
        out.extend(source(path, text));
    }
    if rest.starts_with("src/") {
        let rule = if !pure {
            (!policy.floats.contains(&name)).then_some(Levels::Floats)
        } else if purity::in_adapter(path) {
            Some(Levels::Adapter)
        } else {
            Some(Levels::Pure)
        };
        if let Some(rule) = rule {
            out.extend(levels(path, text, rule));
        }
    }
    if rest == "src/lib.rs" || rest == "src/main.rs" {
        if pure {
            out.extend(crate_root(path, text, &PURE_LINTS));
        } else if !policy.floats.contains(&name) {
            out.extend(crate_root(path, text, &[FLOAT_LINT]));
        }
    }
    out
}

/// The given checks. Findings come file by file in path order, each
/// file's sorted and each once; then allow entries that no hit used, a
/// finding only when the leak check runs, since only a run over every file
/// can tell; then kept entries whose file is not there; then the purity
/// check's findings about whole crates (a
/// missing root or `clippy.toml`, and `cargo tree`), then the dependency
/// rules', each sorted; then the commit messages in input order.
pub fn run_checks(checks: &[Check], input: Input<'_>) -> Result<Vec<Finding>, ScanError> {
    let has = |c: Check| checks.contains(&c);
    let config = if has(Check::Leak) || has(Check::Names) || has(Check::Commits) {
        Some(Config::load(input.root)?)
    } else {
        None
    };
    let reads_files = [
        Check::Leak,
        Check::Names,
        Check::Primes,
        Check::Purity,
        Check::Deletes,
        Check::Rules,
    ]
    .into_iter()
    .any(has);
    let paths = if reads_files {
        files(input.root)?
    } else {
        Vec::new()
    };
    let policy = DepPolicy::REPOSITORY;
    let crates = crate_names(&paths);
    let pure: Vec<&str> = crates
        .iter()
        .copied()
        .filter(|c| policy.pure.contains(c))
        .collect();
    let lattice = lattice_primes();
    let reads_kept = has(Check::Leak) || has(Check::Names) || has(Check::Primes);
    let kept = if reads_kept {
        kept_list(input.root)?
    } else {
        Kept::default()
    };
    let mut out = Vec::new();
    let mut used = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for path in &paths {
        let bytes =
            fs::read(input.root.join(path)).map_err(|_| ScanError::Read { path: path.clone() })?;
        let mut found = Vec::new();
        // A kept file at the bytes it is kept at: its path's names and the
        // findings that it does not read as text or as its format pass.
        let pin = kept.find(path).filter(|_| reads_kept);
        let as_kept = pin.is_some_and(|k| {
            let digest: [u8; 32] = Sha256::digest(&bytes).into();
            digest == kept.entries()[k].sha256
        });
        if let Some(k) = pin {
            seen.insert(k);
            if !as_kept {
                found.push(finding(path, 0, "not as kept"));
            }
        }
        if let Some(config) = &config {
            if has(Check::Leak) {
                let mut scanned = leak(config, path, &bytes);
                if as_kept {
                    scanned.findings.retain(|f| f.line != 0);
                }
                found.extend(scanned.findings);
                used.extend(scanned.used);
            }
            if has(Check::Names) {
                let mut named = names_in(config, path, &bytes);
                if as_kept {
                    named.retain(|f| f.what != UNREAD[0]);
                }
                found.extend(named);
            }
        }
        if has(Check::Primes) {
            let mut tables = primes(path, &bytes, &lattice);
            if as_kept {
                tables.retain(|f| !UNREAD.contains(&f.what.as_str()));
            }
            found.extend(tables);
        }
        if has(Check::Rules) {
            found.extend(rules(path, &bytes));
        }
        let reads_rust = has(Check::Deletes) || has(Check::Purity);
        match std::str::from_utf8(&bytes) {
            Ok(text) => {
                if has(Check::Deletes) {
                    found.extend(deletes(path, text));
                }
                if has(Check::Purity) {
                    found.extend(purity_of(&crates, &policy, path, text));
                }
            }
            Err(_) if reads_rust && path.ends_with(".rs") => {
                found.push(finding(path, 0, "not UTF-8"));
            }
            Err(_) => {}
        }
        found.sort();
        found.dedup();
        out.extend(found);
    }
    if let (Some(config), true) = (&config, has(Check::Leak)) {
        for (k, entry) in config.allow.entries().iter().enumerate() {
            if !used.contains(&k) {
                out.push(finding(ALLOW, entry.at, "unused allow entry"));
            }
        }
    }
    if reads_kept {
        for (k, entry) in kept.entries().iter().enumerate() {
            if !seen.contains(&k) {
                out.push(finding(KEPT, entry.at, "unused kept entry"));
            }
        }
    }
    if has(Check::Purity) {
        let mut found = Vec::new();
        for c in &pure {
            for file in [
                format!("crates/{c}/clippy.toml"),
                format!("crates/{c}/src/lib.rs"),
            ] {
                if !paths.contains(&file) {
                    found.push(finding(&file, 0, "missing"));
                }
            }
            if let Some(cargo) = input.cargo {
                let manifest = format!("crates/{c}/Cargo.toml");
                found.extend(tree(&manifest, c, &cargo.tree(c)?, &policy)?);
            }
        }
        found.sort();
        out.extend(found);
    }
    if let (Some(cargo), true) = (input.cargo, has(Check::Deps)) {
        out.extend(deps(&cargo.metadata()?, &policy)?);
    }
    if let (Some(config), Some(messages), true) = (&config, input.messages, has(Check::Commits)) {
        out.extend(commits(config, messages));
    }
    Ok(out)
}
