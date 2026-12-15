//! The erasure canary (contract section 15.8, step F5.2; MVP (e) and (k)):
//! a hook capture of a canary text with a paste copy, the capture erased,
//! every file under the test's temporary folder searched, each hit checked
//! against the tombstone's classes, the previous key-file generation
//! opened, and CER's checks run, on `SqliteLog` and on `MemLog`.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::canary::*;
use common::erasure::{reason, Ids};
use common::rotation::{open_copy, TestSeal};
use common::writes::{shipped, Rig, Ticks};
use evidence_log::VerifyOptions;
use evidence_store::{verify_log, verify_store, MemLog, SqliteLog};
use pneuma_vault::{
    BlobState, Derived, Erasure, HitCheck, KeyFile, KeyStore, Ledger, Remains, Vault, VaultError,
    KEYS, KEYS_RECOVERY, STORE,
};

/// Erase the hook capture, keeping its event key, with the derived store.
fn erase<L: Ledger>(v: Vault<L>, c: &Canary, ids: &mut Ids) -> (Vault<L>, Erasure) {
    let mut derived: [&mut dyn Derived; 1] = [ids];
    let e = v.erase(&c.turn, &reason(Some(c.event)), &TestSeal, &mut derived);
    (e.vault.unwrap(), e.result.unwrap())
}

