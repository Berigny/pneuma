//! Shared by the rotation tests: a stand-in for the recovery seal, a fault
//! point that watches each step of a change and may stop it there, and
//! vaults built with them.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use pneuma_vault::{
    aead, Entropy, FaultPoint, FileKeyStore, Key, KeyStore, Ledger, RecoverySeal, Seams,
    SeededEntropy, Step, SyncDurable, Vault, VaultError, KEYS, KEYS_NEXT, KEYS_RECOVERY,
    KEYS_RECOVERY_NEXT, RECOVERY_LEN,
};

use super::writes::{shipped, signer, Rig, Ticks, NAME, RECOVERY};

/// The stand-in's header: its own format id and a zero byte, then the
/// generation in eight bytes.
const FORMAT: &[u8] = b"test-recovery/0\0";

/// A stand-in for the recovery seal of step F5.5: the key-encryption key
/// sealed with XChaCha20-Poly1305 under the recovery public key itself,
/// with its generation in a header that is the AAD. It only stands in for
/// the order of the writes; its layout is not the vault's.
#[derive(Clone, Copy, Debug, Default)]
pub struct TestSeal;

impl RecoverySeal for TestSeal {
    fn seal(
        &self,
        generation: u64,
        kek: &Key,
        public: &[u8; RECOVERY_LEN],
        e: &mut dyn Entropy,
    ) -> Result<Vec<u8>, VaultError> {
        let mut head = FORMAT.to_vec();
        head.extend(generation.to_be_bytes());
        let mut nonce = [0; 24];
        e.fill(&mut nonce)?;
        let sealed = aead::seal(&Key::new(public)?, &nonce, &head, kek.as_bytes())?;
        let mut out = head;
        out.extend(nonce);
        out.extend(sealed);
        Ok(out)
    }
}

/// A seal that always fails, as a recovery seam whose system refuses.
#[derive(Clone, Copy, Debug, Default)]
pub struct FailingSeal;

impl RecoverySeal for FailingSeal {
    fn seal(
        &self,
        _generation: u64,
        _kek: &Key,
        _public: &[u8; RECOVERY_LEN],
        _e: &mut dyn Entropy,
    ) -> Result<Vec<u8>, VaultError> {
        Err(VaultError::Entropy)
    }
}

/// The generation and key a stand-in recovery copy holds.
pub fn open_copy(file: &[u8]) -> (u64, Key) {
    let head = &file[..FORMAT.len() + 8];
    assert_eq!(&head[..FORMAT.len()], FORMAT);
    let generation = u64::from_be_bytes(head[FORMAT.len()..].try_into().unwrap());
    let nonce: [u8; 24] = file[head.len()..head.len() + 24].try_into().unwrap();
    let plain = aead::open(
        &Key::new(&RECOVERY).unwrap(),
        &nonce,
        head,
        &file[head.len() + 24..],
    )
    .unwrap();
    (generation, Key::new(&plain).unwrap())
}

/// The key files in a vault folder, in the order `keys`, `keys.next`.
pub fn key_files(dir: &Path) -> Vec<&'static str> {
    [KEYS, KEYS_NEXT]
        .into_iter()
        .filter(|n| dir.join(n).exists())
        .collect()
}

/// The recovery copies in a vault folder, in the order `keys.recovery`,
/// `keys.recovery.next`.
pub fn recovery_files(dir: &Path) -> Vec<&'static str> {
    [KEYS_RECOVERY, KEYS_RECOVERY_NEXT]
        .into_iter()
        .filter(|n| dir.join(n).exists())
        .collect()
}

/// What the vault folder and the key store held after one step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub step: Step,
    /// The generations the key store held.
    pub held: Vec<u64>,
    /// The key files in the folder.
    pub keys: Vec<&'static str>,
    /// The recovery copies in the folder.
    pub copies: Vec<&'static str>,
}

#[derive(Default)]
struct Watched {
    dir: PathBuf,
    kek: PathBuf,
    stop: Option<Step>,
    seen: Vec<Seen>,
}

/// A fault point that records, after each step of a change, the
/// generations the key store holds and the files the vault folder holds,
/// and stops the change once at the step it is given, as a crash would.
/// Batches run through.
#[derive(Clone, Default)]
pub struct Watch(Rc<RefCell<Watched>>);

impl Watch {
    /// A watch over a rig's vault folder and key store.
    pub fn over(rig: &Rig) -> Watch {
        Watch(Rc::new(RefCell::new(Watched {
            dir: rig.dir(),
            kek: rig.kek(),
            ..Watched::default()
        })))
    }

    /// Stop the next change after `step`, once.
    pub fn stop_at(&self, step: Step) {
        self.0.borrow_mut().stop = Some(step);
    }

    /// What was seen since the last call.
    pub fn take(&self) -> Vec<Seen> {
        std::mem::take(&mut self.0.borrow_mut().seen)
    }
}

impl FaultPoint for Watch {
    fn at(&mut self, step: Step) -> Result<(), VaultError> {
        let mut w = self.0.borrow_mut();
        let store = FileKeyStore::open(&w.kek, &[], SyncDurable).unwrap();
        let seen = Seen {
            step,
            held: store.generations().unwrap(),
            keys: key_files(&w.dir),
            copies: recovery_files(&w.dir),
        };
        w.seen.push(seen);
        if w.stop == Some(step) {
            w.stop = None;
            return Err(VaultError::Io(std::io::ErrorKind::Interrupted));
        }
        Ok(())
    }
}

/// Seams over a rig's key store and sync record, entropy from `seed`, and
/// the watch as their fault point.
pub fn watched_seams(rig: &Rig, watch: &Watch, seed: &[u8]) -> Seams {
    Seams {
        keys: Box::new(rig.store()),
        entropy: Box::new(SeededEntropy::new(seed)),
        durable: Box::new(rig.syncs.clone()),
        faults: Box::new(watch.clone()),
    }
}

/// A new vault on log `L` whose changes the watch sees.
pub fn watched_init<L: Ledger>(rig: &Rig, watch: &Watch) -> Vault<L> {
    Vault::init(
        &rig.dir(),
        watched_seams(rig, watch, b"rotation"),
        Box::new(Ticks::default()),
        NAME,
        &signer(),
        RECOVERY,
        &shipped,
    )
    .unwrap()
}
