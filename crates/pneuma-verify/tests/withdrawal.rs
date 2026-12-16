//! The verifier over a vault whose person withdrew a record and restored
//! it (E08-T08; contract reading 20): no finding at the head, as of each
//! act, over an export or after the vault is opened again, and every grade
//! as before the first act.

#![allow(clippy::unwrap_used)]

mod common;

use common::*;
use evidence_log::clock::format_millis;
use evidence_store::{MemLog, SqliteLog};
use pneuma_profile::{Actor, Content, Data, Kind, Record, RecordId, Seq};
use pneuma_vault::Ledger;
use pneuma_verify::{verify_export, verify_vault, Report};

/// The person's act of `kind` naming `record` alone, as capture writes it.
fn act<L: Ledger>(s: &Session<L>, kind: &str, record: &RecordId) -> Record {
    Record {
        kind: Kind::Act,
        subject: of_record(record),
        actor: Actor::Human {
            id: "human:adde4205c5ad931b6de19bac3d67701c".into(),
        },
        at: format_millis(s.vault.last_received()),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("act", Data::text(kind)),
            ("with", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    }
}

/// No finding, nothing erased, and A, B and C graded as before.
fn clean(r: &Report, grades: &[(RecordId, String)]) {
    assert!(r.findings.is_empty(), "{:?}", r.findings);
    assert!(r.passed() && r.deferred.is_empty() && r.erased.is_empty());
    assert_eq!(r.grades, grades);
}

fn withdrawal_on<L: Ledger>() {
    let mut s = Session::<L>::new();
    let a = s.turns[0].clone();
    let grades = verify_vault(&s.vault, s.head()).unwrap().grades;
    let mut heads = Vec::new();
    for kind in ["withdraw", "restore", "withdraw"] {
        let rec = act(&s, kind, &a);
        s.vault.append_events(&[rec]).unwrap();
        heads.push(s.head());
    }
    for at in &heads {
        clean(&verify_vault(&s.vault, *at).unwrap(), &grades);
    }
    let out = s.root.path().join("export");
    s.export(&out);
    clean(&verify_export(&out).unwrap(), &grades);
    if s.vault.log().wal().is_some() {
        let s = s.reopen_with(|| {});
        clean(&verify_vault(&s.vault, s.head()).unwrap(), &grades);
    }
    // Each act one entry, appended.
    assert_eq!(heads[2], Seq(heads[0].0 + 2));
}

#[test]
fn a_withdrawal_and_a_restore_give_no_finding_and_change_no_grade() {
    withdrawal_on::<MemLog>();
    withdrawal_on::<SqliteLog>();
}
