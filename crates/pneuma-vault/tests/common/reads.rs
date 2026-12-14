//! Shared by the read tests: a log whose reads give edited text, as an
//! edited row of `log.db` would, on either log; deliveries built from
//! chosen idempotency keys; and the helpers that edit a copy of `log.db`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use evidence_log::{merkle, Digest, Genesis, SubjectKey};
use evidence_store::{
    CheckpointInfo, Clock, Head, Item, LogRead, LogWrite, Receipt, Signer, StoreError,
    StoredAttestation, StoredObject,
};
use pneuma_profile::{Actor, Content, Data, Kind, Record, RecordId, Subject, SubjectType};
use pneuma_vault::{CaptureBatch, IdemKey, Ledger, SealedBlob, Vault};

use super::writes::{id, prompt, signer, turn};

/// A CER log whose reads give its lines and objects with each edit made,
/// and its leaf hashes from the edited entries, as a store whose rows
/// were edited would. The log is shared, so a test keeps a handle to it
/// and can write a checkpoint into it while the vault holds it.
pub struct Edited<L> {
    pub log: Rc<RefCell<Option<L>>>,
    pub edits: Rc<RefCell<Vec<(String, String)>>>,
    pub hidden: Rc<RefCell<Vec<String>>>,
    log_id: String,
    genesis: Genesis,
}

/// A test's handle to an edited log.
pub struct Handle<L> {
    pub log: Rc<RefCell<Option<L>>>,
    pub edits: Rc<RefCell<Vec<(String, String)>>>,
    pub hidden: Rc<RefCell<Vec<String>>>,
}

impl<L: LogWrite> Handle<L> {
    /// Edit every line and object that holds `from`.
    pub fn edit(&self, from: &str, to: &str) {
        assert_eq!(from.len(), to.len());
        assert_ne!(from, to);
        self.edits.borrow_mut().push((from.into(), to.into()));
    }

    /// Hide the object row of this record, as a store that lost the row
    /// would: `object` finds nothing, and its line holds its entry alone.
    pub fn hide(&self, record: &str) {
        self.hidden.borrow_mut().push(record.into());
    }

    /// Undo every edit, and show every row hidden.
    pub fn clear(&self) {
        self.edits.borrow_mut().clear();
        self.hidden.borrow_mut().clear();
    }

    /// Write a checkpoint into the log, through the vault's clock.
    pub fn checkpoint(&self) -> CheckpointInfo {
        self.log
            .borrow_mut()
            .as_mut()
            .unwrap()
            .checkpoint(&signer())
            .unwrap()
    }
}

impl<L: LogRead> Edited<L> {
    fn wrap(log: L) -> Edited<L> {
        Edited {
            log_id: log.log_id().to_string(),
            genesis: log.genesis().clone(),
            log: Rc::new(RefCell::new(Some(log))),
            edits: Rc::default(),
            hidden: Rc::default(),
        }
    }

    /// A handle that outlives the vault's borrow.
    pub fn handle(&self) -> Handle<L> {
        Handle {
            log: self.log.clone(),
            edits: self.edits.clone(),
            hidden: self.hidden.clone(),
        }
    }

    fn with<T>(&self, f: impl FnOnce(&L) -> T) -> T {
        f(self.log.borrow().as_ref().unwrap())
    }

    fn edit(&self, mut text: String) -> String {
        for (from, to) in self.edits.borrow().iter() {
            text = text.replace(from.as_str(), to);
        }
        text
    }

    /// Whether this record's object row is hidden.
    fn hides(&self, record: &str) -> bool {
        self.hidden.borrow().iter().any(|h| h == record)
    }

    /// A line as the store gives it, with a hidden row's object left out.
    fn shown(&self, line: String) -> String {
        if line.starts_with("{\"entry\":") && line.contains(",\"object\":") {
            let entry = entry_of(&line);
            if let Ok(e) = evidence_log::Entry::parse(entry.as_bytes()) {
                if self.hides(&e.reference) {
                    return format!("{{\"entry\":{entry}}}");
                }
            }
        }
        line
    }
}

/// A line's entry text, as `render_line` writes it.
pub fn entry_of(line: &str) -> &str {
    match line.strip_prefix("{\"entry\":") {
        Some(rest) => &rest[..=rest.find('}').unwrap()],
        None => {
            let at = line.rfind(",\"entry\":").unwrap();
            line[at + 9..].strip_suffix('}').unwrap()
        }
    }
}

/// An object line's object text.
pub fn object_of(line: &str) -> &str {
    let at = line.find(",\"object\":").unwrap();
    line[at + 10..].strip_suffix('}').unwrap()
}

impl<L: LogRead> LogRead for Edited<L> {
    fn log_id(&self) -> &str {
        &self.log_id
    }

    fn genesis(&self) -> &Genesis {
        &self.genesis
    }

    fn head(&self) -> Result<Head, StoreError> {
        self.with(|l| l.head())
    }

    fn lines(&self, from_seq: u64, limit: usize) -> Result<Vec<(u64, String)>, StoreError> {
        let lines = self.with(|l| l.lines(from_seq, limit))?;
        Ok(lines
            .into_iter()
            .map(|(seq, line)| (seq, self.edit(self.shown(line))))
            .collect())
    }

    fn object(&self, id: &str) -> Result<Option<StoredObject>, StoreError> {
        if self.hides(id) {
            return Ok(None);
        }
        let object = self.with(|l| l.object(id))?;
        Ok(object.map(|mut o| {
            o.bytes = self.edit(o.bytes);
            o
        }))
    }

