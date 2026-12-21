//! The vault's writes (contract sections 7 and 8): init and open, rule-set
//! records, batches, duplicates, stale heads, the durable sync before every
//! receipt, fault points, the start-up sweep and retries. Every test that
//! names no log runs on `MemLog` and on `SqliteLog`.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::cell::{Cell, RefCell};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use common::writes::*;
use common::SyncCut;
use pneuma_log::VerifyOptions;
use pneuma_profile::{Record, Seq, Timestamp};
use pneuma_store::{verify_log, verify_store, MemLog, SqliteLog};
use pneuma_vault::{
    blob_folder, open_blob, BatchStep, BlobId, CaptureBatch, Ledger, Vault, VaultError, Written,
    BLOBS, INIT_LEFTOVERS, KEYS, STORE,
};
use pneuma_vault::{Durable, KeyStore};

/// The genesis, its author attestation and the six rule-set records.
const AFTER_INIT: u64 = 8;

fn rules_on<L: Ledger>() {
    let rig = Rig::new();
    let v = rig.init::<L>(Ticks::default());
    assert_eq!(rule_records(v.log()), 6);
    assert_eq!(head(v.log()), AFTER_INIT);
    // Each set once, at one received_at past the genesis's.
    let times = received(v.log());
    assert_ne!(times[1].1, times[2].1);
    assert!(times[2..].iter().all(|(_, r)| *r == times[2].1));

    // A second open writes nothing.
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(head(v.log()), AFTER_INIT);

    // A shipped set with a new hash is written at the next open, once.
    let v = v.reopen(&changed).unwrap();
    assert_eq!(head(v.log()), AFTER_INIT + 1);
    assert_eq!(rule_records(v.log()), 7);
    let (_, last) = lines(v.log()).pop().unwrap();
    assert!(last.contains("pneuma-rules-decay/0"), "{last}");
    let v = v.reopen(&changed).unwrap();
    assert_eq!(head(v.log()), AFTER_INIT + 1);
    // The old hash is still held.
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(head(v.log()), AFTER_INIT + 1);
}

#[test]
fn rule_sets_are_written_at_init_and_again_only_for_a_new_hash() {
    rules_on::<MemLog>();
    rules_on::<SqliteLog>();
}

#[test]
fn a_rule_set_record_that_is_not_one_is_refused() {
    let rig = Rig::new();
    let not_rules = |_: Seq, _: Timestamp| -> Vec<Record> { vec![setting(1, "on", &[])] };
    let got = Vault::<MemLog>::init(
        &rig.dir(),
        rig.seams(b"x"),
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        RECOVERY,
        &not_rules,
    );
    assert_eq!(got.err(), Some(VaultError::Record));
    let mut no_hash = shipped(Seq(2), t(0, 0));
    no_hash.truncate(1);
    no_hash[0].data = pneuma_profile::Data::map([("set", pneuma_profile::Data::text("x"))]);
    let rig = Rig::new();
    let got = Vault::<MemLog>::init(
        &rig.dir(),
        rig.seams(b"x"),
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        RECOVERY,
        &|_: Seq, _: Timestamp| no_hash.clone(),
    );
    assert_eq!(got.err(), Some(VaultError::Record));
}

#[test]
fn init_needs_an_empty_store_and_open_its_files_only() {
    // A file CER does not write: init refuses, on either log.
    for kind in 0..2 {
        let rig = Rig::new();
        fs::create_dir_all(rig.dir().join(STORE)).unwrap();
        fs::write(rig.dir().join(STORE).join("notes"), b"x").unwrap();
        let got = match kind {
            0 => rig.try_init::<MemLog>(Ticks::default()).err(),
            _ => rig.try_init::<SqliteLog>(Ticks::default()).err(),
        };
        assert_eq!(got, Some(VaultError::Exists));
    }
    // What a killed CER init leaves is taken over.
    let rig = Rig::new();
    fs::create_dir_all(rig.dir().join(STORE)).unwrap();
    for name in INIT_LEFTOVERS {
        fs::write(rig.dir().join(STORE).join(name), b"").unwrap();
    }
    let v = rig.init::<SqliteLog>(Ticks::default());
    assert_eq!(head(v.log()), AFTER_INIT);
    drop(v);
    // A store that exists: init refuses.
    assert_eq!(
        rig.try_init::<SqliteLog>(Ticks::default()).err(),
        Some(VaultError::Exists)
    );
    // A foreign file: open refuses.
    fs::write(rig.dir().join(STORE).join("notes"), b"x").unwrap();
    let got = Vault::<SqliteLog>::open(
        &rig.dir(),
        rig.seams(b"y"),
        Box::new(Ticks::default()),
        &shipped,
    );
    assert_eq!(got.err(), Some(VaultError::ForeignFile));
    let rig = Rig::new();
    let v = rig.init::<MemLog>(Ticks::default());
    fs::write(rig.dir().join(STORE).join("notes"), b"x").unwrap();
    assert_eq!(v.reopen(&shipped).err(), Some(VaultError::ForeignFile));
}

fn init_over_records_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    drop(v);
    // The log moved aside, as a caller that tests for store/ to choose
    // between init and open would find it: init refuses, and removes no
    // blob and drops no data key.
    let store = rig.dir().join(STORE);
    let aside = rig.root.path().join("store-aside");
    fs::rename(&store, &aside).unwrap();
    let before = blob_files(&rig.dir());
    assert_eq!(before.len(), 2);
    assert_eq!(
        rig.try_init::<L>(Ticks::default()).err(),
        Some(VaultError::Exists)
    );
    assert_eq!(blob_files(&rig.dir()), before);
    assert_eq!(rig.keys().data.len(), 2);
    // The key file's data keys alone are enough.
    let blobs = rig.dir().join(BLOBS);
    let blobs_aside = rig.root.path().join("blobs-aside");
    fs::rename(&blobs, &blobs_aside).unwrap();
    assert_eq!(
        rig.try_init::<L>(Ticks::default()).err(),
        Some(VaultError::Exists)
    );
    assert_eq!(rig.keys().data.len(), 2);
    assert!(!store.exists());
}

#[test]
fn init_refuses_a_folder_whose_blobs_or_key_file_hold_records() {
    init_over_records_on::<MemLog>();
    init_over_records_on::<SqliteLog>();
    // A record folder in blobs/ alone, beside a key file with no data key.
    let rig = Rig::new();
    drop(rig.init::<MemLog>(Ticks::default()));
    fs::remove_dir_all(rig.dir().join(STORE)).unwrap();
    let folder = rig.dir().join(BLOBS).join("a".repeat(64));
    fs::create_dir(&folder).unwrap();
    assert_eq!(
        rig.try_init::<MemLog>(Ticks::default()).err(),
        Some(VaultError::Exists)
    );
    assert!(folder.exists());
}

