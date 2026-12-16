//! Gate B (foundation 7.2; contract section 8): seeded erasures interleaved
//! in every scripted session, written through a vault on `SqliteLog`.
//!
//! Each of the state contract's scripted sessions (`spikes/vectors/state/
//! sessions.json`) is written through a vault as the app's one writer
//! would: each write batch in log order, a blob record with a blob of its
//! own, and after each batch the events the fold lists as due, written as
//! the next batch until none is due. At seeded points between batches the
//! person erases a live blob record through `Vault::erase`, one that a
//! verified use cites when there is one; the session's own erasures are
//! made through the vault too. Then:
//!
//! - the verifier replays every written event from the logged facts, its
//!   check facts among them, and gives the written grades: no finding and
//!   no deferred difference, with the erased records listed as erased;
//! - each erased record keeps every item it counted before its erasure
//!   and counts none after it (question 4's default);
//! - the byte re-checks report `blob-altered` for a live blob with a byte
//!   changed and `blob-missing` for one whose file is gone, and never a
//!   finding for an erased record.
//!
//! The scenarios of `scenarios/` get the same seeded erasures through the
//! runner, on `SqliteLog`.

#![allow(clippy::unwrap_used)]
// Reads the state contract's vector file and the vault's blob files.
#![allow(clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use evidence_log::SubjectKey;
use evidence_store::{LogRead, ScriptClock, SeedSigner, SqliteLog};
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, AtForm, Content, Data, FactLog, Kind, LogItem,
    PrevForm, Record, RecordId, RunStamp, Seq, Subject, SubjectType, Timestamp, SYSTEM,
};
use pneuma_state::State;
use pneuma_synth::{advance, NoSync, Runner, Scenario, Words};
use pneuma_vault::{
    blob_folder, CaptureBatch, ErasureReason, FileKeyStore, NoFaults, Seams, SeededEntropy,
    SyncDurable, Vault, X25519Seal,
};
use pneuma_verify::{verify_vault, Finding, Report};
use serde_json::Value;

/// The person who asks for each seeded erasure: synthetic.
const PERSON: &str = "human:e2a5e0e2a5e0e2a5e0e2a5e0e2a5e000";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn shipped() -> &'static pneuma_decide::Shipped {
    pneuma_decide::shipped().unwrap()
}

fn rules(read: Seq, received: Timestamp) -> Vec<Record> {
    shipped().records(read, received)
}

/// The state contract's scripted sessions.
fn sessions() -> Vec<Value> {
    let path = root().join("spikes/vectors/state/sessions.json");
    let v: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(v["contract"], "state");
    v["cases"].as_array().unwrap().clone()
}

/// Profile data from a vector's JSON.
fn data(v: &Value) -> Data {
    match v {
        Value::String(s) => Data::text(s.as_str()),
        Value::Array(items) => Data::List(items.iter().map(data).collect()),
        Value::Object(fields) => Data::map(fields.iter().map(|(k, v)| (k.as_str(), data(v)))),
        other => panic!("not profile data: {other}"),
    }
}

/// The typed record a vector's JSON gives.
fn record(r: &Value) -> Record {
    let actor = &r["actor"];
    let id = actor["id"].as_str().unwrap().to_string();
    let actor = match actor["kind"].as_str().unwrap() {
        "service" => Actor::Service,
        "human" => Actor::Human { id },
        "agent" => Actor::Agent {
            id,
            on_behalf_of: actor["on_behalf_of"].as_str().unwrap().to_string(),
        },
        other => panic!("actor kind {other}"),
    };
    let content = match r["content"].get("hash") {
        Some(hash) => Content::Blob {
            hash: hash.as_str().unwrap().to_string(),
        },
        None => Content::Inline(data(&r["content"]["inline"])),
    };
    Record {
        kind: Kind::from_name(r["kind"].as_str().unwrap()).unwrap(),
        subject: Subject {
            kind: SubjectType::from_name(r["subject"]["type"].as_str().unwrap()).unwrap(),
            key: r["subject"]["key"].as_str().unwrap().to_string(),
        },
        actor,
        at: r["at"].as_str().unwrap().to_string(),
        prev: r["prev"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| RecordId::parse(id.as_str().unwrap()).unwrap())
            .collect(),
        content,
        data: data(&r["data"]),
    }
}

