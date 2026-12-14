//! The two checks (contract sections 4 to 8): a vault as of a seq, and an
//! export, each read line by line, checked by CER's verifier, the profile
//! and its log rules, recomputed by the fold and the walk rule, and for a
//! vault, its blobs.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use evidence_core::canon;
use evidence_core::json::Value;
use evidence_log::{Manifest, Source, StoreReport, VerifyOptions};
use evidence_store::{read_export_dir, verify_log};
use pneuma_profile::{Content, FactLog, Kind, Seq, PROFILE};
use pneuma_vault::{
    check_anchor_file, AnchorFile, AnchorVerdict, BlobDetail, Ledger, RecordCodes, Vault,
    VaultError, EXPORT_FILE,
};

use crate::finding::{Finding, Found, Report, VerifyError};
use crate::logrules::log_rules;
use crate::read::Read;
use crate::recompute::{dictionaries, grades, placed_codes, recompute};

/// How many lines the verifier asks a log for at a time.
const CHUNK: usize = 1024;

/// How many of CER's findings a check keeps: all of them.
const CER_OPTIONS: VerifyOptions = VerifyOptions {
    max_findings: usize::MAX,
    source: Source::Store,
};

/// Check a vault as of seq `as_of` (contract section 7): CER's verifier
/// over its log, then every line up to `as_of` against the profile and its
/// log rules, every blob record's blob, every written event replayed, and
/// every placed record's codes derived. Erased records and the unsigned
/// tail are reported, never as findings. An error only when the log or a
/// blob folder cannot be read at all.
pub fn verify_vault<L: Ledger>(v: &Vault<L>, as_of: Seq) -> Result<Report, VerifyError> {
    check_vault(v, as_of, None, None)
}

/// [`verify_vault`] with one check left out: the removal seam (contract
/// section 9). Its findings are not reported, and nothing else changes.
pub fn verify_vault_without<L: Ledger>(
    v: &Vault<L>,
    as_of: Seq,
    check: Finding,
) -> Result<Report, VerifyError> {
    check_vault(v, as_of, None, Some(check))
}

/// [`verify_vault`], and the anchor file the person keeps checked against
/// the vault's log (contract section 1.4): a log id, a signature, a size
/// or a root that does not match is `anchor-mismatch` at the anchor's
/// size, naming which. A log grown past the anchor passes when the
/// consistency proof holds.
pub fn verify_vault_anchored<L: Ledger>(
    v: &Vault<L>,
    as_of: Seq,
    anchor: &AnchorFile,
) -> Result<Report, VerifyError> {
    check_vault(v, as_of, Some(anchor), None)
}

/// [`verify_vault_anchored`] with one check left out.
pub fn verify_vault_anchored_without<L: Ledger>(
    v: &Vault<L>,
    as_of: Seq,
    anchor: &AnchorFile,
    check: Finding,
) -> Result<Report, VerifyError> {
    check_vault(v, as_of, Some(anchor), Some(check))
}

/// Check an export in `dir` (contract section 8) with no keys: CER's
/// verifier over its manifest and segments, then every line against the
/// profile and its log rules, every written event replayed, and the codes
/// and rule-set records of its `pneuma.json` against those the lines give.
/// Its blobs are not exported, so none is checked. An error only when
/// `dir` holds no export CER can read (`store: S_NOT_A_STORE`).
pub fn verify_export(dir: &Path) -> Result<Report, VerifyError> {
    check_export(dir, None)
}

/// [`verify_export`] with one check left out: the removal seam.
pub fn verify_export_without(dir: &Path, check: Finding) -> Result<Report, VerifyError> {
    check_export(dir, Some(check))
}

fn check_vault<L: Ledger>(
    v: &Vault<L>,
    as_of: Seq,
    anchor: Option<&AnchorFile>,
    without: Option<Finding>,
) -> Result<Report, VerifyError> {
    let log = v.log();
    let at = as_of.0.min(log.head()?.seq);
    let mut lines = Vec::new();
    // Walked by a range, so no step can stall.
    for from in (1..=at).step_by(CHUNK) {
        lines.extend(log.lines(from, CHUNK)?.into_iter().map(|(_, line)| line));
    }
    let mut read = Read::lines(lines.iter().map(String::as_bytes), at);
    let mut found = cer_findings(&verify_log(log, CER_OPTIONS)?, at);
    // A blob erased after `as_of` is listed as erased (reading 3): its
    // tombstone is past the lines read, so the vault's state names it.
    let mut later = Vec::new();
    for item in read.facts.upto(Seq(at)) {
        if !matches!(item.record.content, Content::Blob { .. }) {
            continue;
        }
        let finding = match v.blob_detail(&item.id) {
            Ok(BlobDetail::Erased) => {
                later.push(item.id.clone());
                None
            }
            Ok(detail) => blob_finding(detail),
            Err(VaultError::UnknownRecord) => None,
            Err(e) => return Err(e.into()),
        };
        found.extend(finding.map(|finding| Found {
            finding,
            seq: Some(item.seq),
            record: Some(item.id.to_string()),
            factor: "blob".to_string(),
        }));
    }
    read.erased.extend(later);
    if let Some(a) = anchor {
        if let AnchorVerdict::Mismatch(m) = check_anchor_file(log, a) {
            found.push(Found {
                finding: Finding::AnchorMismatch,
                seq: Some(Seq(a.size)),
                record: None,
                factor: m.code().to_string(),
            });
        }
    }
    report(read, at, found, without, |_| Vec::new())
}

