//! The verifier over a record the vault erases (contract section 11.1;
//! step F5.2, vault contract section 15.8): the record listed as erased,
//! never as a finding, at the head, as of the seq before its tombstone,
//! over an export made after, and after the vault is opened again; and a
//! record a verified use cites, erased (question 4's verifier part,
//! reading 19).

#![allow(clippy::unwrap_used)]

mod common;

use common::*;
use evidence_store::{MemLog, SqliteLog};
use pneuma_profile::{deterministic_at, Actor, Content, Data, Kind, Record, RecordId, Seq};
use pneuma_state::{Counted, State};
use pneuma_vault::{aead, Entropy, ErasureReason, Key, Ledger, RecoverySeal, VaultError};
use pneuma_verify::{verify_export, verify_vault, Report};

/// A stand-in for the recovery seal of step F5.5: the key-encryption key
/// sealed under the recovery public key itself, after its generation. It
/// stands in for the copy's bytes only; its layout is not the vault's.
struct Seal;

impl RecoverySeal for Seal {
    fn seal(
        &self,
        generation: u64,
        kek: &Key,
        public: &[u8; 32],
        e: &mut dyn Entropy,
    ) -> Result<Vec<u8>, VaultError> {
        let head = generation.to_be_bytes();
        let mut nonce = [0; 24];
        e.fill(&mut nonce)?;
        let mut out = head.to_vec();
        out.extend(nonce);
        out.extend(aead::seal(
            &Key::new(public)?,
            &nonce,
            &head,
            kek.as_bytes(),
        )?);
        Ok(out)
    }
}

/// Erase A through the vault, as the person asks.
fn erase_a<L: Ledger>(s: Session<L>) -> Session<L> {
    let Session {
        root,
        vault,
        turns,
        prompts,
    } = s;
    let why = ErasureReason {
        by: "human:adde4205c5ad931b6de19bac3d67701c".into(),
        kept: None,
    };
    let erased = vault.erase(&turns[0], &why, &Seal, &mut []);
    erased.result.unwrap();
    Session {
        root,
        vault: erased.vault.unwrap(),
        turns,
        prompts,
    }
}

/// `pneuma-verify-export` over an export, in a process of its own with an
/// empty environment and an empty HOME, as the person checks it offline:
/// it exits 0, and its report lists A as erased and holds no finding.
fn lists_a_in_a_fresh_process(out: &std::path::Path, a: &RecordId) {
    let home = tempfile::tempdir().unwrap();
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_pneuma-verify-export"))
        .arg(out)
        .env_clear()
        .env("HOME", home.path())
        .current_dir(home.path())
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let report: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(report["erased"], serde_json::json!([a.as_str()]));
    assert_eq!(report["findings"], serde_json::json!([]));
}

/// The report lists A as erased, apart from its findings, which are none.
fn lists_a(r: &Report, a: &RecordId) {
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert_eq!(r.erased, std::slice::from_ref(a));
    assert!(r.passed());
    let json = r.to_json();
    assert!(json.contains(&format!("\"erased\":[\"{a}\"]")), "{json}");
    assert!(json.contains("\"findings\":[]"), "{json}");
}

fn vault_erasure_on<L: Ledger>() {
    let s = Session::<L>::new();
    let a = s.turns[0].clone();
    let before = s.head();
    let s = erase_a(s);
    let head = s.head();
    assert!(head.0 > before.0);
    // At the head, and as of the seq before the tombstone: A is listed as
    // erased, never as a finding, and B and C are still graded.
    let r = verify_vault(&s.vault, head).unwrap();
    lists_a(&r, &a);
    let graded: Vec<&RecordId> = r.grades.iter().map(|(id, _)| id).collect();
    assert!(graded.contains(&&s.turns[1]) && graded.contains(&&s.turns[2]));
    lists_a(&verify_vault(&s.vault, before).unwrap(), &a);
    // An export made after the erasure, checked with no keys, here and in
    // a fresh process: the same.
    let out = s.root.path().join("export");
    s.export(&out);
    lists_a(&verify_export(&out).unwrap(), &a);
    lists_a_in_a_fresh_process(&out, &a);
    // On disk, the vault opened again from its folder: the same.
    if s.vault.log().wal().is_some() {
        let s = s.reopen_with(|| {});
        lists_a(&verify_vault(&s.vault, s.head()).unwrap(), &a);
    }
}

#[test]
fn a_record_the_vault_erases_is_listed_as_erased_never_as_a_finding() {
    vault_erasure_on::<MemLog>();
    vault_erasure_on::<SqliteLog>();
}

