//! Key custody, the key stores and the durability seam (contract sections 5,
//! 6 and 13): at most two generations and two recovery copies, the previous
//! key opening its file until a change ends, a fault at each step, keys
//! outside backup paths, and short keys refused.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::rotation::{key_files, open_copy, recovery_files, FailingSeal, TestSeal};
use common::*;
use pneuma_vault::{
    aead, create_keys, open_keys, resume, rotate, BlobId, FaultPoint, FileKeyStore, Key, KeyFile,
    KeyStore, MemKeyStore, NoFaults, SeededEntropy, Step, SyncDurable, VaultError, KEYS, KEYS_NEXT,
    KEYS_RECOVERY, KEYS_RECOVERY_NEXT,
};
use tempfile::TempDir;

use common::writes::{store_seed, RECOVERY};

/// Stops a change after one step, as a crash would.
struct StopAt(Step);

impl FaultPoint for StopAt {
    fn at(&mut self, step: Step) -> Result<(), VaultError> {
        if step == self.0 {
            return Err(VaultError::Io(std::io::ErrorKind::Interrupted));
        }
        Ok(())
    }
}

/// A memory store, and a file store in a folder beside the vault's.
fn stores(root: &Path, vault: &Path) -> Vec<Box<dyn KeyStore>> {
    vec![
        Box::new(MemKeyStore::new()),
        Box::new(FileKeyStore::open(&root.join("kek"), &[vault], SyncDurable).unwrap()),
    ]
}

/// A vault folder and its root, with `keys` at generation 1.
fn vault(store: &mut dyn KeyStore) -> (TempDir, std::path::PathBuf, SeededEntropy) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("vault");
    std::fs::create_dir(&dir).unwrap();
    let mut e = SeededEntropy::new(b"custody");
    create_keys(&dir, store, &mut e, &SyncDurable, RECOVERY, &store_seed()).unwrap();
    (root, dir, e)
}

fn blob(n: u8) -> BlobId {
    BlobId::from_bytes([n; 16])
}

/// Adds a data key, as a change's edit may.
fn add_one(data: &mut BTreeMap<BlobId, Key>) {
    data.insert(blob(1), Key::new(&[1; 32]).unwrap());
}

/// The generation a recovery copy in the folder holds, after checking that
/// it opens to the key the store holds for that generation, if it holds
/// one.
fn copy_of(dir: &Path, name: &str, store: &dyn KeyStore) -> u64 {
    let (g, kek) = open_copy(&std::fs::read(dir.join(name)).unwrap());
    if let Some(held) = store.get(g).unwrap() {
        assert_eq!(held.as_bytes(), kek.as_bytes(), "{name}");
    }
    g
}

/// Every store, every step: generation 1 created and changed to 2, then the
/// change to 3, which adds a data key, stopped there.
fn each_stopped_change(mut check: impl FnMut(Step, &Path, &mut dyn KeyStore, &mut SeededEntropy)) {
    for step in Step::ALL {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("vault");
        std::fs::create_dir(&dir).unwrap();
        for mut store in stores(root.path(), &dir) {
            for name in [KEYS, KEYS_NEXT, KEYS_RECOVERY, KEYS_RECOVERY_NEXT] {
                let _ = std::fs::remove_file(dir.join(name));
            }
            let mut e = SeededEntropy::new(b"custody");
            create_keys(
                &dir,
                store.as_mut(),
                &mut e,
                &SyncDurable,
                RECOVERY,
                &store_seed(),
            )
            .unwrap();
            let s = store.as_mut();
            rotate(
                &dir,
                s,
                &mut e,
                &SyncDurable,
                &mut NoFaults,
                &TestSeal,
                |_| {},
            )
            .unwrap();
            let got = rotate(
                &dir,
                store.as_mut(),
                &mut e,
                &SyncDurable,
                &mut StopAt(step),
                &TestSeal,
                add_one,
            );
            assert_eq!(
                got.map(|_| ()),
                Err(VaultError::Io(std::io::ErrorKind::Interrupted))
            );
            check(step, &dir, store.as_mut(), &mut e);
        }
    }
}

/// Whether the change to 3 had put its key when it stopped after `step`.
fn put(step: Step) -> bool {
    !matches!(step, Step::NextWritten | Step::RecoveryWritten)
}

