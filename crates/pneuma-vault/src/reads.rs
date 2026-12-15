//! The vault's reads (contract sections 9 to 12): the log read into memory
//! at open and after each batch (the idempotency map, the open-time check's
//! verdicts and the fact log), the lookup of idempotency keys, a record's
//! blob and its state, the check of a hit, and export through CER.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use evidence_core::canon;
use evidence_core::json::Value;
use evidence_log::{Entry, Manifest};
use evidence_store::{Receipt, DEFAULT_SEGMENT_SIZE};
use pneuma_profile::{
    check_profile, idem_key, Content, Data, FactLog, IdemParts, Kind, LogItem, MemFactLog, Record,
    RecordId, Seq,
};
use zeroize::Zeroizing;

use crate::blob::{open_blob, witness_hash, BlobId, BlobPlain, IdemKey, WITNESS_LEN};
use crate::durable::{read_if_any, write_file};
use crate::erasure::kept_of;
use crate::error::VaultError;
use crate::hits::{Hits, OpenCheck};
use crate::idem::{IdemMap, IDEM_FILE};
use crate::key::Key;
use crate::keyfile::KeyFile;
use crate::ledger::Ledger;
use crate::vault::{blob_folder, Vault};

/// How many lines the vault asks its log for at a time.
const CHUNK: usize = 1024;

/// The file an export holds beside CER's: the codes and the rule-set
/// records (contract section 12).
pub const EXPORT_FILE: &str = "pneuma.json";

/// 2^1024, which every code is below (design 3), in decimal.
const CODE_LIMIT: &str = "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216";

/// A record's blob, as the vault finds it (foundation 3.3, "Reads").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobState {
    /// It opens under its data key and hashes to its record's
    /// `content.hash`.
    Live,
    /// A tombstone names its record.
    Erased,
    /// No blob file, or no data key for it.
    Missing,
    /// A blob file that does not open as its record's, whose plaintext is
    /// not its record's content, or more than one blob file.
    Altered,
}

/// Why a blob is in its state, finer than [`BlobState`]: what the verifier
/// names (contract section 10.2; `docs/contracts/verify.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobDetail {
    /// It opens under its data key and hashes to its record's
    /// `content.hash`.
    Live,
    /// A tombstone names its record.
    Erased,
    /// No folder, or no blob file in it.
    NoFile,
    /// One blob file, whose blob id has no data key in the key file.
    NoKey,
    /// More than one blob file.
    Several,
    /// The one blob file does not open as its record's under its data key.
    Unopened,
    /// It opens, but its plaintext does not hash to its record's
    /// `content.hash`.
    OtherContent,
}

impl BlobDetail {
    /// The state it is a case of.
    pub fn state(self) -> BlobState {
        match self {
            BlobDetail::Live => BlobState::Live,
            BlobDetail::Erased => BlobState::Erased,
            BlobDetail::NoFile | BlobDetail::NoKey => BlobState::Missing,
            BlobDetail::Several | BlobDetail::Unopened | BlobDetail::OtherContent => {
                BlobState::Altered
            }
        }
    }
}

/// A blob's state and, when it is live, its redacted bytes, cleared when
/// dropped.
pub type OpenedBlob = (BlobState, Option<Zeroizing<Vec<u8>>>);

/// What the check of one hit found (contract section 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitCheck {
    /// Its entry was verified at open or along the chain after, its
    /// object's stored bytes hash to the id that entry names, and its
    /// blob, if it has one, is live.
    Verified,
    /// Its entry is not verified: the stored entries do not give the
    /// checkpoint's signed root, or the chain broke before it.
    Unverified,
    /// Its object's stored bytes do not hash to its id.
    ObjectAltered,
    /// Its blob is not live.
    Blob(BlobState),
}

/// Each record's codes by name, as coordinate/0 decimal strings, that an
/// export carries (contract section 12). The vault derives no code: its
/// caller passes them.
pub type RecordCodes = BTreeMap<RecordId, BTreeMap<String, String>>;

