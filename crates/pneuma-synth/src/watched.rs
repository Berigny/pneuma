//! A CER log the runner watches (contract section 4.4): it counts the
//! commits the vault makes, so a test can see one `commit` per capture
//! batch, and its reads can give the log's text with chosen edits made,
//! as a store whose rows were edited by hand would. On `SqliteLog` the
//! spine edits `log.db` itself; on `MemLog`, which has no file, the edit is
//! made here (reading 9).

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use evidence_log::{Digest, Genesis, SubjectKey};
use evidence_store::{
    CheckpointInfo, Clock, Head, Item, LogRead, LogWrite, Receipt, Signer, StoreError,
    StoredAttestation, StoredObject,
};
use pneuma_vault::Ledger;

/// What a test holds of a watched log: its commit count and its edits.
#[derive(Clone, Debug, Default)]
pub struct Watch {
    /// The commits the log has taken.
    pub commits: Rc<Cell<u64>>,
    /// Each edit, made in every line and object read: the text, and what
    /// replaces it, of the same length.
    pub edits: Rc<RefCell<Vec<(String, String)>>>,
}

impl Watch {
    /// Edit every line and object that holds `from` as it is read.
    pub fn edit(&self, from: &str, to: &str) {
        self.edits.borrow_mut().push((from.into(), to.into()));
    }

    /// How many commits the log has taken.
    pub fn commits(&self) -> u64 {
        self.commits.get()
    }
}

/// A log `L` whose commits are counted and whose reads are edited.
pub struct Watched<L> {
    log: L,
    watch: Watch,
}

impl<L> Watched<L> {
    fn wrap(log: L) -> Watched<L> {
        Watched {
            log,
            watch: Watch::default(),
        }
    }

    /// The handle a test keeps.
    pub fn watch(&self) -> Watch {
        self.watch.clone()
    }

    fn edit(&self, mut text: String) -> String {
        for (from, to) in self.watch.edits.borrow().iter() {
            text = text.replace(from.as_str(), to);
        }
        text
    }
}

impl<L: LogRead> LogRead for Watched<L> {
    fn log_id(&self) -> &str {
        self.log.log_id()
    }

    fn genesis(&self) -> &Genesis {
        self.log.genesis()
    }

    fn head(&self) -> Result<Head, StoreError> {
        self.log.head()
    }

    fn lines(&self, from_seq: u64, limit: usize) -> Result<Vec<(u64, String)>, StoreError> {
        Ok(self
            .log
            .lines(from_seq, limit)?
            .into_iter()
            .map(|(seq, line)| (seq, self.edit(line)))
            .collect())
    }

    fn object(&self, id: &str) -> Result<Option<StoredObject>, StoreError> {
        Ok(self.log.object(id)?.map(|mut o| {
            o.bytes = self.edit(o.bytes);
            o
        }))
    }

    fn attestations(&self, object_id: &str) -> Result<Vec<StoredAttestation>, StoreError> {
        self.log.attestations(object_id)
    }

    fn heads(&self, subject: &SubjectKey, lane: &str) -> Result<Vec<String>, StoreError> {
        self.log.heads(subject, lane)
    }

    fn head_rows(&self) -> Result<Vec<(SubjectKey, String, String)>, StoreError> {
        self.log.head_rows()
    }

    fn checkpoints(&self) -> Result<Vec<CheckpointInfo>, StoreError> {
        self.log.checkpoints()
    }

    /// The leaf hashes as the log gives them, unedited: the open-time
    /// check reads them only up to a checkpoint, and the spine writes none
    /// (reading 9).
    fn leaf_hashes(&self, upto: u64) -> Result<Vec<Digest>, StoreError> {
        self.log.leaf_hashes(upto)
    }
}

impl<L: LogWrite> LogWrite for Watched<L> {
    fn epoch(&self) -> u64 {
        self.log.epoch()
    }

    fn commit(&mut self, items: &[Item<'_>]) -> Result<Vec<Receipt>, StoreError> {
        self.watch.commits.set(self.watch.commits.get() + 1);
        self.log.commit(items)
    }

    fn checkpoint(&mut self, signer: &dyn Signer) -> Result<CheckpointInfo, StoreError> {
        self.log.checkpoint(signer)
    }
}

impl<L: Ledger> Ledger for Watched<L> {
    fn create(
        store: &Path,
        name: &str,
        signer: &dyn Signer,
        clock: Box<dyn Clock>,
    ) -> Result<Watched<L>, StoreError> {
        L::create(store, name, signer, clock).map(Watched::wrap)
    }

    fn open(store: &Path, clock: Box<dyn Clock>) -> Result<Watched<L>, StoreError> {
        L::open(store, clock).map(Watched::wrap)
    }

    fn reopen(self, store: &Path, clock: Box<dyn Clock>) -> Result<Watched<L>, StoreError> {
        let Watched { log, watch } = self;
        Ok(Watched {
            log: log.reopen(store, clock)?,
            watch,
        })
    }

    fn wal(&self) -> Option<PathBuf> {
        self.log.wal()
    }
}
