//! Check a closed, recovered vault against a position kept by the trusted host.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use pneuma_store::{Head, LogRead, SqliteLog, SqliteReader, StoreError, SystemClock};
use pneuma_vault::{
    FileKeyStore, Key, KeyStore, NoFaults, OsEntropy, Seams, SyncDurable, Vault, VaultError, STORE,
};

use super::identity;
use super::{refuse_inside_repo, BridgeError, VerifiedIdentity};

/// The exact position and signed identity of the trusted source vault.
/// The host retains this independently of the backup being checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedPosition {
    pub log_id: String,
    pub head: Head,
    pub instance_id: String,
    pub identity_id: String,
    pub sponsor: String,
}

// The host stores this witness separately from a backup, in trusted custody.
// It carries no profile, session text, secrets or payloads.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Witness {
    version: String,
    log_id: String,
    seq: String,
    entry_hash: String,
    instance_id: String,
    identity_id: String,
    sponsor: String,
}
const VERSION: &str = "sealed-chat-witness/1";
fn invalid() -> BridgeError {
    BridgeError::Capture("invalid-restore-witness".into())
}

pub fn save_position(vault_dir: &Path, keys_dir: &Path, out: &Path) -> Result<(), BridgeError> {
    refuse_inside_repo(vault_dir)?;
    refuse_inside_repo(keys_dir)?;
    refuse_inside_repo(out)?;
    let parent = out.parent().ok_or_else(invalid)?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    }
    .canonicalize()?;
    if parent.starts_with(vault_dir.canonicalize()?)
        || parent.starts_with(keys_dir.canonicalize()?)
        || !vault_dir.join(STORE).join(crate::LOG).is_file()
    {
        return Err(invalid());
    }
    let vault = crate::open_vault(vault_dir, keys_dir)?;
    save_open(&vault, out)
}

pub(crate) fn save_open(vault: &Vault<SqliteLog>, out: &Path) -> Result<(), BridgeError> {
    use std::io::Write;
    let id = identity::current(vault)?.ok_or_else(invalid)?;
    let head = vault.log().head().map_err(store_error)?;
    let witness = Witness {
        version: VERSION.into(),
        log_id: vault.log().log_id().into(),
        seq: head.seq.to_string(),
        entry_hash: head.entry_hash,
        instance_id: id.instance_id,
        identity_id: id.record_id,
        sponsor: id.sponsor,
    };
    let mut file = std::fs::File::create_new(out)?;
    file.write_all(&serde_json::to_vec(&witness).map_err(|_| invalid())?)?;
    file.sync_all()?;
    Ok(())
}

pub fn read_position(path: &Path) -> Result<TrustedPosition, BridgeError> {
    let w: Witness = serde_json::from_slice(&std::fs::read(path)?).map_err(|_| invalid())?;
    if w.version != VERSION {
        return Err(invalid());
    }
    Ok(TrustedPosition {
        log_id: w.log_id,
        head: Head {
            seq: w.seq.parse().map_err(|_| invalid())?,
            entry_hash: w.entry_hash,
        },
        instance_id: w.instance_id,
        identity_id: w.identity_id,
        sponsor: w.sponsor,
    })
}

/// Verify an already recovered vault using its recovered key store.
/// The result describes this verified cut only. A later open needs its own check.
/// Normal vault startup can finish custody recovery. This check appends no
/// rules or identity events and requires the exact head before and after startup.
pub fn verify_restored(
    vault_dir: &Path,
    keys_dir: &Path,
    trusted: &TrustedPosition,
) -> Result<VerifiedIdentity, BridgeError> {
    open_verified(vault_dir, keys_dir, trusted).map(|(_, identity)| identity)
}

impl super::CaptureBridge {
    /// Serve the checked vault under the same lease, with no fallback to
    /// ordinary startup or identity creation if a restore fails verification.
    pub fn start_restored(
        vault_dir: PathBuf,
        keys_dir: PathBuf,
        trusted: TrustedPosition,
    ) -> Result<Self, BridgeError> {
        Self::start_with(vault_dir, keys_dir, move |vault, keys| {
            open_verified(vault, keys, &trusted).map(|(opened, _)| opened)
        })
    }
}