#[test]
fn init_takes_a_blobs_folder_with_no_record_folder_and_refuses_one_it_cannot_read() {
    // A folder of another name and a file with a record's name are no
    // record folders: init goes on.
    let rig = Rig::new();
    let blobs = rig.dir().join(BLOBS);
    fs::create_dir_all(blobs.join("notes")).unwrap();
    fs::write(blobs.join("b".repeat(64)), b"").unwrap();
    assert!(rig.try_init::<MemLog>(Ticks::default()).is_ok());
    // A blobs/ that is a file cannot be read: init fails before it writes
    // a key file.
    let rig = Rig::new();
    fs::create_dir_all(rig.dir()).unwrap();
    fs::write(rig.dir().join(BLOBS), b"").unwrap();
    assert!(matches!(
        rig.try_init::<MemLog>(Ticks::default()).err(),
        Some(VaultError::Io(_))
    ));
    assert!(!rig.dir().join(KEYS).exists(), "no key file");
}

#[test]
fn a_sqlite_vault_opens_again_from_its_folder_and_a_memory_one_cannot() {
    let rig = Rig::new();
    let mut v = rig.init::<SqliteLog>(Ticks::default());
    let batch = capture(&mut v, 1);
    let first = v.write_capture(&batch).unwrap().into_receipts();
    let witness_key = rig.keys().witness;
    drop(v);
    let clock = Ticks::default();
    clock.now_from(100);
    let mut v =
        Vault::<SqliteLog>::open(&rig.dir(), rig.seams(b"again"), Box::new(clock), &shipped)
            .unwrap();
    assert_eq!(head(v.log()), first.last().unwrap().seq);
    assert_eq!(rig.keys().witness.as_bytes(), witness_key.as_bytes());
    let batch = capture(&mut v, 2);
    assert_eq!(v.write_capture(&batch).unwrap().into_receipts().len(), 3);

    let rig = Rig::new();
    let got = Vault::<MemLog>::open(
        &rig.dir(),
        rig.seams(b"x"),
        Box::new(Ticks::default()),
        &shipped,
    );
    assert_eq!(got.err(), Some(VaultError::Store("S_NOT_A_STORE")));
}

#[test]
fn init_takes_over_the_keys_an_init_cut_short_left() {
    // Keys written and their key put, then no log: init keeps them.
    let rig = Rig::new();
    fs::create_dir_all(rig.dir()).unwrap();
    let mut store = rig.store();
    let made = pneuma_vault::create_keys(
        &rig.dir(),
        &mut store,
        &mut pneuma_vault::SeededEntropy::new(b"cut"),
        &pneuma_vault::SyncDurable,
        RECOVERY,
        &store_seed(),
    )
    .unwrap();
    let before = fs::read(rig.dir().join(KEYS)).unwrap();
    let v = rig.init::<SqliteLog>(Ticks::default());
    assert_eq!(fs::read(rig.dir().join(KEYS)).unwrap(), before);
    assert_eq!(rig.keys().witness.as_bytes(), made.witness.as_bytes());
    drop(v);

    // Keys written, their key never put: init writes new keys over them.
    let rig = Rig::new();
    fs::create_dir_all(rig.dir()).unwrap();
    let mut elsewhere = pneuma_vault::MemKeyStore::new();
    let lost = pneuma_vault::create_keys(
        &rig.dir(),
        &mut elsewhere,
        &mut pneuma_vault::SeededEntropy::new(b"lost"),
        &pneuma_vault::SyncDurable,
        RECOVERY,
        &store_seed(),
    )
    .unwrap();
    let v = rig.init::<MemLog>(Ticks::default());
    assert_ne!(rig.keys().witness.as_bytes(), lost.witness.as_bytes());
    assert_eq!(rig.store().generations().unwrap(), vec![1]);
    drop(v);

    // A key store that holds a key with no key file: refused.
    let rig = Rig::new();
    fs::create_dir_all(rig.dir()).unwrap();
    let mut store = rig.store();
    pneuma_vault::KeyStore::put(&mut store, 1, pneuma_vault::Key::new(&[3; 32]).unwrap()).unwrap();
    assert_eq!(
        rig.try_init::<MemLog>(Ticks::default()).err(),
        Some(VaultError::Missing)
    );
}

fn capture_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let batch = capture(&mut v, 1);
    let receipts = v.write_capture(&batch).unwrap().into_receipts();
    // One commit: one receipt per record, consecutive seqs, one time.
    assert_eq!(receipts.len(), 3);
    for (i, r) in receipts.iter().enumerate() {
        assert_eq!(r.seq, AFTER_INIT + 1 + i as u64);
        assert_eq!(r.received_at, receipts[0].received_at);
        assert!(!r.duplicate);
        assert_eq!(r.reference, id(&batch.records[i]).as_str());
    }
    assert_eq!(text(v.last_received()), receipts[0].received_at);
    // Each blob in its record's folder, its data key in the key file.
    let keys = rig.keys();
    for (record, blob) in &batch.blobs {
        let folder = blob_folder(&rig.dir(), record);
        let file = fs::read(folder.join(blob.id.to_hex())).unwrap();
        assert_eq!(file, blob.file);
        let key = keys.data.get(&blob.id).unwrap();
        open_blob(&file, &blob.id, record, key).unwrap();
    }
    assert_eq!(keys.data.len(), 2);
    assert_eq!(blob_files(&rig.dir()).len(), 2);
}

#[test]
fn a_capture_is_one_batch_with_its_blobs_and_data_keys() {
    capture_on::<MemLog>();
    capture_on::<SqliteLog>();
}

fn all_or_nothing_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let held = setting(9, "on", &[]);
    v.append_events(std::slice::from_ref(&held)).unwrap();
    let before = head(v.log());
    let last = v.last_received();
    // A batch whose item i alone is refused: nothing of it is written.
    let good = [
        setting(1, "on", &[]),
        setting(2, "on", &[]),
        setting(3, "on", &[]),
    ];
    for i in 0..good.len() {
        let mut batch = good.to_vec();
        batch[i] = setting(9, "off", &[]);
        assert_eq!(
            v.append_events(&batch).err(),
            Some(VaultError::Store("S_STALE_HEADS")),
            "item {i}"
        );
        assert_eq!(head(v.log()), before, "item {i}");
        assert_eq!(v.last_received(), last);
    }
    // A capture whose last item is refused writes no entry; its blobs are
    // orphans, which the next start-up sweeps with their data keys.
    let mut batch = capture(&mut v, 1);
    batch.records.push(setting(9, "off", &[]));
    assert_eq!(
        v.write_capture(&batch).err(),
        Some(VaultError::Store("S_STALE_HEADS"))
    );
    assert_eq!(head(v.log()), before);
    assert_eq!(blob_files(&rig.dir()).len(), 2);
    assert_eq!(rig.keys().data.len(), 2);
    let v = v.reopen(&shipped).unwrap();
    assert!(blob_files(&rig.dir()).is_empty());
    assert!(rig.keys().data.is_empty());
    assert_eq!(head(v.log()), before);
}

