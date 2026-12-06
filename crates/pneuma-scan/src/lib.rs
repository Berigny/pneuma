//! The checks design sections 2, 3 and 10 ask CI to make, as one library
//! and binary so local runs match CI. See `docs/contracts/scan.md` and
//! foundation section 3.3.
//!
//! This step holds three of them:
//!
//! - **Leak.** The internal terms of design section 2, read from the design
//!   at run time, in every file outside section 2 and code spans. Terms
//!   that are also ordinary words (`scan/ordinary.toml`) are refused only
//!   where pneuma names something. Lines in `scan/allow.toml` pass, each
//!   with a reason.
//! - **Names.** Model names, matched by the SHA-256 of each lowercased word
//!   and pair of adjacent words against `scan/names.toml`, which holds only
//!   the hashes.
//! - **Commits.** Both, over commit messages, without their trailer.
//!
//! A finding gives a path, a line and the term, never the line's text.

#![deny(clippy::float_arithmetic)]

mod commits;
mod declared;
mod files;
mod lexicon;
mod lists;
mod matcher;
mod names;

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::ops::Range;
use std::path::Path;

pub use files::files;
pub use lexicon::{lexicon, section_two, Lexicon, Term, DESIGN};
pub use lists::{
    allow, names, ordinary, Allow, AllowEntry, Names, Ordinary, ALLOW, NAMES, ORDINARY,
};
pub use names::digest;

use matcher::{mask_code_spans, Matcher};

/// The checks of this crate, each one part a run can leave out
/// (`run_without`). Foundation step F0.4 adds the dependency, purity,
/// word-to-prime and delete checks, and F1 the rule-set check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Check {
    /// Internal terms in the repository's files.
    Leak,
    /// Model names in the repository's files.
    Names,
    /// Internal terms and model names in commit messages.
    Commits,
}

impl Check {
    /// Every check, in the order a run makes them.
    pub const ALL: [Check; 3] = [Check::Leak, Check::Names, Check::Commits];

    /// The check's fixed kebab-case code.
    pub fn code(self) -> &'static str {
        match self {
            Check::Leak => "leak",
            Check::Names => "names",
            Check::Commits => "commits",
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
    /// else failed, such as `not UTF-8` or `unused allow entry`.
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
    /// A names entry that is not 64 lowercase hex digits.
    #[error("not-a-digest: {NAMES} line {line}")]
    NotADigest { line: u32 },
    /// A names list with no digest.
    #[error("empty-names: {NAMES} lists no digest")]
    EmptyNames,
    /// A file or folder that could not be read.
    #[error("read: {path}")]
    Read { path: String },
    /// Git could not list the checkout's files.
    #[error("git: could not list the checkout's files")]
    Git,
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
/// text, outside code spans and, in the design, outside section 2, is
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
/// --format='%H%n%B%x00'` writes them), without its trailer, through the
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

fn finding(path: &str, line: u32, what: &str) -> Finding {
    Finding {
        path: path.to_owned(),
        line,
        what: what.to_owned(),
    }
}

/// What a run reads: the repository at `root`, and commit messages for the
/// commit check.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// The repository root.
    pub root: &'a Path,
    /// Commit messages, as `commits` reads them; none skips that check.
    pub messages: Option<&'a str>,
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

/// The given checks. Findings come file by file in path order, each
/// file's by line and each once; then allow entries that no hit used, a
/// finding only when the leak check runs, since only a run over every file
/// can tell; then the commit messages in input order.
pub fn run_checks(checks: &[Check], input: Input<'_>) -> Result<Vec<Finding>, ScanError> {
    let config = Config::load(input.root)?;
    let has = |c: Check| checks.contains(&c);
    let mut out = Vec::new();
    if has(Check::Leak) || has(Check::Names) {
        let mut used = BTreeSet::new();
        for path in files(input.root)? {
            let bytes = fs::read(input.root.join(&path))
                .map_err(|_| ScanError::Read { path: path.clone() })?;
            let mut found = Vec::new();
            if has(Check::Leak) {
                let scanned = leak(&config, &path, &bytes);
                found.extend(scanned.findings);
                used.extend(scanned.used);
            }
            if has(Check::Names) {
                found.extend(names_in(&config, &path, &bytes));
            }
            found.sort();
            found.dedup();
            out.extend(found);
        }
        if has(Check::Leak) {
            for (k, entry) in config.allow.entries().iter().enumerate() {
                if !used.contains(&k) {
                    out.push(finding(ALLOW, entry.at, "unused allow entry"));
                }
            }
        }
    }
    if has(Check::Commits) {
        if let Some(messages) = input.messages {
            out.extend(commits(&config, messages));
        }
    }
    Ok(out)
}