/// What an export wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportInfo {
    /// CER's manifest.
    pub manifest: Manifest,
    /// How many records' codes `pneuma.json` holds.
    pub codes: usize,
    /// How many rule-set records it lists.
    pub rules: usize,
}

impl<L: Ledger> Vault<L> {
    /// Read the log into memory at start-up (contract section 9.3): the
    /// map's file, when it opens under the snapshot key at a seq the log
    /// has reached, then the open-time check, then every line.
    pub(crate) fn load(&mut self) -> Result<(), VaultError> {
        let head = self.log.head()?.seq;
        self.map = match read_if_any(&self.dir.join(IDEM_FILE))? {
            Some(file) => IdemMap::open(&file, &self.keys.snapshot)
                .ok()
                .filter(|map| map.seq <= head)
                .unwrap_or_default(),
            None => IdemMap::default(),
        };
        self.hits = Hits::open(&self.log)?;
        self.follow()
    }

    /// Read every line after the last one read: each entry's verdict, each
    /// pneuma record into the fact log, each tombstone, and the rows of
    /// each blob record past the map's seq that it does not hold, from its
    /// blob; then the map is complete through the head.
    pub(crate) fn follow(&mut self) -> Result<(), VaultError> {
        let head = self.log.head()?;
        // Walked by a range, so no step can stall.
        for from in (self.next..=head.seq).step_by(CHUNK) {
            for (seq, text) in self.log.lines(from, CHUNK)? {
                self.read_line(seq, &text)?;
            }
        }
        self.next = head.seq + 1;
        self.hits.end(&head);
        self.map.seq = head.seq;
        Ok(())
    }

    fn read_line(&mut self, seq: u64, text: &str) -> Result<(), VaultError> {
        let (entry, body) = split_line(text);
        let entry = entry.and_then(|e| Entry::parse(e.as_bytes()).ok());
        self.hits.push(seq, entry.as_ref(), self.log.log_id());
        let Some(entry) = entry else {
            self.hits.lose();
            return Ok(());
        };
        if entry.kind != evidence_log::Kind::Object {
            return Ok(());
        }
        // An object whose stored bytes are missing or do not hash to its
        // ref is damage; one CER accepts that is not a pneuma record (the
        // log's genesis) is not.
        let Some(value) = body.and_then(|body| cer_object(body.as_bytes(), &entry.reference))
        else {
            self.hits.lose();
            return Ok(());
        };
        let Ok(record) = check_profile(&value) else {
            return Ok(());
        };
        let (Some(id), Ok(received_at)) = (
            RecordId::parse(&entry.reference),
            evidence_core::time::parse(&entry.received_at),
        ) else {
            return Ok(());
        };
        if record.kind == Kind::Erasure {
            // A tombstone: its record is erased, and the map keeps only
            // the key it names as kept, as an erased row (section 15.5).
            // A map sealed after the tombstone holds that already, and
            // erasing its rows again changes nothing.
            if let Some(erased) = RecordId::parse(&record.subject.key) {
                self.map.erase(&erased, kept_of(&record));
                self.erased.insert(erased);
            }
        }
        if let Content::Blob { hash } = &record.content {
            if seq > self.map.seq && !self.map.holds(&id) {
                if let (BlobDetail::Live, Some(plain)) =
                    read_blob(&self.dir, &self.keys, &self.erased, &id, hash)?
                {
                    self.map.add(&id, &plain);
                }
            }
        }
        // A record the fact log refuses (a time before the last, which
        // only damage gives) is left out of it, as one that does not hash
        // to its entry's id is.
        let _ = self.facts.push(LogItem {
            seq: Seq(seq),
            received_at,
            id,
            record,
        });
        Ok(())
    }