#[test]
fn a_batch_is_all_or_nothing_whichever_item_is_refused() {
    all_or_nothing_on::<MemLog>();
    all_or_nothing_on::<SqliteLog>();
}

fn duplicates_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let batch = capture(&mut v, 1);
    let turn = id(&batch.records[1]);
    let prompt = id(&batch.records[0]);
    v.write_capture(&batch).unwrap().into_receipts();
    let events = [witness(&prompt, &turn), setting(1, "on", &[])];
    let first = v.append_events(&events).unwrap();
    assert!(first.iter().all(|r| !r.duplicate));
    let at = head(v.log());
    let last = v.last_received();
    // The same deterministic events again: success, nothing written.
    let again = v.append_events(&events).unwrap();
    assert_eq!(again.len(), 2);
    for (a, b) in first.iter().zip(&again) {
        assert!(b.duplicate);
        assert_eq!(
            (a.seq, &a.reference, &a.received_at),
            (b.seq, &b.reference, &b.received_at)
        );
    }
    assert_eq!(head(v.log()), at);
    assert_eq!(v.last_received(), last);
    // The capture's own witness, run again in a batch of new events: it is
    // a duplicate and the new one is written.
    let mixed = [batch.records[2].clone(), setting(2, "on", &[])];
    let got = v.append_events(&mixed).unwrap();
    assert!(got[0].duplicate);
    assert!(!got[1].duplicate);
    assert_eq!(head(v.log()), at + 1);
}

#[test]
fn a_deterministic_event_run_again_is_a_duplicate_and_success() {
    duplicates_on::<MemLog>();
    duplicates_on::<SqliteLog>();
}

fn stale_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let a = setting(1, "on", &[]);
    let a_id = id(&a);
    v.append_events(std::slice::from_ref(&a)).unwrap();
    let b = setting(1, "off", &[&a_id]);
    v.append_events(std::slice::from_ref(&b)).unwrap();
    let at = head(v.log());
    // Another change of a, which b has replaced already: stale.
    let c = setting(1, "on", &[&a_id]);
    let fork = v.append_events(std::slice::from_ref(&c)).err();
    assert_eq!(fork, Some(VaultError::Store("S_STALE_HEADS")));
    assert_eq!(fork.unwrap().to_string(), "store: S_STALE_HEADS");
    // A first setting of a scope that has one: stale.
    let d = setting(1, "off", &[]);
    assert_eq!(
        v.append_events(std::slice::from_ref(&d)).err(),
        Some(VaultError::Store("S_STALE_HEADS"))
    );
    assert_eq!(head(v.log()), at);
    // The change of b is not stale.
    let e = setting(1, "on", &[&id(&b)]);
    v.append_events(std::slice::from_ref(&e)).unwrap();
    assert_eq!(head(v.log()), at + 1);
    // A kind whose prev is always empty is not compared: two witnesses of
    // one record.
    let x = id(&setting(7, "on", &[]));
    v.append_events(&[witness(&x, &a_id)]).unwrap();
    v.append_events(&[witness(&x, &id(&b))]).unwrap();
    assert_eq!(head(v.log()), at + 3);
}

#[test]
fn stale_heads_give_s_stale_heads_never_a_fork() {
    stale_on::<MemLog>();
    stale_on::<SqliteLog>();
}

fn mismatch_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let at = head(v.log());
    let batch = capture(&mut v, 1);
    // A blob record with no blob.
    assert_eq!(
        v.append_events(&batch.records[..1]).err(),
        Some(VaultError::BlobMismatch)
    );
    // A blob with no record.
    let lone = CaptureBatch {
        blobs: batch.blobs[..1]
            .iter()
            .map(|(r, b)| (r.clone(), clone(b)))
            .collect(),
        records: vec![setting(1, "on", &[])],
    };
    assert_eq!(v.write_capture(&lone).err(), Some(VaultError::BlobMismatch));
    // Each record given the other's blob.
    let swapped = CaptureBatch {
        blobs: vec![
            (batch.blobs[0].0.clone(), clone(&batch.blobs[1].1)),
            (batch.blobs[1].0.clone(), clone(&batch.blobs[0].1)),
        ],
        records: batch.records.clone(),
    };
    assert_eq!(
        v.write_capture(&swapped).err(),
        Some(VaultError::BlobMismatch)
    );
    // A blob sealed for its record over another plaintext.
    let other = v.plain(b"w", Vec::new(), b"other words").unwrap();
    let wrong = v.seal_blob(&other, &batch.blobs[0].0).unwrap();
    let mut blobs: Vec<_> = batch
        .blobs
        .iter()
        .map(|(r, b)| (r.clone(), clone(b)))
        .collect();
    blobs[0].1 = wrong;
    let wrong = CaptureBatch {
        blobs,
        records: batch.records.clone(),
    };
    assert_eq!(
        v.write_capture(&wrong).err(),
        Some(VaultError::BlobMismatch)
    );
    // A blob given twice.
    let mut blobs: Vec<_> = batch
        .blobs
        .iter()
        .map(|(r, b)| (r.clone(), clone(b)))
        .collect();
    blobs.push((batch.blobs[0].0.clone(), clone(&batch.blobs[0].1)));
    let twice = CaptureBatch {
        blobs,
        records: batch.records.clone(),
    };
    assert_eq!(
        v.write_capture(&twice).err(),
        Some(VaultError::BlobMismatch)
    );
    // A record the profile refuses.
    let mut bad = setting(1, "on", &[]);
    bad.at = "yesterday".to_string();
    assert_eq!(v.append_events(&[bad]).err(), Some(VaultError::Record));
    // Nothing was written by any of them, and an empty batch writes nothing.
    assert!(v.append_events(&[]).unwrap().is_empty());
    assert_eq!(
        v.write_capture(&CaptureBatch::default()).unwrap(),
        Written::New(Vec::new())
    );
    assert_eq!(head(v.log()), at);
    assert!(blob_files(&rig.dir()).is_empty());
}

