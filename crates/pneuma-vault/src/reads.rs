//! The vault's reads (contract sections 9 to 12): the log read into memory
//! at open and after each batch (the idempotency map, the open-time check's
//! verdicts and the fact log), the lookup of idempotency keys, a record's
//! blob and its state, the check of a hit, and export through CER.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use pneuma_evidence::canon;
use pneuma_evidence::json::Value;
use pneuma_log::{Entry, Manifest};
use pneuma_profile::{
    check_profile, idem_key, Content, Data, FactLog, IdemParts, Kind, LogItem, MemFactLog,
    ReadItem, Record, RecordId, Seq,
};
use pneuma_store::{Head, Receipt, DEFAULT_SEGMENT_SIZE};
use sha2::{Digest, Sha256};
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
use crate::pieces::{seal_pieces, PieceReader};
use crate::vault::{blob_folder, Vault};

/// How many lines the vault asks its log for at a time.
const CHUNK: usize = 1024;
/// The most threads that read one chunk of the log.
const MAX_READERS: usize = 8;

/// The file an export holds beside CER's: the codes and the rule-set
/// records (contract section 12).
pub const EXPORT_FILE: &str = "pneuma.json";

/// The thin exact index's snapshot file and its seal's role.
pub const EXACT_INDEX_FILE: &str = "exact-index";

/// The saved exact index of a checked open, opened a piece at a time. It
/// holds two sealed pieces at most.
pub struct IndexPieces<'v> {
    reader: PieceReader<'v, fs::File>,
}

impl IndexPieces<'_> {
    /// The next piece of the saved form, or `None` after the last. A
    /// refusal makes the whole snapshot unusable: the caller keeps nothing
    /// built from the pieces before it and rebuilds.
    pub fn next_piece(&mut self) -> Result<Option<Zeroizing<Vec<u8>>>, VaultError> {
        self.reader.next_piece()
    }
}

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

