//! Recall of an erased record's words (step F5.2; vault contract section
//! 15.8 and reading 62): a hook capture and the person's paste of the same
//! words in a vault, the capture erased, and the exact index, the answer
//! and the vault's check of each hit afterwards. Synthetic words only.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

use pneuma_decide::AbstainReason;
use pneuma_grade::Grade;
use pneuma_match::Form;
use pneuma_profile::{
    seal, Actor, Content, Data, Kind, Period, Record, RecordId, Seq, Subject, SubjectType,
};
use pneuma_recall::{
    answer, Answer, Candidate, ExactIndex, OpenedIndex, Query, RecallError, Scope, Search,
    TextSource, Verifier,
};
use pneuma_store::{LogRead, MemLog, SystemClock};
use pneuma_vault::{
    BlobState, CaptureBatch, ErasureReason, ErasureStep, FaultPoint, IdemKey, MemKeyStore,
    NoFaults, SeededEntropy, Step, SyncDurable, Vault, VaultError, X25519Seal,
};

/// The person who pastes and asks for the erasure: a made-up id.
const PERSON: &str = "human:5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";

/// The words of the capture and its paste.
const WORDS: &str = "quokka marmalade zephyrine";

fn key32(n: u64) -> String {
    format!("{n:032x}")
}

fn screen() -> Data {
    let zeros = || {
        Data::map(
            [
                "bearer",
                "jwt",
                "private-key",
                "provider-key",
                "secret-assign",
                "url-userinfo",
            ]
            .map(|k| (k, Data::text("0"))),
        )
    };
    Data::map([
        ("version", Data::text("1")),
        ("redacted", zeros()),
        ("leftovers", zeros()),
    ])
}

/// A hook capture whose blob's plaintext hashes to `hash`.
fn turn(hash: &str, n: u64) -> Record {
    Record {
        kind: Kind::Turn,
        subject: Subject {
            kind: SubjectType::SelfKey,
            key: key32(n),
        },
        actor: Actor::Service,
        at: "2026-12-05T00:00:00.000Z".to_string(),
        prev: Vec::new(),
        content: Content::Blob {
            hash: hash.to_string(),
        },
        data: Data::map([
            ("client", Data::text("claude-code")),
            ("scope", Data::text(key32(1))),
            ("session", Data::text(key32(2))),
            ("turn", Data::text(key32(n))),
            ("path", Data::text("hook-stop")),
            ("prompt", Data::set([])),
            ("previous", Data::set([])),
            ("labels", Data::set([Data::text("client")])),
            ("screen", screen()),
            ("flags", Data::set([])),
        ]),
    }
}

/// A paste by the person: a turn on the paste path.
fn paste(hash: &str, n: u64) -> Record {
    let mut r = turn(hash, n);
    r.actor = Actor::Human { id: PERSON.into() };
    if let Data::Map(fields) = &mut r.data {
        fields.insert("path".into(), Data::text("paste"));
    }
    r
}

/// The witness event that joins a capture to its paste.
fn witness(capture: &RecordId, copy: &RecordId) -> Record {
    Record {
        kind: Kind::Witness,
        subject: Subject {
            kind: SubjectType::Record,
            key: capture.to_string(),
        },
        actor: Actor::Service,
        at: "2026-12-05T00:00:00.000Z".to_string(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([("copy", Data::text(copy.as_str()))])),
        data: Data::map([
            ("read", Data::text("2")),
            ("period", Data::text("5198")),
            ("rules", Data::List(Vec::new())),
            ("engine", Data::List(Vec::new())),
            ("conclusions", Data::List(Vec::new())),
            ("model", Data::List(Vec::new())),
        ]),
    }
}

/// Each live blob's redacted bytes as one text part; none for a blob that
/// is not live.
struct VaultTexts<'a>(&'a Vault<MemLog>);

impl TextSource for VaultTexts<'_> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        match self.0.open_blob(record)? {
            (BlobState::Live, Some(bytes)) => Ok(Some(vec![(
                Form::Text,
                String::from_utf8(bytes.to_vec()).map_err(|_| RecallError::Texts)?,
            )])),
            _ => Ok(None),
        }
    }
}

/// One blob record of `words` with its own key, sealed into a batch.
fn sealed(
    v: &mut Vault<MemLog>,
    batch: &mut CaptureBatch,
    n: u8,
    make: impl FnOnce(&str) -> Record,
) -> RecordId {
    let plain = v
        .plain(WORDS.as_bytes(), vec![IdemKey([n; 32])], WORDS.as_bytes())
        .unwrap();
    let record = make(&plain.content_hash().unwrap());
    let (rid, _) = seal(&record).unwrap();
    batch
        .blobs
        .push((rid.clone(), v.seal_blob(&plain, &rid).unwrap()));
    batch.records.push(record);
    rid
}

