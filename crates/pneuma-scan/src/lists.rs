//! The scan's reviewed lists under `scan/` (`docs/contracts/scan.md`,
//! section 4): allowed lines, ordinary words, hashed model names and kept
//! files.

use std::collections::BTreeSet;

use serde::Deserialize;
use toml::Spanned;

use crate::lexicon::{line_of, Lexicon};
use crate::ScanError;

/// The allow list, relative to the repository root.
pub const ALLOW: &str = "scan/allow.toml";
/// The ordinary words, relative to the repository root.
pub const ORDINARY: &str = "scan/ordinary.toml";
/// The hashed model names, relative to the repository root.
pub const NAMES: &str = "scan/names.toml";
/// The files kept byte for byte, relative to the repository root.
pub const KEPT: &str = "scan/kept.toml";

/// One allowed line: a path, a literal piece of the line, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllowEntry {
    /// The repository-relative path the entry covers.
    pub path: String,
    /// Text the allowed line contains.
    pub line: String,
    /// Why the line may hold an internal term.
    pub reason: String,
    /// Where the entry starts in `scan/allow.toml`.
    pub at: u32,
}

/// The allow list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Allow {
    entries: Vec<AllowEntry>,
}

impl Allow {
    /// Every entry, in file order.
    pub fn entries(&self) -> &[AllowEntry] {
        &self.entries
    }

    /// The index of the first entry that allows a hit on `line_text` of
    /// `path`.
    pub fn find(&self, path: &str, line_text: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.path == path && line_text.contains(e.line.as_str()))
    }
}

/// One kept file: a path, the SHA-256 of the bytes it is kept at, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptEntry {
    /// The repository-relative path of the file.
    pub path: String,
    /// The SHA-256 of its bytes.
    pub sha256: [u8; 32],
    /// Why the file is kept as it is.
    pub reason: String,
    /// Where the entry starts in `scan/kept.toml`.
    pub at: u32,
}

/// The files kept byte for byte as they came from elsewhere.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    entries: Vec<KeptEntry>,
}

impl Kept {
    /// Every entry, in file order.
    pub fn entries(&self) -> &[KeptEntry] {
        &self.entries
    }

    /// The index of the entry for `path`, if it is kept.
    pub fn find(&self, path: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.path == path)
    }
}

/// The ordinary words: terms flagged only where pneuma names something.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ordinary {
    words: BTreeSet<String>,
}

impl Ordinary {
    /// Whether `term` is listed.
    pub fn contains(&self, term: &str) -> bool {
        self.words.contains(term)
    }

    /// Every listed word.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        self.words.iter().map(String::as_str)
    }
}

/// The hashed model names: lowercase hex SHA-256 digests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    hashes: BTreeSet<[u8; 32]>,
}

impl Names {
    /// A list of digests, as `scan/names.toml` holds them. Empty is an
    /// error, like an empty lexicon.
    pub fn from_digests(digests: impl IntoIterator<Item = [u8; 32]>) -> Result<Names, ScanError> {
        let hashes: BTreeSet<[u8; 32]> = digests.into_iter().collect();
        if hashes.is_empty() {
            return Err(ScanError::EmptyNames);
        }
        Ok(Names { hashes })
    }

    /// Whether this digest is listed.
    pub fn contains(&self, digest: &[u8; 32]) -> bool {
        self.hashes.contains(digest)
    }

    /// The number of listed digests.
    pub fn len(&self) -> usize {
        self.hashes.len()
    }