/// The result of checking a record together with any verified live bytes.
/// The byte buffer is cleared on drop.
pub type VerifiedBody = (HitCheck, Option<Zeroizing<Vec<u8>>>);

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
        #[cfg(feature = "open-timing")]
        self.open_stages.mark("idempotency_map");
        self.hits = Hits::open(&self.log)?;
        #[cfg(feature = "open-timing")]
        self.open_stages.mark("checkpoint");
        self.follow()?;
        #[cfg(feature = "open-timing")]
        self.open_stages.mark("verify_and_apply");
        Ok(())
    }

    /// Read every line after the last one read: each entry's verdict, each
    /// pneuma record into the fact log, each tombstone, and the rows of
    /// each blob record past the map's seq that it does not hold, from its
    /// blob; then the map is complete through the head.
    pub(crate) fn follow(&mut self) -> Result<(), VaultError> {
        let head = self.log.head()?;
        let log_id = self.log.log_id().to_string();
        // Walked by a range, so no step can stall. Each chunk's lines are
        // read from the log while the chunk before is checked, and the
        // checked chunk is applied, in log order, while the next is.
        std::thread::scope(|scope| -> Result<(), VaultError> {
            let mut checking = None;
            for from in (self.next..=head.seq).step_by(CHUNK) {
                let lines = self.log.lines(from, CHUNK)?;
                let log_id = &log_id;
                let next = scope.spawn(move || read_lines(&lines, log_id));
                if let Some(before) = checking.replace(next) {
                    self.apply_lines(before)?;
                }
            }
            match checking {
                Some(last) => self.apply_lines(last),
                None => Ok(()),
            }
        })?;
        self.next = head.seq + 1;
        self.hits.end(&head);
        self.map.seq = head.seq;
        Ok(())
    }

    /// Apply a chunk's readings, in log order, once its readers are done.
    fn apply_lines(
        &mut self,
        readers: std::thread::ScopedJoinHandle<'_, Vec<ReadLine>>,
    ) -> Result<(), VaultError> {
        let read = match readers.join() {
            Ok(read) => read,
            Err(panic) => std::panic::resume_unwind(panic),
        };
        for line in read {
            self.apply_line(line)?;
        }
        Ok(())
    }

    /// Take one line's reading, in log order: its verdict, then a record
    /// into the fact log, a tombstone and a blob's rows.
    fn apply_line(&mut self, line: ReadLine) -> Result<(), VaultError> {
        let ReadLine { seq, entry, object } = line;
        let (entry, hash) = entry.unzip();
        self.hits
            .push(seq, entry.as_ref().zip(hash), self.log.log_id());
        let read = match object {
            None | Some(ReadObject::Damaged) => {
                self.hits.lose();
                return Ok(());
            }
            Some(ReadObject::NotObject | ReadObject::NotRecord) => return Ok(()),
            Some(ReadObject::Record(read)) => *read,
        };
        let item = match &read {
            Ok(read) => read.item(),
            Err(item) => item.as_ref(),
        };
        let (id, record) = (&item.id, &item.record);
        if record.kind == Kind::Erasure {
            // A tombstone: its record is erased, and the map keeps only
            // the key it names as kept, as an erased row (section 15.5).
            // A map sealed after the tombstone holds that already, and
            // erasing its rows again changes nothing.
            if let Some(erased) = RecordId::parse(&record.subject.key) {
                self.map.erase(&erased, kept_of(record));
                self.erased.insert(erased);
            }
        }
        if let Content::Blob { hash } = &record.content {
            if seq > self.map.seq && !self.map.holds(id) {
                if let (BlobDetail::Live, Some(plain)) =
                    read_blob(&self.dir, &self.keys, &self.erased, id, hash)?
                {
                    self.map.add(id, &plain);
                }
            }
        }
        // A record the fact log refuses (a time before the last, which
        // only damage gives) is left out of it, as one that does not hash
        // to its entry's id is.
        if read.map_or(true, |read| self.facts.push_read(read).is_err()) {
            self.hits.lose();
        }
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

    /// Check that the log read for this open can supply an index.
    pub fn check_index_log(&self) -> Result<(), VaultError> {
        self.checked_index_head().map(|_| ())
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

    /// Save a thin exact index at the last fact read, sealed in pieces
    /// under the current snapshot key (section 11.4), each piece bound to
    /// this checked open. The newest checkpoint must have passed the
    /// open-time check and the checked chain must reach the current head.
    pub fn seal_index_snapshot(
        &mut self,
        applied: Seq,
        rules: &[&str],
        bytes: Vec<u8>,
    ) -> Result<(), VaultError> {
        let (seq, binding) = self.index_binding(rules)?.ok_or(VaultError::NoCheckpoint)?;
        if seq != applied {
            return Err(VaultError::BadLayout);
        }
        let file = seal_pieces(
            EXACT_INDEX_FILE,
            seq.0,
            &binding,
            &bytes,
            &self.keys.snapshot,
            self.seams.entropy.as_mut(),
        )?;
        write_file(
            &self.dir,
            EXACT_INDEX_FILE,
            &file,
            self.seams.durable.as_ref(),
        )
    }

    /// The saved exact index for this checked open, a piece at a time
    /// (section 11.4). An absent cache, or one of another format, seq or
    /// role, on an intact log gives none and asks the caller to rebuild;
    /// one bound to another open is refused at its first piece. Damage in
    /// the log refuses both paths.
    pub fn open_index_pieces(&self, rules: &[&str]) -> Result<Option<IndexPieces<'_>>, VaultError> {
        let Some((seq, binding)) = self.index_binding(rules)? else {
            return Ok(None);
        };
        let Ok(file) = fs::File::open(self.dir.join(EXACT_INDEX_FILE)) else {
            return Ok(None);
        };
        let Ok(reader) = PieceReader::open(file, EXACT_INDEX_FILE, &binding, &self.keys.snapshot)
        else {
            return Ok(None);
        };
        Ok((reader.seq() == seq.0).then_some(IndexPieces { reader }))
    }

    /// The authenticated exact-index bytes for this checked open, held
    /// whole: every piece of [`Vault::open_index_pieces`], or none when
    /// any piece is refused. A load reads the pieces instead.
    pub fn open_index_snapshot(
        &self,
        rules: &[&str],
    ) -> Result<Option<Zeroizing<Vec<u8>>>, VaultError> {
        let Some(mut pieces) = self.open_index_pieces(rules)? else {
            return Ok(None);
        };
        let mut bytes = Zeroizing::new(Vec::new());
        loop {
            match pieces.next_piece() {
                Ok(Some(piece)) => bytes.extend_from_slice(&piece),
                Ok(None) => return Ok(Some(bytes)),
                Err(_) => return Ok(None),
            }
        }
    }

    fn index_binding(&self, rules: &[&str]) -> Result<Option<(Seq, Vec<u8>)>, VaultError> {
        let head = self.checked_index_head()?;
        let Some(checkpoint) = &self.hits.checkpoint else {
            return Ok(None);
        };
        if self.log.checkpoints()?.last() != Some(checkpoint) {
            // A checkpoint written after this open has no open-time proof yet.
            return Ok(None);
        }
        let seq = self.facts.items().last().map_or(Seq(0), |item| item.seq);
        // Erasure can drop a data key before it changes the snapshot key
        // or writes to the log. Bind the cache to the current key ids too.
        let mut inventory = Sha256::new();
        inventory.update(b"pneuma-exact-index-data-keys\0");
        for id in self.keys.data.keys() {
            inventory.update(id.as_bytes());
        }
        let inventory = format!("sha256:{}", crate::hex::encode(&inventory.finalize()));
        let binding = Value::Array(vec![
            Value::String(self.log.log_id().into()),
            Value::String(checkpoint.id.clone()),
            Value::String(checkpoint.size.to_string()),
            Value::String(checkpoint.root.clone()),
            Value::String(head.seq.to_string()),
            Value::String(head.entry_hash),
            Value::String(inventory),
            Value::Array(
                rules
                    .iter()
                    .map(|hash| Value::String((*hash).into()))
                    .collect(),
            ),
        ]);
        Ok(Some((seq, canon::canonicalize(&binding).into_bytes())))
    }

    fn checked_index_head(&self) -> Result<Head, VaultError> {
        let head = self.log.head()?;
        if !self.hits.checked_head(&head) {
            return Err(VaultError::DamagedLog);
        }
        Ok(head)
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
        self.verified_body(id).map(|(check, _)| check)
    }

    /// The same check as verify_hit, returning the bytes of a live blob
    /// from that check. Failed checks never expose bytes. A verified
    /// record with no blob has no body.
    pub fn verified_body(&self, id: &RecordId) -> Result<VerifiedBody, VaultError> {
        let (_, verified) = self
            .hits
            .object(id.as_str())
            .ok_or(VaultError::UnknownRecord)?;
        if !verified {
            return Ok((HitCheck::Unverified, None));
        }
        let record = self
            .log
            .object(id.as_str())?
            .and_then(|held| object_record(held.bytes.as_bytes(), id.as_str()));
        let Some(record) = record else {
            return Ok((HitCheck::ObjectAltered, None));
        };
        let Content::Blob { hash } = &record.content else {
            return Ok((HitCheck::Verified, None));
        };
        let (detail, body) = read_blob(&self.dir, &self.keys, &self.erased, id, hash)?;
        Ok(match detail.state() {
            BlobState::Live => (HitCheck::Verified, body.map(|plain| plain.bytes)),
            state => (HitCheck::Blob(state), None),
        })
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
        let manifest = pneuma_store::export(&self.log, out, DEFAULT_SEGMENT_SIZE)?;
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
        let fresh = pneuma_store::export_files(&self.log, DEFAULT_SEGMENT_SIZE)?;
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
/// What one line of the log reads as, before any of it is applied.
struct ReadLine {
    seq: u64,
    /// The entry, when it parses and is this line's of this log, with its
    /// hash.
    entry: Option<(Entry, String)>,
    /// None when the entry is not there; otherwise what its object is.
    object: Option<ReadObject>,
}

/// What an entry's object reads as.
enum ReadObject {
    /// The entry is not an object's.
    NotObject,
    /// The stored bytes are missing or do not hash to the entry's ref:
    /// damage.
    Damaged,
    /// An object CER accepts that is not a pneuma record, such as the
    /// log's genesis, or one whose id or time does not parse.
    NotRecord,
    /// A pneuma record at its seq, with its id and `received_at`: checked
    /// for the fact log, or, when its object does not hash to its id, as
    /// read, for the fact log to refuse.
    Record(Box<Result<ReadItem, Box<LogItem>>>),
}

/// Read a chunk's lines: parse each entry, check its object's bytes
/// against its ref and the record against the profile. Each line's
/// reading depends on that line alone, so the chunk is split across the
/// machine's cores; the readings come back in log order, and are applied
/// in that order, as one thread would.
fn read_lines(lines: &[(u64, String)], log_id: &str) -> Vec<ReadLine> {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        let readers: Vec<_> = lines
            .chunks(part_len(lines.len(), cores))
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .map(|(seq, text)| read_line(*seq, text, log_id))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        readers
            .into_iter()
            .flat_map(|reader| match reader.join() {
                Ok(read) => read,
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    })
}

/// How many lines each reader takes: the lines shared as evenly as can be
/// among the cores, at most [`MAX_READERS`] of them, and at least one.
fn part_len(lines: usize, cores: usize) -> usize {
    lines.div_ceil(cores.clamp(1, MAX_READERS)).max(1)
}

/// One line's reading, from its text alone.
fn read_line(seq: u64, text: &str, log_id: &str) -> ReadLine {
    let (entry, body) = split_line(text);
    let entry = entry
        .and_then(|e| Entry::parse(e.as_bytes()).ok())
        .filter(|e| e.seq == seq && e.log == log_id);
    let object = entry.as_ref().map(|entry| {
        if entry.kind != pneuma_log::Kind::Object {
            return ReadObject::NotObject;
        }
        // An object whose stored bytes are missing or do not hash to its
        // ref is damage; one CER accepts that is not a pneuma record (the
        // log's genesis) is not.
        let Some(checked) = body.and_then(|body| checked_object(body.as_bytes(), &entry.reference))
        else {
            return ReadObject::Damaged;
        };
        let Ok(record) = check_profile(&checked.value) else {
            return ReadObject::NotRecord;
        };
        match (
            RecordId::parse(&entry.reference),
            pneuma_evidence::time::parse(&entry.received_at),
        ) {
            (Some(id), Ok(received_at)) => {
                let item = LogItem {
                    seq: Seq(seq),
                    received_at,
                    id,
                    record,
                };
                ReadObject::Record(Box::new(ReadItem::new(item, &checked)))
            }
            _ => ReadObject::NotRecord,
        }
    });
    let entry = entry.map(|entry| {
        let hash = entry.hash();
        (entry, hash)
    });
    ReadLine { seq, entry, object }
}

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
    checked_object(bytes, id).map(|checked| checked.value)
}

/// What CER's check gives for an object's stored bytes, when it accepts
/// them with this id.
fn checked_object(bytes: &[u8], id: &str) -> Option<pneuma_evidence::object::Checked> {
    pneuma_evidence::object::check(bytes)
        .ok()
        .filter(|checked| checked.id == id)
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

#[cfg(test)]
mod tests {
    use super::part_len;

    #[test]
    fn a_chunk_is_shared_among_at_most_eight_readers_of_at_least_one_line() {
        assert_eq!(part_len(1024, 4), 256);
        assert_eq!(part_len(10, 4), 3);
        assert_eq!(part_len(1024, 64), 128);
        assert_eq!(part_len(5, 0), 5);
        assert_eq!(part_len(3, 16), 1);
        assert_eq!(part_len(0, 4), 1);
    }
}
