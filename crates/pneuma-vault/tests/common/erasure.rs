//! Shared by the erasure tests: a fault point that stops an erasure after a
//! step, a derived store that keeps record ids, a vault holding a turn and
//! each kind of matching copy, and the list of what an erasure left that it
//! should have removed.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;
use std::rc::Rc;

use evidence_store::{LogRead, Receipt};
use pneuma_profile::{Actor, Content, Data, Kind, Record, RecordId, Subject, SubjectType};
use pneuma_vault::{
    open_snapshot, BlobId, CaptureBatch, Derived, ErasureReason, ErasureStep, FaultPoint, IdemKey,
    KeyFile, KeyStore, Ledger, Seams, SeededEntropy, Step, Vault, VaultError, IDEM_FILE, IDEM_ROLE,
};

use super::writes::{
    capture, id, idem, prompt, shipped, signer, store_seed, turn, witness, Rig, Ticks, NAME,
    RECOVERY,
};

/// The person who asks for each erasure: a made-up id.
pub const PERSON: &str = "human:5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";

/// The derived store's role in these tests.
pub const ROLE: &str = "exact";

/// A fault point that records each erasure step and stops the next erasure
/// once after the step it is given, as a crash would. Changes and batches
/// run through.
#[derive(Clone, Default)]
pub struct Halt(Rc<RefCell<(Option<ErasureStep>, Vec<ErasureStep>)>>);

impl Halt {
    /// Stop the next erasure after `step`, once.
    pub fn at(&self, step: ErasureStep) {
        self.0.borrow_mut().0 = Some(step);
    }

    /// The steps seen since the last call.
    pub fn take(&self) -> Vec<ErasureStep> {
        std::mem::take(&mut self.0.borrow_mut().1)
    }
}

impl FaultPoint for Halt {
    fn at(&mut self, _step: Step) -> Result<(), VaultError> {
        Ok(())
    }

    fn erasure(&mut self, step: ErasureStep) -> Result<(), VaultError> {
        let mut h = self.0.borrow_mut();
        h.1.push(step);
        if h.0 == Some(step) {
            h.0 = None;
            return Err(VaultError::Io(std::io::ErrorKind::Interrupted));
        }
        Ok(())
    }
}

/// A derived store that keeps the ids of the records it holds, one to a
/// line, and the last seq it read.
#[derive(Clone, Debug, Default)]
pub struct Ids {
    pub role: String,
    pub ids: BTreeSet<RecordId>,
    pub seq: u64,
}

impl Ids {
    pub fn of(role: &str, ids: &[&RecordId]) -> Ids {
        Ids {
            role: role.into(),
            ids: ids.iter().map(|&r| r.clone()).collect(),
            seq: 9,
        }
    }
}

impl Derived for Ids {
    fn role(&self) -> &str {
        &self.role
    }

    fn drop_record(&mut self, id: &RecordId) {
        self.ids.remove(id);
    }

    fn snapshot(&self) -> (u64, Vec<u8>) {
        let body: Vec<&str> = self.ids.iter().map(RecordId::as_str).collect();
        (self.seq, body.join("\n").into_bytes())
    }
}

/// Seams over a rig's key store and sync record, entropy from `seed`, and
/// the halt as their fault point.
pub fn halt_seams(rig: &Rig, halt: &Halt, seed: &[u8]) -> Seams {
    Seams {
        keys: Box::new(rig.store()),
        entropy: Box::new(SeededEntropy::new(seed)),
        durable: Box::new(rig.syncs.clone()),
        faults: Box::new(halt.clone()),
    }
}

/// A turn's words, which are also its witness bytes.
pub const WORDS: &str = "synthetic turn to erase";

/// The records in the vault an erasure test starts from.
pub struct Scene {
    pub halt: Halt,
    /// The turn the tests erase. Its blob carries two keys: `event`, built
    /// as from a client event id, and `witnessed`, as from the witness
    /// hash.
    pub turn: RecordId,
    /// Its prompt, which a witness event names as the turn's copy.
    pub prompt: RecordId,
    /// A second version of the turn: the same client, session, turn key
    /// and prompt.
    pub sibling: RecordId,
    /// A prompt whose witness bytes are the turn's: a same-hash copy.
    pub paste: RecordId,
    /// A prompt a witness event names as holding the turn as its copy.
    pub quote: RecordId,
    /// A turn a fold names with the turn.
    pub folded: RecordId,
    /// A prompt nothing joins to the turn, which a witness event names.
    pub other: RecordId,
    /// A prompt only a turn's profile data names.
    pub named: RecordId,
    /// That turn, which nothing joins to the erased turn.
    pub unrelated: RecordId,
    pub event: IdemKey,
    pub witnessed: IdemKey,
    /// The receipts of the batch that wrote the turn.
    pub receipts: Vec<Receipt>,
    /// The batches of blob records that stay, with the words of each blob.
    pub kept: Vec<(RecordId, Vec<u8>)>,
    /// What the vault held before the erasure.
    pub before: Before,
}