/// A vector's JSON with every record id the session wrote replaced by the
/// id the vault's copy of that record has; a pair's halves are put back in
/// byte order.
fn remap(v: &Value, ids: &BTreeMap<String, String>) -> Value {
    match v {
        Value::String(s) if s.contains(',') && s.split(',').all(|p| ids.contains_key(p)) => {
            let mut parts: Vec<&str> = s.split(',').map(|p| ids[p].as_str()).collect();
            parts.sort_unstable();
            Value::from(parts.join(","))
        }
        Value::String(s) => Value::from(ids.get(s).cloned().unwrap_or_else(|| s.clone())),
        Value::Array(items) => Value::Array(items.iter().map(|x| remap(x, ids)).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(k, x)| (k.clone(), remap(x, ids)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Whether the fold writes this record: a grade event, or a link event
/// whose stamp names a rule set (state contract, reading 41).
fn fold_written(r: &Record) -> bool {
    match r.kind {
        Kind::Grade => true,
        Kind::Link => RunStamp::from_data(&r.data).is_some_and(|s| !s.rules.is_empty()),
        _ => false,
    }
}

fn received(v: &Value) -> Timestamp {
    evidence_core::time::parse(v["received_at"].as_str().unwrap()).unwrap()
}

fn seq_of(v: &Value) -> u64 {
    v["seq"].as_str().unwrap().parse().unwrap()
}

/// A seeded choice below `n`.
fn below(rng: &mut Words, n: usize) -> usize {
    usize::try_from((rng.next_u64() >> 32) % n as u64).unwrap()
}

/// An erasure the test made, and the record's items just before it.
struct Made {
    record: RecordId,
    kind: Kind,
    /// Whether a verified use cited it before its erasure.
    cited: bool,
    tombstone: Seq,
    items: Vec<(pneuma_state::Counted, Seq)>,
}

/// A scripted session written through a vault on `SqliteLog`.
struct Writer {
    _dir: tempfile::TempDir,
    vault: Option<Vault<SqliteLog>>,
    clock: ScriptClock,
    state: State,
    /// Each vector record id, as the vault's copy of it.
    ids: BTreeMap<String, String>,
    /// Each vector seq, as the vault seq of its record, or for an event the
    /// fold writes, the vault's head once the events due were written.
    seqs: BTreeMap<u64, u64>,
    /// Each vault seq's `received_at`.
    times: BTreeMap<u64, Timestamp>,
    made: Vec<Made>,
    blobs: u64,
}

impl Writer {
    fn new(name: &str, first: Timestamp) -> Writer {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let clock = ScriptClock::from_timestamps([]);
        // The genesis and the shipped sets, just before the session's
        // first batch.
        clock.push(Timestamp {
            secs: first.secs - 1,
            nanos: 0,
        });
        clock.push(Timestamp {
            secs: first.secs - 1,
            nanos: 1_000_000,
        });
        let seams = Seams {
            keys: Box::new(FileKeyStore::open(&root.join("kek"), &[], SyncDurable).unwrap()),
            entropy: Box::new(SeededEntropy::new(name.as_bytes())),
            durable: Box::new(NoSync),
            faults: Box::new(NoFaults),
        };
        let signer = SeedSigner::from_hex(&"5e".repeat(32)).unwrap();
        let vault = Vault::<SqliteLog>::init(
            &root.join("vault"),
            seams,
            Box::new(clock.clone()),
            "gate-b",
            &signer,
            [7; 32],
            &rules,
        )
        .unwrap();
        let mut w = Writer {
            _dir: dir,
            vault: Some(vault),
            clock,
            state: State::new(shipped()),
            ids: BTreeMap::new(),
            seqs: BTreeMap::new(),
            times: BTreeMap::new(),
            made: Vec::new(),
            blobs: 0,
        };
        w.catch_up();
        w
    }

    fn vault(&self) -> &Vault<SqliteLog> {
        self.vault.as_ref().unwrap()
    }

    fn head(&self) -> u64 {
        LogRead::head(self.vault().log()).unwrap().seq
    }

    fn catch_up(&mut self) {
        let vault = self.vault.as_ref().unwrap();
        let new: Vec<LogItem> = vault
            .facts()
            .upto(Seq(u64::MAX))
            .iter()
            .filter(|i| i.seq > self.state.head())
            .cloned()
            .collect();
        for item in &new {
            self.times.insert(item.seq.0, item.received_at);
            if let Err(e) = self.state.apply(item) {
                panic!("{e:?}: {:?}", item.record);
            }
        }
    }

    /// The next batch's time: `wanted`, or a millisecond past the last
    /// batch's when that is not past it.
    fn open_at(&mut self, wanted: Option<Timestamp>) {
        let last = self.vault().last_received();
        let next = advance(last, 1);
        let t = match wanted {
            Some(w) if (w.secs, w.nanos) >= (next.secs, next.nanos) => w,
            _ => next,
        };
        self.clock.push(t);
    }

    /// A vector record as the vault writes it: its ids remapped, its stamp
    /// read at the vault's seq for the vector's, its period and derived
    /// `at` from that seq's time, and its `prev` the heads of its kind and
    /// subject now.
    fn convert(&self, item: &Value, vector_head: u64) -> Record {
        let mut r = record(&remap(&item["record"], &self.ids));
        if r.kind.prev() == PrevForm::Replaces {
            // The heads of its subject and lane in the vault's log.
            let subject = SubjectKey {
                system: SYSTEM.to_string(),
                r#type: r.subject.kind.name().to_string(),
                key: r.subject.key.clone(),
            };
            let mut heads: Vec<RecordId> =
                LogRead::heads(self.vault().log(), &subject, r.kind.lane())
                    .unwrap()
                    .iter()
                    .map(|h| RecordId::parse(h).unwrap())
                    .collect();
            heads.sort();
            r.prev = heads;
        }
        let read = r
            .data
            .get("read")
            .and_then(Data::as_text)
            .map(|t| t.parse::<u64>().unwrap());
        if let Some(read) = read {
            let at = if read == vector_head {
                self.head()
            } else {
                *self.seqs.range(..=read).next_back().unwrap().1
            };
            let time = self.times[&at];
            if let Data::Map(fields) = &mut r.data {
                fields.insert("read".into(), Data::text(at.to_string()));
                fields.insert("period".into(), Data::text(period_of(time).0.to_string()));
            }
            if r.kind.at() == AtForm::Derived {
                let prev_ats: Vec<Timestamp> = r
                    .prev
                    .iter()
                    .map(|p| {
                        let held = self.vault().facts().by_id(p).unwrap();
                        evidence_core::time::parse(&held.record.at).unwrap()
                    })
                    .collect();
                r.at = deterministic_at(time, &prev_ats);
            }
        }
        r
    }

    /// Write vector items as one batch, each blob record with a blob of
    /// its own, at `wanted` or just after the last batch.
    fn write(&mut self, items: &[&Value], wanted: Timestamp) {
        if items.is_empty() {
            return;
        }
        let vector_head = seq_of(items[0]) - 1;
        let mut batch = CaptureBatch::default();
        let mut olds = Vec::new();
        for item in items {
            let mut r = self.convert(item, vector_head);
            if let Content::Blob { hash } = &r.content {
                self.blobs += 1;
                let text = format!("gate b blob {} of {hash}", self.blobs);
                let vault = self.vault.as_mut().unwrap();
                let plain = vault
                    .plain(text.as_bytes(), Vec::new(), text.as_bytes())
                    .unwrap();
                r.content = Content::Blob {
                    hash: plain.content_hash().unwrap(),
                };
                let id = seal(&r).unwrap().0;
                let blob = vault.seal_blob(&plain, &id).unwrap();
                batch.blobs.push((id, blob));
            }
            let id = seal(&r).unwrap().0;
            self.ids
                .insert(item["id"].as_str().unwrap().to_string(), id.to_string());
            olds.push(seq_of(item));
            batch.records.push(r);
        }
        self.open_at(Some(wanted));
        let written = self.vault.as_mut().unwrap().write_capture(&batch).unwrap();
        for (old, receipt) in olds.iter().zip(written.receipts()) {
            assert!(!receipt.duplicate);
            self.seqs.insert(*old, receipt.seq);
        }
        self.catch_up();
    }

    /// The events the fold lists as due, each list written as a batch of
    /// its own, until none is due.
    fn settle(&mut self) {
        for _ in 0..8 {
            let now = self.state.head_period().unwrap();
            let due = self.state.due_events(now).unwrap();
            if due.is_empty() {
                return;
            }
            self.open_at(None);
            self.vault.as_mut().unwrap().append_events(&due).unwrap();
            self.catch_up();
        }
        panic!("events still due");
    }

    /// The person's erasure of a record through the vault.
    fn erase(&mut self, record: &RecordId, by: &str, wanted: Option<Timestamp>) {
        if self.vault().is_erased(record) {
            return;
        }
        let items = self
            .state
            .record(record)
            .map(|v| v.items.clone())
            .unwrap_or_default();
        let kind = self.vault().facts().by_id(record).unwrap().record.kind;
        let cited = self
            .live_blobs()
            .iter()
            .any(|(r, cited)| r == record && *cited);
        self.open_at(wanted);
        let why = ErasureReason {
            by: by.to_string(),
            kept: None,
        };
        let vault = self.vault.take().unwrap();
        let erased = vault.erase(record, &why, &X25519Seal, &mut []);
        self.vault = erased.vault;
        let receipt = erased.result.unwrap().receipt.unwrap();
        self.catch_up();
        self.made.push(Made {
            record: record.clone(),
            kind,
            cited,
            tombstone: Seq(receipt.seq),
            items,
        });
    }

    /// The live blob records, each with whether a verified use cites it.
    fn live_blobs(&self) -> Vec<(RecordId, bool)> {
        let facts = self.vault().facts();
        let cited: BTreeSet<String> = facts
            .items()
            .iter()
            .filter(|i| i.record.kind == Kind::Check)
            .filter_map(|i| match &i.record.content {
                Content::Inline(d)
                    if matches!(
                        d.get("check").and_then(Data::as_text),
                        Some("quote-match" | "id-match")
                    ) =>
                {
                    d.get("record").and_then(Data::as_list).map(|l| {
                        l.iter()
                            .filter_map(Data::as_text)
                            .map(str::to_string)
                            .collect::<Vec<_>>()
                    })
                }
                _ => None,
            })
            .flatten()
            .collect();
        facts
            .items()
            .iter()
            .filter(|i| matches!(i.record.content, Content::Blob { .. }))
            .filter(|i| !self.vault().is_erased(&i.id))
            .map(|i| (i.id.clone(), cited.contains(i.id.as_str())))
            .collect()
    }

    /// A seeded erasure: a live blob record, one a verified use cites when
    /// there is one and the draw says so.
    fn seeded_erasure(&mut self, rng: &mut Words) -> bool {
        let live = self.live_blobs();
        if live.is_empty() {
            return false;
        }
        let cited: Vec<&RecordId> = live.iter().filter(|(_, c)| *c).map(|(r, _)| r).collect();
        let pick = if !cited.is_empty() && below(rng, 2) == 0 {
            cited[below(rng, cited.len())].clone()
        } else {
            live[below(rng, live.len())].0.clone()
        };
        self.erase(&pick, PERSON, None);
        self.settle();
        true
    }
}

/// The written batches of a vector log: runs of items with one
/// `received_at`.
fn batches(log: &[Value]) -> Vec<Vec<&Value>> {
    let mut out: Vec<Vec<&Value>> = Vec::new();
    for item in log {
        match out.last_mut() {
            Some(b) if b[0]["received_at"] == item["received_at"] => b.push(item),
            _ => out.push(vec![item]),
        }
    }
    out
}

/// A scripted session written through a vault, with seeded erasures.
fn write_session(case: &Value, seed: u64) -> Writer {
    let name = case["name"].as_str().unwrap();
    let log = case["input"]["log"].as_array().unwrap();
    let mut rng = Words::new(seed).unwrap();
    let mut w = Writer::new(name, received(&log[0]));
    let all = batches(log);
    // One or two points between batches, never before the first.
    let points: BTreeSet<usize> = (0..1 + below(&mut rng, 2))
        .map(|_| 1 + below(&mut rng, all.len()))
        .collect();
    // An erasure due where no blob record is live yet waits for one.
    let mut owed = 0;
    for (n, batch) in all.iter().enumerate() {
        if points.contains(&n) {
            owed += 1;
        }
        while owed > 0 && w.seeded_erasure(&mut rng) {
            owed -= 1;
        }
        let mut run: Vec<&Value> = Vec::new();
        for item in batch {
            let r = record(&item["record"]);
            if fold_written(&r) {
                continue;
            }
            if r.kind == Kind::Erasure {
                w.write(&run, received(item));
                run.clear();
                let target = RecordId::parse(&w.ids[&r.subject.key]).unwrap();
                let Actor::Human { id } = &r.actor else {
                    panic!("an erasure by the person")
                };
                w.erase(&target, id, Some(received(item)));
                w.seqs.insert(seq_of(item), w.head());
                continue;
            }
            run.push(item);
        }
        w.write(&run, received(batch[0]));
        w.settle();
        let head = w.head();
        for item in batch {
            w.seqs.entry(seq_of(item)).or_insert(head);
        }
    }
    if points.contains(&all.len()) {
        owed += 1;
    }
    while owed > 0 && w.seeded_erasure(&mut rng) {
        owed -= 1;
    }
    w
}

/// The report has no finding and no deferred difference, lists exactly
/// the erased records, and gives the fold's grades.
fn replays(r: &Report, w: &Writer, what: &str) {
    assert!(r.findings.is_empty(), "{what}: {:?}", r.findings);
    assert!(r.deferred.is_empty(), "{what}: {:?}", r.deferred);
    assert!(r.passed(), "{what}");
    let erased: BTreeSet<&RecordId> = w
        .vault()
        .facts()
        .items()
        .iter()
        .filter(|i| i.record.kind == Kind::Erasure)
        .map(|i| {
            w.vault()
                .facts()
                .by_id(&RecordId::parse(&i.record.subject.key).unwrap())
                .map(|x| &x.id)
                .unwrap()
        })
        .collect();
    assert_eq!(
        r.erased.iter().collect::<BTreeSet<_>>(),
        erased,
        "{what}: the erased records"
    );
    let fold: Vec<(String, String)> = w
        .state
        .records()
        .iter()
        .map(|v| (v.record.clone(), v.graded.grade.name().to_string()))
        .collect();
    let mut got: Vec<(String, String)> = r
        .grades
        .iter()
        .map(|(id, g)| (id.to_string(), g.clone()))
        .collect();
    let mut want = fold;
    got.sort();
    want.sort();
    assert_eq!(got, want, "{what}: the grades");
}

/// Each record's newest grade event gives the grade the fold gives it.
fn written_grades_are_the_folds(w: &Writer, what: &str) {
    let mut newest: BTreeMap<&str, &Record> = BTreeMap::new();
    for i in w.vault().facts().items() {
        if i.record.kind == Kind::Grade {
            newest.insert(i.record.subject.key.as_str(), &i.record);
        }
    }
    for (record, event) in newest {
        let Content::Inline(inline) = &event.content else {
            panic!("a grade event is inline")
        };
        let written = inline.get("grade").and_then(Data::as_text).unwrap();
        let view = w.state.record(&RecordId::parse(record).unwrap()).unwrap();
        assert_eq!(written, view.graded.grade.name(), "{what}: {record}");
    }
}

/// Question 4's default: an erased record keeps every item it counted
/// before its erasure, and counts none from a fact after it.
fn erased_records_count_nothing_new(w: &Writer, what: &str) {
    for m in &w.made {
        let Some(view) = w.state.record(&m.record) else {
            continue;
        };
        assert!(view.erased, "{what}");
        for item in &m.items {
            assert!(view.items.contains(item), "{what}: {item:?} kept");
        }
        for (item, seq) in &view.items {
            assert!(
                *seq < m.tombstone,
                "{what}: {item:?} at {seq:?} after the erasure"
            );
        }
    }
}

/// The one blob file of a live record.
fn blob_file(v: &Vault<SqliteLog>, record: &RecordId) -> PathBuf {
    let folder = blob_folder(v.dir(), record);
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(files.len(), 1);
    files.pop().unwrap()
}

/// The findings of a check that names records, without the erased.
fn findings(r: &Report) -> Vec<(Finding, String)> {
    r.findings
        .iter()
        .map(|f| (f.finding, f.record.clone().unwrap_or_default()))
        .collect()
}

/// Byte re-checks (gate B): a live blob with one byte changed is
/// `blob-altered`, and one whose file is gone `blob-missing`, each for
/// that record alone; the erased records stay listed as erased. Gives
/// whether a live blob was left to re-check.
fn byte_rechecks(w: &Writer, what: &str) -> bool {
    let live = w.live_blobs();
    let Some((target, _)) = live.last() else {
        return false;
    };
    let v = w.vault();
    let head = Seq(w.head());
    let path = blob_file(v, target);
    let bytes = fs::read(&path).unwrap();
    let mut altered = bytes.clone();
    let mid = altered.len() / 2;
    altered[mid] ^= 1;
    fs::write(&path, &altered).unwrap();
    let r = verify_vault(v, head).unwrap();
    assert_eq!(
        findings(&r),
        [(Finding::BlobAltered, target.to_string())],
        "{what}"
    );
    assert!(!r.erased.is_empty(), "{what}");
    fs::remove_file(&path).unwrap(); // DELETE-OK(test: a planted missing blob)
    let r = verify_vault(v, head).unwrap();
    assert_eq!(
        findings(&r),
        [(Finding::BlobMissing, target.to_string())],
        "{what}"
    );
    fs::write(&path, &bytes).unwrap();
    assert!(verify_vault(v, head).unwrap().findings.is_empty(), "{what}");
    true
}

/// Gate B over one session; gives each erasure's kind and whether a
/// verified use cited it, and whether a live blob was left for the byte
/// re-checks.
fn gate_b_over(case: &Value, seed: u64) -> (Vec<(Kind, bool)>, bool) {
    let name = case["name"].as_str().unwrap();
    let what = format!("{name}, seed {seed}");
    let w = write_session(case, seed);
    assert!(!w.made.is_empty(), "{what}: an erasure made");
    let head = Seq(w.head());
    let r = verify_vault(w.vault(), head).unwrap();
    replays(&r, &w, &what);
    written_grades_are_the_folds(&w, &what);
    erased_records_count_nothing_new(&w, &what);
    let rechecked = byte_rechecks(&w, &what);
    (
        w.made.iter().map(|m| (m.kind, m.cited)).collect(),
        rechecked,
    )
}

/// The seed of a session's erasures.
fn seed_of(name: &str, n: u64) -> u64 {
    name.bytes()
        .fold(0x9e37_79b9_7f4a_7c15_u64 ^ n, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })
        .max(1)
}

#[test]
fn seeded_erasures_in_every_scripted_session_replay_to_the_written_grades() {
    let cases = sessions();
    assert!(cases.len() >= 25);
    let mut made = Vec::new();
    let mut unchecked = Vec::new();
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        let (erasures, rechecked) = gate_b_over(case, seed_of(name, 1));
        made.extend(erasures);
        if !rechecked {
            unchecked.push(name);
        }
    }
    // The byte re-checks run in every session that keeps a live blob: all
    // but four, whose seeded erasures leave none (contract section 8).
    assert_eq!(
        unchecked,
        [
            "H23-refused-claims",
            "H24-also",
            "H43-card-chat-off",
            "H50-card-erased-before-chat"
        ]
    );
    // The erasures reach cited turns, turns no use cites, and prompts,
    // and every one is made (contract section 8).
    let count = |f: &dyn Fn(&(Kind, bool)) -> bool| made.iter().filter(|m| f(m)).count();
    let tally = [
        made.len(),
        count(&|m| m.0 == Kind::Turn && m.1),
        count(&|m| m.0 == Kind::Turn && !m.1),
        count(&|m| m.0 == Kind::Prompt),
    ];
    assert_eq!(tally, [91, 12, 44, 35], "{made:?}");
}

/// A scenario of `scenarios/` played on `SqliteLog` with an erase step
/// before each of one or two seeded steps past its last capture, each of a
/// seeded live blob record; every outcome is the runner's own, as no
/// reference wrote them.
fn scenario_with_erasures(text: &str, seed: u64) {
    // The erasures read the vault's clock: a reading each minute for
    // three hours past the scenario's last.
    let mut v: Value = serde_json::from_str(text).unwrap();
    let clock = v["setup"]["vault_clock"].as_array_mut().unwrap();
    let last = evidence_core::time::parse(clock.last().unwrap().as_str().unwrap()).unwrap();
    for n in 1..=180 {
        let t = Timestamp {
            secs: last.secs + 60 * n,
            nanos: 0,
        };
        clock.push(Value::from(evidence_log::clock::format_millis(t)));
    }
    let s = Scenario::from_value(v).unwrap();
    let mut rng = Words::new(seed).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut runner = Runner::<SqliteLog>::new(&s, &dir.path().join("run")).unwrap();
    let steps = s.steps();
    // The capturer's clock is the scenario's own, read by each capture in
    // turn, and an erasure reads the vault's: so the erasures come after
    // the last step that captures, at seeded points among the rest (one
    // past the end included).
    let first = 1 + steps
        .iter()
        .rposition(|s| matches!(s["step"].as_str(), Some("capture" | "paste")))
        .unwrap();
    let points: BTreeSet<usize> = (0..1 + below(&mut rng, 2))
        .map(|_| first + below(&mut rng, steps.len() + 1 - first))
        .collect();
    let mut erased = Vec::new();
    let mut erase = |runner: &mut Runner<SqliteLog>, erased: &mut Vec<RecordId>| {
        let vault = runner.vault().unwrap();
        let live: Vec<RecordId> = vault
            .facts()
            .items()
            .iter()
            .filter(|i| matches!(i.record.content, Content::Blob { .. }))
            .filter(|i| !vault.is_erased(&i.id))
            .map(|i| i.id.clone())
            .collect();
        let pick = live[below(&mut rng, live.len())].clone();
        let step = serde_json::json!({"step": "erase", "record": pick.as_str(), "by": PERSON});
        runner.run(&[step]).unwrap();
        erased.push(pick);
    };
    for (n, step) in steps.iter().enumerate() {
        if points.contains(&n) {
            erase(&mut runner, &mut erased);
        }
        if step["step"] == "erase" {
            let own = RecordId::parse(step["record"].as_str().unwrap()).unwrap();
            if erased.contains(&own) {
                continue;
            }
            erased.push(own);
        }
        runner.run(std::slice::from_ref(step)).unwrap();
    }
    if points.contains(&steps.len()) {
        erase(&mut runner, &mut erased);
    }
    let head = Seq(runner.head().unwrap());
    let r = verify_vault(runner.vault().unwrap(), head).unwrap();
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert!(r.deferred.is_empty(), "{:?}", r.deferred);
    let mut want = erased;
    want.sort();
    assert_eq!(r.erased, want);
    let mut fold: Vec<(String, String)> = runner
        .state()
        .records()
        .iter()
        .map(|v| (v.record.clone(), v.graded.grade.name().to_string()))
        .collect();
    let mut got: Vec<(String, String)> = r
        .grades
        .iter()
        .map(|(id, g)| (id.to_string(), g.clone()))
        .collect();
    fold.sort();
    got.sort();
    assert_eq!(got, fold);
}

#[test]
fn seeded_erasures_in_every_scenario_replay_to_the_written_grades() {
    let scenarios = [
        include_str!("../scenarios/three-turns.json"),
        include_str!("../scenarios/pastes-and-siblings.json"),
        include_str!("../scenarios/erase-one.json"),
    ];
    for (n, text) in scenarios.iter().enumerate() {
        for seed in 1..=2 {
            scenario_with_erasures(text, seed_of("scenario", (n as u64) * 16 + seed));
        }
    }
}
