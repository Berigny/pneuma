//! Key-file rotation of a vault (contract section 13, step F5.1a): a crash
//! at each rotation step leaves a vault that opens, and custody during a
//! change, each on `MemLog` and on `SqliteLog`.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use common::rotation::*;
use common::writes::*;
use evidence_log::VerifyOptions;
use evidence_store::{verify_log, verify_store, MemLog, SqliteLog};
use pneuma_profile::RecordId;
use pneuma_vault::{
    BlobState, CaptureBatch, HitCheck, Key, KeyFile, KeyStore, Ledger, Step, Vault, VaultError,
    KEYS, KEYS_NEXT, KEYS_RECOVERY, KEYS_RECOVERY_NEXT, STORE,
};

const K: &str = KEYS;
const KN: &str = KEYS_NEXT;
const COPY: &str = KEYS_RECOVERY;
const COPY_NEXT: &str = KEYS_RECOVERY_NEXT;

/// What the key store and the vault folder hold after each step of the
/// change from generation 2 to 3, and the generation whose held key opens
/// `keys`, if any.
fn custody_table() -> Vec<(Seen, Option<u64>)> {
    let row = |step, held: &[u64], keys: &[&'static str], copies: &[&'static str], opens| {
        (
            Seen {
                step,
                held: held.to_vec(),
                keys: keys.to_vec(),
                copies: copies.to_vec(),
            },
            opens,
        )
    };
    vec![
        row(Step::NextWritten, &[2], &[K, KN], &[COPY], Some(2)),
        row(
            Step::RecoveryWritten,
            &[2],
            &[K, KN],
            &[COPY, COPY_NEXT],
            Some(2),
        ),
        row(Step::KekPut, &[2, 3], &[K, KN], &[COPY, COPY_NEXT], Some(2)),
        row(Step::OldDeleted, &[3], &[K, KN], &[COPY, COPY_NEXT], None),
        row(Step::RecoveryRenamed, &[3], &[K, KN], &[COPY], None),
        row(Step::Renamed, &[3], &[K], &[COPY], Some(3)),
    ]
}

/// The generation of `keys` when the key store holds its key and that key
/// opens it.
fn keys_opens(rig: &Rig) -> Option<u64> {
    let file = std::fs::read(rig.dir().join(KEYS)).unwrap();
    let g = KeyFile::generation_of(&file).unwrap();
    let kek = rig.store().get(g).unwrap()?;
    KeyFile::open(&file, g, &kek).ok().map(|kf| kf.generation)
}

/// The generation a recovery copy holds, after checking that its key is
/// the one the store holds for that generation, if the store holds it.
fn copy_generation(rig: &Rig, name: &str) -> u64 {
    let (g, kek) = open_copy(&std::fs::read(rig.dir().join(name)).unwrap());
    if let Some(held) = rig.store().get(g).unwrap() {
        assert_eq!(held.as_bytes(), kek.as_bytes(), "{name}");
    }
    g
}

/// The blob records of the batches, captures 1, 2 and on, with the words
/// [`capture`] sealed in each blob.
fn blob_records(batches: &[CaptureBatch]) -> Vec<(RecordId, Vec<u8>)> {
    let mut out = Vec::new();
    for (n, batch) in (1..).zip(batches) {
        for (i, (record, _)) in batch.blobs.iter().enumerate() {
            out.push((
                record.clone(),
                format!("synthetic text {n}.{i}").into_bytes(),
            ));
        }
    }
    out
}