/// CER's checks of the log, and on disk of the store's folder, find
/// nothing.
fn cer_checks_pass(rig: &Rig, log: &dyn evidence_store::LogRead, on_disk: bool) {
    let report = verify_log(log, VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    if on_disk {
        let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }
}

/// The classes the hits of one needle lie in.
fn classes_of(hits: &[Hit], needle: &str) -> BTreeSet<Option<Class>> {
    hits.iter()
        .filter(|h| h.needle == needle)
        .map(|h| h.class)
        .collect()
}

fn listed(classes: &[Remains]) -> BTreeSet<Option<Class>> {
    classes.iter().map(|&c| Some(Class::Listed(c))).collect()
}

fn canary_on<L: Ledger>() {
    let rig = Rig::new();
    let (v, c) = canary::<L>(&rig);
    let on_disk = v.log().wal().is_some();
    let needles = needles(&c);
    let mut ids = derived(&c);
    let (mut v, erasure) = erase(v, &c, &mut ids);
    let t = &erasure.tombstone;

    // The paste is named: in the result, and in the tombstone as a copy
    // that stays.
    assert_eq!(t.copies, [c.paste.clone()].into());
    assert_eq!(t.kept, Some(c.event));
    assert_eq!(
        t.remains,
        [
            Remains::Checkpoints,
            Remains::Copies,
            Remains::Entry,
            Remains::Events,
            Remains::Exports,
            Remains::IdemKey,
            Remains::Object,
        ]
        .into()
    );

    // Exports and an anchor file made after the erasure.
    v.export(&rig.root.path().join(AFTER), &codes(&c.turn))
        .unwrap();
    v.checkpoint(&common::writes::signer()).unwrap();
    v.write_anchor_file(&rig.root.path().join(ANCHOR)).unwrap();

    // Every file, with the vault open: no hit of the canary text, the
    // salt, the data key, its wrap or the previous key-encryption key;
    // every hit of the record id and the content hash in a class the
    // tombstone lists; none of the blob id.
    let log = log_lines(v.log());
    let hits = search(&rig, &needles, &c.turn, &log);
    let left = unlisted(&hits, &t.remains);
    assert!(left.is_empty(), "{left:#?}");
    assert!(hits.iter().all(|h| !h.forbidden), "{hits:#?}");
    let mut id_classes = listed(&[
        Remains::Entry,
        Remains::Events,
        Remains::Exports,
        Remains::IdemKey,
        Remains::Object,
    ]);
    id_classes.insert(Some(Class::Tombstone));
    assert_eq!(classes_of(&hits, "record id"), id_classes);
    assert_eq!(
        classes_of(&hits, "content hash"),
        listed(&[Remains::Exports, Remains::Object])
    );
    assert_eq!(classes_of(&hits, "blob id"), BTreeSet::new());

    // Leave out of the tombstone any class a hit falls in, and the check
    // fails on exactly that class's hits.
    for class in id_classes.iter().flatten() {
        let Class::Listed(remains) = *class else {
            continue;
        };
        let mut fewer = t.remains.clone();
        fewer.remove(&remains);
        let left = unlisted(&hits, &fewer);
        assert!(!left.is_empty(), "{remains:?}");
        assert!(
            left.iter().all(|h| h.class == Some(*class)),
            "{remains:?}: {left:#?}"
        );
    }
    cer_checks_pass(&rig, v.log(), on_disk);

    // The previous generation no longer opens: its key-encryption key is
    // gone from the store, the vault's own key and recovery copy are
    // generation n + 1's, and that key does not open generation n's file,
    // which only the test kept, in memory.
    let s = &c.secrets;
    let store = rig.store();
    let next = s.generation + 1;
    assert_eq!(store.generations().unwrap(), vec![next]);
    assert!(store.get(s.generation).unwrap().is_none());
    let kek = store.get(next).unwrap().unwrap();
    assert_eq!(
        KeyFile::open(&s.keys_file, s.generation, &kek).unwrap_err(),
        VaultError::OpenFailed
    );
    let file = std::fs::read(rig.dir().join(KEYS)).unwrap();
    assert_eq!(KeyFile::generation_of(&file).unwrap(), next);
    let (copy, copied) = open_copy(&std::fs::read(rig.dir().join(KEYS_RECOVERY)).unwrap());
    assert_eq!(copy, next);
    assert_ne!(copied.as_bytes(), s.kek.as_bytes());
    // The file opened under the key the test kept is the generation the
    // erasure ended.
    assert!(KeyFile::open(&s.keys_file, s.generation, &s.kek)
        .unwrap()
        .data
        .contains_key(&s.blob));

    // On disk, closed as after the last connection: the same. Then
    // opened again, the capture is erased, and the paste opens to the
    // canary text and verifies.
    let v = if on_disk {
        drop(v);
        let hits = search(&rig, &needles, &c.turn, &log);
        let left = unlisted(&hits, &t.remains);
        assert!(left.is_empty(), "{left:#?}");
        assert_eq!(classes_of(&hits, "record id"), id_classes);
        let clock = Ticks::default();
        clock.now_from(1000);
        Vault::<L>::open(&rig.dir(), rig.seams(b"again"), Box::new(clock), &shipped).unwrap()
    } else {
        v.reopen(&shipped).unwrap()
    };
    assert_eq!(v.open_blob(&c.turn).unwrap().0, BlobState::Erased);
    let (state, bytes) = v.open_blob(&c.paste).unwrap();
    assert_eq!(state, BlobState::Live);
    assert_eq!(bytes.unwrap().as_slice(), CANARY.as_bytes());
    assert_eq!(v.verify_hit(&c.paste).unwrap(), HitCheck::Verified);
    assert_ne!(v.verify_hit(&c.turn).unwrap(), HitCheck::Verified);
    cer_checks_pass(&rig, v.log(), on_disk);
}

#[test]
fn the_erasure_canary_leaves_only_listed_traces_on_disk() {
    canary_on::<SqliteLog>();
}

#[test]
fn the_erasure_canary_leaves_only_listed_traces_in_memory() {
    canary_on::<MemLog>();
}

fn finds_what_it_looks_for<L: Ledger>() {
    let rig = Rig::new();
    let (v, c) = canary::<L>(&rig);
    let needles = needles(&c);
    let log = log_lines(v.log());
    // Before the erasure the check fails: the blob folder and file are
    // named by the record id and the blob id, the opened key file holds
    // the blob id and the data key's wrap, the map holds the record's
    // witness row, and the key store holds generation n's key; the canary
    // text, the salt and the data key itself are sealed.
    let hits = search(&rig, &needles, &c.turn, &log);
    let left: BTreeSet<(&str, &str)> = unlisted(&hits, &Remains::ALL.into())
        .into_iter()
        .map(|h| (h.needle, h.place.as_str()))
        .collect();
    let blob = format!(
        "vault/blobs/{}/{} (name)",
        c.turn.as_str().strip_prefix("sha256:").unwrap(),
        c.secrets.blob.to_hex()
    );
    for want in [
        ("record id", blob.as_str()),
        ("blob id", blob.as_str()),
        ("blob id", "vault/keys (opened)"),
        ("wrapped data key", "vault/keys (opened)"),
        ("sealed data key", "vault/keys (opened)"),
        ("record id", "vault/idem (opened)"),
        ("previous key-encryption key", "kek/kek-1"),
    ] {
        assert!(left.contains(&want), "{want:?} not in {left:#?}");
    }
    for (needle, _) in &left {
        assert!(
            !needle.starts_with("canary") && !["salt", "data key"].contains(needle),
            "{needle}"
        );
    }

    // A file anywhere in the test's folder holding the canary text, a word
    // of it, the salt in hex or the data key's bytes, is found.
    let stray = rig.root.path().join("stray");
    let hex = |b: &[u8]| -> String { b.iter().map(|x| format!("{x:02x}")).collect() };
    for planted in [
        CANARY.as_bytes().to_vec(),
        b"x marmalade y".to_vec(),
        hex(&c.secrets.salt).into_bytes(),
        c.secrets.data_key.clone(),
    ] {
        std::fs::write(&stray, &planted).unwrap();
        let hits = search(&rig, &needles, &c.turn, &log);
        assert!(
            unlisted(&hits, &Remains::ALL.into())
                .iter()
                .any(|h| h.forbidden && h.place == "stray"),
            "{planted:?}"
        );
    }
    drop(v);
}

#[test]
fn the_canary_search_finds_what_it_looks_for() {
    finds_what_it_looks_for::<SqliteLog>();
    finds_what_it_looks_for::<MemLog>();
}
