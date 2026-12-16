//! The thin verifier over a vault (contract section 11.1): a clean vault
//! on either log, each planted edit and its finding, erasure, the unsigned
//! tail, and a vault read as of an earlier seq.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;

use common::*;
use pneuma_evidence::canon::canonicalize;
use pneuma_evidence::json::Value;
use pneuma_evidence::object;
use pneuma_profile::{
    period_of, Actor, Content, Data, Kind, Record, RecordId, Seq, Subject, SubjectType,
};
use pneuma_store::{LogWrite, MemLog, SeedSigner, SqliteLog};
use pneuma_vault::{aead, open_keys, BlobId, FileKeyStore, Ledger, SyncDurable, BLOB_FORMAT};
use pneuma_verify::{
    verify_vault, verify_vault_anchored, verify_vault_anchored_without, verify_vault_without,
    Finding, Found, Report,
};

/// The findings as (finding, seq, record, factor).
pub fn found(r: &Report) -> Vec<(Finding, Option<u64>, Option<String>, String)> {
    r.findings
        .iter()
        .map(|f: &Found| {
            (
                f.finding,
                f.seq.map(|s| s.0),
                f.record.clone(),
                f.factor.clone(),
            )
        })
        .collect()
}

fn seq_of<L: Ledger>(s: &Session<L>, id: &RecordId) -> u64 {
    s.vault
        .facts()
        .items()
        .iter()
        .find(|i| i.id == *id)
        .unwrap()
        .seq
        .0
}

fn clean_on<L: Ledger>() {
    let s = Session::<L>::new();
    let head = s.head();
    let r = verify_vault(&s.vault, head).unwrap();
    assert_eq!(found(&r), []);
    assert!(r.passed() && r.deferred.is_empty() && r.erased.is_empty());
    assert_eq!(r.as_of, head);
    // No checkpoint: every entry is in the unsigned tail.
    assert_eq!(r.unsigned_tail, head.0);
    // The six rule sets, the setting, five records a turn and the grade
    // events: each recomputed.
    assert_eq!(r.records, 25);
    assert_eq!(r.events, 4);
    // A, B and C recomputed: Thin, Established, Thin (foundation 6.1).
    let grade = |n: usize| {
        r.grades
            .iter()
            .find(|(id, _)| *id == s.turns[n])
            .map(|(_, g)| g.as_str())
    };
    assert_eq!(
        [grade(0), grade(1), grade(2)],
        [Some("thin"), Some("established"), Some("thin")]
    );
    // Each a record placed in Text, B with Actions in "also".
    assert_eq!(r.codes, 4);
    let codes = s.codes();
    let named = |n: usize| {
        codes[&s.turns[n]]
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect::<Vec<_>>()
    };
    assert_eq!(named(0), [("place", "18340530")]);
    assert_eq!(named(1), [("also-b6", "9927891870"), ("place", "18340530")]);
    assert_eq!(named(2), [("place", "18340530")]);
    // As of an earlier seq: B's first capture, before its grade event.
    let b = Seq(seq_of(&s, &s.turns[1]));
    let r = verify_vault(&s.vault, b).unwrap();
    assert_eq!(found(&r), []);
    assert_eq!((r.as_of, r.unsigned_tail), (b, b.0));
    assert_eq!(r.events, 1);
    // Past the head: as of the head.
    let r = verify_vault(&s.vault, Seq(head.0 + 10)).unwrap();
    assert_eq!(r.as_of, head);
}

#[test]
fn a_clean_vault_has_no_finding_and_recomputes_a_b_and_c() {
    clean_on::<MemLog>();
    clean_on::<SqliteLog>();
}

/// The vault's own data key of a record's blob.
fn data_key(s: &Session<impl Ledger>, blob: &BlobId) -> pneuma_vault::Key {
    let store = FileKeyStore::open(&s.root.path().join("kek"), &[], SyncDurable).unwrap();
    let keys = open_keys(&s.dir(), &store).unwrap();
    keys.data[blob].clone()
}