/// A candidate as plain code reads a hit's: placed, Established and
/// written in the query's period.
fn candidate(record: &RecordId, seq: Seq) -> Candidate {
    Candidate {
        record: record.clone(),
        seq,
        kind: Kind::Turn,
        path: Some("hook-stop".into()),
        matched: None,
        written: Period(5198),
        grade: Grade::Established,
        score: 120,
        ticks: 0,
        erased: false,
        withdrawn: false,
        place: Some("b1".into()),
        also: Vec::new(),
        citations: 0,
        terms: 1,
    }
}

fn hits(a: &Answer) -> Vec<RecordId> {
    a.hits.iter().map(|h| h.record.clone()).collect()
}

struct CutAtDataKeyDeletion;

impl FaultPoint for CutAtDataKeyDeletion {
    fn at(&mut self, _: Step) -> Result<(), VaultError> {
        Ok(())
    }

    fn erasure(&mut self, step: ErasureStep) -> Result<(), VaultError> {
        if step == ErasureStep::DataKeyDeleted {
            return Err(VaultError::Io(std::io::ErrorKind::Interrupted));
        }
        Ok(())
    }
}

#[test]
fn snapshot_rebuilds_after_a_cut_at_data_key_deleted_on_both_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let shipped = pneuma_decide::shipped().unwrap();
    let rules = |s, t| shipped.records(s, t);
    let seams = pneuma_vault::Seams {
        keys: Box::new(MemKeyStore::new()),
        entropy: Box::new(SeededEntropy::new(b"snapshot-cut")),
        durable: Box::new(SyncDurable),
        faults: Box::new(CutAtDataKeyDeletion),
    };
    let mut v = Vault::<MemLog>::init(
        dir.path(),
        seams,
        Box::new(SystemClock),
        "snapshot-cut",
        &pneuma_vault::Key::new(&[0x5e; 32]).unwrap(),
        [7; 32],
        &rules,
    )
    .unwrap();
    let mut batch = CaptureBatch::default();
    let record = sealed(&mut v, &mut batch, 3, |h| turn(h, 3));
    v.write_capture(&batch).unwrap();
    let signer = v.store_signer().unwrap().unwrap();
    v.checkpoint(&signer).unwrap();
    v = v.reopen(&rules).unwrap();
    let index =
        ExactIndex::rebuild(v.facts(), Seq(u64::MAX), &VaultTexts(&v), v.term_key()).unwrap();
    index.seal_snapshot(&mut v, shipped).unwrap();
    let scope = Scope {
        client: "claude-code".into(),
        scope: key32(1),
    };
    assert!(index
        .lookup(&scope, &index.term_id("marmalade"))
        .unwrap()
        .contains(&&record));
    assert!(matches!(
        ExactIndex::open_snapshot(&v, shipped, &VaultTexts(&v)).unwrap(),
        OpenedIndex::Loaded(_)
    ));
    let head = v.log().head().unwrap();
    let checked = v.open_check().clone();
    let generation = v.generation();
    let snapshot = dir.path().join("exact-index");
    let sealed_before = std::fs::read(&snapshot).unwrap();

    let why = ErasureReason {
        by: PERSON.into(),
        kept: None,
    };
    let interrupted = v.erase(&record, &why, &X25519Seal, &mut []);
    assert_eq!(
        interrupted.result.unwrap_err(),
        VaultError::Io(std::io::ErrorKind::Interrupted)
    );
    let mut v = interrupted.vault.unwrap();
    for _ in 0..2 {
        v = v.reopen(&rules).unwrap();
        assert_eq!(v.generation(), generation);
        assert_eq!(v.log().head().unwrap(), head);
        assert_eq!(v.open_check(), &checked);
        assert_eq!(std::fs::read(&snapshot).unwrap(), sealed_before);
        assert_eq!(v.open_blob(&record).unwrap().0, BlobState::Missing);
        let OpenedIndex::Rebuilt(rebuilt) =
            ExactIndex::open_snapshot(&v, shipped, &VaultTexts(&v)).unwrap()
        else {
            panic!("the dropped data key must invalidate the snapshot");
        };
        assert!(rebuilt
            .lookup(&scope, &rebuilt.term_id("marmalade"))
            .is_none());
    }
}

