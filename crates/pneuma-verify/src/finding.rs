//! The thin verifier's findings, its report and its errors (contract
//! sections 2 and 3).

use std::fmt;

use pneuma_profile::{RecordId, Seq};
use pneuma_state::WrittenFinding;

/// A finding of the thin verifier: foundation 3.3's first eight
/// (`pneuma-verify`), in the order of the contract's table, and
/// `anchor-mismatch`, which step F5.3 reports and the full verifier
/// (F10.3) adds to [`Finding::ALL`] with the rest (contract section 1.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Finding {
    /// CER's verifier reports the line: an edited line, a broken chain, a
    /// segment whose hash differs, a checkpoint that does not hold.
    LogInvalid,
    /// A record breaks the profile: the profile check, a log rule, an item
    /// the fold refuses, or an export's `pneuma.json` that is not the
    /// vault's.
    ProfileInvalid,
    /// A blob opens, but its plaintext does not hash to its record's
    /// `content.hash`.
    HashMismatch,
    /// A blob file whose blob id has no data key, so it cannot be opened.
    DecryptFailed,
    /// No blob file, and no tombstone.
    BlobMissing,
    /// A blob file that does not open as its record's, or more than one.
    BlobAltered,
    /// A code an export carries differs from the walk rule's, or a placed
    /// record's code does not derive.
    CodeMismatch,
    /// A grade event differs from its replay as of the seq its stamp names.
    GradeMismatch,
    /// The anchor file the person keeps does not match the log: another
    /// log id, a signature that does not hold, a log behind it, or a root
    /// its entries do not give.
    AnchorMismatch,
}

impl Finding {
    /// The eight, in the order of the contract's table.
    pub const ALL: [Finding; 8] = [
        Finding::LogInvalid,
        Finding::ProfileInvalid,
        Finding::HashMismatch,
        Finding::DecryptFailed,
        Finding::BlobMissing,
        Finding::BlobAltered,
        Finding::CodeMismatch,
        Finding::GradeMismatch,
    ];

    /// The stable code.
    pub fn code(self) -> &'static str {
        match self {
            Finding::LogInvalid => "log-invalid",
            Finding::ProfileInvalid => "profile-invalid",
            Finding::HashMismatch => "hash-mismatch",
            Finding::DecryptFailed => "decrypt-failed",
            Finding::BlobMissing => "blob-missing",
            Finding::BlobAltered => "blob-altered",
            Finding::CodeMismatch => "code-mismatch",
            Finding::GradeMismatch => "grade-mismatch",
            Finding::AnchorMismatch => "anchor-mismatch",
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// One finding and what it names: the seq, the record and the factor,
/// field or rule (foundation 3.3: "each finding names the record, seq, and
/// the factor or rule"). Ids, seqs, codes and field names only, never
/// record text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    /// The finding.
    pub finding: Finding,
    /// The seq of the line or record, when it names one.
    pub seq: Option<Seq>,
    /// The record's id, or an event's subject key, when it names one.
    pub record: Option<String>,
    /// What it names: CER's finding code, the profile rule or log rule, the
    /// state crate's refusal, a code's name, or the field of a grade event
    /// that differs from its replay.
    pub factor: String,
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.finding)?;
        if let Some(seq) = self.seq {
            write!(f, " at seq {}", seq.0)?;
        }
        if let Some(record) = &self.record {
            write!(f, ", {record}")?;
        }
        write!(f, ": {}", self.factor)
    }
}

/// What a check of a vault or an export found (contract section 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The seq checked up to: the one asked for a vault, the size of an
    /// export.
    pub as_of: Seq,
    /// The findings, sorted by finding, then seq, record and factor.
    pub findings: Vec<Found>,
    /// The records a tombstone names, each reported as erased, never as a
    /// finding.
    pub erased: Vec<RecordId>,
    /// The entries after the newest checkpoint, up to `as_of`: the unsigned
    /// tail, reported as a count, never as a finding (question 24's
    /// default).
    pub unsigned_tail: u64,
    /// How many pneuma records were checked against the profile.
    pub records: u64,
    /// How many written events the fold replayed.
    pub events: u64,
    /// How many codes were recomputed by the walk rule.
    pub codes: u64,
    /// Each graded record's grade as recomputed as of `as_of`, by id.
    pub grades: Vec<(RecordId, String)>,
    /// Written events whose replay differs under a code the full verifier
    /// adds (F10.3): the state crate's `decay-mismatch`,
    /// `demotion-mismatch`, `rule-replay-mismatch` and `rule-set-unshipped`.
    /// Not findings of the thin verifier, but a report that lists any has
    /// not passed.
    pub deferred: Vec<WrittenFinding>,
}

impl Report {
    /// True when nothing was found: no finding and no deferred difference.
    pub fn passed(&self) -> bool {
        self.findings.is_empty() && self.deferred.is_empty()
    }

    /// The findings of one kind.
    pub fn of(&self, finding: Finding) -> impl Iterator<Item = &Found> + '_ {
        self.findings.iter().filter(move |f| f.finding == finding)
    }
}

/// Why no report could be given: the source could not be read at all.
/// Damage to what was read is a finding, never an error.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum VerifyError {
    /// CER could not read the log or the export: its code, never its
    /// detail, which may name a path.
    #[error("store: {0}")]
    Store(&'static str),
    /// The vault could not read a blob folder or its key file: the vault's
    /// code.
    #[error("vault: {0}")]
    Vault(&'static str),
    /// The shipped rule sets or the dictionaries did not load.
    #[error("shipped: {0}")]
    Shipped(&'static str),
    /// The fold refused a call that names no item it could leave out: the
    /// state crate's code.
    #[error("refused: {0}")]
    Refused(String),
}

impl From<evidence_store::StoreError> for VerifyError {
    fn from(e: evidence_store::StoreError) -> VerifyError {
        VerifyError::Store(e.code_str())
    }
}

impl From<pneuma_vault::VaultError> for VerifyError {
    fn from(e: pneuma_vault::VaultError) -> VerifyError {
        VerifyError::Vault(e.code())
    }
}