fn clone(b: &pneuma_vault::SealedBlob) -> pneuma_vault::SealedBlob {
    pneuma_vault::SealedBlob {
        id: b.id,
        key: b.key.clone(),
        file: b.file.clone(),
    }
}

#[test]
fn a_blob_belongs_to_its_record_in_its_batch() {
    mismatch_on::<MemLog>();
    mismatch_on::<SqliteLog>();
}

/// After a stop at `step`, the vault opens, its log verifies, every blob
/// folder is a held record's and opens under the key file, and nothing is
/// orphaned.
fn check_after_stop<L: Ledger>(rig: &Rig, v: &Vault<L>, committed: bool, batch: &CaptureBatch) {
    let report = verify_log(v.log(), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    if v.log().wal().is_some() {
        let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }
    let keys = rig.keys();
    let folders = blob_files(&rig.dir());
    if committed {
        assert_eq!(folders.len(), 2);
        for (record, blob) in &batch.blobs {
            assert!(v.log().object(record.as_str()).unwrap().is_some());
            let file = fs::read(blob_folder(&rig.dir(), record).join(blob.id.to_hex())).unwrap();
            open_blob(&file, &blob.id, record, keys.data.get(&blob.id).unwrap()).unwrap();
        }
    } else {
        assert!(folders.is_empty(), "{folders:?}");
        assert!(keys.data.is_empty());
    }
}

fn faults_on<L: Ledger>() {
    for step in BatchStep::ALL {
        let rig = Rig::new();
        let mut v = rig.init::<L>(Ticks::default());
        let before = head(v.log());
        let batch = capture(&mut v, 1);
        rig.stop.at(step);
        let got = v.write_capture(&batch);
        assert_eq!(
            got.err(),
            Some(VaultError::Io(std::io::ErrorKind::Interrupted)),
            "{step:?}"
        );
        let committed = matches!(step, BatchStep::Committed | BatchStep::Synced);
        let interrupted = lines(v.log());
        for _ in 0..2 {
            v = v.reopen(&shipped).unwrap();
            assert_eq!(
                head(v.log()),
                before + if committed { 3 } else { 0 },
                "{step:?}"
            );
            assert_eq!(lines(v.log()), interrupted, "{step:?}");
            check_after_stop(&rig, &v, committed, &batch);
        }
        // The same batch again succeeds: written, or, once committed, its
        // original receipts from the idempotency map. A reopened vault has
        // synced nothing past seq 0, so on disk the log is synced once
        // before those receipts are returned, and not again for the same
        // receipts, nor for a lookup of them.
        rig.syncs.take();
        let again = v.write_capture(&batch).unwrap();
        assert_eq!(matches!(again, Written::Already(_)), committed, "{step:?}");
        if committed {
            let wal: Vec<Synced> = v
                .log()
                .wal()
                .map(|_| Synced::Wal(before + 3))
                .into_iter()
                .collect();
            assert_eq!(rig.syncs.take(), wal, "{step:?}");
            assert!(matches!(
                v.write_capture(&batch).unwrap(),
                Written::Already(_)
            ));
            assert!(v.lookup(&[idem(1, 0)]).unwrap().is_some());
            assert!(rig.syncs.take().is_empty(), "{step:?}");
            // A lookup is the first read of them after a reopen: the same.
            v = v.reopen(&shipped).unwrap();
            rig.syncs.take();
            assert!(v.lookup(&[idem(1, 1)]).unwrap().is_some());
            assert_eq!(rig.syncs.take(), wal, "{step:?}");
            assert!(v.lookup(&[idem(1, 0)]).unwrap().is_some());
            assert!(rig.syncs.take().is_empty(), "{step:?}");
        }
        assert_eq!(head(v.log()), before + 3, "{step:?}");
        let again = again.into_receipts();
        assert_eq!(again.len(), 3, "{step:?}");
        assert!(again.iter().all(|r| r.duplicate == committed), "{step:?}");
        check_after_stop(&rig, &v, true, &batch);
    }
}

#[test]
fn a_fault_at_each_step_of_a_batch_leaves_a_vault_that_opens_and_verifies() {
    faults_on::<MemLog>();
    faults_on::<SqliteLog>();
}

#[test]
fn a_crash_at_each_step_leaves_a_sqlite_vault_that_opens_from_its_folder() {
    for step in BatchStep::ALL {
        let rig = Rig::new();
        let mut v = rig.init::<SqliteLog>(Ticks::default());
        let batch = capture(&mut v, 1);
        rig.stop.at(step);
        assert!(v.write_capture(&batch).is_err());
        drop(v);
        let clock = Ticks::default();
        clock.now_from(50);
        let v =
            Vault::<SqliteLog>::open(&rig.dir(), rig.seams(b"after"), Box::new(clock), &shipped)
                .unwrap();
        let committed = matches!(step, BatchStep::Committed | BatchStep::Synced);
        check_after_stop(&rig, &v, committed, &batch);
    }
}

#[test]
fn an_init_stopped_after_its_rule_sets_commit_opens() {
    for step in [BatchStep::Committed, BatchStep::Synced] {
        let rig = Rig::new();
        rig.stop.at(step);
        assert!(rig.try_init::<SqliteLog>(Ticks::default()).is_err());
        let clock = Ticks::default();
        clock.now_from(50);
        let v = Vault::<SqliteLog>::open(&rig.dir(), rig.seams(b"y"), Box::new(clock), &shipped)
            .unwrap();
        assert_eq!(rule_records(v.log()), 6);
        assert_eq!(head(v.log()), AFTER_INIT);
    }
}

fn sweep_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let kept = capture(&mut v, 1);
    v.write_capture(&kept).unwrap().into_receipts();
    // A blob left by a crash before commit, with its data key.
    let orphan = capture(&mut v, 2);
    rig.stop.at(BatchStep::KeysWritten);
    assert!(v.write_capture(&orphan).is_err());
    // A cut write's temporary file beside a live blob, and a folder that is
    // not a record's, which the sweep leaves.
    let live = blob_folder(&rig.dir(), &kept.blobs[0].0);
    fs::write(live.join(".cut.tmp"), b"x").unwrap();
    // Folders that are not a record's, which the sweep leaves: too short,
    // not hex, and the length of one but not hex.
    for name in ["abc".to_string(), "other".to_string(), "g".repeat(64)] {
        fs::create_dir(rig.dir().join(BLOBS).join(name)).unwrap();
    }
    assert_eq!(rig.keys().data.len(), 4);
    rig.syncs.take();
    let v = v.reopen(&shipped).unwrap();
    let folders = blob_files(&rig.dir());
    let names: Vec<&str> = folders.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(names.len(), 5, "{names:?}");
    assert!(names.contains(&"other") && names.contains(&"abc"));
    for (record, blob) in &kept.blobs {
        assert!(folders
            .iter()
            .any(|(f, files)| record.as_str().ends_with(f.as_str())
                && files == &vec![blob.id.to_hex()]));
    }
    let keys = rig.keys();
    assert_eq!(keys.data.len(), 2);
    for (_, blob) in &orphan.blobs {
        assert!(!keys.data.contains_key(&blob.id));
    }
    // The key file's two syncs precede removal: a sync of blobs/ for each
    // orphan folder and one of the held folder for the temporary file.
    let syncs = rig.syncs.take();
    let blobs = rig.dir().join(BLOBS);
    assert_eq!(
        syncs,
        [
            Synced::File(rig.dir().join(".keys.tmp")),
            Synced::File(rig.dir()),
            Synced::File(blobs.clone()),
            Synced::File(blobs),
            Synced::File(live)
        ]
    );
    drop(v);
}