/// The finding a blob's detail gives, if any (contract, reading 4).
fn blob_finding(detail: BlobDetail) -> Option<Finding> {
    match detail {
        BlobDetail::Live | BlobDetail::Erased => None,
        BlobDetail::NoFile => Some(Finding::BlobMissing),
        BlobDetail::NoKey => Some(Finding::DecryptFailed),
        BlobDetail::Unopened | BlobDetail::Several => Some(Finding::BlobAltered),
        BlobDetail::OtherContent => Some(Finding::HashMismatch),
    }
}

fn check_export(dir: &Path, without: Option<Finding>) -> Result<Report, VerifyError> {
    let bytes = read_export_dir(dir)?;
    let cer = evidence_log::verify_export(&bytes.manifest, &bytes.segment_slices(), CER_OPTIONS);
    let lines: Vec<&[u8]> = bytes
        .segments
        .iter()
        .flat_map(|s| s.split(|&b| b == b'\n'))
        .filter(|l| !l.is_empty())
        .collect();
    // Read up to the manifest's size, or, when CER refuses the manifest,
    // every line, and then the last seq read is the seq checked.
    let size = Manifest::parse(&bytes.manifest).ok().map(|m| m.size);
    let read = Read::lines(lines, size.unwrap_or(u64::MAX));
    let at = size.unwrap_or_else(|| read.received.keys().next_back().copied().unwrap_or(0));
    let found = cer_findings(&cer, at);
    let pneuma = side_file(&dir.join(EXPORT_FILE));
    report(read, at, found, without, |r| side_findings(pneuma, r))
}

/// What a check of a log's lines gives, with the findings found already
/// and those of an export's `pneuma.json`, which `side` gives from the
/// read and the codes recomputed.
fn report(
    read: Read,
    at: u64,
    mut found: Vec<Found>,
    without: Option<Finding>,
    side: impl FnOnce(&Side) -> Vec<Found>,
) -> Result<Report, VerifyError> {
    found.extend(read.broken.iter().cloned());
    found.extend(log_rules(&read.facts, &read.received));
    let recomputed = recompute(&read.facts, Seq(at))?;
    found.extend(recomputed.findings);
    let (codes, unplaced) = placed_codes(&recomputed.state, dictionaries()?);
    found.extend(unplaced);
    let rules = read
        .facts
        .upto(Seq(at))
        .iter()
        .filter(|i| i.record.kind == Kind::Rules)
        .map(|i| {
            let field = |name: &str| {
                let data = i.record.data.get(name);
                data.and_then(|d| d.as_text()).unwrap_or("").to_string()
            };
            (
                i.id.to_string(),
                i.seq.0.to_string(),
                field("set"),
                field("hash"),
            )
        })
        .collect();
    found.extend(side(&Side {
        size: at,
        codes: &codes,
        rules,
    }));
    found.retain(|f| Some(f.finding) != without);
    found.sort();
    found.dedup();
    Ok(Report {
        as_of: Seq(at),
        findings: found,
        erased: read.erased.into_iter().collect(),
        unsigned_tail: at.saturating_sub(read.covered),
        records: read.records,
        events: recomputed.events,
        codes: codes.values().map(|c| c.len() as u64).sum(),
        grades: grades(&recomputed.state),
        deferred: recomputed.deferred,
    })
}

/// CER's findings at seqs up to `at`, and those that name no seq, each
/// `log-invalid` naming CER's code and the line's ref.
fn cer_findings(report: &StoreReport, at: u64) -> Vec<Found> {
    report
        .findings
        .iter()
        .filter(|f| f.seq.is_none_or(|s| s <= at))
        .map(|f| Found {
            finding: Finding::LogInvalid,
            seq: f.seq.map(Seq),
            record: f.reference.clone().or_else(|| f.file.clone()),
            factor: f.code.as_str().to_string(),
        })
        .collect()
}