/// The checks of turn `by`'s batch when its reply quotes `cited`, as
/// design 6 writes them: the quote's match, and the cited record's verify
/// result naming the reply.
fn quote_of(cited: &RecordId, at: String) -> impl Fn(&RecordId, Data) -> Vec<Record> + '_ {
    move |by, stamp| {
        let check = |subject: &RecordId, check: &str, record: &RecordId| Record {
            kind: Kind::Check,
            subject: of_record(subject),
            actor: Actor::Service,
            at: at.clone(),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("check", Data::text(check)),
                ("record", Data::List(vec![Data::text(record.as_str())])),
            ])),
            data: stamp.clone(),
        };
        vec![
            check(by, "quote-match", cited),
            check(cited, "verified", by),
        ]
    }
}

/// A record's counted items as of the head.
fn items_of<L: Ledger>(s: &Session<L>, record: &RecordId) -> Vec<(Counted, Seq)> {
    let sets = pneuma_decide::shipped().unwrap();
    let state = State::as_of(s.vault.facts(), s.head(), sets).unwrap();
    state.record(record).unwrap().items.clone()
}

/// Turn `n` of a chat session of its own, its batch quoting `cited`, then
/// the grade events due.
fn quoting<L: Ledger>(s: &mut Session<L>, n: u64, cited: &RecordId) {
    let at = deterministic_at(s.vault.last_received(), &[]);
    s.turn_with(n, &[], 10 + n, &quote_of(cited, at));
    s.grade();
}

fn cited_erasure_on<L: Ledger>() {
    // D's batch quotes A, and the use counts for A.
    let mut s = Session::<L>::new();
    let a = s.turns[0].clone();
    let before = items_of(&s, &a);
    quoting(&mut s, 4, &a);
    let cited = items_of(&s, &a);
    assert!(cited.len() > before.len(), "{before:?} {cited:?}");
    let grade = verify_vault(&s.vault, s.head())
        .unwrap()
        .grades
        .into_iter()
        .find(|(id, _)| *id == a)
        .unwrap()
        .1;
    // A erased: its tombstone lists the events that name it, which stay.
    let s = erase_a(s);
    let tombstone = s
        .vault
        .facts()
        .items()
        .iter()
        .rev()
        .find(|i| i.record.kind == Kind::Erasure)
        .unwrap()
        .record
        .clone();
    let Content::Inline(inline) = &tombstone.content else {
        panic!("a tombstone is inline")
    };
    let remains: Vec<&str> = inline
        .get("remains")
        .and_then(Data::as_list)
        .unwrap()
        .iter()
        .filter_map(Data::as_text)
        .collect();
    assert!(remains.contains(&"events"), "{remains:?}");
    // E's batch quotes A again: A gains nothing (question 4's default).
    let mut s = s;
    s.grade();
    quoting(&mut s, 5, &a);
    assert_eq!(items_of(&s, &a), cited);
    // The verifier lists A as erased, no finding, with the grade it had.
    let r = verify_vault(&s.vault, s.head()).unwrap();
    lists_a(&r, &a);
    let after = r.grades.iter().find(|(id, _)| *id == a).unwrap();
    assert_eq!(after.1, grade);
    // The events that name A hold its id only: no line of the log, and no
    // file the vault holds, carries A's text, while the checks citing it
    // and its tombstone are there by id.
    let naming: Vec<&Record> = s
        .vault
        .facts()
        .items()
        .iter()
        .map(|i| &i.record)
        .filter(|r| r.subject.key == a.as_str() || format!("{:?}", r.content).contains(a.as_str()))
        .filter(|r| r.kind != Kind::Turn)
        .collect();
    let checks = naming.iter().filter(|r| r.kind == Kind::Check).count();
    assert_eq!(checks, 4);
    for r in &naming {
        assert!(matches!(r.content, Content::Inline(_)), "{:?}", r.kind);
        let (_, bytes) = pneuma_profile::seal(r).unwrap();
        assert!(!contains(&bytes, words(1, true).as_bytes()));
    }
    for (path, bytes) in files_under(s.root.path()) {
        assert!(
            !contains(&bytes, words(1, true).as_bytes()),
            "{}",
            path.display()
        );
    }
    // An export made after, checked with no keys, here and in a fresh
    // process: the same.
    let out = s.root.path().join("export");
    s.export(&out);
    lists_a(&verify_export(&out).unwrap(), &a);
    lists_a_in_a_fresh_process(&out, &a);
}

#[test]
fn a_cited_record_erased_is_listed_as_erased_and_its_events_hold_ids_only() {
    cited_erasure_on::<MemLog>();
    cited_erasure_on::<SqliteLog>();
}