#[test]
fn at_most_two_generations_at_every_step() {
    const K: &str = KEYS;
    const KN: &str = KEYS_NEXT;
    const COPY: &str = KEYS_RECOVERY;
    const COPY_NEXT: &str = KEYS_RECOVERY_NEXT;
    each_stopped_change(|step, dir, store, _| {
        let (gens, files, copies): (Vec<u64>, Vec<&str>, Vec<&str>) = match step {
            Step::NextWritten => (vec![2], vec![K, KN], vec![COPY]),
            Step::RecoveryWritten => (vec![2], vec![K, KN], vec![COPY, COPY_NEXT]),
            Step::KekPut => (vec![2, 3], vec![K, KN], vec![COPY, COPY_NEXT]),
            Step::OldDeleted => (vec![3], vec![K, KN], vec![COPY, COPY_NEXT]),
            Step::RecoveryRenamed => (vec![3], vec![K, KN], vec![COPY]),
            Step::Renamed => (vec![3], vec![K], vec![COPY]),
        };
        assert_eq!(store.generations().unwrap(), gens, "{step:?}");
        assert_eq!(key_files(dir), files, "{step:?}");
        assert_eq!(recovery_files(dir), copies, "{step:?}");
        if gens.len() == 2 {
            let third = store.put(4, Key::new(&[4; 32]).unwrap());
            assert_eq!(third, Err(VaultError::ThirdGeneration), "{step:?}");
        }
        // The next copy is generation 3's from the step that writes it; the
        // previous copy is generation 2's until it is renamed over.
        if copies.contains(&COPY_NEXT) {
            assert_eq!(copy_of(dir, COPY_NEXT, store), 3, "{step:?}");
        }
        // Each copy names the generation of a key file still in the folder.
        let files: Vec<u64> = key_files(dir)
            .into_iter()
            .map(|n| KeyFile::generation_of(&std::fs::read(dir.join(n)).unwrap()).unwrap())
            .collect();
        for name in &copies {
            let g = copy_of(dir, name, store);
            assert!(files.contains(&g), "{step:?}: {name} of {g}, {files:?}");
        }
        let renamed = matches!(step, Step::RecoveryRenamed | Step::Renamed);
        assert_eq!(
            copy_of(dir, COPY, store),
            if renamed { 3 } else { 2 },
            "{step:?}"
        );
        resume(dir, store, &SyncDurable).unwrap();
        let after = store.generations().unwrap();
        assert_eq!(after, vec![if put(step) { 3 } else { 2 }], "{step:?}");
        let (left, copies) = match step {
            Step::NextWritten => (vec![K, KN], vec![COPY]),
            Step::RecoveryWritten => (vec![K, KN], vec![COPY, COPY_NEXT]),
            _ => (vec![K], vec![COPY]),
        };
        assert_eq!(key_files(dir), left, "{step:?}");
        assert_eq!(recovery_files(dir), copies, "{step:?}");
        assert_eq!(copy_of(dir, COPY, store), after[0], "{step:?}");
    });
}

#[test]
fn the_previous_key_opens_its_file_until_the_change_ends() {
    each_stopped_change(|step, dir, store, _| {
        let old = store.get(2).unwrap();
        let file = std::fs::read(dir.join(KEYS)).unwrap();
        match step {
            Step::NextWritten | Step::RecoveryWritten | Step::KekPut => {
                let kf = KeyFile::open(&file, 2, &old.expect("generation 2's key")).unwrap();
                assert_eq!(kf.generation, 2, "{step:?}");
                assert!(kf.data.is_empty(), "{step:?}");
            }
            Step::OldDeleted | Step::RecoveryRenamed | Step::Renamed => {
                assert!(old.is_none(), "{step:?}")
            }
        }
        // The new key's recovery copy is written before the previous key
        // is deleted: from `RecoveryWritten` on, one copy opens to it.
        if step != Step::NextWritten {
            let copies: Vec<u64> = recovery_files(dir)
                .into_iter()
                .map(|name| copy_of(dir, name, store))
                .collect();
            assert!(copies.contains(&3), "{step:?}: {copies:?}");
        }
    });
}

