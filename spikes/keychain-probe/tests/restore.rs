//! E22-T03 on this Mac: a synthetic vault whose recovery key is held in a
//! throwaway keychain and nowhere else; records written and two erased, so
//! the key file changes generation twice; a restore from the keychain-held
//! key alone into an empty key store; the show-once screen; and, after
//! the run, a search of the probe's files and log for the key, then the
//! key and the keychain deleted.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use pneuma_keychain_probe::keychain::{
    user_keychains, ProbeKeychain, FILE, NOT_FOUND, RECOVERY_ACCOUNT, SERVICE, SHOWN_ACCOUNT,
};
use pneuma_keychain_probe::log::ProbeLog;
use pneuma_keychain_probe::screen::{key_lines, show_once, Shown, ADVICE, HEADING, NOT_AGAIN};
use pneuma_keychain_probe::search::{pieces, search, Hit};
use pneuma_keychain_probe::synthetic::{self, blob_file, erase, write_capture};
use pneuma_keychain_probe::ProbeError;
use pneuma_log::VerifyOptions;
use pneuma_store::{verify_store, Signer};
use pneuma_vault::{
    open_blob, open_keys, restore, BlobState, FileKeyStore, HitCheck, KeyStore, OsEntropy,
    RecoverySecret, Restored, SyncDurable, KEYS_RECOVERY, STORE,
};
use security_framework::os::macos::keychain::SecKeychain;
use zeroize::Zeroizing;

/// A run's folder, resolved, so every path the probe writes is absolute.
fn folder() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap();
    (dir, path)
}

/// How many times `piece` occurs in `bytes`.
fn count(bytes: &[u8], piece: &[u8]) -> usize {
    bytes.windows(piece.len()).filter(|w| *w == piece).count()
}