#[test]
fn recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record() {
    let dir = tempfile::tempdir().unwrap();
    let shipped = pneuma_decide::shipped().unwrap();
    let rules = |s, t| shipped.records(s, t);
    let seams = pneuma_vault::Seams {
        keys: Box::new(MemKeyStore::new()),
        entropy: Box::new(SeededEntropy::new(b"recall-erasure")),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    let mut v: Vault<MemLog> = Vault::init(
        &dir.path().join("vault"),
        seams,
        Box::new(SystemClock),
        "recall-test",
        &pneuma_vault::Key::new(&[0x5e; 32]).unwrap(),
        [7; 32],
        &rules,
    )
    .unwrap();
    // The person's paste, then the hook capture of the same words, which
    // a witness event joins to the paste.
    let mut a = CaptureBatch::default();
    let pasted = sealed(&mut v, &mut a, 3, |h| paste(h, 3));
    v.write_capture(&a).unwrap();
    let mut b = CaptureBatch::default();
    let hooked = sealed(&mut v, &mut b, 4, |h| turn(h, 4));
    b.records.push(witness(&hooked, &pasted));
    v.write_capture(&b).unwrap();
    let signer = v.store_signer().unwrap().unwrap();
    v.checkpoint(&signer).unwrap();
    v = v.reopen(&rules).unwrap();
    let mut ix =
        ExactIndex::rebuild(v.facts(), Seq(u64::MAX), &VaultTexts(&v), v.term_key()).unwrap();
    // The vault and recall entry points must agree on the shipped hashes.
    // A round trip through recall alone could use the same wrong hashes twice.
    let hashes = shipped.sets().map(|set| set.hash());
    ix.seal_snapshot(&mut v, shipped).unwrap();
    let sealed_index = v.open_index_snapshot(&hashes).unwrap().unwrap();
    assert_eq!(sealed_index.as_slice(), ix.saved());
    // A file holding the index's text form, as one did before the saved
    // form, is not read as good: the index is rebuilt from the log.
    v.seal_index_snapshot(ix.seq(), &hashes, ix.bytes())
        .unwrap();
    assert!(matches!(
        ExactIndex::open_snapshot(&v, shipped, &VaultTexts(&v)).unwrap(),
        OpenedIndex::Rebuilt(rebuilt) if rebuilt == ix
    ));
    v.seal_index_snapshot(ix.seq(), &hashes, ix.saved())
        .unwrap();
    assert!(matches!(
        ExactIndex::open_snapshot(&v, shipped, &VaultTexts(&v)).unwrap(),
        OpenedIndex::Loaded(loaded) if loaded == ix
    ));
    let scope = Scope {
        client: "claude-code".into(),
        scope: key32(1),
    };
    let reached = |ix: &ExactIndex| {
        ix.lookup(&scope, &ix.term_id("marmalade")).map(|ids| {
            ids.into_iter()
                .cloned()
                .collect::<std::collections::BTreeSet<RecordId>>()
        })
    };
    assert_eq!(reached(&ix), Some([pasted.clone(), hooked.clone()].into()));

    // The hook capture erased: its result names the paste.
    let why = ErasureReason {
        by: PERSON.into(),
        kept: None,
    };
    let erased = v.erase(&hooked, &why, &X25519Seal, &mut []);
    let e = erased.result.unwrap();
    assert_eq!(e.tombstone.copies, [pasted.clone()].into());
    let v = erased.vault.unwrap();
    // The index kept in step takes the tombstone, and holds what the log
    // rebuilds: the paste alone.
    let tombstone = v.facts().items().last().unwrap();
    assert_eq!(tombstone.record.kind, Kind::Erasure);
    ix.apply(tombstone, &VaultTexts(&v)).unwrap();
    let rebuilt =
        ExactIndex::rebuild(v.facts(), Seq(u64::MAX), &VaultTexts(&v), v.term_key()).unwrap();
    assert!(matches!(
        ExactIndex::open_snapshot(&v, shipped, &VaultTexts(&v)).unwrap(),
        OpenedIndex::Rebuilt(after_erasure) if after_erasure == rebuilt
    ));
    assert_eq!(ix, rebuilt);
    assert_eq!(reached(&ix), Some([pasted.clone()].into()));
    assert_eq!(ix.doc(&hooked), None);

    // Recall of the erased record's words: the paste, matched to a
    // capture and read as a hit's candidate, is the hit, checked by the
    // vault.
    let q = Query::new("marmalade");
    let s = Search {
        read: ix.seq(),
        now: Period(5198),
        place: None,
        includes: None,
        filter: q.filter(),
        limit: 20,
        of: 1,
        unknown: 0,
    };
    let mut copy = candidate(&pasted, ix.doc(&pasted).unwrap().seq);
    copy.path = Some("paste".into());
    copy.matched = Some(true);
    let a = answer(shipped, &s, std::slice::from_ref(&copy), &mut |r| {
        v.verified(r)
    })
    .unwrap();
    assert_eq!(hits(&a), std::slice::from_ref(&pasted));
    assert_eq!(a.checked, std::slice::from_ref(&pasted));
    // Never the erased record: reached by a stale index and named erased,
    // it is skipped; named live, the vault's check fails it.
    let mut gone = candidate(&hooked, Seq(1));
    gone.erased = true;
    let a = answer(shipped, &s, &[copy.clone(), gone.clone()], &mut |r| {
        v.verified(r)
    })
    .unwrap();
    assert_eq!(hits(&a), std::slice::from_ref(&pasted));
    assert!(a.why_not.contains(&"erased"), "{:?}", a.why_not);
    gone.erased = false;
    assert!(!v.verified(&hooked).unwrap());
    let a = answer(shipped, &s, &[gone], &mut |r| v.verified(r)).unwrap();
    assert!(a.hits.is_empty());
    assert_eq!(a.abstain, Some(AbstainReason::NoneVerified));
}
