//! Recovery (contract section 16, step F5.5; question 7): generation 1's
//! copy at init, a copy at every change made with the recovery public key
//! alone, and a restore from the recovery secret alone into an empty key
//! store, after two erasures, at each step of a change and when it is
//! refused. On `SqliteLog`, since a restored vault opens from its folder.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use common::erasure::{halt_seams, reason, Halt, PERSON};
use common::files_under;
use common::rotation::{key_files, recovery_files, watched_seams, Seen, Watch};
use common::writes::*;
use common::SyncCut;
use pneuma_log::VerifyOptions;
use pneuma_profile::RecordId;
use pneuma_store::{verify_store, Signer, SqliteLog};
use pneuma_vault::{
    blob_folder, open_blob, open_keys, open_recovery, restore, BlobId, BlobState, CaptureBatch,
    ErasureReason, ErasureStep, FileKeyStore, HitCheck, KeyStore, MemKeyStore, RecoverySecret,
    Restored, SeededEntropy, Step, SyncDurable, Vault, VaultError, X25519Seal, KEYS, KEYS_NEXT,
    KEYS_RECOVERY, KEYS_RECOVERY_NEXT, STORE,
};

type V = Vault<SqliteLog>;

/// The words sealed in blob `i` of capture `n` (`capture`).
fn words(n: u64, i: usize) -> Vec<u8> {
    format!("synthetic text {n}.{i}").into_bytes()
}

/// Each blob record of the batches, captures 1, 2 and on, with its words.
fn blob_records(batches: &[CaptureBatch]) -> Vec<(RecordId, Vec<u8>)> {
    let mut out = Vec::new();
    for (n, batch) in (1..).zip(batches) {
        for (i, (record, _)) in batch.blobs.iter().enumerate() {
            out.push((record.clone(), words(n, i)));
        }
    }
    out
}

/// A vault on disk whose key file holds the test secret's public key, with
/// `captures` captures written.
fn vault_with(rig: &Rig, seams_seed: &[u8], captures: u64) -> (V, Vec<CaptureBatch>) {
    let mut v = Vault::<SqliteLog>::init(
        &rig.dir(),
        rig.seams(seams_seed),
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        RECOVERY,
        &shipped,
    )
    .unwrap();
    let mut batches = Vec::new();
    for n in 1..=captures {
        let batch = capture(&mut v, n);
        v.write_capture(&batch).unwrap();
        batches.push(batch);
    }
    (v, batches)
}

/// Erase a record with the vault's own seal, as a person asks.
fn erase(v: V, record: &RecordId) -> V {
    let why = ErasureReason {
        by: PERSON.into(),
        kept: None,
    };
    let erased = v.erase(record, &why, &X25519Seal, &mut []);
    erased.result.unwrap();
    erased.vault.unwrap()
}

/// The vault opened from its folder with the key store in `kek`.
fn open_with(rig: &Rig, kek: &Path, seed: &[u8]) -> V {
    let clock = Ticks::default();
    clock.now_from(1000);
    Vault::open(
        &rig.dir(),
        pneuma_vault::Seams {
            keys: Box::new(FileKeyStore::open(kek, &[], SyncDurable).unwrap()),
            entropy: Box::new(SeededEntropy::new(seed)),
            durable: Box::new(SyncDurable),
            faults: Box::new(pneuma_vault::NoFaults),
        },
        Box::new(clock),
        &shipped,
    )
    .unwrap()
}

/// Every blob that stays is live, opens to its words and verifies as a
/// hit, and the store verifies with no finding.
fn check_live(rig: &Rig, v: &V, live: &[(RecordId, Vec<u8>)]) {
    for (record, words) in live {
        let (state, bytes) = v.open_blob(record).unwrap();
        assert_eq!(state, BlobState::Live, "{record:?}");
        assert_eq!(bytes.unwrap().as_slice(), words.as_slice(), "{record:?}");
        assert_eq!(v.verify_hit(record).unwrap(), HitCheck::Verified);
    }
    let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
}