/// What an erasure's checks compare with.
#[derive(Clone, Debug)]
pub struct Before {
    pub generation: u64,
    pub snapshot: Vec<u8>,
    /// The blob ids of the turn's blob files.
    pub blobs: Vec<BlobId>,
    pub head: u64,
}

/// One blob record of a batch: its record, sealed with its blob.
fn blob(
    v: &mut Vault<impl Ledger>,
    batch: &mut CaptureBatch,
    witness_bytes: &str,
    words: &str,
    keys: Vec<IdemKey>,
    make: impl FnOnce(&str) -> Record,
) -> RecordId {
    let plain = v
        .plain(witness_bytes.as_bytes(), keys, words.as_bytes())
        .unwrap();
    let record = make(&plain.content_hash().unwrap());
    let rid = id(&record);
    let sealed = v.seal_blob(&plain, &rid).unwrap();
    batch.blobs.push((rid.clone(), sealed));
    batch.records.push(record);
    rid
}

/// A fold of these versions, by the service.
pub fn fold(subject: &RecordId, versions: &[&RecordId]) -> Record {
    Record {
        kind: Kind::Fold,
        subject: Subject {
            kind: SubjectType::Record,
            key: subject.to_string(),
        },
        actor: Actor::Service,
        at: "2026-12-05T00:00:00.000Z".into(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            (
                "versions",
                Data::set(versions.iter().map(|r| Data::text(r.as_str()))),
            ),
            ("carried", Data::text(versions[0].as_str())),
        ])),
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

/// A vault on log `L` holding the turn to erase and one copy of each kind:
/// the turn and its prompt as one batch, then a checkpoint, then the
/// witness event of the turn by its prompt, a sibling, a paste, a quote
/// with its witness event, an unrelated capture, a fold of the turn with
/// that capture's turn, and the map sealed.
pub fn scene<L: Ledger>(rig: &Rig) -> (Vault<L>, Scene) {
    let halt = Halt::default();
    let mut v = Vault::<L>::init(
        &rig.dir(),
        halt_seams(rig, &halt, b"erasure"),
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        RECOVERY,
        &shipped,
    )
    .unwrap();
    let event = idem(1, 1);
    let witnessed = idem(1, 2);
    let mut a = CaptureBatch::default();
    let p = blob(
        &mut v,
        &mut a,
        "its prompt",
        "its prompt",
        vec![idem(1, 0)],
        |h| prompt(h, 1000),
    );
    let t = blob(&mut v, &mut a, WORDS, WORDS, vec![event, witnessed], |h| {
        turn(h, 1001)
    });
    let receipts = v.write_capture(&a).unwrap().into_receipts();
    v.checkpoint(&signer()).unwrap();

    let mut b = CaptureBatch::default();
    b.records.push(witness(&t, &p));
    let s = blob(
        &mut v,
        &mut b,
        "another version",
        "another version",
        vec![idem(2, 0)],
        |h| turn(h, 1001),
    );
    let paste = blob(
        &mut v,
        &mut b,
        WORDS,
        "pasted, redacted",
        vec![idem(3, 0)],
        |h| prompt(h, 3000),
    );
    let quote = blob(
        &mut v,
        &mut b,
        "a quote",
        "a quote",
        vec![idem(4, 0)],
        |h| prompt(h, 4000),
    );
    b.records.push(witness(&quote, &t));
    v.write_capture(&b).unwrap();

    let c = capture(&mut v, 5);
    v.write_capture(&c).unwrap();
    let other = c.blobs[0].0.clone();
    let folded = c.blobs[1].0.clone();
    v.append_events(&[fold(&other, &[&t, &folded])]).unwrap();

    let mut d = CaptureBatch::default();
    let named = blob(
        &mut v,
        &mut d,
        "seventh prompt",
        "seventh prompt",
        vec![idem(7, 0)],
        |h| prompt(h, 7000),
    );
    let unrelated = blob(
        &mut v,
        &mut d,
        "seventh turn",
        "seventh turn",
        vec![idem(7, 1)],
        |h| {
            let mut r = turn(h, 7001);
            if let Data::Map(fields) = &mut r.data {
                fields.insert("prompt".into(), Data::set([Data::text(named.as_str())]));
            }
            r
        },
    );
    v.write_capture(&d).unwrap();
    v.seal_map().unwrap();

    let keys = rig.keys();
    let before = Before {
        generation: keys.generation,
        snapshot: keys.snapshot.as_bytes().to_vec(),
        blobs: blob_ids(&rig.dir(), &t),
        head: v.log().head().unwrap().seq,
    };
    assert_eq!(before.blobs.len(), 1);
    let words = |w: &str| w.as_bytes().to_vec();
    let kept = vec![
        (p.clone(), words("its prompt")),
        (s.clone(), words("another version")),
        (paste.clone(), words("pasted, redacted")),
        (quote.clone(), words("a quote")),
        (other.clone(), words("synthetic text 5.0")),
        (folded.clone(), words("synthetic text 5.1")),
        (named.clone(), words("seventh prompt")),
        (unrelated.clone(), words("seventh turn")),
    ];
    halt.take();
    let scene = Scene {
        halt,
        turn: t,
        prompt: p,
        sibling: s,
        paste,
        quote,
        folded,
        other,
        named,
        unrelated,
        event,
        witnessed,
        receipts,
        kept,
        before,
    };
    (v, scene)
}