fn blobs_on<L: Ledger>() {
    let s = Session::<L>::new();
    let head = s.head();
    let b = &s.turns[1];
    let at = seq_of(&s, b);
    let only =
        |finding: Finding| vec![(finding, Some(at), Some(b.to_string()), "blob".to_string())];
    let path = s.blob_path(b);
    let file = fs::read(&path).unwrap();
    let check = |expect: Vec<_>| {
        let r = verify_vault(&s.vault, head).unwrap();
        assert_eq!(found(&r), expect);
        assert_eq!(r.passed(), expect.is_empty());
    };
    // One byte of B's blob changed on disk: blob-altered for B and nothing
    // else (foundation 6.1, check 9).
    let mut changed = file.clone();
    *changed.last_mut().unwrap() ^= 1;
    fs::write(&path, &changed).unwrap();
    check(only(Finding::BlobAltered));
    // A second blob file beside it.
    fs::write(&path, &file).unwrap();
    check(vec![]);
    let second = path.with_file_name("ab".repeat(16));
    fs::write(&second, &file).unwrap();
    check(only(Finding::BlobAltered));
    fs::remove_file(&second).unwrap(); // DELETE-OK(test: undo)
                                       // Under a blob id the key file holds no data key for: it cannot be
                                       // opened.
    let renamed = path.with_file_name("cd".repeat(16));
    fs::rename(&path, &renamed).unwrap();
    check(only(Finding::DecryptFailed));
    fs::rename(&renamed, &path).unwrap();
    // Another plaintext sealed as B's under its own blob id and data key:
    // it opens, but does not hash to B's content.
    let blob = BlobId::parse(path.file_name().unwrap().to_str().unwrap()).unwrap();
    let mut aad = BLOB_FORMAT.as_bytes().to_vec();
    aad.push(0);
    aad.extend_from_slice(blob.as_bytes());
    aad.extend_from_slice(b.as_str().as_bytes());
    let nonce = [7; 24];
    let mut forged = aad[..BLOB_FORMAT.len() + 1 + 16].to_vec();
    forged.extend_from_slice(&nonce);
    let other = pneuma_vault::BlobPlain::decode(
        &pneuma_vault::open_blob(&file, &blob, b, &data_key(&s, &blob))
            .unwrap()
            .encode()
            .unwrap(),
    )
    .unwrap();
    let mut plain = other.encode().unwrap().to_vec();
    *plain.last_mut().unwrap() ^= 1;
    forged.extend_from_slice(&aead::seal(&data_key(&s, &blob), &nonce, &aad, &plain).unwrap());
    fs::write(&path, &forged).unwrap();
    check(only(Finding::HashMismatch));
    // No blob file, then no folder.
    fs::remove_file(&path).unwrap(); // DELETE-OK(test: a lost blob)
    check(only(Finding::BlobMissing));
    fs::remove_dir(path.parent().unwrap()).unwrap(); // DELETE-OK(test: a lost blob)
    check(only(Finding::BlobMissing));
    // Each left out: the plant goes unfound, and nothing else changes.
    let r = verify_vault(&s.vault, head).unwrap();
    assert_eq!(r.of(Finding::BlobMissing).count(), 1);
    assert_eq!(r.of(Finding::BlobAltered).count(), 0);
    let r = verify_vault_without(&s.vault, head, Finding::BlobMissing).unwrap();
    assert_eq!(found(&r), []);
    let r = verify_vault_without(&s.vault, head, Finding::BlobAltered).unwrap();
    assert_eq!(found(&r), only(Finding::BlobMissing));
    fs::create_dir(path.parent().unwrap()).unwrap();
    fs::write(&path, &file).unwrap();
    check(vec![]);
}

#[test]
fn each_planted_blob_edit_gives_exactly_its_finding() {
    blobs_on::<MemLog>();
    blobs_on::<SqliteLog>();
}