#[test]
fn a_fault_at_each_step_leaves_keys_that_open() {
    each_stopped_change(|step, dir, store, e| {
        let kf = open_keys(dir, store).unwrap();
        let want = if put(step) { 3 } else { 2 };
        assert_eq!(kf.generation, want, "{step:?}");
        assert_eq!(kf.data.contains_key(&blob(1)), want == 3, "{step:?}");
        resume(dir, store, &SyncDurable).unwrap();
        assert_eq!(open_keys(dir, store).unwrap().generation, want, "{step:?}");
        let next = rotate(
            dir,
            store,
            e,
            &SyncDurable,
            &mut NoFaults,
            &TestSeal,
            |_| {},
        )
        .unwrap();
        assert_eq!(next.generation, want + 1, "{step:?}");
        assert_eq!(store.generations().unwrap(), vec![want + 1], "{step:?}");
        assert_eq!(key_files(dir), vec![KEYS], "{step:?}");
        assert_eq!(recovery_files(dir), vec![KEYS_RECOVERY], "{step:?}");
        assert_eq!(copy_of(dir, KEYS_RECOVERY, store), want + 1, "{step:?}");
        let opened = open_keys(dir, store).unwrap();
        assert_eq!(opened.generation, want + 1, "{step:?}");
        assert_eq!(opened.witness.as_bytes(), kf.witness.as_bytes(), "{step:?}");
        assert_ne!(
            opened.snapshot.as_bytes(),
            kf.snapshot.as_bytes(),
            "{step:?}"
        );
    });
}

#[test]
fn a_recovery_seal_that_fails_stops_the_change_before_its_key_is_put() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("vault");
    std::fs::create_dir(&dir).unwrap();
    for mut store in stores(root.path(), &dir) {
        for name in [KEYS, KEYS_NEXT, KEYS_RECOVERY] {
            let _ = std::fs::remove_file(dir.join(name));
        }
        let mut e = SeededEntropy::new(b"failing");
        create_keys(
            &dir,
            store.as_mut(),
            &mut e,
            &SyncDurable,
            RECOVERY,
            &store_seed(),
        )
        .unwrap();
        let s = store.as_mut();
        let got = rotate(
            &dir,
            s,
            &mut e,
            &SyncDurable,
            &mut NoFaults,
            &FailingSeal,
            add_one,
        );
        assert_eq!(got.map(|_| ()), Err(VaultError::Entropy));
        assert_eq!(store.generations().unwrap(), vec![1]);
        assert_eq!(key_files(&dir), vec![KEYS, KEYS_NEXT]);
        // Generation 1's copy, written at create, alone.
        assert_eq!(recovery_files(&dir), vec![KEYS_RECOVERY]);
        assert_eq!(
            open_copy(&std::fs::read(dir.join(KEYS_RECOVERY)).unwrap()).0,
            1
        );
        assert_eq!(open_keys(&dir, store.as_ref()).unwrap().generation, 1);
    }
}

#[test]
fn a_rotation_keeps_keys_and_changes_the_snapshot_key() {
    let mut store = MemKeyStore::new();
    let (_root, dir, mut e) = vault(&mut store);
    let first = open_keys(&dir, &store).unwrap();
    let second = rotate(
        &dir,
        &mut store,
        &mut e,
        &SyncDurable,
        &mut NoFaults,
        &TestSeal,
        add_one,
    )
    .unwrap();
    for (a, b) in [
        (&first.witness, &second.witness),
        (&first.id, &second.id),
        (&first.term, &second.term),
    ] {
        assert_eq!(a.as_bytes(), b.as_bytes());
    }
    assert_eq!(second.recovery, RECOVERY);
    let third = rotate(
        &dir,
        &mut store,
        &mut e,
        &SyncDurable,
        &mut NoFaults,
        &TestSeal,
        |d| {
            d.remove(&blob(1));
        },
    )
    .unwrap();
    assert_eq!(third.generation, 3);
    assert!(third.data.is_empty());
    let read = open_keys(&dir, &store).unwrap();
    assert_eq!(read.generation, 3);
    assert_eq!(read.snapshot.as_bytes(), third.snapshot.as_bytes());
}