#[test]
fn the_start_up_sweep_removes_orphan_blobs_and_their_data_keys() {
    sweep_on::<MemLog>();
    sweep_on::<SqliteLog>();
}

fn stray_copy_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let kept = capture(&mut v, 1);
    v.write_capture(&kept).unwrap().into_receipts();
    // A copy of a live blob in the folder of a record the log does not
    // hold: the sweep removes the folder, and keeps the live blob's key.
    let (record, blob) = &kept.blobs[0];
    let name = blob.id.to_hex();
    let stray = rig.dir().join(BLOBS).join("f".repeat(64));
    fs::create_dir(&stray).unwrap();
    fs::copy(
        blob_folder(&rig.dir(), record).join(&name),
        stray.join(&name),
    )
    .unwrap();
    let v = v.reopen(&shipped).unwrap();
    assert!(!stray.exists());
    let keys = rig.keys();
    for (_, blob) in &kept.blobs {
        assert!(keys.data.contains_key(&blob.id));
    }
    let file = fs::read(blob_folder(&rig.dir(), record).join(&name)).unwrap();
    open_blob(&file, &blob.id, record, keys.data.get(&blob.id).unwrap()).unwrap();
    drop(v);
}

#[test]
fn a_copy_of_a_live_blob_in_a_stray_folder_keeps_its_data_key() {
    stray_copy_on::<MemLog>();
    stray_copy_on::<SqliteLog>();
}

fn retries_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    let batch = capture(&mut v, 1);
    // A fault after the first blob: the same batch again writes it once.
    rig.stop.at(BatchStep::BlobWritten);
    assert!(v.write_capture(&batch).is_err());
    rig.syncs.take();
    let receipts = v.write_capture(&batch).unwrap().into_receipts();
    // The first blob was there already: only the second's file is written
    // and handed to the drive; both folders and blobs/ are handed on, since
    // the first try's were not yet; then the key file (two full flushes),
    // and the log's write-ahead log on disk.
    let wal = v.log().wal().map(|_| receipts[2].seq);
    let mut want = capture_syncs(&rig.dir(), &batch, wal);
    want.remove(0);
    assert_eq!(rig.syncs.take(), want);
    assert_eq!(blob_files(&rig.dir()).len(), 2);

    // A blob sealed again for the same record, after a fault before
    // commit: another blob in its folder, refused.
    let next = capture(&mut v, 2);
    rig.stop.at(BatchStep::KeysWritten);
    assert!(v.write_capture(&next).is_err());
    let (record, _) = &next.blobs[0];
    let plain = {
        // The same plaintext, as the record names it, sealed anew.
        let keys = rig.keys();
        let (_, blob) = &next.blobs[0];
        open_blob(
            &blob.file,
            &blob.id,
            record,
            keys.data.get(&blob.id).unwrap(),
        )
        .unwrap()
    };
    let resealed = v.seal_blob(&plain, record).unwrap();
    let mut again = CaptureBatch {
        blobs: next
            .blobs
            .iter()
            .map(|(r, b)| (r.clone(), copy(b)))
            .collect(),
        records: next.records.clone(),
    };
    again.blobs[0].1 = resealed;
    let at = head(v.log());
    assert_eq!(v.write_capture(&again).err(), Some(VaultError::BlobDiffers));
    // The same blob id with other bytes on disk: refused.
    let (record, blob) = &next.blobs[1];
    let path = blob_folder(&rig.dir(), record).join(blob.id.to_hex());
    let mut bytes = fs::read(&path).unwrap();
    let n = bytes.len() - 1;
    bytes[n] ^= 1;
    fs::write(&path, &bytes).unwrap();
    assert_eq!(v.write_capture(&next).err(), Some(VaultError::BlobDiffers));
    bytes[n] ^= 1;
    fs::write(&path, &bytes).unwrap();
    // A key that does not open its blob: not the record's blob.
    let mut other_key = CaptureBatch {
        blobs: next
            .blobs
            .iter()
            .map(|(r, b)| (r.clone(), copy(b)))
            .collect(),
        records: next.records.clone(),
    };
    other_key.blobs[1].1.key = pneuma_vault::Key::new(&[9; 32]).unwrap();
    assert_eq!(
        v.write_capture(&other_key).err(),
        Some(VaultError::BlobMismatch)
    );
    // The same blob id sealed under another data key, its file gone from
    // disk: the key file already holds another key for it, refused.
    let resealed = {
        let key = pneuma_vault::Key::new(&[9; 32]).unwrap();
        let plain = open_blob(
            &bytes,
            &blob.id,
            record,
            rig.keys().data.get(&blob.id).unwrap(),
        )
        .unwrap();
        let mut head = b"pneuma-blob/0\0".to_vec();
        head.extend(blob.id.as_bytes());
        let mut aad = head.clone();
        aad.extend(record.as_str().as_bytes());
        let nonce = [5; 24];
        let sealed =
            pneuma_vault::aead::seal(&key, &nonce, &aad, &plain.encode().unwrap()).unwrap();
        head.extend(nonce);
        head.extend(sealed);
        pneuma_vault::SealedBlob {
            id: blob.id,
            key,
            file: head,
        }
    };
    other_key.blobs[1].1 = resealed;
    fs::remove_file(&path).unwrap();
    assert_eq!(
        v.write_capture(&other_key).err(),
        Some(VaultError::BlobDiffers)
    );
    fs::write(&path, &bytes).unwrap();
    assert_eq!(head(v.log()), at);
    // Identical bytes: success.
    assert_eq!(v.write_capture(&next).unwrap().into_receipts().len(), 3);
    assert_eq!(head(v.log()), at + 3);
}