pub(crate) fn open_verified(
    vault_dir: &Path,
    keys_dir: &Path,
    trusted: &TrustedPosition,
) -> Result<(Vault<SqliteLog>, VerifiedIdentity), BridgeError> {
    refuse_inside_repo(vault_dir)?;
    refuse_inside_repo(keys_dir)?;
    let store_dir = vault_dir.join(STORE);
    {
        let log = SqliteReader::open(&store_dir)
            .map_err(store_error)
            .map_err(bridge_error)?;
        check_head(&log, trusted).map_err(bridge_error)?;
    }
    if !keys_dir.metadata()?.is_dir() {
        return Err(BridgeError::Capture("restore-keys-unavailable".into()));
    }

    let keys = CheckedKeys {
        inner: FileKeyStore::open(keys_dir, &[vault_dir], SyncDurable)?,
        store_dir,
        trusted: trusted.clone(),
        checked: Cell::new(false),
    };
    let seams = Seams {
        keys: Box::new(keys),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    let vault =
        Vault::<SqliteLog>::open(vault_dir, seams, Box::new(SystemClock), &|_, _| Vec::new())
            .map_err(bridge_error)?;
    check_head(vault.log(), trusted).map_err(bridge_error)?;

    // A prospective bootstrap or migration is never accepted as evidence.
    let Some(identity) = identity::current(&vault)? else {
        return Err(BridgeError::Capture("restore-identity-unavailable".into()));
    };
    if identity.instance_id != trusted.instance_id
        || identity.record_id != trusted.identity_id
        || identity.sponsor != trusted.sponsor
    {
        return Err(BridgeError::Capture("restore-identity-mismatch".into()));
    }
    Ok((vault, identity))
}

fn check_head(log: &dyn LogRead, trusted: &TrustedPosition) -> Result<(), VaultError> {
    if log.log_id() != trusted.log_id || log.head().map_err(store_error)? != trusted.head {
        return Err(VaultError::Store("restore-log-mismatch"));
    }
    Ok(())
}

fn store_error(error: StoreError) -> VaultError {
    VaultError::Store(error.code_str())
}

fn bridge_error(error: VaultError) -> BridgeError {
    match error {
        VaultError::Store(code) => BridgeError::Capture(code.into()),
        error => error.into(),
    }
}

// Vault::open has acquired the writer lease when it first asks for generations.
// Check the complete chain under that lease, before any recovery or blob sweep.
struct CheckedKeys {
    inner: FileKeyStore<SyncDurable>,
    store_dir: PathBuf,
    trusted: TrustedPosition,
    checked: Cell<bool>,
}

impl KeyStore for CheckedKeys {
    fn generations(&self) -> Result<Vec<u64>, VaultError> {
        if !self.checked.get() {
            let log = SqliteReader::open(&self.store_dir).map_err(store_error)?;
            check_head(&log, &self.trusted)?;
            let report = pneuma_store::verify_log(&log, Default::default()).map_err(store_error)?;
            if !report.ok()
                || report.log.as_deref() != Some(&self.trusted.log_id)
                || report.head
                    != Some((self.trusted.head.seq, self.trusted.head.entry_hash.clone()))
            {
                return Err(VaultError::Store("restore-log-unverified"));
            }
            self.checked.set(true);
        }
        self.inner.generations()
    }

    fn get(&self, generation: u64) -> Result<Option<Key>, VaultError> {
        self.inner.get(generation)
    }

    fn put(&mut self, generation: u64, key: Key) -> Result<(), VaultError> {
        self.inner.put(generation, key)
    }

    fn delete(&mut self, generation: u64) -> Result<(), VaultError> {
        self.inner.delete(generation)
    }
}

#[cfg(all(test, feature = "trial-read"))]
mod tests {
    use std::fs;

    use pneuma_vault::{restore as restore_keys, RecoverySecret};

    use super::*;
    use crate::{CaptureBridge, RecordTurnRequest, LOG};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn closed_position(vault: &Path, identity: &VerifiedIdentity) -> TrustedPosition {
        let log = SqliteReader::open(&vault.join(STORE)).expect("closed fixture log");
        TrustedPosition {
            log_id: log.log_id().into(),
            head: log.head().expect("closed fixture head"),
            instance_id: identity.instance_id.clone(),
            identity_id: identity.record_id.clone(),
            sponsor: identity.sponsor.clone(),
        }
    }

    fn copy_closed_fixture(source: &Path, destination: &Path) -> std::io::Result<()> {
        fs::create_dir(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let to = destination.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                copy_closed_fixture(&entry.path(), &to)?;
            } else {
                fs::copy(entry.path(), to)?;
            }
        }
        Ok(())
    }

    fn fixture_secret(keys: &Path) -> Result<RecoverySecret, Box<dyn std::error::Error>> {
        let text = fs::read_to_string(keys.join("recovery.key"))?;
        let text = text.trim();
        let bytes = (0..text.len())
            .step_by(2)
            .map(|offset| u8::from_str_radix(&text[offset..offset + 2], 16))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(RecoverySecret::new(&bytes)?)
    }

    fn recover(vault: &Path, keys: &Path, secret: &RecoverySecret) -> TestResult {
        let mut store = FileKeyStore::open(keys, &[vault], SyncDurable)?;
        restore_keys(vault, secret, &mut store)?;
        Ok(())
    }

    async fn append(bridge: &CaptureBridge, prompt: &str) -> TestResult {
        bridge
            .record_turn(RecordTurnRequest {
                session_id: "restore-fixture".into(),
                turn_id: "turn-1".into(),
                model: "fixture-worker".into(),
                prompt: prompt.into(),
                reply: "The fixture reply.".into(),
            })
            .await?;
        Ok(())
    }

    fn assert_refused(result: Result<VerifiedIdentity, BridgeError>, expected: &str) {
        assert!(
            matches!(&result, Err(BridgeError::Capture(code)) if code == expected),
            "{result:?}"
        );
    }

    #[tokio::test]
    async fn current_recovery_accepts_and_older_or_divergent_copies_fail() -> TestResult {
        let dir = tempfile::tempdir()?;
        let source = dir.path().join("source");
        let source_keys = dir.path().join("source-keys");
        let bridge = CaptureBridge::start(source.clone(), source_keys.clone())?;
        let identity = bridge.identity()?;
        bridge.shutdown()?;
        let earlier = closed_position(&source, &identity);

        let older = dir.path().join("older");
        let fork = dir.path().join("fork");
        copy_closed_fixture(&source, &older)?;
        copy_closed_fixture(&source, &fork)?;
        let secret = fixture_secret(&source_keys)?;

        let bridge = CaptureBridge::start(source.clone(), source_keys)?;
        let command = "remember commitment parcel = Bring the lamp";
        append(&bridge, command).await?;
        let request = || crate::TrialSessionRequest {
            session_id: "restore-fixture".into(),
        };
        let original = bridge.trial_session(request()).await?;
        bridge.shutdown()?;
        let trusted = closed_position(&source, &identity);

        let current = dir.path().join("current");
        let current_keys = dir.path().join("current-keys");
        copy_closed_fixture(&source, &current)?;
        recover(&current, &current_keys, &secret)?;
        assert_eq!(
            verify_restored(&current, &current_keys, &trusted)?,
            identity
        );
        assert_eq!(closed_position(&current, &identity), trusted);
        assert_refused(
            verify_restored(&current, &current_keys, &earlier),
            "restore-log-mismatch",
        );

        let older_keys = dir.path().join("older-keys");
        recover(&older, &older_keys, &secret)?;
        assert_eq!(verify_restored(&older, &older_keys, &earlier)?, identity);
        assert_refused(
            verify_restored(&older, &older_keys, &trusted),
            "restore-log-mismatch",
        );

        assert!(CaptureBridge::start_restored(older, older_keys, trusted.clone()).is_err());
        let resumed =
            CaptureBridge::start_restored(current.clone(), current_keys.clone(), trusted.clone())?;
        assert_eq!(resumed.identity()?, identity);
        let replay = resumed.trial_session(request()).await?;
        assert_eq!(replay.turns.len(), 1);
        assert_eq!(replay.turns[0].prompt, command);
        assert_eq!(replay.turns[0].prompt_id, original.turns[0].prompt_id);
        assert_eq!(replay.next_turn, "turn-2");
        resumed.shutdown()?;

        let fork_keys = dir.path().join("fork-keys");
        recover(&fork, &fork_keys, &secret)?;
        let bridge = CaptureBridge::start(fork.clone(), fork_keys.clone())?;
        append(&bridge, "Keep the alternate record.").await?;
        bridge.shutdown()?;
        let fork_position = closed_position(&fork, &identity);
        assert_eq!(fork_position.log_id, trusted.log_id);
        assert_eq!(fork_position.head.seq, trusted.head.seq);
        assert_ne!(fork_position.head.entry_hash, trusted.head.entry_hash);
        assert_eq!(
            verify_restored(&fork, &fork_keys, &fork_position)?,
            identity
        );
        assert_refused(
            verify_restored(&fork, &fork_keys, &trusted),
            "restore-log-mismatch",
        );

        let log = fs::OpenOptions::new()
            .write(true)
            .open(current.join(STORE).join(LOG))?;
        log.set_len(1)?;
        drop(log);
        assert!(verify_restored(&current, &current_keys, &trusted).is_err());
        Ok(())
    }

    #[test]
    fn matching_head_requires_the_trusted_live_identity() -> TestResult {
        let dir = tempfile::tempdir()?;
        let vault = dir.path().join("vault");
        let keys = dir.path().join("keys");
        let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
        let identity = bridge.identity()?;
        bridge.shutdown()?;
        let trusted = closed_position(&vault, &identity);
        for wrong in [
            TrustedPosition {
                instance_id: "did:pneuma:local:00000000000000000000000000000000".into(),
                ..trusted.clone()
            },
            TrustedPosition {
                identity_id: trusted.head.entry_hash.clone(),
                ..trusted.clone()
            },
            TrustedPosition {
                sponsor: String::new(),
                ..trusted.clone()
            },
        ] {
            assert_refused(
                verify_restored(&vault, &keys, &wrong),
                "restore-identity-mismatch",
            );
        }

        let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
        bridge.withdraw_identity(identity.record_id.clone())?;
        bridge.shutdown()?;
        let after_withdrawal = closed_position(&vault, &identity);
        let recovered = dir.path().join("withdrawn");
        let recovered_keys = dir.path().join("withdrawn-keys");
        copy_closed_fixture(&vault, &recovered)?;
        recover(&recovered, &recovered_keys, &fixture_secret(&keys)?)?;
        assert_refused(
            verify_restored(&recovered, &recovered_keys, &after_withdrawal),
            "restore-identity-unavailable",
        );
        assert_refused(
            verify_restored(&recovered, &recovered_keys, &trusted),
            "restore-log-mismatch",
        );
        Ok(())
    }

    #[test]
    fn refuses_a_different_vault_and_never_bootstraps_missing_identity() -> TestResult {
        let dir = tempfile::tempdir()?;
        let vault = dir.path().join("vault");
        let keys = dir.path().join("keys");
        let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
        bridge.shutdown()?;

        let other = dir.path().join("other");
        let other_keys = dir.path().join("other-keys");
        let bridge = CaptureBridge::start(other.clone(), other_keys.clone())?;
        let identity = bridge.identity()?;
        bridge.shutdown()?;
        let other_position = closed_position(&other, &identity);
        let uninitialised = closed_position(&vault, &identity);
        assert_ne!(uninitialised.log_id, other_position.log_id);

        assert_refused(
            verify_restored(&other, &other_keys, &uninitialised),
            "restore-log-mismatch",
        );
        assert_refused(
            verify_restored(&vault, &keys, &uninitialised),
            "restore-identity-unavailable",
        );
        assert_eq!(closed_position(&vault, &identity), uninitialised);
        Ok(())
    }
}