#[test]
fn no_key_under_a_backup_path() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("vault");
    std::fs::create_dir(&dir).unwrap();
    for inside in [dir.join("kek"), dir.clone(), dir.join("a/b")] {
        let got = FileKeyStore::open(&inside, &[dir.as_path()], SyncDurable).map(|_| ());
        assert_eq!(got, Err(VaultError::UnderBackup), "{inside:?}");
    }
    // A store refused makes no folder.
    assert!(!dir.join("kek").exists() && !dir.join("a").exists());
    // A path that cannot be resolved for a reason other than a missing
    // part, here one through a file, is refused with that reason, not
    // walked past.
    let backup = root.path().join("backup");
    std::fs::create_dir(&backup).unwrap();
    std::fs::write(backup.join("file"), b"").unwrap();
    let got =
        FileKeyStore::open(&backup.join("file/kek"), &[backup.as_path()], SyncDurable).map(|_| ());
    assert!(matches!(got, Err(VaultError::Io(_))), "{got:?}");
    #[cfg(unix)]
    {
        let link = root.path().join("link");
        std::os::unix::fs::symlink(&dir, &link).unwrap();
        let got = FileKeyStore::open(&link.join("kek"), &[dir.as_path()], SyncDurable).map(|_| ());
        assert_eq!(got, Err(VaultError::UnderBackup));
        // A folder not made yet under a link is resolved through the link.
        let got = FileKeyStore::open(&link.join("x/y"), &[dir.as_path()], SyncDurable).map(|_| ());
        assert_eq!(got, Err(VaultError::UnderBackup));
        assert!(!dir.join("x").exists());
        let got = FileKeyStore::open(&dir.join("kek2"), &[link.as_path()], SyncDurable).map(|_| ());
        assert_eq!(got, Err(VaultError::UnderBackup));
    }
    let other = root.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let got = FileKeyStore::open(
        &dir.join("kek3"),
        &[other.as_path(), dir.as_path()],
        SyncDurable,
    );
    assert_eq!(
        got.map(|_| ()),
        Err(VaultError::UnderBackup),
        "the second backup path counts"
    );

    let mut store =
        FileKeyStore::open(&root.path().join("kek"), &[dir.as_path()], SyncDurable).unwrap();
    let mut e = SeededEntropy::new(b"backup");
    let mut secrets: Vec<[u8; 32]> = Vec::new();
    let remember = |kf: &KeyFile, store: &dyn KeyStore, secrets: &mut Vec<[u8; 32]>| {
        secrets.push(*store.current().unwrap().1.as_bytes());
        for k in [&kf.witness, &kf.id, &kf.term, &kf.snapshot]
            .into_iter()
            .chain(kf.data.values())
        {
            secrets.push(*k.as_bytes());
        }
    };
    let kf = create_keys(
        &dir,
        &mut store,
        &mut e,
        &SyncDurable,
        RECOVERY,
        &store_seed(),
    )
    .unwrap();
    remember(&kf, &store, &mut secrets);
    for _ in 0..2 {
        let kf = rotate(
            &dir,
            &mut store,
            &mut e,
            &SyncDurable,
            &mut NoFaults,
            &TestSeal,
            add_one,
        )
        .unwrap();
        remember(&kf, &store, &mut secrets);
    }
    let files = files_under(&dir);
    assert_eq!(
        files.len(),
        2,
        "only the key file and its key's recovery copy lie in the vault folder"
    );
    for (path, b) in &files {
        for s in &secrets {
            assert!(!contains(b, s), "{path:?} holds a key");
        }
    }
    let held = files_under(&root.path().join("kek"));
    assert_eq!(held.len(), 1, "one KEK file once the changes end");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for (path, _) in &held {
            let mode = std::fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{path:?}");
        }
    }
}

#[test]
fn short_keys_are_refused() {
    for n in [0usize, 16, 31] {
        assert_eq!(
            Key::new(&vec![1; n]).map(|_| ()),
            Err(VaultError::ShortKey),
            "{n}"
        );
    }
    assert_eq!(Key::new(&[1; 33]).map(|_| ()), Err(VaultError::LongKey));
    assert_eq!(Key::new(&[1; 32]).unwrap().as_bytes(), &[1; 32]);

    // A file store's KEK of 31 bytes.
    let root = tempfile::tempdir().unwrap();
    let store = FileKeyStore::open(root.path(), &[], SyncDurable).unwrap();
    std::fs::write(root.path().join("kek-1"), [9u8; 31]).unwrap();
    assert_eq!(store.get(1).map(|_| ()), Err(VaultError::ShortKey));
    assert_eq!(store.current().map(|_| ()), Err(VaultError::ShortKey));
    // A key file cannot hold a short key: each wrap is 72 bytes, so its
    // key is 32 bytes whenever its tag matches.
}