    /// The fact log: every pneuma record the log holds whose object hashes
    /// to its entry's id, with its seq and `received_at` (contract section
    /// 10). Kept in memory and read on as each batch lands.
    pub fn facts(&self) -> &MemFactLog {
        &self.facts
    }

    /// What the open-time check found.
    pub fn open_check(&self) -> &OpenCheck {
        &self.hits.check
    }

    /// The key file's term key, under which recall keys its term ids
    /// (contract section 10; foundation 3.3, `pneuma-recall`, "Term ids").
    /// Only recall's index reads it; it is never written anywhere else.
    pub fn term_key(&self) -> &Key {
        &self.keys.term
    }

    /// The receipts of the batch that wrote the record the first held key
    /// names, read back from the log, each with `duplicate: true`, the log
    /// synced first when any lies past the seq it is synced through; None
    /// when no key is held (contract section 9.2). The capturer looks up a
    /// delivery's keys before it seals a blob, and a prompt's key decides
    /// whether the prompt is new.
    pub fn lookup(&self, keys: &[IdemKey]) -> Result<Option<Vec<Receipt>>, VaultError> {
        match keys.iter().find_map(|key| self.map.get(key)) {
            Some(record) => self.synced_batch_of(record).map(Some),
            None => Ok(None),
        }
    }

    /// A live record's keyed witness hash, from the map.
    pub fn witness_of(&self, record: &RecordId) -> Option<[u8; WITNESS_LEN]> {
        self.map.witness(record)
    }

    /// The record the map holds under this idempotency key, if any: the
    /// first written with it (section 9.1). The capturer names a held
    /// prompt by it.
    pub fn holder(&self, key: &IdemKey) -> Option<RecordId> {
        self.map.get(key).cloned()
    }

    /// A capture's idempotency key under the key file's id key (profile
    /// contract, section 9). `record` when the profile refuses its parts.
    pub fn idem_key(&self, parts: &IdemParts<'_>) -> Result<IdemKey, VaultError> {
        let text = idem_key(self.keys.id.as_bytes(), parts).map_err(|_| VaultError::Record)?;
        IdemKey::parse(&text).ok_or(VaultError::Record)
    }

    /// The keyed witness hash of bytes before redaction, under the key
    /// file's witness key: what a blob's plaintext holds, and what a turn
    /// delivered with no event id of its own is keyed by (section 3.1).
    pub fn witness_hash(&self, witness: &[u8]) -> [u8; WITNESS_LEN] {
        witness_hash(&self.keys.witness, witness)
    }

    /// Seal the map to its file, `idem`, under the snapshot key, at the
    /// last seq read (contract section 9.3).
    pub fn seal_map(&mut self) -> Result<(), VaultError> {
        let file = self
            .map
            .seal(&self.keys.snapshot, self.seams.entropy.as_mut())?;
        write_file(&self.dir, IDEM_FILE, &file, self.seams.durable.as_ref())
    }

    /// The receipts of the batch that wrote `record`: every entry with its
    /// `received_at`, which no other batch shares (contract section 8.3).
    pub(crate) fn batch_of(&self, record: &RecordId) -> Result<Vec<Receipt>, VaultError> {
        let held = self
            .log
            .object(record.as_str())?
            .ok_or(VaultError::UnknownRecord)?;
        let at = held.received_at;
        // Walked by ranges, so no step can stall: CER's seqs start at 1,
        // and the head ends the batch.
        let mut first = held.seq;
        for seq in (1..held.seq).rev() {
            match self.receipt_at(seq)? {
                Some(r) if r.received_at == at => first = seq,
                _ => break,
            }
        }
        let mut out = Vec::new();
        for seq in first.. {
            match self.receipt_at(seq)? {
                Some(r) if r.received_at == at => out.push(r),
                _ => break,
            }
        }
        Ok(out)
    }