/// The ids of the blob files in a record's folder.
pub fn blob_ids(dir: &Path, record: &RecordId) -> Vec<BlobId> {
    let folder = pneuma_vault::blob_folder(dir, record);
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .map(|e| BlobId::parse(e.unwrap().file_name().to_str().unwrap()).unwrap())
        .collect()
}

/// Asked by the person, keeping the event key.
pub fn reason(kept: Option<IdemKey>) -> ErasureReason {
    ErasureReason {
        by: PERSON.into(),
        kept,
    }
}

/// The writer number, CER's `epoch`, of the entry at `seq`.
pub fn writer_at(log: &dyn LogRead, seq: u64) -> u64 {
    let (_, line) = log.lines(seq, 1).unwrap().pop().unwrap();
    let entry = super::reads::entry_of(&line);
    let v: serde_json::Value = serde_json::from_str(entry).unwrap();
    v["epoch"].as_u64().unwrap()
}

/// The body of the snapshot file `name` of this role, if it opens under
/// this key file's snapshot key.
pub fn snapshot_body(dir: &Path, name: &str, role: &str, keys: &KeyFile) -> Option<Vec<u8>> {
    let file = std::fs::read(dir.join(name)).ok()?;
    open_snapshot(&file, role, &keys.snapshot)
        .ok()
        .map(|(_, body)| body.to_vec())
}

/// What an erasure of `record` left that it should have removed, or did
/// not do, one line each; empty when every step ran (contract section
/// 15.7). `derived` is the test's derived store after the erasure.
pub fn problems<L: Ledger>(
    rig: &Rig,
    v: &Vault<L>,
    record: &RecordId,
    keys_of: &[IdemKey],
    kept: Option<IdemKey>,
    before: &Before,
    derived: &Ids,
) -> Vec<String> {
    let mut out = Vec::new();
    let keys = rig.keys();
    let dir = rig.dir();
    // Step 1.
    if before.blobs.iter().any(|b| keys.data.contains_key(b)) {
        out.push("a data key remains".into());
    }
    // Steps 2 and 3.
    if keys.generation <= before.generation
        || keys.snapshot.as_bytes() == before.snapshot.as_slice()
    {
        out.push("the key file did not change".into());
    }
    if rig.store().generations().unwrap() != vec![keys.generation] {
        out.push("another key-encryption key remains".into());
    }
    if std::fs::read_dir(&dir)
        .unwrap()
        .any(|e| e.unwrap().file_name().to_str().unwrap().ends_with(".next"))
    {
        out.push("a next key file remains".into());
    }
    // Step 4.
    if pneuma_vault::blob_folder(&dir, record).exists() {
        out.push("the blob remains".into());
    }
    for key in keys_of {
        let held = v.holder(key);
        if Some(*key) == kept {
            if held.as_ref() != Some(record) {
                out.push("the kept key is gone".into());
            }
        } else if held.is_some() {
            out.push("an idempotency row remains".into());
        }
    }
    if v.witness_of(record).is_some() {
        out.push("the witness row remains".into());
    }
    if derived.ids.contains(record) {
        out.push("a derived entry remains".into());
    }
    // Step 5.
    if snapshot_body(&dir, IDEM_FILE, IDEM_ROLE, &keys).is_none() {
        out.push("the map is not sealed under the new key".into());
    }
    match snapshot_body(&dir, &derived.role, &derived.role, &keys) {
        None => out.push("the derived store is not sealed under the new key".into()),
        Some(body) if String::from_utf8_lossy(&body).contains(record.as_str()) => {
            out.push("the derived snapshot holds the record".into());
        }
        Some(_) => {}
    }
    // Steps 6 and 7.
    let head = v.log().head().unwrap().seq;
    let tombstone = (before.head + 1..=head).find(|&seq| {
        let (_, line) = v.log().lines(seq, 1).unwrap().pop().unwrap();
        line.contains("\"pneuma/erasure@1\"") && line.contains(record.as_str())
    });
    match tombstone {
        None => out.push("no tombstone".into()),
        Some(seq) => {
            if writer_at(v.log(), seq) <= writer_at(v.log(), before.head) {
                out.push("the writer was not opened again".into());
            }
        }
    }
    if !v.is_erased(record) {
        out.push("the record is not erased".into());
    }
    out
}