#[test]
fn the_run_restores_from_the_keychain_alone_and_leaves_the_key_nowhere() {
    let theirs = user_keychains().unwrap();
    let (_dir, root) = folder();
    let vault = root.join("vault");
    let keys = root.join("keys");
    let mut log = ProbeLog::open(&root).unwrap();

    // 1. The keychain, the recovery key held in it, and a vault given its
    // public key alone.
    let keychain = ProbeKeychain::create(&root).unwrap();
    assert!(!SecKeychain::user_interaction_allowed().unwrap());
    log.line(&format!("keychain made: {}", keychain.path().display()))
        .unwrap();
    let public = keychain.hold_new_recovery_key().unwrap();
    log.line(&format!(
        "recovery key held in the keychain: service {SERVICE}, account {RECOVERY_ACCOUNT}"
    ))
    .unwrap();
    let mut v = synthetic::init(&vault, &keys, public).unwrap();
    assert_eq!(v.generation(), 1);
    let signer = v.store_signer().unwrap().expect("the sealed store key");
    log.line("vault made at generation 1").unwrap();

    // The screen, when the vault is made: the key, once.
    let mut terminal = Zeroizing::new(Vec::new());
    assert_eq!(show_once(&keychain, &mut *terminal).unwrap(), Shown::Now);
    log.line("screen shown").unwrap();

    // 2. Three captures, six blobs; capture 1's turn and capture 3's
    // prompt erased, their blob files kept aside first, as a copy made
    // before an erasure would be.
    let mut records = Vec::new();
    for n in 1..=3 {
        records.extend(write_capture(&mut v, n).unwrap());
    }
    assert_eq!(records.len(), 6);
    log.line("captures 1 to 3 written").unwrap();
    let erased = [records[1].0.clone(), records[4].0.clone()];
    let aside: Vec<_> = erased
        .iter()
        .map(|r| blob_file(&vault, r).unwrap())
        .collect();
    let v = erase(v, &erased[0]).unwrap();
    assert_eq!(v.generation(), 2);
    let v = erase(v, &erased[1]).unwrap();
    assert_eq!(v.generation(), 3);
    log.line("two records erased; the key file is at generation 3")
        .unwrap();
    drop(v);

    // 3. The key store is lost. The keychain-held key alone restores
    // generation 3 into an empty key store.
    std::fs::remove_dir_all(&keys).unwrap();
    let fresh = root.join("restored-keys");
    let mut store = FileKeyStore::open(&fresh, &[&vault], SyncDurable).unwrap();
    assert!(store.generations().unwrap().is_empty());
    let secret = keychain.recovery_secret().unwrap();
    assert_eq!(secret.public(), public);
    assert_eq!(
        restore(&vault, &secret, &mut store).unwrap(),
        Restored {
            generation: 3,
            copy: KEYS_RECOVERY
        }
    );
    drop(secret);
    assert_eq!(store.generations().unwrap(), vec![3]);
    log.line("restored generation 3 from keys.recovery")
        .unwrap();

    // Every surviving blob opens to its words and verifies; neither erased
    // one opens.
    let mut v = synthetic::open(&vault, &fresh).unwrap();
    let live: Vec<_> = records
        .iter()
        .filter(|(r, _)| !erased.contains(r))
        .collect();
    assert_eq!(live.len(), 4);
    for (record, words) in &live {
        let (state, bytes) = v.open_blob(record).unwrap();
        assert_eq!(state, BlobState::Live, "{record:?}");
        assert_eq!(bytes.unwrap().as_slice(), words.as_slice(), "{record:?}");
        assert_eq!(v.verify_hit(record).unwrap(), HitCheck::Verified);
    }
    for record in &erased {
        assert_eq!(v.open_blob(record).unwrap(), (BlobState::Erased, None));
    }
    // No key the keychain-held key reaches opens an erased blob's file
    // kept aside: the restored key file holds neither data key, and no
    // data key it holds opens either file.
    let held = open_keys(&vault, &store as &dyn KeyStore).unwrap();
    assert_eq!(held.generation, 3);
    assert_eq!(held.data.len(), 4);
    for ((id, file), record) in aside.iter().zip(&erased) {
        assert!(!held.data.contains_key(id), "{record:?}");
        for key in held.data.values() {
            assert!(open_blob(file, id, record, key).is_err(), "{record:?}");
        }
    }
    // The key file seals the store key, so the restored vault signs its
    // checkpoints with the same key, and the store verifies.
    let restored = v.store_signer().unwrap().expect("the sealed store key");
    assert_eq!(restored.public_key(), signer.public_key());
    v.checkpoint(&restored).unwrap();
    let report = verify_store(&vault.join(STORE), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    log.line("four blobs open, two erased ones do not, checkpoint signed")
        .unwrap();
    drop(v);

    // The screen again: no key.
    let mut again = Vec::new();
    assert_eq!(show_once(&keychain, &mut again).unwrap(), Shown::Before);

    // 5. The key, read from the keychain for the search: on the terminal
    // once, in no file under the run's folder, its log and the keychain
    // file among them, and not on the second screen.
    let key = keychain.recovery_bytes().unwrap();
    for line in key_lines(&key) {
        assert_eq!(count(&terminal, line.as_bytes()), 1);
    }
    for (form, piece) in pieces(&key) {
        assert_eq!(count(&again, &piece), 0, "{form}");
    }
    log.line("searching the run's files").unwrap();
    let found = search(&root, &key).unwrap();
    for must in [log.path(), keychain.path(), &vault.join("keys")] {
        assert!(found.files.iter().any(|f| f == must), "{}", must.display());
    }
    assert!(found.files.len() > 10, "{:?}", found.files);
    assert_eq!(found.hits, Vec::<Hit>::new());
    drop(key);

    // Then the test key is deleted, and the keychain with it.
    keychain.forget_recovery_key().unwrap();
    assert!(!keychain.holds(RECOVERY_ACCOUNT).unwrap());
    assert!(matches!(
        keychain.recovery_bytes(),
        Err(ProbeError::Keychain(NOT_FOUND))
    ));
    let path = keychain.path().to_path_buf();
    keychain.delete().unwrap();
    assert!(!path.exists());
    assert_eq!(user_keychains().unwrap(), theirs);
}

#[test]
fn the_held_key_is_the_one_the_vault_carries_and_no_other_restores() {
    let (_dir, root) = folder();
    let vault = root.join("vault");
    let keys = root.join("keys");
    let keychain = ProbeKeychain::create(&root).unwrap();
    let public = keychain.hold_new_recovery_key().unwrap();
    // A second key is refused: the item is held once.
    assert!(matches!(
        keychain.hold_new_recovery_key(),
        Err(ProbeError::Keychain(_))
    ));
    let mut v = synthetic::init(&vault, &keys, public).unwrap();
    write_capture(&mut v, 1).unwrap();
    assert_eq!(
        open_keys(
            &vault,
            &FileKeyStore::open(&keys, &[], SyncDurable).unwrap() as &dyn KeyStore
        )
        .unwrap()
        .recovery,
        keychain.recovery_secret().unwrap().public()
    );
    drop(v);
    std::fs::remove_dir_all(&keys).unwrap();

    // Another secret restores nothing, and leaves the key store empty.
    let fresh = root.join("restored-keys");
    let mut store = FileKeyStore::open(&fresh, &[&vault], SyncDurable).unwrap();
    let other = RecoverySecret::draw(&mut OsEntropy).unwrap();
    assert!(restore(&vault, &other, &mut store).is_err());
    assert!(store.generations().unwrap().is_empty());
    // The keychain-held one does.
    let secret = keychain.recovery_secret().unwrap();
    assert_eq!(restore(&vault, &secret, &mut store).unwrap().generation, 1);
    keychain.delete().unwrap();
}

#[test]
fn the_screen_shows_the_key_once() {
    let (_dir, root) = folder();
    let keychain = ProbeKeychain::create(&root).unwrap();
    keychain.hold_new_recovery_key().unwrap();
    let key = keychain.recovery_bytes().unwrap();

    let mut first = Zeroizing::new(Vec::new());
    assert_eq!(show_once(&keychain, &mut *first).unwrap(), Shown::Now);
    let text = String::from_utf8(first.to_vec()).unwrap();
    assert!(text.starts_with(HEADING));
    assert!(text.contains(ADVICE));
    for line in key_lines(&key) {
        assert_eq!(line.len(), 19);
        assert_eq!(count(&first, line.as_bytes()), 1);
    }
    assert!(keychain.holds(SHOWN_ACCOUNT).unwrap());

    for _ in 0..2 {
        let mut later = Vec::new();
        assert_eq!(show_once(&keychain, &mut later).unwrap(), Shown::Before);
        assert_eq!(later, format!("{HEADING}\n\n{NOT_AGAIN}\n").into_bytes());
        for (form, piece) in pieces(&key) {
            assert_eq!(count(&later, &piece), 0, "{form}");
        }
    }
    keychain.delete().unwrap();
}

#[test]
fn a_screen_cut_short_after_the_mark_never_shows_the_key() {
    // The mark is added before the key is read, so a screen that fails
    // after it shows nothing, and no later screen shows the key either.
    let (_dir, root) = folder();
    let keychain = ProbeKeychain::create(&root).unwrap();
    // No key held: the read after the mark fails.
    let mut first = Vec::new();
    assert!(matches!(
        show_once(&keychain, &mut first),
        Err(ProbeError::Keychain(NOT_FOUND))
    ));
    assert!(first.is_empty());
    keychain.hold_new_recovery_key().unwrap();
    let mut later = Vec::new();
    assert_eq!(show_once(&keychain, &mut later).unwrap(), Shown::Before);
    let key = keychain.recovery_bytes().unwrap();
    for (form, piece) in pieces(&key) {
        assert_eq!(count(&later, &piece), 0, "{form}");
    }
    keychain.delete().unwrap();
}

#[test]
fn the_search_finds_the_key_in_each_form() {
    // A control for the search after a run: each form of a planted key is
    // found, in a nested folder, and a file without it is not.
    let (_dir, root) = folder();
    let key: Vec<u8> = (0u8..32)
        .map(|i| i.wrapping_mul(37).wrapping_add(11))
        .collect();
    let nested = root.join("a").join("b");
    std::fs::create_dir_all(&nested).unwrap();
    let mut planted = Vec::new();
    for (i, (form, piece)) in pieces(&key).into_iter().enumerate() {
        let path = nested.join(format!("{i}-{form}"));
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(b"before ").unwrap();
        f.write_all(&piece).unwrap();
        f.write_all(b" after").unwrap();
        planted.push(Hit { file: path, form });
    }
    std::fs::write(root.join("clean"), b"nothing of the key here").unwrap();
    let found = search(&root, &key).unwrap();
    assert_eq!(found.files.len(), planted.len() + 1);
    for hit in &planted {
        assert!(found.hits.contains(hit), "{hit:?}");
    }
    assert!(found.hits.iter().all(|h| h.file != root.join("clean")));
    // Four pieces of 8 bytes in each of four forms.
    assert_eq!(planted.len(), 16);
}

#[test]
fn the_keychain_is_a_throwaway_file_gone_pass_or_fail() {
    let theirs = user_keychains().unwrap();

    // A relative folder is refused before Keychain Services is called,
    // since it would read the path from ~/Library/Keychains.
    assert!(matches!(
        ProbeKeychain::create(Path::new("relative")),
        Err(ProbeError::Relative(_))
    ));

    let (_dir, root) = folder();
    let made = ProbeKeychain::create(&root).unwrap();
    let path = made.path().to_path_buf();
    assert_eq!(path, root.join(FILE));
    assert!(path.is_file());
    // No dialog can open, and the keychain is not in the person's list.
    assert!(!SecKeychain::user_interaction_allowed().unwrap());
    assert!(!user_keychains().unwrap().contains(path.to_str().unwrap()));
    // A second keychain in the same folder is refused.
    assert!(matches!(
        ProbeKeychain::create(&root),
        Err(ProbeError::Exists(_))
    ));
    made.delete().unwrap();
    assert!(!path.exists());

    // A run that fails partway, with the key and the mark held, still
    // deletes its keychain and its items. It uses a new folder: Keychain
    // Services refuses a new keychain at the path of one this process
    // deleted (errSecDuplicateKeychain), and `held` shows the run got as
    // far as holding both items before it panicked (E22-T05).
    let again = root.join("failed-run");
    std::fs::create_dir(&again).unwrap();
    let mut held = false;
    let failed = catch_unwind(AssertUnwindSafe(|| {
        let keychain = ProbeKeychain::create(&again).unwrap();
        keychain.hold_new_recovery_key().unwrap();
        assert!(keychain.mark_shown().unwrap());
        assert!(keychain.holds(RECOVERY_ACCOUNT).unwrap());
        assert!(keychain.holds(SHOWN_ACCOUNT).unwrap());
        held = true;
        panic!("a run that fails with the key held");
    }));
    assert!(failed.is_err());
    assert!(held, "the failed run never held the key");
    assert!(!again.join(FILE).exists());
    // Nothing is left under the run's folder: the keychain file and the
    // lock file Keychain Services keeps beside it are gone.
    let left: Vec<PathBuf> = std::fs::read_dir(&root)
        .unwrap()
        .chain(std::fs::read_dir(&again).unwrap())
        .map(|e| e.unwrap().path())
        .filter(|p| *p != again)
        .collect();
    assert!(left.is_empty(), "{left:?}");
    assert!(!path.exists());
    assert_eq!(user_keychains().unwrap(), theirs);
}
