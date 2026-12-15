//! The verifier over a record the vault erases (contract section 11.1;
//! step F5.2, vault contract section 15.8): the record listed as erased,
//! never as a finding, at the head, as of the seq before its tombstone,
//! over an export made after, and after the vault is opened again.

#![allow(clippy::unwrap_used)]

mod common;

use common::*;
use evidence_store::{MemLog, SqliteLog};
use pneuma_profile::RecordId;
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
    // An export made after the erasure, checked with no keys: the same.
    let out = s.root.path().join("export");
    s.export(&out);
    lists_a(&verify_export(&out).unwrap(), &a);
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