/// A tombstone of `record`, by the person.
fn erasure(record: &RecordId, at: &str) -> Record {
    Record {
        kind: Kind::Erasure,
        subject: Subject {
            kind: SubjectType::Record,
            key: record.to_string(),
        },
        actor: Actor::Human {
            id: "human:adde4205c5ad931b6de19bac3d67701c".into(),
        },
        at: at.into(),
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

#[test]
fn an_erased_record_is_listed_as_erased_never_as_a_finding() {
    let mut s = Session::<MemLog>::new();
    let a = s.turns[0].clone();
    let path = s.blob_path(&a);
    s.vault
        .append_events(&[erasure(&a, "2026-12-05T09:00:00.000Z")])
        .unwrap();
    // Its blob gone too: erased, not missing.
    fs::remove_file(&path).unwrap(); // DELETE-OK(test: an erased blob)
    let r = verify_vault(&s.vault, s.head()).unwrap();
    assert_eq!(found(&r), []);
    assert_eq!(r.erased, [a]);
}

#[test]
fn an_export_is_read_only_up_to_its_manifest_s_size() {
    // An export at the head, then the segments of a later export put in
    // its place: the lines past the manifest's size are not read, so they
    // are neither counted nor named by a finding.
    let mut s = Session::<SqliteLog>::new();
    let size = s.head().0;
    let first = s.root.path().join("first");
    s.export(&first);
    let records = pneuma_verify::verify_export(&first).unwrap().records;
    let a = s.turns[0].clone();
    s.vault
        .append_events(&[erasure(&a, "2026-12-05T09:00:00.000Z")])
        .unwrap();
    let later = s.root.path().join("later");
    s.export(&later);
    for entry in fs::read_dir(&later).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|x| x == "jsonl") {
            fs::copy(&path, first.join(path.file_name().unwrap())).unwrap();
        }
    }
    let r = pneuma_verify::verify_export(&first).unwrap();
    assert_eq!(r.as_of, Seq(size));
    assert_eq!(r.records, records);
    assert_eq!(r.erased, []);
    assert!(r.findings.iter().all(|f| f.seq.is_none_or(|q| q.0 <= size)));
}

#[test]
fn a_blob_erased_after_as_of_is_listed_as_erased() {
    let mut s = Session::<MemLog>::new();
    let a = s.turns[0].clone();
    let before = s.head();
    let path = s.blob_path(&a);
    s.vault
        .append_events(&[erasure(&a, "2026-12-05T09:00:00.000Z")])
        .unwrap();
    fs::remove_file(&path).unwrap(); // DELETE-OK(test: an erased blob)

    // As of a seq before the tombstone: the blob is checked as it is now,
    // erased, so it is listed as erased and is no finding (reading 3).
    let r = verify_vault(&s.vault, before).unwrap();
    assert_eq!(found(&r), []);
    assert_eq!(r.erased, [a]);
    assert!(r.passed());
}

/// A witness event of `turn`, read at the head and stamped with `period`.
fn witness(s: &Session<impl Ledger>, turn: &RecordId, period: i64) -> Record {
    let received = s.vault.last_received();
    Record {
        kind: Kind::Witness,
        subject: Subject {
            kind: SubjectType::Record,
            key: turn.to_string(),
        },
        actor: Actor::Service,
        at: pneuma_profile::deterministic_at(received, &[]),
        prev: Vec::new(),
        content: Content::Inline(Data::map([("copy", Data::text(turn.as_str()))])),
        data: Data::map([
            ("read", Data::text(s.head().0.to_string())),
            ("period", Data::text(period.to_string())),
            ("rules", Data::List(Vec::new())),
            ("engine", Data::List(Vec::new())),
            ("conclusions", Data::List(Vec::new())),
            ("model", Data::List(Vec::new())),
        ]),
    }
}

/// The log-rule finding of a witness of C, `edit`ed, appended alone.
fn planted_witness(
    edit: &dyn Fn(&mut Record, &Session<MemLog>),
) -> Vec<(Finding, Option<u64>, Option<String>, String)> {
    let mut s = Session::<MemLog>::new();
    let c = s.turns[2].clone();
    let period = period_of(s.vault.last_received()).0;
    let mut w = witness(&s, &c, period);
    edit(&mut w, &s);
    s.vault.append_events(std::slice::from_ref(&w)).unwrap();
    let r = verify_vault_without(&s.vault, s.head(), Finding::ProfileInvalid).unwrap();
    assert!(r.passed());
    found(&verify_vault(&s.vault, s.head()).unwrap())
}