#[test]
fn a_key_file_built_by_hand_to_the_layout_opens() {
    // Section 4.1's layout, written out here rather than by the crate.
    let kek = Key::new(&[2; 32]).unwrap();
    let mut head = b"pneuma-keys/0\0".to_vec();
    head.extend(1u64.to_be_bytes());
    let mut body = vec![0u8; 32];
    for role in ["witness", "id", "term", "snapshot"] {
        let mut aad = head.clone();
        aad.extend(role.as_bytes());
        aad.push(0);
        let nonce = [5; 24];
        body.extend(nonce);
        body.extend(aead::seal(&kek, &nonce, &aad, &[4; 32]).unwrap());
    }
    body.extend(0u32.to_be_bytes());
    let mut file = head.clone();
    file.extend([6; 24]);
    file.extend(aead::seal(&kek, &[6; 24], &head, &body).unwrap());
    let kf = KeyFile::open(&file, 1, &kek).unwrap();
    assert_eq!(kf.witness.as_bytes(), &[4; 32]);
}

#[test]
fn each_store_keeps_the_custody_rules() {
    let root = tempfile::tempdir().unwrap();
    let vault = root.path().join("vault");
    std::fs::create_dir(&vault).unwrap();
    for mut store in stores(root.path(), &vault) {
        let k = |b: u8| Key::new(&[b; 32]).unwrap();
        assert_eq!(store.current().map(|_| ()), Err(VaultError::NoGeneration));
        assert!(store.get(1).unwrap().is_none());
        store.put(1, k(1)).unwrap();
        assert_eq!(store.put(1, k(1)), Err(VaultError::StaleGeneration));
        assert_eq!(store.put(0, k(1)), Err(VaultError::StaleGeneration));
        assert_eq!(store.delete(1), Err(VaultError::DeleteNewest));
        store.put(3, k(3)).unwrap();
        assert_eq!(store.generations().unwrap(), vec![1, 3]);
        assert_eq!(store.put(4, k(4)), Err(VaultError::ThirdGeneration));
        assert_eq!(store.put(2, k(2)), Err(VaultError::StaleGeneration));
        assert_eq!(store.delete(3), Err(VaultError::DeleteNewest));
        let (g, key) = store.current().unwrap();
        assert_eq!((g, *key.as_bytes()), (3, [3; 32]));
        assert_eq!(store.get(1).unwrap().unwrap().as_bytes(), &[1; 32]);
        store.delete(2).unwrap();
        store.delete(1).unwrap();
        store.delete(1).unwrap();
        assert_eq!(store.generations().unwrap(), vec![3]);
        store.put(4, k(4)).unwrap();
        assert_eq!(store.generations().unwrap(), vec![3, 4]);
    }
}

#[test]
fn a_file_store_reads_only_its_own_names() {
    let root = tempfile::tempdir().unwrap();
    let mut store = FileKeyStore::open(root.path(), &[], SyncDurable).unwrap();
    store.put(12, Key::new(&[1; 32]).unwrap()).unwrap();
    for name in [
        "kek-012",
        "kek-+13",
        "kek-x",
        "kek-",
        ".kek-14.tmp",
        "other",
        "kek-99999999999999999999",
    ] {
        std::fs::write(root.path().join(name), [1u8; 32]).unwrap();
    }
    let reopened = FileKeyStore::open(root.path(), &[], SyncDurable).unwrap();
    assert_eq!(reopened.generations().unwrap(), vec![12]);
    assert_eq!(reopened.current().unwrap().0, 12);
    std::fs::write(root.path().join("kek-0"), [1u8; 32]).unwrap();
    assert_eq!(reopened.generations().unwrap(), vec![0, 12]);
    std::fs::remove_file(root.path().join("kek-0")).unwrap();
    store.delete(0).unwrap();
    // A delete that the system refuses is an error.
    #[cfg(unix)]
    {
        std::fs::create_dir(root.path().join("kek-5")).unwrap();
        std::fs::write(root.path().join("kek-5/x"), b"x").unwrap();
        assert!(matches!(store.delete(5), Err(VaultError::Io(_))));
        assert!(matches!(store.get(5), Err(VaultError::Io(_))));
    }
}