    /// The receipt of the entry at `seq`, as a duplicate; None past the
    /// head.
    fn receipt_at(&self, seq: u64) -> Result<Option<Receipt>, VaultError> {
        let lines = self.log.lines(seq, 1)?;
        let Some((seq, text)) = lines.first().filter(|(at, _)| *at == seq) else {
            return Ok(None);
        };
        let entry = split_line(text)
            .0
            .and_then(|e| Entry::parse(e.as_bytes()).ok())
            .ok_or(VaultError::Store("S_IO"))?;
        Ok(Some(Receipt {
            kind: entry.kind,
            entry_hash: entry.hash(),
            reference: entry.reference,
            seq: *seq,
            received_at: entry.received_at,
            duplicate: true,
        }))
    }

    /// A blob record's blob: its state, and when live its redacted bytes
    /// (contract section 10). `unknown-record` when the fact log holds no
    /// blob record of that id.
    pub fn open_blob(&self, id: &RecordId) -> Result<OpenedBlob, VaultError> {
        let item = self.facts.by_id(id).ok_or(VaultError::UnknownRecord)?;
        let Content::Blob { hash } = &item.record.content else {
            return Err(VaultError::UnknownRecord);
        };
        let (detail, plain) = read_blob(&self.dir, &self.keys, &self.erased, id, hash)?;
        Ok((detail.state(), plain.map(|p| p.bytes)))
    }

    /// Why a blob record's blob is in its state, as [`Vault::open_blob`]
    /// finds it, with no bytes: the verifier's reading of it.
    /// `unknown-record` as for `open_blob`.
    pub fn blob_detail(&self, id: &RecordId) -> Result<BlobDetail, VaultError> {
        let item = self.facts.by_id(id).ok_or(VaultError::UnknownRecord)?;
        let Content::Blob { hash } = &item.record.content else {
            return Err(VaultError::UnknownRecord);
        };
        Ok(read_blob(&self.dir, &self.keys, &self.erased, id, hash)?.0)
    }

    /// Check one hit (contract section 11): its entry's verdict from the
    /// open-time check, then its object's stored bytes read again and
    /// hashed, then its blob, if it has one, opened and hashed. No proof
    /// is run. `unknown-record` when the log holds no object of that id.
    pub fn verify_hit(&self, id: &RecordId) -> Result<HitCheck, VaultError> {
        let (_, verified) = self
            .hits
            .object(id.as_str())
            .ok_or(VaultError::UnknownRecord)?;
        if !verified {
            return Ok(HitCheck::Unverified);
        }
        let record = self
            .log
            .object(id.as_str())?
            .and_then(|held| object_record(held.bytes.as_bytes(), id.as_str()));
        let Some(record) = record else {
            return Ok(HitCheck::ObjectAltered);
        };
        let Content::Blob { hash } = &record.content else {
            return Ok(HitCheck::Verified);
        };
        Ok(
            match read_blob(&self.dir, &self.keys, &self.erased, id, hash)?
                .0
                .state()
            {
                BlobState::Live => HitCheck::Verified,
                state => HitCheck::Blob(state),
            },
        )
    }

    /// Export the log to `out` (contract sections 12 and 14.5): CER's
    /// export, then `pneuma.json` beside it with each record's codes by name
    /// and the rule-set records the export holds. `bad-code` for a code that
    /// is not a canonical decimal below 2^1024, an empty name, or a record
    /// the log does not hold, before anything is written. When `out` exists,
    /// this is a retry: it succeeds only if `out` holds this export's files
    /// with identical bytes, writing `pneuma.json` if an export cut short
    /// left it out and nothing else; otherwise `store: S_EXISTS`, CER's
    /// refusal of a path that exists, with nothing written.
    pub fn export(&self, out: &Path, codes: &RecordCodes) -> Result<ExportInfo, VaultError> {
        for (record, named) in codes {
            let held = self.facts.by_id(record).is_some();
            if !held
                || named
                    .iter()
                    .any(|(name, code)| name.is_empty() || !is_code(code))
            {
                return Err(VaultError::BadCode);
            }
        }
        if fs::symlink_metadata(out).is_ok() {
            return self.export_again(out, codes);
        }
        let manifest = evidence_store::export(&self.log, out, DEFAULT_SEGMENT_SIZE)?;
        let (info, file) = self.side_file(manifest, codes);
        write_file(out, EXPORT_FILE, &file, self.seams.durable.as_ref())?;
        Ok(info)
    }