    fn attestations(&self, object_id: &str) -> Result<Vec<StoredAttestation>, StoreError> {
        self.with(|l| l.attestations(object_id))
    }

    fn heads(&self, subject: &SubjectKey, lane: &str) -> Result<Vec<String>, StoreError> {
        self.with(|l| l.heads(subject, lane))
    }

    fn head_rows(&self) -> Result<Vec<(SubjectKey, String, String)>, StoreError> {
        self.with(|l| l.head_rows())
    }

    fn checkpoints(&self) -> Result<Vec<CheckpointInfo>, StoreError> {
        self.with(|l| l.checkpoints())
    }

    fn leaf_hashes(&self, upto: u64) -> Result<Vec<Digest>, StoreError> {
        self.with(|l| l.leaf_hashes(upto))?;
        let lines = self.lines(1, usize::try_from(upto).unwrap())?;
        Ok(lines
            .iter()
            .map(|(_, line)| merkle::leaf_hash(entry_of(line).as_bytes()))
            .collect())
    }
}

impl<L: LogWrite> LogWrite for Edited<L> {
    fn epoch(&self) -> u64 {
        self.with(|l| l.epoch())
    }

    fn commit(&mut self, items: &[Item<'_>]) -> Result<Vec<Receipt>, StoreError> {
        self.log.borrow_mut().as_mut().unwrap().commit(items)
    }

    fn checkpoint(&mut self, signer: &dyn Signer) -> Result<CheckpointInfo, StoreError> {
        self.log.borrow_mut().as_mut().unwrap().checkpoint(signer)
    }
}

impl<L: Ledger> Ledger for Edited<L> {
    fn create(
        store: &Path,
        name: &str,
        signer: &dyn Signer,
        clock: Box<dyn Clock>,
    ) -> Result<Edited<L>, StoreError> {
        L::create(store, name, signer, clock).map(Edited::wrap)
    }

    fn open(store: &Path, clock: Box<dyn Clock>) -> Result<Edited<L>, StoreError> {
        L::open(store, clock).map(Edited::wrap)
    }

    fn reopen(self, store: &Path, clock: Box<dyn Clock>) -> Result<Edited<L>, StoreError> {
        let log = self.log.borrow_mut().take().unwrap();
        let log = log.reopen(store, clock)?;
        *self.log.borrow_mut() = Some(log);
        Ok(self)
    }

    fn wal(&self) -> Option<PathBuf> {
        self.with(|l| l.wal())
    }
}

/// One blob record of a delivery: a prompt or a turn of capture `n`, its
/// one idempotency key, and its words.
pub struct Part<'a> {
    pub prompt: bool,
    pub n: u64,
    pub key: IdemKey,
    pub words: &'a str,
}

/// A delivery of these blob records, each sealed now with a fresh salt.
pub fn delivery<L: Ledger>(v: &mut Vault<L>, parts: &[Part<'_>]) -> CaptureBatch {
    let mut batch = CaptureBatch::default();
    for part in parts {
        let plain = v
            .plain(part.words.as_bytes(), vec![part.key], part.words.as_bytes())
            .unwrap();
        let hash = plain.content_hash().unwrap();
        let record = if part.prompt {
            prompt(&hash, part.n)
        } else {
            turn(&hash, part.n)
        };
        let rid = id(&record);
        let blob: SealedBlob = v.seal_blob(&plain, &rid).unwrap();
        batch.blobs.push((rid, blob));
        batch.records.push(record);
    }
    batch
}

/// A tombstone of `record`.
pub fn erasure(record: &RecordId) -> Record {
    Record {
        kind: Kind::Erasure,
        subject: Subject {
            kind: SubjectType::Record,
            key: record.to_string(),
        },
        actor: Actor::Human {
            id: "human:adde4205c5ad931b6de19bac3d67701c".into(),
        },
        at: "2026-12-05T00:00:00.000Z".into(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("generation", Data::text("2")),
            ("remains", Data::set([Data::text("entry")])),
            ("removed", Data::set([Data::text("blob")])),
            ("copies", Data::set([])),
            ("kept", Data::List(Vec::new())),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }
}

/// Replace every occurrence of `from` in a file with `to`, of the same
/// length; how many there were.
pub fn edit_file(path: &Path, from: &[u8], to: &[u8]) -> usize {
    assert_eq!(from.len(), to.len());
    let mut bytes = std::fs::read(path).unwrap();
    let mut count = 0;
    let mut at = 0;
    while let Some(i) = bytes[at..].windows(from.len()).position(|w| w == from) {
        bytes[at + i..at + i + from.len()].copy_from_slice(to);
        count += 1;
        at += i + from.len();
    }
    std::fs::write(path, bytes).unwrap();
    count
}

/// Copy a folder and everything under it.
pub fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The text with its last character before `"` after `marker` changed:
/// the next hex digit or decimal digit, wrapping.
pub fn bump_after(text: &str, marker: &str) -> String {
    let start = text.find(marker).unwrap() + marker.len();
    let end = start + text[start..].find('"').unwrap();
    let mut out = text.to_string();
    let last = end - 1;
    let c = text.as_bytes()[last];
    let next = match c {
        b'9' => b'0',
        b'f' => b'0',
        b'Z' => {
            // A time: change the last millisecond digit before the Z.
            let d = text.as_bytes()[last - 1];
            let n = if d == b'9' { b'0' } else { d + 1 };
            out.replace_range(last - 1..last, std::str::from_utf8(&[n]).unwrap());
            return out;
        }
        c => c + 1,
    };
    out.replace_range(last..end, std::str::from_utf8(&[next]).unwrap());
    out
}