/// Every blob of the batches is live, opens to its words and verifies as a
/// hit; the log and, on disk, the store verify with no finding.
fn check_vault<L: Ledger>(rig: &Rig, v: &Vault<L>, batches: &[CaptureBatch]) {
    for (record, words) in blob_records(batches) {
        let (state, bytes) = v.open_blob(&record).unwrap();
        assert_eq!(state, BlobState::Live, "{record:?}");
        assert_eq!(bytes.unwrap().as_slice(), words.as_slice(), "{record:?}");
        assert_eq!(v.verify_hit(&record).unwrap(), HitCheck::Verified);
    }
    let report = verify_log(v.log(), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    if v.log().wal().is_some() {
        let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }
}

/// Open the vault again as after a crash: a vault on disk dropped and
/// opened from its folder, one in memory reopened.
fn restart<L: Ledger>(rig: &Rig, watch: &Watch, v: Vault<L>, seed: &[u8]) -> Vault<L> {
    if v.log().wal().is_none() {
        return v.reopen(&shipped).unwrap();
    }
    drop(v);
    let clock = Ticks::default();
    clock.now_from(100);
    Vault::open(
        &rig.dir(),
        watched_seams(rig, watch, seed),
        Box::new(clock),
        &shipped,
    )
    .unwrap()
}

/// A vault with two captures, changed once to generation 2, and a third
/// capture written at generation 2.
fn at_generation_2<L: Ledger>(rig: &Rig, watch: &Watch) -> (Vault<L>, Vec<CaptureBatch>) {
    let mut v = watched_init::<L>(rig, watch);
    let mut batches = Vec::new();
    for n in 1..=2 {
        let batch = capture(&mut v, n);
        v.write_capture(&batch).unwrap();
        batches.push(batch);
    }
    assert_eq!(v.rotate(&TestSeal).unwrap(), 2);
    let batch = capture(&mut v, 3);
    v.write_capture(&batch).unwrap();
    batches.push(batch);
    watch.take();
    (v, batches)
}

fn crash_on<L: Ledger>() {
    let table = custody_table();
    for (row, _) in &table {
        let step = row.step;
        let rig = Rig::new();
        let watch = Watch::over(&rig);
        let (mut v, mut batches) = at_generation_2::<L>(&rig, &watch);
        let seq = head(v.log());
        watch.stop_at(step);
        assert_eq!(
            v.rotate(&TestSeal),
            Err(VaultError::Io(std::io::ErrorKind::Interrupted)),
            "{step:?}"
        );
        // What the crash left: the watch's last sight of it.
        assert_eq!(watch.take().last(), Some(row), "{step:?}");
        // Once the new key is put, the vault in hand adds no data key under
        // the previous generation; its blobs are orphans, swept at the
        // start-up.
        let put = !matches!(step, Step::NextWritten | Step::RecoveryWritten);
        if put {
            let refused = capture(&mut v, 9);
            assert_eq!(
                v.write_capture(&refused).map(|_| ()),
                Err(VaultError::WrongGeneration),
                "{step:?}"
            );
        }

        let mut v = restart(&rig, &watch, v, b"after");
        let want = if put { 3 } else { 2 };
        assert_eq!(v.generation(), want, "{step:?}");
        assert_eq!(rig.keys().generation, want, "{step:?}");
        assert_eq!(rig.store().generations().unwrap(), vec![want], "{step:?}");
        let (keys, copies) = match step {
            Step::NextWritten => (vec![K, KN], vec![COPY]),
            Step::RecoveryWritten => (vec![K, KN], vec![COPY, COPY_NEXT]),
            _ => (vec![K], vec![COPY]),
        };
        assert_eq!(key_files(&rig.dir()), keys, "{step:?}");
        assert_eq!(recovery_files(&rig.dir()), copies, "{step:?}");
        assert_eq!(copy_generation(&rig, COPY), want, "{step:?}");
        assert_eq!(keys_opens(&rig), Some(want), "{step:?}");
        // A rotation writes nothing to the log.
        assert_eq!(head(v.log()), seq, "{step:?}");
        check_vault(&rig, &v, &batches);
        assert!(v.lookup(&[idem(1, 0)]).unwrap().is_some(), "{step:?}");

        // The vault writes on, and the next change runs to its end.
        let batch = capture(&mut v, 4);
        v.write_capture(&batch).unwrap();
        batches.push(batch);
        assert_eq!(v.rotate(&TestSeal).unwrap(), want + 1, "{step:?}");
        assert_eq!(rig.store().generations().unwrap(), vec![want + 1]);
        assert_eq!(key_files(&rig.dir()), vec![K], "{step:?}");
        assert_eq!(recovery_files(&rig.dir()), vec![COPY], "{step:?}");
        assert_eq!(copy_generation(&rig, COPY), want + 1, "{step:?}");
        check_vault(&rig, &v, &batches);
        let v = restart(&rig, &watch, v, b"again");
        assert_eq!(v.generation(), want + 1, "{step:?}");
        check_vault(&rig, &v, &batches);
    }
}

#[test]
fn a_crash_at_each_rotation_step_leaves_a_vault_that_opens() {
    crash_on::<MemLog>();
    crash_on::<SqliteLog>();
}

fn custody_on<L: Ledger>() {
    let table = custody_table();

    // One change, watched after each of its steps: at most two generations
    // held, two key files and two recovery copies, and the new key's copy
    // written before its key is put and before the previous one is gone.
    let rig = Rig::new();
    let watch = Watch::over(&rig);
    let (mut v, mut batches) = at_generation_2::<L>(&rig, &watch);
    let before = rig.keys();
    let (_, old) = rig.store().current().unwrap();
    let seq = head(v.log());
    rig.syncs.take();
    assert_eq!(v.rotate(&TestSeal).unwrap(), 3);
    assert_eq!(v.generation(), 3);
    let rows: Vec<Seen> = table.iter().map(|(s, _)| s.clone()).collect();
    assert_eq!(watch.take(), rows);

    // Each file is written to a temporary name and synced, then its folder;
    // each rename syncs the folder; the log is neither written nor synced.
    let dir = rig.dir();
    let file = |name: &str| Synced::File(dir.join(name));
    assert_eq!(
        rig.syncs.take(),
        vec![
            file(".keys.next.tmp"),
            Synced::File(dir.clone()),
            file(".keys.recovery.next.tmp"),
            Synced::File(dir.clone()),
            Synced::File(dir.clone()),
            Synced::File(dir.clone()),
        ]
    );
    assert_eq!(head(v.log()), seq);

    // A new key-encryption key and a new snapshot key; every other key kept.
    let after = rig.keys();
    assert_eq!(after.generation, 3);
    let (_, new) = rig.store().current().unwrap();
    assert_ne!(old.as_bytes(), new.as_bytes());
    let keys = std::fs::read(dir.join(KEYS)).unwrap();
    assert_eq!(
        KeyFile::open(&keys, 3, &old).map(|_| ()),
        Err(VaultError::OpenFailed)
    );
    assert_eq!(copy_generation(&rig, COPY), 3);
    for (a, b) in [
        (&before.witness, &after.witness),
        (&before.id, &after.id),
        (&before.term, &after.term),
    ] {
        assert_eq!(a.as_bytes(), b.as_bytes());
    }
    assert_ne!(before.snapshot.as_bytes(), after.snapshot.as_bytes());
    assert_eq!(before.recovery, after.recovery);
    let data =
        |kf: &KeyFile| -> Vec<_> { kf.data.iter().map(|(id, k)| (*id, *k.as_bytes())).collect() };
    assert_eq!(data(&before), data(&after));
    check_vault(&rig, &v, &batches);
    // The vault holds the new generation: a capture's data keys go into it.
    let batch = capture(&mut v, 4);
    v.write_capture(&batch).unwrap();
    batches.push(batch);
    assert_eq!(rig.keys().generation, 3);
    assert_eq!(rig.keys().data.len(), 8);
    // The map sealed under the new snapshot key, and the vault opened again.
    v.seal_map().unwrap();
    let v = restart(&rig, &watch, v, b"sealed");
    check_vault(&rig, &v, &batches);
    assert!(v.lookup(&[idem(4, 1)]).unwrap().is_some());
    drop(v);

    // Stopped at each step: the previous key opens its own file, with
    // every data key, until it is deleted, and a third generation is
    // refused while two are held.
    for (row, want) in &table {
        let rig = Rig::new();
        let watch = Watch::over(&rig);
        let (mut v, _) = at_generation_2::<L>(&rig, &watch);
        let held = rig.keys();
        watch.stop_at(row.step);
        assert!(v.rotate(&TestSeal).is_err(), "{:?}", row.step);
        assert_eq!(keys_opens(&rig), *want, "{:?}", row.step);
        if *want == Some(2) {
            let file = std::fs::read(rig.dir().join(KEYS)).unwrap();
            let kek = rig.store().get(2).unwrap().unwrap();
            let kf = KeyFile::open(&file, 2, &kek).unwrap();
            assert_eq!(data(&kf), data(&held), "{:?}", row.step);
        }
        if row.held.len() == 2 {
            let third = rig.store().put(4, Key::new(&[4; 32]).unwrap());
            assert_eq!(third, Err(VaultError::ThirdGeneration), "{:?}", row.step);
        }
    }
}

#[test]
fn at_most_two_generations_during_a_change_and_the_previous_one_opens_its_file() {
    custody_on::<MemLog>();
    custody_on::<SqliteLog>();
}

fn refused_on<L: Ledger>() {
    let rig = Rig::new();
    let watch = Watch::over(&rig);
    let (mut v, mut batches) = at_generation_2::<L>(&rig, &watch);
    assert_eq!(v.rotate(&FailingSeal), Err(VaultError::Entropy));
    // Stopped before its key was put: the vault holds generation 2 and
    // writes on, and the next change overwrites what this one left.
    assert_eq!(v.generation(), 2);
    assert_eq!(rig.store().generations().unwrap(), vec![2]);
    assert_eq!(key_files(&rig.dir()), vec![K, KN]);
    let batch = capture(&mut v, 4);
    v.write_capture(&batch).unwrap();
    batches.push(batch);
    check_vault(&rig, &v, &batches);
    assert_eq!(v.rotate(&TestSeal).unwrap(), 3);
    assert_eq!(key_files(&rig.dir()), vec![K]);
    assert_eq!(recovery_files(&rig.dir()), vec![COPY]);
    let v = restart(&rig, &watch, v, b"refused");
    assert_eq!(v.generation(), 3);
    check_vault(&rig, &v, &batches);
}

#[test]
fn a_rotation_its_recovery_seal_refuses_leaves_the_vault_at_its_generation() {
    refused_on::<MemLog>();
    refused_on::<SqliteLog>();
}