#[test]
fn every_write_syncs_its_file_then_its_folder() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("vault");
    std::fs::create_dir(&dir).unwrap();
    let rec = Recording::default();
    let mut store = MemKeyStore::new();
    let mut e = SeededEntropy::new(b"sync");
    create_keys(&dir, &mut store, &mut e, &rec, RECOVERY, &store_seed()).unwrap();
    assert_eq!(
        rec.paths(),
        vec![
            dir.join(".keys.tmp"),
            dir.clone(),
            dir.join(".keys.recovery.tmp"),
            dir.clone()
        ]
    );
    rotate(
        &dir,
        &mut store,
        &mut e,
        &rec,
        &mut NoFaults,
        &TestSeal,
        |_| {},
    )
    .unwrap();
    assert_eq!(
        rec.paths()[4..],
        [
            dir.join(".keys.next.tmp"),
            dir.clone(),
            dir.join(".keys.recovery.next.tmp"),
            dir.clone(),
            dir.clone(),
            dir.clone()
        ]
    );

    let kek_dir = root.path().join("kek");
    let rec = Recording::default();
    let mut files = FileKeyStore::open(&kek_dir, &[dir.as_path()], rec.clone()).unwrap();
    files.put(1, Key::new(&[1; 32]).unwrap()).unwrap();
    let kek_dir = std::fs::canonicalize(&kek_dir).unwrap();
    assert_eq!(
        rec.paths(),
        vec![kek_dir.join(".kek-1.tmp"), kek_dir.clone()]
    );
    assert_eq!(std::fs::read(kek_dir.join("kek-1")).unwrap(), [1; 32]);
    assert!(!kek_dir.join(".kek-1.tmp").exists());
}

#[test]
fn create_keys_refuses_where_keys_exist() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let mut e = SeededEntropy::new(b"exists");
    let mut held = MemKeyStore::new();
    held.put(1, Key::new(&[1; 32]).unwrap()).unwrap();
    let got = create_keys(
        dir,
        &mut held,
        &mut e,
        &SyncDurable,
        RECOVERY,
        &store_seed(),
    )
    .map(|_| ());
    assert_eq!(got, Err(VaultError::Exists));
    for name in [KEYS, KEYS_NEXT] {
        std::fs::write(dir.join(name), b"x").unwrap();
        let got = create_keys(
            dir,
            &mut MemKeyStore::new(),
            &mut e,
            &SyncDurable,
            RECOVERY,
            &store_seed(),
        )
        .map(|_| ());
        assert_eq!(got, Err(VaultError::Exists), "{name}");
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    create_keys(
        dir,
        &mut MemKeyStore::new(),
        &mut e,
        &SyncDurable,
        RECOVERY,
        &store_seed(),
    )
    .unwrap();
}

#[test]
fn open_keys_names_what_is_missing() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let mut store = MemKeyStore::new();
    assert_eq!(
        open_keys(dir, &store).map(|_| ()),
        Err(VaultError::NoGeneration)
    );
    store.put(1, Key::new(&[1; 32]).unwrap()).unwrap();
    assert_eq!(open_keys(dir, &store).map(|_| ()), Err(VaultError::Missing));

    let mut other = MemKeyStore::new();
    let mut e = SeededEntropy::new(b"missing");
    create_keys(
        dir,
        &mut other,
        &mut e,
        &SyncDurable,
        RECOVERY,
        &store_seed(),
    )
    .unwrap();
    store.put(2, Key::new(&[2; 32]).unwrap()).unwrap();
    assert_eq!(
        open_keys(dir, &store).map(|_| ()),
        Err(VaultError::WrongGeneration)
    );
    std::fs::rename(dir.join(KEYS), dir.join(KEYS_NEXT)).unwrap();
    assert_eq!(
        open_keys(dir, &store).map(|_| ()),
        Err(VaultError::WrongGeneration)
    );
    // Generation 1's key file, under a store whose newest is 1 but whose key is another.
    let mut wrong = MemKeyStore::new();
    wrong.put(1, Key::new(&[1; 32]).unwrap()).unwrap();
    assert_eq!(
        open_keys(dir, &wrong).map(|_| ()),
        Err(VaultError::OpenFailed)
    );
    // A key file that cannot be read is an error, not a missing file.
    std::fs::remove_file(dir.join(KEYS_NEXT)).unwrap();
    std::fs::create_dir(dir.join(KEYS)).unwrap();
    assert!(matches!(open_keys(dir, &wrong), Err(VaultError::Io(_))));
    // A key file of another format is refused, wherever it lies.
    std::fs::remove_dir(dir.join(KEYS)).unwrap();
    std::fs::write(dir.join(KEYS_NEXT), b"not a key file").unwrap();
    assert_eq!(
        open_keys(dir, &wrong).map(|_| ()),
        Err(VaultError::BadFormat)
    );
}