fn copy(b: &pneuma_vault::SealedBlob) -> pneuma_vault::SealedBlob {
    clone(b)
}

#[test]
fn retries_succeed_only_on_identical_bytes() {
    retries_on::<MemLog>();
    retries_on::<SqliteLog>();
}

/// Every batch of a SQLite vault, init's included: the write-ahead log is
/// synced once after its commit, as the last sync before its receipts,
/// and the head a fresh reader sees then is the batch's last seq.
#[test]
fn sync_durable_runs_after_every_commit_and_before_any_receipt() {
    let rig = Rig::new();
    let mut v = rig.init::<SqliteLog>(Ticks::default());
    let syncs = rig.syncs.take();
    // The key file and its recovery copy (two each), store/ and blobs/
    // made (one), the rule sets' batch (one).
    assert_eq!(syncs.len(), 6, "{syncs:?}");
    assert_eq!(syncs.last(), Some(&Synced::Wal(AFTER_INIT)));

    let batch = capture(&mut v, 1);
    let receipts = v.write_capture(&batch).unwrap().into_receipts();
    let syncs = rig.syncs.take();
    // Two blobs and their folders handed to the drive, the key file's two
    // full flushes, then the log, last.
    assert_eq!(
        syncs,
        capture_syncs(&rig.dir(), &batch, Some(receipts[2].seq))
    );
    assert_eq!(
        syncs.iter().filter(|s| matches!(s, Synced::Wal(_))).count(),
        1
    );

    let events = [setting(1, "on", &[])];
    let receipts = v.append_events(&events).unwrap();
    assert_eq!(rig.syncs.take(), vec![Synced::Wal(receipts[0].seq)]);
    // A batch of duplicates commits nothing new, and still syncs before
    // its receipts.
    v.append_events(&events).unwrap();
    assert_eq!(rig.syncs.take(), vec![Synced::Wal(receipts[0].seq)]);
    // A refused batch returns no receipt and syncs nothing.
    assert!(v.append_events(&[setting(1, "off", &[])]).is_err());
    assert!(rig.syncs.take().is_empty());
    // An open that writes a rule set syncs it too; one that writes
    // nothing syncs nothing.
    let v = v.reopen(&changed).unwrap();
    assert_eq!(rig.syncs.take(), vec![Synced::Wal(head(v.log()))]);
    let v = v.reopen(&changed).unwrap();
    assert!(rig.syncs.take().is_empty());
    assert_eq!(v.dir(), rig.dir());
}

/// On a log in memory there is no file to flush: a capture's syncs are its
/// blobs' and the key file's, each before the receipts.
#[test]
fn a_memory_log_syncs_its_blobs_and_key_file_only() {
    let rig = Rig::new();
    let mut v = rig.init::<MemLog>(Ticks::default());
    assert_eq!(rig.syncs.take().len(), 5);
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap().into_receipts();
    let syncs = rig.syncs.take();
    assert_eq!(syncs, capture_syncs(&rig.dir(), &batch, None));
    assert_eq!(syncs.last(), Some(&Synced::File(rig.dir())));
    // Init into a folder whose store/ and blobs/ exist makes no folder.
    let rig = Rig::new();
    fs::create_dir_all(rig.dir().join(STORE)).unwrap();
    fs::create_dir_all(rig.dir().join(BLOBS)).unwrap();
    let _v = rig.init::<MemLog>(Ticks::default());
    assert_eq!(rig.syncs.take().len(), 4);
}

/// A batch of `blobs` blobs, 1, 2 or 4, from `capture`'s records: the
/// prompt alone, one capture, or the captures `n` and `n + 1`.
fn batch_of<L: Ledger>(v: &mut Vault<L>, n: u64, blobs: usize) -> CaptureBatch {
    let mut batch = capture(v, n);
    match blobs {
        1 => {
            batch.blobs.truncate(1);
            batch.records.truncate(1);
        }
        2 => {}
        _ => {
            let more = capture(v, n + 1);
            batch.blobs.extend(more.blobs);
            batch.records.extend(more.records);
        }
    }
    batch
}

fn once_per_batch_on<L: Ledger>() {
    let rig = Rig::new();
    let mut v = rig.init::<L>(Ticks::default());
    for (n, blobs) in [(1, 1), (2, 2), (4, 4)] {
        let batch = batch_of(&mut v, n, blobs);
        rig.syncs.take();
        let receipts = v.write_capture(&batch).unwrap().into_receipts();
        let syncs = rig.syncs.take();
        let wal = v.log().wal().map(|_| receipts.last().unwrap().seq);
        assert_eq!(syncs, capture_syncs(&rig.dir(), &batch, wal), "{blobs}");
        // Each blob file, each blob record's folder and blobs/ handed to
        // the drive once; two full flushes for the vault's own files,
        // whatever the number of blobs.
        let outs = syncs.iter().filter(|s| matches!(s, Synced::Out(_))).count();
        let full = syncs
            .iter()
            .filter(|s| matches!(s, Synced::File(_)))
            .count();
        assert_eq!((outs, full), (2 * blobs + 1, 2), "{blobs}");
    }
    // A stop after the key file: the same batch again finds every blob and
    // data key written, hands its folders and blobs/ on once more, and
    // flushes blobs/ in full, since no key file follows.
    let batch = capture(&mut v, 7);
    rig.stop.at(BatchStep::KeysWritten);
    assert!(v.write_capture(&batch).is_err());
    rig.syncs.take();
    let receipts = v.write_capture(&batch).unwrap().into_receipts();
    let mut want: Vec<Synced> = batch
        .blobs
        .iter()
        .map(|(r, _)| Synced::Out(blob_folder(&rig.dir(), r)))
        .collect();
    want.push(Synced::File(rig.dir().join(BLOBS)));
    want.extend(v.log().wal().map(|_| Synced::Wal(receipts[2].seq)));
    assert_eq!(rig.syncs.take(), want);
}

#[test]
fn a_capture_hands_each_blob_and_folder_to_the_drive_once_and_flushes_twice() {
    once_per_batch_on::<MemLog>();
    once_per_batch_on::<SqliteLog>();
}