fn set_data(w: &mut Record, field: &str, value: String) {
    set_in(&mut w.data, &[field], Data::text(value));
}

#[test]
fn a_record_that_breaks_a_log_rule_is_profile_invalid() {
    let only = |f: Vec<(Finding, Option<u64>, Option<String>, String)>, field: &str| {
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!((f[0].0, f[0].3.as_str()), (Finding::ProfileInvalid, field));
    };
    // As written, it breaks none.
    assert_eq!(planted_witness(&|_, _| {}), []);
    // Stamped with the period after its read seq's: the profile check
    // passes it, and the log rule does not.
    only(
        planted_witness(&|w, s| {
            let p = period_of(s.vault.last_received()).0 + 1;
            set_data(w, "period", p.to_string());
        }),
        "data.period",
    );
    // Read at its own seq, or at a seq the log does not hold.
    only(
        planted_witness(&|w, s| set_data(w, "read", (s.head().0 + 1).to_string())),
        "data.read",
    );
    only(
        planted_witness(&|w, _| set_data(w, "read", "0".into())),
        "data.read",
    );
    // An `at` a second late.
    only(
        planted_witness(&|w, s| {
            let mut t = s.vault.last_received();
            t.secs += 1;
            w.at = pneuma_profile::deterministic_at(t, &[]);
        }),
        "at",
    );
}

#[test]
fn a_prev_of_another_kind_or_subject_breaks_a_log_rule() {
    // The vault refuses a lane's event whose prev is not its heads
    // (`S_STALE_HEADS`), so each is appended to a closed log by hand: B's
    // last grade event again, its prev B's place claim, then A's first
    // grade event.
    for (kind, turn) in [(Kind::PlaceClaim, 1), (Kind::Grade, 0)] {
        let s = Session::<SqliteLog>::new();
        let items = s.vault.facts().items();
        let subject = s.turns[turn].to_string();
        let other = items
            .iter()
            .find(|i| i.record.kind == kind && i.record.subject.key == subject)
            .unwrap()
            .id
            .clone();
        let (_, mut event) = s.last_grade(&s.turns[1]);
        event.prev = vec![other];
        let planted = canonicalize(&object::seal(&pneuma_profile::to_object(&event)));
        let id = common::id(&event).to_string();
        let seq = s.head().0 + 1;
        let dir = s.dir();
        let s = s.reopen_with(|| {
            let mut log =
                SqliteLog::open(&dir.join(pneuma_vault::STORE), Box::new(Ticks::from(900)))
                    .unwrap();
            log.append(planted.as_bytes()).unwrap();
        });
        let f = found(&verify_vault(&s.vault, s.head()).unwrap());
        assert!(
            f.contains(&(
                Finding::ProfileInvalid,
                Some(seq),
                Some(id),
                "prev".to_string()
            )),
            "{f:?}"
        );
    }
}

#[test]
fn an_object_that_breaks_the_profile_is_profile_invalid() {
    let s = Session::<SqliteLog>::new();
    let head = s.head().0;
    // A setting whose profile data holds a JSON number: CER takes it, the
    // profile does not.
    let items = s.vault.facts().items();
    let mut setting = items
        .iter()
        .find(|i| i.record.kind == Kind::Setting)
        .unwrap()
        .record
        .clone();
    setting.subject.key = key32(9);
    let object = pneuma_profile::to_object(&setting);
    let ext = Value::Object(vec![(
        "pneuma/0".into(),
        Value::Object(vec![("x".into(), Value::Number(1.0))]),
    )]);
    let planted = canonicalize(&object::seal(&object.with("ext", ext)));
    let dir = s.dir();
    let s = s.reopen_with(|| {
        let mut log =
            SqliteLog::open(&dir.join(pneuma_vault::STORE), Box::new(Ticks::from(900))).unwrap();
        log.append(planted.as_bytes()).unwrap();
    });
    let r = verify_vault(&s.vault, s.head()).unwrap();
    let f = found(&r);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(
        (f[0].0, f[0].1, f[0].3.as_str()),
        (Finding::ProfileInvalid, Some(head + 1), "unknown-field")
    );
    assert_eq!(r.records, 26);
}