#[test]
fn the_last_generation_has_no_next() {
    let mut e = SeededEntropy::new(b"overflow");
    let mut kf = KeyFile::create(&mut e, RECOVERY).unwrap();
    kf.generation = u64::MAX - 1;
    assert_eq!(kf.next(&mut e).unwrap().generation, u64::MAX);
    kf.generation = u64::MAX;
    assert_eq!(
        kf.next(&mut e).map(|_| ()),
        Err(VaultError::GenerationOverflow)
    );
}

#[cfg(unix)]
#[test]
fn a_sync_the_system_refuses_is_an_error() {
    use pneuma_vault::Durable;
    // No file system flushes a pipe: the system refuses, and the seam says so.
    let (_read, write) = std::io::pipe().unwrap();
    let pipe = std::fs::File::from(std::os::fd::OwnedFd::from(write));
    assert!(pneuma_vault::sync_durable(&pipe).is_err());
    assert!(SyncDurable.sync(&pipe, Path::new("pipe")).is_err());
}

/// Which call `sync_durable` makes, read from the error the system gives
/// for a file no drive holds (E20-T01). On Apple targets
/// `fcntl(F_FULLFSYNC)` refuses `/dev/null` with ENODEV (19) and a pipe
/// with EBADF (9), where a plain `fsync` takes `/dev/null` and refuses a
/// pipe with EINVAL (22); on Linux `fsync` refuses both with EINVAL.
#[cfg(unix)]
#[test]
fn sync_durable_is_a_full_flush_on_apple_and_fsync_on_linux() {
    let null = std::fs::File::open("/dev/null").unwrap();
    let (_read, write) = std::io::pipe().unwrap();
    let pipe = std::fs::File::from(std::os::fd::OwnedFd::from(write));
    let code = |f: &std::fs::File| {
        pneuma_vault::sync_durable(f)
            .err()
            .and_then(|e| e.raw_os_error())
    };
    if cfg!(target_vendor = "apple") {
        assert_eq!((code(&null), code(&pipe)), (Some(19), Some(9)));
    } else if cfg!(target_os = "linux") {
        assert_eq!((code(&null), code(&pipe)), (Some(22), Some(22)));
    }
}

/// `write_out` is plain `fsync` on every target (contract section 8.4,
/// E09-T05): on Apple targets `fsync` takes `/dev/null`, where the full
/// flush refuses it with ENODEV, and refuses a pipe with EINVAL (22); on
/// Linux it refuses both with EINVAL. The real seam's `write_out` is the
/// same call.
#[cfg(unix)]
#[test]
fn write_out_is_fsync_without_the_full_flush() {
    use pneuma_vault::Durable;
    let null = std::fs::File::open("/dev/null").unwrap();
    let (_read, write) = std::io::pipe().unwrap();
    let pipe = std::fs::File::from(std::os::fd::OwnedFd::from(write));
    let code = |r: std::io::Result<()>| r.err().and_then(|e| e.raw_os_error());
    let path = Path::new("pipe");
    let seen = (
        code(pneuma_vault::write_out(&null)),
        code(pneuma_vault::write_out(&pipe)),
        code(SyncDurable.write_out(&null, path)),
        code(SyncDurable.write_out(&pipe, path)),
    );
    if cfg!(target_vendor = "apple") {
        assert_eq!(seen, (None, Some(22), None, Some(22)));
    } else if cfg!(target_os = "linux") {
        assert_eq!(seen, (Some(22), Some(22), Some(22), Some(22)));
    }
}