/// A durability seam that records each call with the head a fresh reader
/// of `store/` sees then (0 before the log exists, and for a log in
/// memory), and refuses a full flush or a write-out when told to.
#[derive(Clone)]
struct Watch {
    store: PathBuf,
    seen: Rc<RefCell<Vec<(Synced, u64)>>>,
    refuse_sync: Rc<Cell<bool>>,
    refuse_out: Rc<Cell<bool>>,
}

impl Watch {
    fn new(store: PathBuf) -> Watch {
        Watch {
            store,
            seen: Rc::default(),
            refuse_sync: Rc::default(),
            refuse_out: Rc::default(),
        }
    }

    fn head(&self) -> u64 {
        if self.store.join("log.db").exists() {
            let reader = pneuma_store::SqliteReader::open(&self.store).unwrap();
            pneuma_store::LogRead::head(&reader).unwrap().seq
        } else {
            0
        }
    }

    fn take(&self) -> Vec<(Synced, u64)> {
        self.seen.borrow_mut().drain(..).collect()
    }

    fn record(&self, refuse: &Cell<bool>, seen: Synced) -> io::Result<()> {
        if refuse.get() {
            return Err(io::Error::other("refused"));
        }
        let head = self.head();
        self.seen.borrow_mut().push((seen, head));
        Ok(())
    }
}

impl Durable for Watch {
    fn sync(&self, f: &File, path: &Path) -> io::Result<()> {
        let seen = if path.ends_with("log.db-wal") {
            Synced::Wal(0)
        } else {
            Synced::File(path.to_path_buf())
        };
        self.record(&self.refuse_sync, seen)?;
        pneuma_vault::sync_durable(f)
    }

    fn write_out(&self, f: &File, path: &Path) -> io::Result<()> {
        self.record(&self.refuse_out, Synced::Out(path.to_path_buf()))?;
        pneuma_vault::write_out(f)
    }
}

fn init_with<L: Ledger>(rig: &Rig, durable: Box<dyn Durable>) -> Vault<L> {
    let mut seams = rig.seams(b"writes");
    seams.durable = durable;
    Vault::init(
        &rig.dir(),
        seams,
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        RECOVERY,
        &shipped,
    )
    .unwrap()
}

#[test]
fn a_cut_at_each_capture_sync_preserves_acknowledged_blobs_on_two_opens() {
    for cut_at in 0..8 {
        let rig = Rig::new();
        let cut = SyncCut::default();
        let mut v = init_with::<SqliteLog>(&rig, Box::new(cut.clone()));
        let kept = capture(&mut v, 1);
        let receipts = v.write_capture(&kept).unwrap().into_receipts();
        v.checkpoint(&signer()).unwrap();
        let anchor = v.anchor_file().unwrap();
        let before = lines(v.log());
        let batch = capture(&mut v, 2);
        let wants: Vec<_> = capture_syncs(&rig.dir(), &batch, Some(0))
            .into_iter()
            .map(|call| match call {
                Synced::File(path) | Synced::Out(path) => path,
                Synced::Wal(_) => rig.dir().join(STORE).join("log.db-wal"),
            })
            .collect();
        cut.arm(cut_at);
        assert_eq!(
            v.write_capture(&batch).err(),
            Some(VaultError::Io(io::ErrorKind::Interrupted))
        );
        assert_eq!(cut.paths(), wants[..=cut_at]);
        let committed = cut_at == wants.len() - 1;
        let interrupted = lines(v.log());
        assert_eq!(&interrupted[..before.len()], before.as_slice());
        assert_eq!(
            interrupted.len(),
            before.len() + if committed { 3 } else { 0 }
        );
        drop(v);

        for _ in 0..2 {
            let clock = Ticks::default();
            clock.now_from(100);
            let v = Vault::<SqliteLog>::open(
                &rig.dir(),
                rig.seams(b"reopen capture"),
                Box::new(clock),
                &shipped,
            )
            .unwrap();
            assert_eq!(lines(v.log()), interrupted, "sync {cut_at}");
            assert_eq!(v.anchor_file().unwrap(), anchor);
            let recovered = v.lookup(&[idem(1, 0)]).unwrap().unwrap();
            for (found, written) in recovered.iter().zip(&receipts) {
                assert_eq!(
                    (&found.reference, found.seq),
                    (&written.reference, written.seq)
                );
            }
            assert_eq!(recovered.len(), receipts.len());
            let batches = if committed {
                vec![&kept, &batch]
            } else {
                vec![&kept]
            };
            let folders = blob_files(&rig.dir());
            assert_eq!(folders.len(), 2 * batches.len());
            assert_eq!(rig.keys().data.len(), folders.len());
            for (n, written) in (1..).zip(batches) {
                for (i, (record, _)) in written.blobs.iter().enumerate() {
                    let (state, bytes) = v.open_blob(record).unwrap();
                    assert_eq!(state, pneuma_vault::BlobState::Live);
                    assert_eq!(
                        bytes.unwrap().as_slice(),
                        format!("synthetic text {n}.{i}").as_bytes()
                    );
                }
            }
            let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
            assert!(
                report.findings.is_empty(),
                "sync {cut_at}: {:?}",
                report.findings
            );
        }
    }
}

#[test]
fn a_sweep_cut_after_removing_the_orphan_folder_also_drops_its_key() {
    for cut_at in 0..3 {
        let rig = Rig::new();
        let mut v = rig.init::<SqliteLog>(Ticks::default());
        let kept = capture(&mut v, 1);
        v.write_capture(&kept).unwrap();
        let mut batch = capture(&mut v, 2);
        batch.blobs.truncate(1);
        batch.records.truncate(1);
        let (record, blob) = &batch.blobs[0];
        let orphan = blob_folder(&rig.dir(), record);
        let before = lines(v.log());
        rig.stop.at(BatchStep::KeysWritten);
        let stopped = Some(VaultError::Io(io::ErrorKind::Interrupted));
        assert_eq!(v.write_capture(&batch).err(), stopped);
        drop(v);

        let cut = SyncCut::default();
        let interrupt_open = |after| {
            cut.arm(after);
            let mut seams = rig.seams(b"cut sweep");
            seams.durable = Box::new(cut.clone());
            assert_eq!(
                Vault::<SqliteLog>::open(&rig.dir(), seams, Box::new(Ticks::default()), &shipped)
                    .err(),
                stopped
            );
            cut.paths()
        };
        let paths = [
            rig.dir().join(".keys.tmp"),
            rig.dir(),
            rig.dir().join(BLOBS),
        ];
        assert_eq!(interrupt_open(cut_at), paths[..=cut_at]);
        assert_eq!(orphan.exists(), cut_at < 2);
        assert_eq!(rig.keys().data.contains_key(&blob.id), cut_at == 0);

        if cut_at == 1 {
            // The renamed key file is visible without the orphan key.
            // Retry still syncs the vault before removing its folder.
            assert_eq!(interrupt_open(0), [rig.dir()]);
            assert!(orphan.exists());
        }

        for _ in 0..2 {
            let v = Vault::<SqliteLog>::open(
                &rig.dir(),
                rig.seams(b"resume sweep"),
                Box::new(Ticks::default()),
                &shipped,
            )
            .unwrap();
            assert_eq!(lines(v.log()), before);
            assert!(!orphan.exists());
            assert!(!rig.keys().data.contains_key(&blob.id));
            check_after_stop(&rig, &v, true, &kept);
        }
    }
}