/// The one blob file of a record: its blob id and bytes.
fn blob_file(rig: &Rig, record: &RecordId) -> (BlobId, Vec<u8>) {
    let folder = blob_folder(&rig.dir(), record);
    let entry = std::fs::read_dir(&folder).unwrap().next().unwrap().unwrap();
    let name = entry.file_name().into_string().unwrap();
    let id: [u8; 16] = (0..16)
        .map(|i| u8::from_str_radix(&name[2 * i..2 * i + 2], 16).unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    (BlobId::from_bytes(id), std::fs::read(entry.path()).unwrap())
}

#[test]
fn init_writes_generation_1s_copy() {
    let rig = Rig::new();
    let (v, _) = vault_with(&rig, b"init", 0);
    assert_eq!(recovery_files(&rig.dir()), vec![KEYS_RECOVERY]);
    let file = std::fs::read(rig.dir().join(KEYS_RECOVERY)).unwrap();
    let (generation, kek) = open_recovery(&file, &recovery_secret()).unwrap();
    assert_eq!(generation, 1);
    let (_, held) = rig.store().current().unwrap();
    assert_eq!(kek.as_bytes(), held.as_bytes());
    assert_eq!(v.generation(), 1);
    // The secret is never formatted.
    assert_eq!(format!("{:?}", recovery_secret()), "RecoverySecret(..)");
    // The test secret's public key is the one every test vault carries.
    assert_eq!(recovery_secret().public(), RECOVERY);
    assert_eq!(rig.keys().recovery, RECOVERY);
}

#[test]
fn a_restore_from_the_secret_alone_opens_every_surviving_blob_and_neither_erased_one() {
    let rig = Rig::new();
    let (v, batches) = vault_with(&rig, b"restore", 3);
    let records = blob_records(&batches);
    // Capture 1's turn and capture 3's prompt are erased. Their blob files
    // are kept aside first, as a copy made before an erasure would be.
    let erased = [records[1].0.clone(), records[4].0.clone()];
    let kept_aside: Vec<_> = erased.iter().map(|r| blob_file(&rig, r)).collect();
    let v = erase(v, &erased[0]);
    let v = erase(v, &erased[1]);
    assert_eq!(v.generation(), 3);
    drop(v);

    // The key store is lost. The recovery secret alone, into an empty key
    // store, restores generation 3 from `keys.recovery`, reading the vault
    // folder and writing nothing there.
    std::fs::remove_dir_all(rig.kek()).unwrap();
    let before = files_under(&rig.dir());
    let fresh = rig.root.path().join("restored");
    let mut store = FileKeyStore::open(&fresh, &[&rig.dir()], SyncDurable).unwrap();
    let secret = RecoverySecret::new(&recovery_secret_bytes()).unwrap();
    assert_eq!(
        restore(&rig.dir(), &secret, &mut store).unwrap(),
        Restored {
            generation: 3,
            copy: KEYS_RECOVERY
        }
    );
    assert_eq!(files_under(&rig.dir()), before);
    assert_eq!(store.generations().unwrap(), vec![3]);

    // Every surviving blob opens; neither erased one does.
    let mut v = open_with(&rig, &fresh, b"after");
    let live: Vec<_> = records
        .iter()
        .filter(|(r, _)| !erased.contains(r))
        .cloned()
        .collect();
    assert_eq!(live.len(), 4);
    check_live(&rig, &v, &live);
    for record in &erased {
        assert_eq!(v.open_blob(record).unwrap(), (BlobState::Erased, None));
    }
    // No key the secret reaches opens an erased blob's file kept aside: the
    // restored key file holds neither data key, and no data key it holds
    // opens either file.
    let keys = open_keys(&rig.dir(), &store as &dyn KeyStore).unwrap();
    assert_eq!(keys.generation, 3);
    assert_eq!(keys.data.len(), 4);
    for ((id, file), record) in kept_aside.iter().zip(&erased) {
        assert!(!keys.data.contains_key(id), "{record:?}");
        for key in keys.data.values() {
            assert!(open_blob(file, id, record, key).is_err(), "{record:?}");
        }
    }

    // The restored vault writes on and changes generation again.
    let batch = capture(&mut v, 4);
    v.write_capture(&batch).unwrap();
    assert_eq!(v.rotate(&X25519Seal).unwrap(), 4);
    let mut live = live;
    live.extend(
        blob_records(&[batch])
            .into_iter()
            .map(|(r, _)| r)
            .zip([words(4, 0), words(4, 1)]),
    );
    check_live(&rig, &v, &live);
}

/// Reading 80: the key file seals the store key's seed, so a vault
/// restored from the recovery secret alone, its key store and every other
/// copy of the seed lost, signs its checkpoints with the store key, across
/// an erasure's and a rotation's generations.
#[test]
fn a_restored_vault_signs_its_checkpoints_with_the_sealed_store_key() {
    let rig = Rig::new();
    let (v, batches) = vault_with(&rig, b"store-key", 2);
    let v = erase(v, &blob_records(&batches)[0].0);
    drop(v);
    std::fs::remove_dir_all(rig.kek()).unwrap();
    let fresh = rig.root.path().join("restored");
    let mut store = FileKeyStore::open(&fresh, &[&rig.dir()], SyncDurable).unwrap();
    restore(&rig.dir(), &recovery_secret(), &mut store).unwrap();
    let keys = open_keys(&rig.dir(), &store as &dyn KeyStore).unwrap();
    assert_eq!(keys.store.unwrap().as_bytes(), store_seed().as_bytes());
    let mut v = open_with(&rig, &fresh, b"after");
    let restored = v.store_signer().unwrap().expect("the sealed store key");
    assert_eq!(restored.public_key(), signer().public_key());
    v.checkpoint(&restored).unwrap();
    assert_eq!(v.rotate(&X25519Seal).unwrap(), 3);
    let rotated = v
        .store_signer()
        .unwrap()
        .expect("kept at the next generation");
    assert_eq!(rotated.public_key(), signer().public_key());
    v.checkpoint(&rotated).unwrap();
    let report = verify_store(&rig.dir().join(STORE), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
}

#[test]
fn a_rotation_runs_with_the_secret_absent() {
    // The vault, every change and every erasure see the public key alone:
    // the secret is not made until the restore, from its bytes.
    let rig = Rig::new();
    let (mut v, batches) = vault_with(&rig, b"absent", 2);
    assert_eq!(std::mem::size_of::<X25519Seal>(), 0);
    assert_eq!(v.rotate(&X25519Seal).unwrap(), 2);
    let records = blob_records(&batches);
    let v = erase(v, &records[0].0);
    assert_eq!(v.generation(), 3);
    // Each change wrote a copy the secret opens to the held key.
    let file = std::fs::read(rig.dir().join(KEYS_RECOVERY)).unwrap();
    let (generation, kek) = open_recovery(&file, &recovery_secret()).unwrap();
    assert_eq!(generation, 3);
    assert_eq!(kek.as_bytes(), rig.store().current().unwrap().1.as_bytes());
    drop(v);
    let mut store = MemKeyStore::new();
    let restored = restore(&rig.dir(), &recovery_secret(), &mut store).unwrap();
    assert_eq!(restored.generation, 3);
    assert_eq!(
        store.current().unwrap().1.as_bytes(),
        rig.store().current().unwrap().1.as_bytes()
    );
}

/// What a restore reads at each step of a change from generation 2 to 3
/// stopped there: the copy, and the generation it restores.
fn restored_at(step: Step) -> Restored {
    match step {
        Step::NextWritten => Restored {
            generation: 2,
            copy: KEYS_RECOVERY,
        },
        Step::RecoveryWritten | Step::KekPut | Step::OldDeleted => Restored {
            generation: 3,
            copy: KEYS_RECOVERY_NEXT,
        },
        Step::RecoveryRenamed | Step::Renamed => Restored {
            generation: 3,
            copy: KEYS_RECOVERY,
        },
    }
}

#[test]
fn a_restore_at_each_step_of_a_change_opens_the_vault() {
    for step in Step::ALL {
        let rig = Rig::new();
        let watch = Watch::over(&rig);
        let mut v = Vault::<SqliteLog>::init(
            &rig.dir(),
            watched_seams(&rig, &watch, b"steps"),
            Box::new(Ticks::default()),
            NAME,
            &store_seed(),
            RECOVERY,
            &shipped,
        )
        .unwrap();
        let mut batches = Vec::new();
        for n in 1..=2 {
            let batch = capture(&mut v, n);
            v.write_capture(&batch).unwrap();
            batches.push(batch);
            if n == 1 {
                assert_eq!(v.rotate(&X25519Seal).unwrap(), 2);
            }
        }
        v.checkpoint(&signer()).unwrap();
        let anchor = v.anchor_file().unwrap();
        let before = lines(v.log());
        watch.take();
        watch.stop_at(step);
        assert!(v.rotate(&X25519Seal).is_err(), "{step:?}");
        let seen: Vec<Seen> = watch.take();
        assert_eq!(seen.last().map(|s| s.step), Some(step));
        drop(v);

        // The key store is lost at that point; the secret restores the
        // newest generation whose copy opens its key file.
        let fresh = rig.root.path().join("restored");
        let mut store = FileKeyStore::open(&fresh, &[], SyncDurable).unwrap();
        let got = restore(&rig.dir(), &recovery_secret(), &mut store).unwrap();
        assert_eq!(got, restored_at(step), "{step:?}");
        let live = blob_records(&batches);
        for seed in [b"after", b"again"] {
            let v = open_with(&rig, &fresh, seed);
            assert_eq!(v.generation(), got.generation, "{step:?}");
            assert_eq!(
                key_files(&rig.dir()).len(),
                1 + usize::from(step == Step::NextWritten)
            );
            assert_eq!(lines(v.log()), before, "{step:?}");
            assert_eq!(v.anchor_file().unwrap(), anchor, "{step:?}");
            check_live(&rig, &v, &live);
        }
    }
}

/// Leave both next files in place with only the current generation held.
fn stop_before_registration(rig: &Rig) -> CaptureBatch {
    let watch = Watch::over(rig);
    let mut v = common::rotation::watched_init::<SqliteLog>(rig, &watch);
    let batch = capture(&mut v, 1);
    v.write_capture(&batch).unwrap();
    watch.stop_at(Step::RecoveryWritten);
    assert_eq!(
        v.rotate(&X25519Seal),
        Err(VaultError::Io(std::io::ErrorKind::Interrupted))
    );
    assert_eq!(rig.store().generations().unwrap(), [1]);
    batch
}

fn restore_to_fresh_store(rig: &Rig) -> V {
    let fresh = rig.root.path().join("restored");
    let mut store = FileKeyStore::open(&fresh, &[], SyncDurable).unwrap();
    restore(&rig.dir(), &recovery_secret(), &mut store).unwrap();
    open_with(rig, &fresh, b"restore pending")
}

#[test]
fn recovery_after_an_unregistered_rotation_keeps_a_later_acknowledged_capture() {
    let rig = Rig::new();
    stop_before_registration(&rig);
    let mut v = open_with(&rig, &rig.kek(), b"write after cut");
    let batch = capture(&mut v, 2);
    assert!(!v.write_capture(&batch).unwrap().receipts()[0].duplicate);
    let before = lines(v.log());
    drop(v);

    let v = restore_to_fresh_store(&rig);
    assert_eq!(lines(v.log()), before);
    let first: Vec<_> = batch
        .blobs
        .iter()
        .map(|(record, _)| v.open_blob(record).unwrap())
        .collect();
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(lines(v.log()), before);
    for (i, (record, _)) in batch.blobs.iter().enumerate() {
        let opened = v.open_blob(record).unwrap();
        assert_eq!(first[i], opened);
        let (state, bytes) = opened;
        assert_eq!(
            state,
            BlobState::Live,
            "restored generation {}",
            v.generation()
        );
        assert_eq!(bytes.unwrap().as_slice(), words(2, i));
    }
}

#[test]
fn recovery_after_an_unregistered_rotation_keeps_an_erasure_data_key_deleted() {
    let rig = Rig::new();
    let batch = stop_before_registration(&rig);
    let record = &batch.blobs[1].0;
    let halt = Halt::default();
    let clock = Ticks::default();
    clock.now_from(1000);
    let v = Vault::<SqliteLog>::open(
        &rig.dir(),
        halt_seams(&rig, &halt, b"erase after cut"),
        Box::new(clock),
        &shipped,
    )
    .unwrap();
    halt.at(ErasureStep::DataKeyDeleted);
    let erased = v.erase(record, &reason(None), &X25519Seal, &mut []);
    assert_eq!(
        erased.result.unwrap_err(),
        VaultError::Io(std::io::ErrorKind::Interrupted)
    );
    drop(erased.vault);
    let v = open_with(&rig, &rig.kek(), b"ordinary open");
    assert_eq!(v.open_blob(record).unwrap(), (BlobState::Missing, None));
    let before = lines(v.log());
    drop(v);

    let v = restore_to_fresh_store(&rig);
    assert_eq!(lines(v.log()), before);
    let first = v.open_blob(record).unwrap().0;
    let v = v.reopen(&shipped).unwrap();
    assert_eq!(lines(v.log()), before);
    assert_eq!(
        [first, v.open_blob(record).unwrap().0],
        [BlobState::Missing; 2]
    );
}

fn open_for_retirement(rig: &Rig, cut: &SyncCut, halt: &Halt) -> V {
    let mut seams = halt_seams(rig, halt, b"retire staging");
    seams.durable = Box::new(cut.clone());
    let clock = Ticks::default();
    clock.now_from(1000);
    Vault::open(&rig.dir(), seams, Box::new(clock), &shipped).unwrap()
}

fn check_retirement_cut(rig: &Rig, cut: &SyncCut, before: usize, at: usize, old_keys: &[u8]) {
    let dir = rig.dir();
    let paths = [dir.clone(), dir.clone(), dir.join(".keys.tmp"), dir.clone()];
    assert_eq!(cut.paths()[before..], paths[..=at]);
    assert!(!dir.join(KEYS_RECOVERY_NEXT).exists(), "sync {at}");
    assert_eq!(dir.join(KEYS_NEXT).exists(), at == 0);
    assert_eq!(fs::read(dir.join(KEYS)).unwrap() == old_keys, at < 3);
}

#[test]
fn a_capture_refuses_when_the_staged_recovery_copy_cannot_be_removed() {
    let rig = Rig::new();
    let kept = stop_before_registration(&rig);
    let mut v = open_with(&rig, &rig.kek(), b"blocked retirement");
    let dir = rig.dir();
    let copy = dir.join(KEYS_RECOVERY_NEXT);
    fs::remove_file(&copy).unwrap();
    fs::create_dir(&copy).unwrap();
    // The error kind for removing a directory as a file depends on the platform.
    let refusal = fs::remove_file(&copy).unwrap_err().kind();
    assert_ne!(refusal, ErrorKind::NotFound);

    let keys = fs::read(dir.join(KEYS)).unwrap();
    let staged = fs::read(dir.join(KEYS_NEXT)).unwrap();
    let before = lines(v.log());
    let batch = capture(&mut v, 2);
    assert_eq!(v.write_capture(&batch).err(), Some(VaultError::Io(refusal)));
    assert!(copy.is_dir());
    assert_eq!(fs::read(dir.join(KEYS)).unwrap(), keys);
    assert_eq!(fs::read(dir.join(KEYS_NEXT)).unwrap(), staged);
    assert_eq!(lines(v.log()), before);
    check_live(&rig, &v, &blob_records(&[kept]));
}

#[test]
fn a_staging_retirement_cut_before_a_capture_keeps_acknowledged_blobs_recoverable() {
    for at in 0..4 {
        let rig = Rig::new();
        let kept = stop_before_registration(&rig);
        let cut = SyncCut::default();
        let mut v = open_for_retirement(&rig, &cut, &Halt::default());
        let before = lines(v.log());
        let keys = fs::read(rig.dir().join(KEYS)).unwrap();
        let batch = capture(&mut v, 2);
        // The blob files and their folders precede the first retirement sync.
        let write_outs = 2 * batch.blobs.len() + 1;
        cut.arm(write_outs + at);
        assert_eq!(
            v.write_capture(&batch).err(),
            Some(VaultError::Io(ErrorKind::Interrupted)),
            "sync {at}"
        );
        check_retirement_cut(&rig, &cut, write_outs, at, &keys);
        assert_eq!(lines(v.log()), before);
        drop(v);

        let mut v = open_with(&rig, &rig.kek(), b"retry capture");
        check_live(&rig, &v, &blob_records(std::slice::from_ref(&kept)));
        let receipts = v.write_capture(&batch).unwrap().into_receipts();
        let after = lines(v.log());
        drop(v);
        let live = blob_records(&[kept, batch]);

        let v = restore_to_fresh_store(&rig);
        assert_eq!(v.generation(), 1);
        assert_eq!(lines(v.log()), after);
        check_live(&rig, &v, &live);
        let v = v.reopen(&shipped).unwrap();
        assert_eq!(lines(v.log()), after);
        check_live(&rig, &v, &live);
        let recovered = v.lookup(&[idem(2, 0)]).unwrap().unwrap();
        assert_eq!(recovered.len(), receipts.len());
        for (found, written) in recovered.iter().zip(&receipts) {
            assert_eq!(
                (found.seq, &found.reference),
                (written.seq, &written.reference)
            );
        }
    }
}

#[test]
fn a_staging_retirement_cut_before_erasure_keeps_the_deleted_key_out_of_restore() {
    for at in 0..4 {
        let rig = Rig::new();
        let batch = stop_before_registration(&rig);
        let record = &batch.blobs[1].0;
        let cut = SyncCut::default();
        let halt = Halt::default();
        let v = open_for_retirement(&rig, &cut, &halt);
        let before = lines(v.log());
        let keys = fs::read(rig.dir().join(KEYS)).unwrap();
        cut.arm(at);
        let interrupted = v.erase(record, &reason(None), &X25519Seal, &mut []);
        let stopped = VaultError::Io(ErrorKind::Interrupted);
        assert_eq!(interrupted.result.unwrap_err(), stopped, "sync {at}");
        assert!(halt.take().is_empty());
        check_retirement_cut(&rig, &cut, 0, at, &keys);
        let mut v = interrupted.vault.unwrap();

        if at == 0 {
            // Repeat the refusal with the copy absent and the key file
            // still staged. The copy's removal still needs the sync.
            cut.arm(0);
            let repeated = v.erase(record, &reason(None), &X25519Seal, &mut []);
            assert_eq!(repeated.result.unwrap_err(), stopped);
            assert!(halt.take().is_empty());
            check_retirement_cut(&rig, &cut, 0, at, &keys);
            v = repeated.vault.unwrap();
        }
        drop(v);

        let v = open_for_retirement(&rig, &cut, &halt);
        assert_eq!(lines(v.log()), before);
        halt.at(ErasureStep::DataKeyDeleted);
        let interrupted = v.erase(record, &reason(None), &X25519Seal, &mut []);
        assert_eq!(interrupted.result.unwrap_err(), stopped);
        assert_eq!(halt.take(), [ErasureStep::DataKeyDeleted]);
        drop(interrupted.vault);

        let v = restore_to_fresh_store(&rig);
        assert_eq!(v.generation(), 1);
        assert_eq!(lines(v.log()), before);
        assert_eq!(v.open_blob(record).unwrap(), (BlobState::Missing, None));
        let v = v.reopen(&shipped).unwrap();
        assert_eq!(lines(v.log()), before);
        assert_eq!(v.open_blob(record).unwrap(), (BlobState::Missing, None));
        let v = erase(v, record);
        assert_eq!(v.open_blob(record).unwrap(), (BlobState::Erased, None));
        let v = v.reopen(&shipped).unwrap();
        assert_eq!(v.open_blob(record).unwrap(), (BlobState::Erased, None));
        check_live(&rig, &v, &blob_records(&[batch])[..1]);
    }
}

#[test]
fn a_restore_is_refused_and_changes_nothing() {
    let rig = Rig::new();
    let (v, _) = vault_with(&rig, b"refused", 1);
    drop(v);
    let before = files_under(&rig.dir());
    let secret = recovery_secret();

    // A key store that holds a key: `exists`, and the store keeps it alone.
    let mut held = MemKeyStore::new();
    held.put(9, pneuma_vault::Key::new(&[9; 32]).unwrap())
        .unwrap();
    assert_eq!(
        restore(&rig.dir(), &secret, &mut held),
        Err(VaultError::Exists)
    );
    assert_eq!(held.generations().unwrap(), vec![9]);

    // Another secret: the copy does not open.
    let other = RecoverySecret::new(&[5; 32]).unwrap();
    let mut store = MemKeyStore::new();
    assert_eq!(
        restore(&rig.dir(), &other, &mut store),
        Err(VaultError::OpenFailed)
    );
    assert!(store.generations().unwrap().is_empty());
    assert_eq!(files_under(&rig.dir()), before);

    // A copy whose key file is another vault's: its key opens no key file.
    let other_rig = Rig::new();
    let (w, _) = vault_with(&other_rig, b"other", 0);
    drop(w);
    let scratch = Rig::new();
    std::fs::create_dir_all(scratch.dir()).unwrap();
    std::fs::copy(
        rig.dir().join(KEYS_RECOVERY),
        scratch.dir().join(KEYS_RECOVERY),
    )
    .unwrap();
    std::fs::copy(other_rig.dir().join(KEYS), scratch.dir().join(KEYS)).unwrap();
    assert_eq!(
        restore(&scratch.dir(), &secret, &mut store),
        Err(VaultError::OpenFailed)
    );
    // A copy with no key file of its generation.
    std::fs::remove_file(scratch.dir().join(KEYS)).unwrap();
    assert_eq!(
        restore(&scratch.dir(), &secret, &mut store),
        Err(VaultError::WrongGeneration)
    );
    // No copy at all.
    std::fs::remove_file(scratch.dir().join(KEYS_RECOVERY)).unwrap();
    assert_eq!(
        restore(&scratch.dir(), &secret, &mut store),
        Err(VaultError::Missing)
    );
    assert!(store.generations().unwrap().is_empty());
}

#[test]
fn a_recovery_key_of_low_order_is_refused_at_init_before_any_file() {
    let rig = Rig::new();
    let made = Vault::<SqliteLog>::init(
        &rig.dir(),
        rig.seams(b"low"),
        Box::new(Ticks::default()),
        NAME,
        &store_seed(),
        [0; 32],
        &shipped,
    );
    assert_eq!(made.err(), Some(VaultError::LowOrderKey));
    assert!(rig.store().generations().unwrap().is_empty());
    assert!(!rig.dir().join(KEYS).exists());
    assert!(!rig.dir().join(KEYS_RECOVERY).exists());
    // The same folder takes a vault with a recovery key.
    let (v, _) = vault_with(&rig, b"low", 1);
    assert_eq!(v.generation(), 1);
}
