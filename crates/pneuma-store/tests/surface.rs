//! The app's own tests of the crate's surface (Epic 43, E43-T01): cases the
//! crate's own tests did not hold, so that cargo-mutants finds no mutant
//! here that a test misses. Data: the store key vector and synthetic logs
//! written here. Nothing is real.

use pneuma_log::lane::SubjectKey;
use pneuma_log::merkle::{Digest, MAX_SIZE};
use pneuma_log::Genesis;
use pneuma_store::sqlite::DB_FILE;
use pneuma_store::{
    export, export_files, inclusion, CheckpointInfo, Head, LogRead, LogWrite, MemLog, ScriptClock,
    SqliteLog, SqliteReader, StoreError, StoredAttestation, StoredObject,
};

mod common;
use common::store_key;

/// A one-entry log in memory.
fn log() -> MemLog {
    let clock = ScriptClock::new(&["2026-11-26T00:00:00Z"]);
    MemLog::init("surface", &store_key(), Box::new(clock)).expect("a log")
}

/// A log whose reads can be changed, as damage would change them.
struct Doctored<'a> {
    log: &'a dyn LogRead,
    head_seq: Option<u64>,
    /// Added to the seq of every line read.
    line_shift: u64,
    /// Another log, whose checkpoints follow this log's own, and whose
    /// objects and attestations are read where this log holds none.
    other: Option<&'a dyn LogRead>,
}

impl<'a> Doctored<'a> {
    fn new(log: &'a dyn LogRead) -> Doctored<'a> {
        Doctored {
            log,
            head_seq: None,
            line_shift: 0,
            other: None,
        }
    }
}

impl LogRead for Doctored<'_> {
    fn log_id(&self) -> &str {
        self.log.log_id()
    }
    fn genesis(&self) -> &Genesis {
        self.log.genesis()
    }
    fn head(&self) -> Result<Head, StoreError> {
        let mut head = self.log.head()?;
        if let Some(seq) = self.head_seq {
            head.seq = seq;
        }
        Ok(head)
    }
    fn lines(&self, from_seq: u64, limit: usize) -> Result<Vec<(u64, String)>, StoreError> {
        let lines = self.log.lines(from_seq, limit)?;
        Ok(lines
            .into_iter()
            .map(|(seq, line)| (seq + self.line_shift, line))
            .collect())
    }
    fn object(&self, id: &str) -> Result<Option<StoredObject>, StoreError> {
        match (self.log.object(id)?, self.other) {
            (None, Some(other)) => other.object(id),
            (held, _) => Ok(held),
        }
    }
    fn attestations(&self, object_id: &str) -> Result<Vec<StoredAttestation>, StoreError> {
        let held = self.log.attestations(object_id)?;
        match self.other {
            Some(other) if held.is_empty() => other.attestations(object_id),
            _ => Ok(held),
        }
    }
    fn heads(&self, subject: &SubjectKey, lane: &str) -> Result<Vec<String>, StoreError> {
        self.log.heads(subject, lane)
    }
    fn head_rows(&self) -> Result<Vec<(SubjectKey, String, String)>, StoreError> {
        self.log.head_rows()
    }
    fn checkpoints(&self) -> Result<Vec<CheckpointInfo>, StoreError> {
        let mut checkpoints = self.log.checkpoints()?;
        if let Some(other) = self.other {
            checkpoints.extend(other.checkpoints()?);
        }
        Ok(checkpoints)
    }
    fn leaf_hashes(&self, upto: u64) -> Result<Vec<Digest>, StoreError> {
        self.log.leaf_hashes(upto)
    }
}

fn io_detail<T>(result: Result<T, StoreError>) -> String {
    match result {
        Err(StoreError::Io(detail)) => detail,
        Err(e) => panic!("not S_IO: {e}"),
        Ok(_) => panic!("not refused"),
    }
}

#[test]
fn an_export_refuses_a_head_outside_the_tree_s_sizes() {
    let log = log();
    for seq in [0, MAX_SIZE + 1] {
        let doctored = Doctored {
            head_seq: Some(seq),
            ..Doctored::new(&log)
        };
        let detail = io_detail(export_files(&doctored, 100));
        assert_eq!(
            detail,
            format!("the log's head is seq {seq}: verify the store")
        );
    }
    // The largest size is a size: the export goes on, to find the lines
    // missing.
    let doctored = Doctored {
        head_seq: Some(MAX_SIZE),
        ..Doctored::new(&log)
    };
    let detail = io_detail(export_files(&doctored, 100));
    assert_ne!(
        detail,
        format!("the log's head is seq {MAX_SIZE}: verify the store")
    );
}