fn no_receipt_before_on<L: Ledger>() {
    let rig = Rig::new();
    let watch = Watch::new(rig.dir().join(STORE));
    let mut v = init_with::<L>(&rig, Box::new(watch.clone()));
    let before = watch.head();
    watch.take();
    let batch = capture(&mut v, 1);
    let receipts = v.write_capture(&batch).unwrap().into_receipts();
    let seen = watch.take();
    let (own, wal): (Vec<_>, Vec<_>) = seen.iter().partition(|(s, _)| !matches!(s, Synced::Wal(_)));
    // Every sync of the batch's blobs, folders and key file comes before
    // its commit, which a fresh reader does not see yet, and the last of
    // them is a full flush.
    assert_eq!(own.len(), 7, "{seen:?}");
    assert!(own.iter().all(|(_, h)| *h == before), "{seen:?}");
    assert!(matches!(own.last(), Some((Synced::File(_), _))), "{seen:?}");
    // On disk the write-ahead log is synced once, after the commit, and
    // last: only then are the receipts returned.
    if v.log().wal().is_some() {
        assert_eq!(wal, [&(Synced::Wal(0), receipts[2].seq)]);
        assert_eq!(seen.last(), Some(&(Synced::Wal(0), receipts[2].seq)));
    } else {
        assert!(wal.is_empty());
    }
    // A write-out or a full flush the system refuses: an error, no receipt
    // and nothing committed; the same batch then succeeds.
    for (n, refuse) in [(2, &watch.refuse_out), (3, &watch.refuse_sync)] {
        let batch = capture(&mut v, n);
        let at = head(v.log());
        refuse.set(true);
        assert_eq!(
            v.write_capture(&batch).err(),
            Some(VaultError::Io(io::ErrorKind::Other))
        );
        refuse.set(false);
        assert_eq!(head(v.log()), at);
        assert_eq!(v.write_capture(&batch).unwrap().receipts().len(), 3);
        assert_eq!(head(v.log()), at + 3);
    }
}

#[test]
fn no_receipt_before_the_batch_s_blobs_folders_and_keys_are_flushed() {
    no_receipt_before_on::<MemLog>();
    no_receipt_before_on::<SqliteLog>();
}

/// A seam that does not tell a write-out from a full flush, as
/// `common::Recording`, syncs each write-out.
#[test]
fn a_seam_that_does_not_tell_the_two_apart_syncs_each_write_out() {
    let rig = Rig::new();
    let rec = common::Recording::default();
    let mut v = init_with::<MemLog>(&rig, Box::new(rec.clone()));
    let before = rec.count();
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    let want: Vec<PathBuf> = capture_syncs(&rig.dir(), &batch, None)
        .into_iter()
        .map(|s| match s {
            Synced::Out(p) | Synced::File(p) => p,
            Synced::Wal(_) => unreachable!(),
        })
        .collect();
    assert_eq!(rec.paths()[before..], want[..]);
}

#[test]
fn blob_folders_are_named_by_their_record() {
    let rig = Rig::new();
    let mut v = rig.init::<MemLog>(Ticks::default());
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap().into_receipts();
    for (record, blob) in &batch.blobs {
        let folder = blob_folder(&rig.dir(), record);
        assert_eq!(folder.parent().unwrap(), rig.dir().join(BLOBS));
        assert_eq!(
            format!("sha256:{}", folder.file_name().unwrap().to_str().unwrap()),
            record.as_str()
        );
        assert_eq!(BlobId::parse(&blob.id.to_hex()), Some(blob.id));
    }
}

#[test]
fn a_store_that_is_not_a_folder_is_refused() {
    let rig = Rig::new();
    fs::create_dir_all(rig.dir()).unwrap();
    fs::write(rig.dir().join(STORE), b"x").unwrap();
    assert_eq!(
        rig.try_init::<MemLog>(Ticks::default()).err(),
        Some(VaultError::Io(std::io::ErrorKind::NotADirectory))
    );
}

/// Whether this process is refused a write in a folder without write
/// permission: a privileged one is not, and the next test then has nothing
/// to see.
#[cfg(unix)]
fn permissions_hold(dir: &std::path::Path) -> bool {
    fs::write(dir.join("probe"), b"").is_err()
}

#[cfg(unix)]
#[test]
fn a_folder_the_system_refuses_is_an_io_error() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &std::path::Path, m: u32| {
        fs::set_permissions(p, fs::Permissions::from_mode(m)).unwrap();
    };
    // A vault folder that cannot be written, holding keys an init cut
    // short left: making store/ is refused.
    let rig = Rig::new();
    fs::create_dir_all(rig.dir()).unwrap();
    pneuma_vault::create_keys(
        &rig.dir(),
        &mut rig.store(),
        &mut pneuma_vault::SeededEntropy::new(b"cut"),
        &pneuma_vault::SyncDurable,
        RECOVERY,
        &store_seed(),
    )
    .unwrap();
    mode(&rig.dir(), 0o555);
    if permissions_hold(&rig.dir()) {
        assert_eq!(
            rig.try_init::<MemLog>(Ticks::default()).err(),
            Some(VaultError::Io(std::io::ErrorKind::PermissionDenied))
        );
    }
    mode(&rig.dir(), 0o755);

    // A blob folder that can be searched but not listed: a write into it
    // is refused.
    let rig = Rig::new();
    let mut v = rig.init::<MemLog>(Ticks::default());
    let batch = capture(&mut v, 1);
    let folder = blob_folder(&rig.dir(), &batch.blobs[0].0);
    fs::create_dir(&folder).unwrap();
    mode(&folder, 0o100);
    if fs::read_dir(&folder).is_err() {
        assert_eq!(
            v.write_capture(&batch).err(),
            Some(VaultError::Io(std::io::ErrorKind::PermissionDenied))
        );
    }
    mode(&folder, 0o755);
}