    /// A retry of an export to a folder that exists: every name in it must
    /// be one of this export's files, or the temporary name `pneuma.json` is
    /// written through; each of CER's files must be there with the bytes a
    /// fresh export gives; and `pneuma.json`, when it is there, too. A
    /// missing `pneuma.json` is written. `store: S_EXISTS` otherwise.
    fn export_again(&self, out: &Path, codes: &RecordCodes) -> Result<ExportInfo, VaultError> {
        let exists = VaultError::Store("S_EXISTS");
        let fresh = evidence_store::export_files(&self.log, DEFAULT_SEGMENT_SIZE)?;
        let (info, file) = self.side_file(fresh.manifest, codes);
        let temp = format!(".{EXPORT_FILE}.tmp");
        let entries = fs::read_dir(out).map_err(|_| exists)?;
        for entry in entries {
            let name = entry?.file_name();
            let known = fresh.files.iter().any(|(n, _)| name.to_str() == Some(n))
                || name.to_str() == Some(EXPORT_FILE)
                || name.to_str() == Some(temp.as_str());
            if !known {
                return Err(exists);
            }
        }
        for (name, bytes) in &fresh.files {
            if read_if_any(&out.join(name))?.as_ref() != Some(bytes) {
                return Err(exists);
            }
        }
        match read_if_any(&out.join(EXPORT_FILE))? {
            Some(found) if found == file => Ok(info),
            Some(_) => Err(exists),
            None => {
                write_file(out, EXPORT_FILE, &file, self.seams.durable.as_ref())?;
                Ok(info)
            }
        }
    }

    /// `pneuma.json` for an export of this manifest, and what it counts:
    /// canonical JSON of the profile, the size, the codes as given, and the
    /// rule-set records up to the size.
    fn side_file(&self, manifest: Manifest, codes: &RecordCodes) -> (ExportInfo, Vec<u8>) {
        let rules: Vec<Value> = self
            .facts
            .upto(Seq(manifest.size))
            .iter()
            .filter(|item| item.record.kind == Kind::Rules)
            .map(rule_set_entry)
            .collect();
        let entries: Vec<Value> = codes
            .iter()
            .map(|(record, named)| {
                let named = named
                    .iter()
                    .map(|(name, code)| (name.clone(), Value::String(code.clone())))
                    .collect();
                Value::Object(vec![
                    ("record".into(), Value::String(record.as_str().into())),
                    ("codes".into(), Value::Object(named)),
                ])
            })
            .collect();
        let info = ExportInfo {
            codes: entries.len(),
            rules: rules.len(),
            manifest,
        };
        let file = Value::Object(vec![
            (
                "profile".into(),
                Value::String(pneuma_profile::PROFILE.into()),
            ),
            ("size".into(), Value::String(info.manifest.size.to_string())),
            ("codes".into(), Value::Array(entries)),
            ("rules".into(), Value::Array(rules)),
        ]);
        (info, canon::canonicalize(&file).into_bytes())
    }
}

/// A rule-set record's line in `pneuma.json`: its id, seq, set and hash.
fn rule_set_entry(item: &LogItem) -> Value {
    let hash = item
        .record
        .data
        .get("hash")
        .and_then(Data::as_text)
        .unwrap_or("");
    Value::Object(vec![
        ("record".into(), Value::String(item.id.as_str().into())),
        ("seq".into(), Value::String(item.seq.0.to_string())),
        ("set".into(), Value::String(item.record.subject.key.clone())),
        ("hash".into(), Value::String(hash.into())),
    ])
}