#[test]
fn an_export_reports_a_target_it_cannot_look_at() {
    // A target under a regular file: whether anything is there cannot be
    // told, so the export stops at the target, before any partial folder.
    let tmp = tempfile::tempdir().expect("a folder");
    let file = tmp.path().join("file");
    std::fs::write(&file, b"synthetic").expect("a file");
    let target = file.join("export");
    let detail = io_detail(export(&log(), &target, 100));
    assert!(
        detail.starts_with(&format!("{}: ", target.display())),
        "{detail}"
    );
}

/// A store in `dir`, given one reading.
fn store(dir: &std::path::Path) {
    let clock = ScriptClock::new(&["2026-11-26T00:00:00Z"]);
    drop(SqliteLog::init(dir, "surface", &store_key(), Box::new(clock)).expect("a store"));
}

#[test]
fn a_seq_past_the_sqlite_range_reads_no_line() {
    let tmp = tempfile::tempdir().expect("a folder");
    let dir = tmp.path().join("store");
    store(&dir);
    // Damage: an entry row at the largest SQLite integer.
    let conn = rusqlite::Connection::open(dir.join(DB_FILE)).expect("log.db");
    conn.execute(
        "INSERT INTO entries (seq, kind, ref, received_at, epoch, entry_hash, entry) \
         VALUES (?1, 'object', 'damage', '', 1, 'damage', '{}')",
        [i64::MAX],
    )
    .expect("a row");
    drop(conn);
    let reader = SqliteReader::open(&dir).expect("a reader");
    let max = u64::try_from(i64::MAX).expect("a u64");
    let seqs = |from: u64, limit: usize| -> Vec<u64> {
        let lines = reader.lines(from, limit).expect("lines");
        lines.into_iter().map(|(seq, _)| seq).collect()
    };
    assert_eq!(seqs(max, 10), [max]);
    assert_eq!(seqs(max + 1, 10), Vec::<u64>::new());
    assert_eq!(seqs(1, 0), Vec::<u64>::new());
    assert_eq!(seqs(1, 1), [1]);
}

/// The one-entry log of [`log`] with a checkpoint read at `at`: of size 2.
fn checkpointed(at: &str) -> MemLog {
    let clock = ScriptClock::new(&["2026-11-26T00:00:00Z", at]);
    let mut log = MemLog::init("surface", &store_key(), Box::new(clock)).expect("a log");
    log.checkpoint(&store_key()).expect("a checkpoint");
    log
}

#[test]
fn an_inclusion_proof_needs_the_line_at_its_seq() {
    let log = checkpointed("2026-11-26T00:00:01Z");
    assert!(inclusion(&log, 1, 2).is_ok());
    // A log that gives each line under the next seq.
    let shifted = Doctored {
        line_shift: 1,
        ..Doctored::new(&log)
    };
    let detail = io_detail(inclusion(&shifted, 1, 2));
    assert_eq!(detail, "the log has no line at seq 1: verify the store");
}

#[test]
fn an_inclusion_proof_names_the_first_checkpoint_of_its_size() {
    // Two logs alike up to their checkpoints, read at different times: two
    // checkpoints of size 2 with the same root, as an imported log may have.
    let first = checkpointed("2026-11-26T00:00:01Z");
    let second = checkpointed("2026-11-26T00:00:02Z");
    let id = |log: &MemLog| log.checkpoints().expect("checkpoints")[0].id.clone();
    assert_ne!(id(&first), id(&second));
    let both = Doctored {
        other: Some(&second),
        ..Doctored::new(&first)
    };
    assert_eq!(both.checkpoints().expect("checkpoints").len(), 2);
    let proof = inclusion(&both, 1, 2).expect("a proof");
    assert_eq!(proof.checkpoint, Some(id(&first)));
}

#[test]
fn a_reader_gives_each_head_row_as_the_head_of_its_lane() {
    let tmp = tempfile::tempdir().expect("a folder");
    let dir = tmp.path().join("store");
    store(&dir);
    let reader = SqliteReader::open(&dir).expect("a reader");
    let rows = reader.head_rows().expect("rows");
    assert!(!rows.is_empty());
    for (subject, lane, id) in rows {
        assert_eq!(reader.heads(&subject, &lane).expect("heads"), [id]);
    }
}