/// What an export's `pneuma.json` is checked against: the export's size,
/// the codes recomputed, and each rule-set record as `(record, seq, set,
/// hash)`.
struct Side<'a> {
    size: u64,
    codes: &'a RecordCodes,
    rules: Vec<(String, String, String, String)>,
}

/// An export's `pneuma.json`, read only when it is a regular file and only
/// up to the size it reports, as CER reads an export's files; None when it
/// is not there or cannot be read so.
fn side_file(path: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(meta.len().saturating_add(1))
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 == meta.len()).then_some(bytes)
}

/// The findings of an export's `pneuma.json` (contract section 8.2): a
/// file that is missing, not canonical JSON, or not the vault's layout, or
/// whose profile, size or rule-set records are not the export's, is
/// `profile-invalid` naming the member; each record whose codes differ
/// from those recomputed, or that one side has and the other lacks, is
/// `code-mismatch` naming the first code name that differs.
fn side_findings(bytes: Option<Vec<u8>>, side: &Side) -> Vec<Found> {
    let broken = |member: &str| {
        vec![Found {
            finding: Finding::ProfileInvalid,
            seq: None,
            record: None,
            factor: format!("{EXPORT_FILE}{member}"),
        }]
    };
    let Some(value) = bytes.and_then(|b| {
        let v = evidence_core::json::parse(&b).ok()?;
        (canon::canonicalize(&v).as_bytes() == b.as_slice()).then_some(v)
    }) else {
        return broken("");
    };
    let names: Vec<&str> = value
        .as_object()
        .unwrap_or_default()
        .iter()
        .map(|(n, _)| n.as_str())
        .collect();
    if names != ["codes", "profile", "rules", "size"] {
        return broken("");
    }
    let text = |v: Option<&Value>| v.and_then(Value::as_str).map(str::to_string);
    if text(value.get("profile")).as_deref() != Some(PROFILE) {
        return broken(".profile");
    }
    if text(value.get("size")) != Some(side.size.to_string()) {
        return broken(".size");
    }
    let rules: Option<Vec<(String, String, String, String)>> = value
        .get("rules")
        .and_then(Value::as_array)
        .and_then(|list| {
            list.iter()
                .map(|r| {
                    Some((
                        text(r.get("record"))?,
                        text(r.get("seq"))?,
                        text(r.get("set"))?,
                        text(r.get("hash"))?,
                    ))
                })
                .collect()
        });
    if rules.as_ref() != Some(&side.rules) {
        return broken(".rules");
    }
    let Some(written) = written_codes(value.get("codes")) else {
        return broken(".codes");
    };
    code_findings(&written, side.codes)
}

/// The codes `pneuma.json` holds, by record and name, when each entry is
/// `{codes: {name: code}, record}` with string codes; None otherwise.
fn written_codes(codes: Option<&Value>) -> Option<BTreeMap<String, BTreeMap<String, String>>> {
    let mut out = BTreeMap::new();
    for entry in codes?.as_array()? {
        let record = entry.get("record")?.as_str()?.to_string();
        let named = entry
            .get("codes")?
            .as_object()?
            .iter()
            .map(|(n, c)| Some((n.clone(), c.as_str()?.to_string())))
            .collect::<Option<BTreeMap<String, String>>>()?;
        out.insert(record, named);
    }
    Some(out)
}

/// Each record whose written codes differ from those recomputed, naming
/// the first code name that differs: one side's name the other lacks, or
/// a name whose code differs.
fn code_findings(
    written: &BTreeMap<String, BTreeMap<String, String>>,
    recomputed: &RecordCodes,
) -> Vec<Found> {
    let recomputed: BTreeMap<String, &BTreeMap<String, String>> = recomputed
        .iter()
        .map(|(id, c)| (id.to_string(), c))
        .collect();
    let empty = BTreeMap::new();
    let records: BTreeSet<&String> = written.keys().chain(recomputed.keys()).collect();
    records
        .into_iter()
        .filter_map(|record| {
            let w = written.get(record).unwrap_or(&empty);
            let r = recomputed.get(record).copied().unwrap_or(&empty);
            let names: BTreeSet<&String> = w.keys().chain(r.keys()).collect();
            let first = names.into_iter().find(|n| w.get(*n) != r.get(*n))?;
            Some(Found {
                finding: Finding::CodeMismatch,
                seq: None,
                record: Some(record.clone()),
                factor: first.clone(),
            })
        })
        .collect()
}