/// A canonical decimal below 2^1024: `0`, or digits with no leading zero.
fn is_code(code: &str) -> bool {
    let digits = !code.is_empty() && code.bytes().all(|b| b.is_ascii_digit());
    let canonical = code == "0" || !code.starts_with('0');
    let below =
        code.len() < CODE_LIMIT.len() || (code.len() == CODE_LIMIT.len() && code < CODE_LIMIT);
    digits && canonical && below
}

/// A line's entry text and, for an object, its object text, as CER's
/// `render_line` builds them: `{"entry":E,"object":O}`, `{"entry":E}` when
/// the object row is missing, or `{"attestation":A,"entry":E}`. Taken
/// apart without parsing the object, so an object row that is not
/// canonical JSON leaves its entry readable. An entry holds no `}`.
fn split_line(text: &str) -> (Option<&str>, Option<&str>) {
    if let Some(rest) = text.strip_prefix("{\"entry\":") {
        let Some(end) = rest.find('}') else {
            return (None, None);
        };
        let (entry, rest) = rest.split_at(end + 1);
        let object = rest
            .strip_prefix(",\"object\":")
            .and_then(|o| o.strip_suffix('}'));
        return (Some(entry), object);
    }
    let entry = text
        .rfind(",\"entry\":")
        .and_then(|at| text.get(at + 9..))
        .and_then(|e| e.strip_suffix('}'));
    (entry, None)
}

/// The pneuma record an object's stored bytes hold, when CER's check
/// accepts them with this id and the profile check accepts the object.
fn object_record(bytes: &[u8], id: &str) -> Option<Record> {
    check_profile(&cer_object(bytes, id)?).ok()
}

/// An object's value, when CER's check accepts its stored bytes with this
/// id.
fn cer_object(bytes: &[u8], id: &str) -> Option<Value> {
    let checked = evidence_core::object::check(bytes).ok()?;
    (checked.id == id).then_some(checked.value)
}

/// A blob record's blob and why it is in its state: `Erased` when a
/// tombstone names it; `NoFile` with no blob file in its folder, `NoKey`
/// when its blob id has no data key; `Several` with more than one blob
/// file, `Unopened` when the one does not open as its record's, and
/// `OtherContent` when its plaintext does not hash to `hash`; otherwise
/// `Live` and its plaintext.
pub(crate) fn read_blob(
    dir: &Path,
    keys: &KeyFile,
    erased: &BTreeSet<RecordId>,
    record: &RecordId,
    hash: &str,
) -> Result<(BlobDetail, Option<BlobPlain>), VaultError> {
    if erased.contains(record) {
        return Ok((BlobDetail::Erased, None));
    }
    let folder = blob_folder(dir, record);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok((BlobDetail::NoFile, None)),
        Err(err) => return Err(err.into()),
    };
    let mut found = Vec::new();
    for entry in entries {
        if let Some(id) = entry?.file_name().to_str().and_then(BlobId::parse) {
            found.push(id);
        }
    }
    let id = match found.as_slice() {
        [] => return Ok((BlobDetail::NoFile, None)),
        [id] => *id,
        _ => return Ok((BlobDetail::Several, None)),
    };
    let Some(key) = keys.data.get(&id) else {
        return Ok((BlobDetail::NoKey, None));
    };
    let Some(file) = read_if_any(&folder.join(id.to_hex()))? else {
        return Ok((BlobDetail::NoFile, None));
    };
    match open_blob(&file, &id, record, key) {
        Ok(plain) if plain.content_hash()? == hash => Ok((BlobDetail::Live, Some(plain))),
        Ok(_) => Ok((BlobDetail::OtherContent, None)),
        Err(_) => Ok((BlobDetail::Unopened, None)),
    }
}