    /// Whether the list is empty; never, for a list that loaded.
    pub fn is_empty(&self) -> bool {
        self.hashes.is_empty()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AllowFile {
    #[serde(default)]
    allow: Vec<Spanned<RawAllow>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAllow {
    path: Option<String>,
    line: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OrdinaryFile {
    #[serde(default)]
    word: Vec<Spanned<RawWord>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWord {
    term: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptFile {
    #[serde(default)]
    kept: Vec<Spanned<RawKept>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawKept {
    path: Option<String>,
    sha256: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NamesFile {
    sha256: Vec<Spanned<String>>,
}

fn parse<T: serde::de::DeserializeOwned>(file: &'static str, text: &str) -> Result<T, ScanError> {
    toml::from_str(text).map_err(|e| ScanError::NotReadable {
        file,
        line: e.span().map_or(0, |s| line_of(text, s.start)),
    })
}

/// A field that must be present and hold more than spaces.
fn required(value: Option<String>, missing: ScanError) -> Result<String, ScanError> {
    value.filter(|v| !v.trim().is_empty()).ok_or(missing)
}

/// The allow list in `scan/allow.toml`'s form: `[[allow]]` tables of
/// `path`, `line` and `reason`, each present and not blank.
pub fn allow(text: &str) -> Result<Allow, ScanError> {
    let file: AllowFile = parse(ALLOW, text)?;
    let mut entries = Vec::new();
    for raw in file.allow {
        let at = line_of(text, raw.span().start);
        let raw = raw.into_inner();
        let missing = |field| ScanError::MissingField {
            file: ALLOW,
            line: at,
            field,
        };
        let path = required(raw.path, missing("path"))?;
        let line = required(raw.line, missing("line"))?;
        let reason = required(
            raw.reason,
            ScanError::MissingReason {
                file: ALLOW,
                line: at,
            },
        )?;
        entries.push(AllowEntry {
            path,
            line,
            reason,
            at,
        });
    }
    Ok(Allow { entries })
}

/// The ordinary words in `scan/ordinary.toml`'s form: `[[word]]` tables of
/// `term` and `reason`. Each term must be a term of `lexicon`, listed once,
/// with a reason that is not blank.
pub fn ordinary(text: &str, lexicon: &Lexicon) -> Result<Ordinary, ScanError> {
    let file: OrdinaryFile = parse(ORDINARY, text)?;
    let mut words = BTreeSet::new();
    for raw in file.word {
        let at = line_of(text, raw.span().start);
        let raw = raw.into_inner();
        let missing = ScanError::MissingField {
            file: ORDINARY,
            line: at,
            field: "term",
        };
        let term = required(raw.term, missing)?;
        required(
            raw.reason,
            ScanError::MissingReason {
                file: ORDINARY,
                line: at,
            },
        )?;
        if lexicon.term(&term).is_none() {
            return Err(ScanError::NotATerm { line: at });
        }
        if !words.insert(term) {
            return Err(ScanError::ListedTwice {
                file: ORDINARY,
                line: at,
            });
        }
    }
    Ok(Ordinary { words })
}

/// The hashed model names in `scan/names.toml`'s form: one array,
/// `sha256`, of 64 lowercase hex digits each, none twice, at least one.
pub fn names(text: &str) -> Result<Names, ScanError> {
    let file: NamesFile = parse(NAMES, text)?;
    let mut digests = BTreeSet::new();
    for entry in file.sha256 {
        let at = line_of(text, entry.span().start);
        let digest = from_hex(entry.get_ref()).ok_or(ScanError::NotADigest {
            file: NAMES,
            line: at,
        })?;
        if !digests.insert(digest) {
            return Err(ScanError::ListedTwice {
                file: NAMES,
                line: at,
            });
        }
    }
    Names::from_digests(digests)
}

/// The kept files in `scan/kept.toml`'s form: `[[kept]]` tables of `path`,
/// `sha256` and `reason`, each present and not blank, the digest 64
/// lowercase hex digits, and no path twice.
pub fn kept(text: &str) -> Result<Kept, ScanError> {
    let file: KeptFile = parse(KEPT, text)?;
    let mut entries: Vec<KeptEntry> = Vec::new();
    for raw in file.kept {
        let at = line_of(text, raw.span().start);
        let raw = raw.into_inner();
        let missing = |field| ScanError::MissingField {
            file: KEPT,
            line: at,
            field,
        };
        let path = required(raw.path, missing("path"))?;
        let digest = required(raw.sha256, missing("sha256"))?;
        let sha256 = from_hex(&digest).ok_or(ScanError::NotADigest {
            file: KEPT,
            line: at,
        })?;
        let reason = required(
            raw.reason,
            ScanError::MissingReason {
                file: KEPT,
                line: at,
            },
        )?;
        if entries.iter().any(|e| e.path == path) {
            return Err(ScanError::ListedTwice {
                file: KEPT,
                line: at,
            });
        }
        entries.push(KeptEntry {
            path,
            sha256,
            reason,
            at,
        });
    }
    Ok(Kept { entries })
}

/// 64 lowercase hex digits as 32 bytes.
fn from_hex(text: &str) -> Option<[u8; 32]> {
    let digits = text.as_bytes();
    if digits.len() != 64 {
        return None;
    }
    let value = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let mut out = [0u8; 32];
    for (k, pair) in digits.chunks(2).enumerate() {
        out[k] = value(pair[0])? * 16 + value(pair[1])?;
    }
    Some(out)
}