/// A next prompt of `turn` naming a prompt the log does not hold: the
/// profile takes it, the fold does not.
fn stray_next_prompt(turn: &RecordId, n: u64) -> Record {
    Record {
        kind: Kind::NextPrompt,
        subject: Subject {
            kind: SubjectType::Record,
            key: turn.to_string(),
        },
        actor: Actor::Service,
        at: "2026-12-05T09:00:00.000Z".into(),
        prev: Vec::new(),
        content: Content::Inline(Data::map([(
            "prompt",
            Data::text(format!("sha256:{n:064x}")),
        )])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }
}

#[test]
fn an_item_the_fold_refuses_is_profile_invalid_and_the_fold_goes_on() {
    let mut s = Session::<MemLog>::new();
    let c = s.turns[2].clone();
    let one = stray_next_prompt(&c, 1);
    let two = stray_next_prompt(&c, 2);
    s.vault.append_events(std::slice::from_ref(&one)).unwrap();
    s.vault.append_events(std::slice::from_ref(&two)).unwrap();
    let head = s.head().0;
    let r = verify_vault(&s.vault, s.head()).unwrap();
    let invalid = |id: &Record, seq: u64| {
        (
            Finding::ProfileInvalid,
            Some(seq),
            Some(common::id(id).to_string()),
            "unknown-record".to_string(),
        )
    };
    assert_eq!(found(&r), [invalid(&one, head - 1), invalid(&two, head)]);
    // The rest is folded: A, B and C still graded.
    assert_eq!(r.grades.len(), 3);
    assert_eq!(r.events, 4);
}

/// Set the field at `path` of a map.
pub fn set_in(data: &mut Data, path: &[&str], value: Data) {
    let Data::Map(map) = data else {
        panic!("not a map")
    };
    match path {
        [last] => {
            map.insert((*last).to_string(), value);
        }
        [first, rest @ ..] => set_in(map.get_mut(*first).unwrap(), rest, value),
        [] => unreachable!(),
    }
}

/// B's grade event after C's capture, calling B Durable with one more
/// linked turn than it has.
pub fn durable(e: &mut Record) {
    let Content::Inline(inline) = &mut e.content else {
        panic!("inline")
    };
    let Some(Data::Text(linked)) = inline.get("counts").and_then(|c| c.get("linked")) else {
        panic!("counts")
    };
    let more = (linked.parse::<u64>().unwrap() + 1).to_string();
    set_in(inline, &["counts", "linked"], Data::text(more));
    set_in(inline, &["grade"], Data::text("durable"));
}

#[test]
fn a_forged_grade_event_is_a_grade_mismatch_naming_the_linked_factor() {
    let s = Session::<MemLog>::forged(&durable);
    let b = s.turns[1].clone();
    let (event, record) = s.last_grade(&b);
    let r = verify_vault(&s.vault, s.head()).unwrap();
    let seq = seq_of(&s, &event);
    assert_eq!(
        found(&r),
        [(
            Finding::GradeMismatch,
            Some(seq),
            Some(b.to_string()),
            "inline.counts.linked".to_string()
        )]
    );
    assert!(!r.passed());
    // The forged event is the last for B, written after C's capture.
    assert!(seq > seq_of(&s, &s.turns[2]));
    assert_eq!(record.kind, Kind::Grade);
    let r = verify_vault_without(&s.vault, s.head(), Finding::GradeMismatch).unwrap();
    assert!(r.passed(), "{:?}", found(&r));
}

#[test]
fn the_unsigned_tail_is_counted_never_a_finding() {
    let s = Session::<SqliteLog>::new();
    let head = s.head().0;
    let dir = s.dir();
    let mut s = s.reopen_with(|| {
        let mut log =
            SqliteLog::open(&dir.join(pneuma_vault::STORE), Box::new(Ticks::from(900))).unwrap();
        let signer = SeedSigner::from_hex(&"5e".repeat(32)).unwrap();
        log.checkpoint(&signer).unwrap();
    });
    // The checkpoint covers the head; its own two lines, the object and
    // its attestation, are the tail.
    let r = verify_vault(&s.vault, s.head()).unwrap();
    assert_eq!(found(&r), []);
    assert_eq!((r.as_of.0, r.unsigned_tail), (head + 2, 2));
    assert_eq!(r.unsigned_tail, s.vault.open_check().tail);
    // As of the head, before the checkpoint: all of it.
    let r = verify_vault(&s.vault, Seq(head)).unwrap();
    assert_eq!(r.unsigned_tail, head);
    // A batch after it: the tail grows by the batch's lines.
    let c = s.turns[2].clone();
    s.vault
        .append_events(&[stray_next_prompt(&c, 3), stray_next_prompt(&c, 4)])
        .unwrap();
    let r = verify_vault_without(&s.vault, s.head(), Finding::ProfileInvalid).unwrap();
    assert_eq!(found(&r), []);
    assert_eq!(r.unsigned_tail, s.head().0 - head);
    assert!(r.passed());
}

#[test]
fn an_edited_row_of_log_db_is_log_invalid() {
    let s = Session::<SqliteLog>::new();
    let dir = s.dir();
    let s = s.reopen_with(|| {
        let db = dir.join(pneuma_vault::STORE).join("log.db");
        let bytes = fs::read(&db).unwrap();
        let from = b"\"capture\":\"on\"";
        let at = bytes.windows(from.len()).position(|w| w == from).unwrap();
        let mut edited = bytes.clone();
        edited[at + 12] = b'n';
        edited[at + 13] = b'o';
        fs::write(&db, edited).unwrap();
    });
    let r = verify_vault(&s.vault, s.head()).unwrap();
    let f = found(&r);
    // CER's verifier finds the line; the setting left out, the replay
    // differs downstream (contract, reading 7).
    assert!(
        f.iter()
            .any(|x| x.0 == Finding::LogInvalid && x.3 == "S_LINE_INVALID"),
        "{f:?}"
    );
    assert!(!r.passed());
    let r = verify_vault_without(&s.vault, s.head(), Finding::LogInvalid).unwrap();
    assert!(r.findings.iter().all(|x| x.finding != Finding::LogInvalid));
}

/// The lattice code of an uncited record placed in `b1` by the walk rule.
fn b1_code(constraint: bool, adaptation: bool) -> String {
    let record = pneuma_codes::Record {
        place: pneuma_lattice::Place::parse("b1").unwrap(),
        citations: 0,
        constraint,
        adaptation,
        also: Vec::new(),
    };
    let dictionaries = pneuma_lattice::Dictionaries::load().unwrap();
    let codes = record.codes(&dictionaries).unwrap();
    codes
        .iter()
        .find(|c| pneuma_verify::code_name(c) == "place")
        .unwrap()
        .coordinate
        .to_string()
}

#[test]
fn a_code_reads_the_record_s_constraint_and_adaptation_items() {
    let s = Session::<MemLog>::new();
    let without = |kind: Kind| {
        let mut log = pneuma_profile::MemFactLog::new();
        for i in pneuma_profile::FactLog::upto(s.vault.facts(), s.head()) {
            if i.record.kind != kind {
                log.push(i.clone()).unwrap();
            }
        }
        pneuma_verify::codes_as_of(&log, s.head()).unwrap()
    };
    let (a, c) = (&s.turns[0], &s.turns[2]);
    assert_eq!(s.codes()[a]["place"], b1_code(true, true));
    assert_eq!(b1_code(true, true), "18340530");
    // With no witness, no record has a constraint item.
    let none = b1_code(false, true);
    assert_ne!(none, "18340530");
    assert_eq!(without(Kind::Witness)[a]["place"], none);
    // With no setting, C has no adaptation item.
    let none = b1_code(true, false);
    assert_ne!(none, "18340530");
    assert_eq!(without(Kind::Setting)[c]["place"], none);
}

/// The vault's store key.
fn store_signer() -> SeedSigner {
    SeedSigner::from_hex(&"5e".repeat(32)).unwrap()
}

fn anchored_on<L: Ledger>() {
    let mut s = Session::<L>::new();
    s.vault.checkpoint(&store_signer()).unwrap();
    let a = s.vault.anchor_file().unwrap();
    // At equal size, and after growth: no finding.
    let r = verify_vault_anchored(&s.vault, s.head(), &a).unwrap();
    assert!(r.passed(), "{:?}", found(&r));
    assert_eq!(r, verify_vault(&s.vault, s.head()).unwrap());
    let n = s.head();
    s.another(4);
    s.vault.checkpoint(&store_signer()).unwrap();
    assert!(s.head() > n);
    let r = verify_vault_anchored(&s.vault, s.head(), &a).unwrap();
    assert!(r.passed(), "{:?}", found(&r));

    // Each mismatch at the anchor's size, naming which.
    let newest = s.vault.anchor_file().unwrap();
    let sig = newest.signature.find("\"sig\":\"").unwrap() + 7;
    let mut flipped = newest.signature.clone().into_bytes();
    flipped[sig] = if flipped[sig] == b'A' { b'B' } else { b'A' };
    let edits = [
        (
            "log-id",
            pneuma_vault::AnchorFile {
                log_id: a.head.clone(),
                ..newest.clone()
            },
        ),
        (
            "signature",
            pneuma_vault::AnchorFile {
                signature: String::from_utf8(flipped).unwrap(),
                ..newest.clone()
            },
        ),
        (
            "signature",
            pneuma_vault::AnchorFile {
                root: a.root.clone(),
                ..newest.clone()
            },
        ),
    ];
    for (code, e) in edits {
        let r = verify_vault_anchored(&s.vault, s.head(), &e).unwrap();
        assert_eq!(
            found(&r),
            [(
                Finding::AnchorMismatch,
                Some(newest.size),
                None,
                code.to_string()
            )]
        );
        assert!(!r.passed());
        assert_eq!(
            r.findings[0].to_string(),
            format!("anchor-mismatch at seq {}: {code}", newest.size)
        );
        // Left out, it passes; another check left out leaves it.
        let r = verify_vault_anchored_without(&s.vault, s.head(), &e, Finding::AnchorMismatch);
        assert!(r.unwrap().passed());
        let r = verify_vault_anchored_without(&s.vault, s.head(), &e, Finding::LogInvalid);
        assert!(!r.unwrap().passed());
    }
    // A log behind the anchor: another vault of the same calls, with fewer
    // checkpoints.
    let behind = Session::<L>::new();
    let r = verify_vault_anchored(&behind.vault, behind.head(), &a).unwrap();
    assert_eq!(
        found(&r),
        [(
            Finding::AnchorMismatch,
            Some(a.size),
            None,
            "size".to_string()
        )]
    );
    // The same genesis with other records: its roots differ.
    let mut other = Session::<L>::new();
    other.another(5);
    other.vault.checkpoint(&store_signer()).unwrap();
    other.vault.checkpoint(&store_signer()).unwrap();
    assert_eq!(other.vault.log().log_id(), s.vault.log().log_id());
    let r = verify_vault_anchored(&other.vault, other.head(), &newest).unwrap();
    assert_eq!(
        found(&r),
        [(
            Finding::AnchorMismatch,
            Some(newest.size),
            None,
            "root".to_string()
        )]
    );
}

#[test]
fn an_anchor_file_that_does_not_match_the_log_is_a_mismatch_finding() {
    anchored_on::<MemLog>();
    anchored_on::<SqliteLog>();
}

#[test]
fn the_mismatch_finding_follows_the_eight_and_is_not_yet_in_finding_all() {
    assert_eq!(Finding::AnchorMismatch.code(), "anchor-mismatch");
    assert!(!Finding::ALL.contains(&Finding::AnchorMismatch));
    assert!(Finding::ALL.iter().all(|f| *f < Finding::AnchorMismatch));
}
