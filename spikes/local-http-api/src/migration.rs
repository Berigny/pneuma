//! One-way offline import of a checked legacy profile into a fresh sealed vault.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pneuma_profile::{deterministic_at, Kind, RecordId, SERVICE};
use pneuma_store::{
    open_for_sync, verify_store, Head, Item, LogRead, SeedSigner, Signer, SqliteReader, StoreError,
};
use pneuma_vault::{
    content_hash, open_keys, sync_durable, CaptureBatch, FileKeyStore, SyncDurable, BLOBS, KEYS,
    KEYS_NEXT, KEYS_RECOVERY, KEYS_RECOVERY_NEXT, STORE,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    identity, BridgeError, IdentityOrigin, IdentityRecord, IdentityUpdate, RecoveryBinding,
    DEFAULT_PERSON, LOG, RECOVERY_BINDING_FILE, RECOVERY_INIT_LOCK,
};

const LEGACY: &str = "identity/0";
const LEGACY_SCHEMA: &str = "identity/0\ncommon: vault,instance_id,writer,sponsor\n\
                            version: supersedes,name,purpose,personality,values,operating_principles,origin\n\
                            withdrawal: target\n";
const SEALED: &str = "identity/0@sealed-1";
const RECEIPT: &str = "profile-migration/1";
const RECEIPT_SCHEMA: &str =
    "profile-migration/1: source_kind,source(log_id,seq,entry_hash,identity_id),\
     destination(log_id,seq,entry_hash,instance_id,identity_id),continuity";
const STAGING: &str = ".migration";
const PUBLISHED_UNCERTAIN: &str =
    "migration-published-durability-uncertain. Inspect the signed migration receipt before retrying.";

#[derive(Serialize)]
struct Position {
    log_id: String,
    seq: String,
    entry_hash: String,
}

impl Position {
    fn checked(log: &dyn LogRead, head: Head) -> Self {
        Self {
            log_id: log.log_id().into(),
            seq: head.seq.to_string(),
            entry_hash: head.entry_hash,
        }
    }
}

struct Import {
    profile: IdentityUpdate,
    source: Option<Position>,
    identity_id: Option<String>,
    // Keep the source writer out until the destination is published.
    _source_lease: fs::File,
}

/// Import a legacy profile, giving the destination a fresh identity and keys.
/// Destination parents must already exist. The migration creates both
/// destination directories and refuses to reuse an interrupted destination.
pub fn migrate(
    vault_dir: &Path,
    keys_dir: &Path,
    to_vault: &Path,
    to_keys: &Path,
) -> Result<(), BridgeError> {
    let source = vault_dir.canonicalize()?;
    if !source.is_dir() {
        return Err(refuse("migration-source-directory"));
    }
    let source_keys = crate::resolved_path(keys_dir)?;
    let destination = fresh_path(to_vault)?;
    let destination_keys = fresh_path(to_keys)?;
    for path in [&source, &source_keys, &destination, &destination_keys] {
        crate::refuse_inside_repo(path)?;
    }
    if overlaps(&destination, &destination_keys)
        || [&source, &source_keys]
            .iter()
            .any(|other| overlaps(&destination, other) || overlaps(&destination_keys, other))
    {
        return Err(refuse("migration-path-overlap"));
    }
    let import = checked_import(&source, &source_keys)?;
    publish(&destination, &destination_keys, import)
}

fn fresh_path(path: &Path) -> Result<PathBuf, BridgeError> {
    let path = std::path::absolute(path)?;
    let name = path
        .file_name()
        .ok_or_else(|| refuse("migration-target-path"))?;
    let parent = path
        .parent()
        .ok_or_else(|| refuse("migration-target-path"))?
        .canonicalize()?;
    if !parent.is_dir() {
        return Err(refuse("migration-target-path"));
    }
    let path = parent.join(name);
    if exists(&path)? {
        return Err(refuse("migration-target-exists"));
    }
    Ok(path)
}

fn overlaps(left: &Path, right: &Path) -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    let (left, right) = (
        PathBuf::from(left.to_string_lossy().to_uppercase()),
        PathBuf::from(right.to_string_lossy().to_uppercase()),
    );
    left.starts_with(&right) || right.starts_with(&left)
}

fn exists(path: &Path) -> Result<bool, BridgeError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn sidecar(dir: &Path) -> Result<Option<IdentityRecord>, BridgeError> {
    let path = dir.join("identity.json");
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
        Ok(m) if m.is_file() => serde_json::from_slice(&fs::read(path)?)
            .map(Some)
            .map_err(|_| refuse("migration-legacy-profile")),
        Ok(_) => Err(refuse("migration-legacy-profile")),
    }
}

fn checked_import(dir: &Path, keys: &Path) -> Result<Import, BridgeError> {
    let store = dir.join(STORE);
    if !exists(&store)? {
        if let Some(import) = checked_sidecar(dir)? {
            return Ok(import);
        }
    }
    if !fs::symlink_metadata(&store)?.is_dir()
        || !fs::symlink_metadata(store.join(LOG))?.is_file()
        || !keys.is_dir()
        || exists(&dir.join(KEYS_NEXT))?
        || exists(&dir.join(KEYS_RECOVERY_NEXT))?
    {
        return Err(refuse("migration-source-incomplete"));
    }
    let lock = store.join("LOCK");
    if !fs::symlink_metadata(&lock)?.is_file() {
        return Err(refuse("migration-source-incomplete"));
    }
    let lease = fs::File::open(lock)?;
    lease.try_lock_shared().map_err(|e| match e {
        fs::TryLockError::WouldBlock => refuse("migration-source-in-use"),
        fs::TryLockError::Error(e) => e.into(),
    })?;
    // Leave recovery of an unclosed source to the source's own vault.
    let wal = store.join("log.db-wal");
    if exists(&wal)? {
        let status = fs::symlink_metadata(wal)?;
        if !status.is_file() || status.len() != 0 {
            return Err(refuse("migration-source-incomplete"));
        }
    }
    let log = SqliteReader::open(&store).map_err(store_error)?;
    let head = log.head().map_err(store_error)?;
    let report = verify_store(&store, Default::default()).map_err(store_error)?;
    if !report.ok()
        || report.log.as_deref() != Some(log.log_id())
        || report.head != Some((head.seq, head.entry_hash.clone()))
    {
        return Err(refuse("migration-source-unverified"));
    }
    let store_keys = FileKeyStore::open(keys, &[dir], SyncDurable)?;
    let key = open_keys(dir, &store_keys)?
        .store
        .ok_or_else(|| refuse("migration-source-sponsor"))?;
    let signer = SeedSigner::from_hex(&crate::hex32(key.as_bytes())).map_err(store_error)?;
    if signer.public_key() != log.genesis().key {
        return Err(refuse("migration-source-sponsor"));
    }
    let source = Some(Position::checked(&log, head.clone()));
    let signed = legacy_history(&log, head.seq)?;
    let file = sidecar(dir)?;
    let (profile, identity_id) = match signed {
        Some((id, version)) => {
            if file.is_some_and(|p| {
                p.name != version.name
                    || p.purpose != version.purpose
                    || p.personality != version.personality
            }) {
                return Err(refuse("migration-source-ambiguous"));
            }
            (version.into(), Some(id))
        }
        None => (
            file.ok_or_else(|| refuse("migration-source-unavailable"))?
                .into(),
            None,
        ),
    };
    Ok(Import {
        profile,
        source,
        identity_id,
        _source_lease: lease,
    })
}

fn checked_sidecar(dir: &Path) -> Result<Option<Import>, BridgeError> {
    // Normal startup holds this same lock before creating a store. Leave its
    // control file in place so other operations keep locking the same file.
    let lease = init_lock(dir)?;
    if exists(&dir.join(STORE))? {
        return Ok(None);
    }
    for name in [
        KEYS,
        KEYS_NEXT,
        KEYS_RECOVERY,
        KEYS_RECOVERY_NEXT,
        BLOBS,
        RECOVERY_BINDING_FILE,
    ] {
        if exists(&dir.join(name))? {
            return Err(refuse("migration-source-incomplete"));
        }
    }
    Ok(Some(Import {
        profile: sidecar(dir)?
            .ok_or_else(|| refuse("migration-source-unavailable"))?
            .into(),
        source: None,
        identity_id: None,
        _source_lease: lease,
    }))
}

fn init_lock(dir: &Path) -> Result<fs::File, BridgeError> {
    match fs::symlink_metadata(dir.join(RECOVERY_INIT_LOCK)) {
        Err(e) if e.kind() == ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
        Ok(meta) if meta.is_file() => (),
        Ok(_) => return Err(refuse("migration-init-lock")),
    }
    crate::lock_recovery_init(dir)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Version {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    supersedes: Option<String>,
    name: String,
    purpose: String,
    personality: String,
    values: Vec<String>,
    operating_principles: Vec<String>,
    origin: IdentityOrigin,
}

impl From<Version> for IdentityUpdate {
    fn from(v: Version) -> Self {
        let mut principles = v.operating_principles;
        if v.origin != IdentityOrigin::LocalEdit
            && principles.as_slice() == std::slice::from_ref(&v.purpose)
        {
            principles.clear();
        }
        Self {
            name: v.name,
            purpose: v.purpose,
            personality: v.personality,
            values: Some(v.values),
            operating_principles: Some(principles),
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Change {
    Version(Version),
    Withdrawal { target: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    vault: String,
    instance_id: String,
    writer: String,
    sponsor: String,
    change: Change,
}

fn legacy_history(log: &dyn LogRead, end: u64) -> Result<Option<(String, Version)>, BridgeError> {
    let bad = || refuse("migration-source-lineage");
    let mut head = None;
    let mut current: Option<(String, Version)> = None;
    let mut instance = None;
    let mut versions = BTreeSet::new();
    let mut withdrawn = BTreeSet::new();
    let mut other_acts = BTreeSet::new();
    let mut awaiting: Option<(String, Value)> = None;
    let expected_schema = json!({"ref": LEGACY, "hash": content_hash(LEGACY_SCHEMA.as_bytes())});
    for from in (1..=end).step_by(256) {
        for (_, raw) in log.lines(from, 256).map_err(store_error)? {
            let line: Value = serde_json::from_str(&raw).map_err(|_| bad())?;
            if let Some((id, at)) = awaiting.take() {
                let author = &line["attestation"];
                if author["object"] != id
                    || author["at"] != at
                    || author["purpose"] != "author"
                    || author["key"] != log.genesis().key
                    || author["signer"] != log.genesis().signer
                {
                    return Err(refuse("migration-source-attestation"));
                }
                continue;
            }
            let object = &line["object"];
            let subject = &object["subject"];
            let schema = object["schema"]["ref"].as_str();
            if !matches!(schema, Some(LEGACY | SEALED))
                && (subject["system"] != "pneuma" || subject["type"] != "identity")
            {
                if subject["system"] == "pneuma"
                    && subject["type"] == "record"
                    && [Kind::Act, Kind::Retraction, Kind::Erasure]
                        .iter()
                        .any(|k| schema == Some(k.schema_ref()))
                {
                    other_acts.insert(subject["key"].as_str().ok_or_else(bad)?.to_owned());
                }
                continue;
            }
            if schema == Some(SEALED) {
                return Err(refuse("migration-source-not-legacy"));
            }
            let inline = &object["content"]["inline"];
            let event: Event = serde_json::from_value(inline.clone()).map_err(|_| bad())?;
            let did = event
                .instance_id
                .strip_prefix("did:pneuma:local:")
                .ok_or_else(bad)?;
            let (kind, writer) = match &event.change {
                Change::Version(Version {
                    origin: IdentityOrigin::Default | IdentityOrigin::Legacy,
                    ..
                }) => {
                    if head.is_some() {
                        return Err(bad());
                    }
                    ("service", SERVICE)
                }
                _ => ("human", DEFAULT_PERSON),
            };
            if object["schema"] != expected_schema
                || object["op"] != "assert"
                || *subject != json!({"system": "pneuma", "type": "identity", "key": log.log_id()})
                || object["actor"] != json!({"kind": kind, "id": writer})
                || object["prev"] != json!(head.iter().collect::<Vec<_>>())
                || event.writer != writer
                || event.vault != log.log_id()
                || event.sponsor != log.genesis().key
                || did.len() != 32
                || !did
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                || instance
                    .as_ref()
                    .is_some_and(|old| old != &event.instance_id)
            {
                return Err(bad());
            }
            let id = object["id"]
                .as_str()
                .filter(|id| RecordId::parse(id).is_some())
                .ok_or_else(bad)?;
            match event.change {
                Change::Version(version) => {
                    if version.supersedes.as_ref() != current.as_ref().map(|(id, _)| id)
                        || !versions.insert(id.to_string())
                    {
                        return Err(bad());
                    }
                    current = Some((id.into(), version));
                }
                Change::Withdrawal { target } => {
                    if !versions.contains(&target) || !withdrawn.insert(target) {
                        return Err(bad());
                    }
                }
            }
            head = Some(id.to_string());
            instance = Some(event.instance_id);
            awaiting = Some((id.to_string(), object["at"].clone()));
        }
    }
    if awaiting.is_some() {
        return Err(refuse("migration-source-attestation"));
    }
    if current
        .as_ref()
        .is_some_and(|(id, _)| withdrawn.contains(id) || other_acts.contains(id))
    {
        return Err(refuse("migration-source-withdrawn"));
    }
    Ok(current)
}

fn publish(destination: &Path, keys: &Path, import: Import) -> Result<(), BridgeError> {
    let Import {
        profile,
        source,
        identity_id,
        _source_lease,
    } = import;
    // Claim fresh directories without replacing even an empty existing target.
    fs::create_dir(keys)?;
    fs::create_dir(destination)?;
    let _destination_lock = claim_empty_destination(destination)?;
    // Normal startup refuses this reserved state before a store is published.
    crate::save_recovery_binding(
        destination,
        &RecoveryBinding {
            id: [0; 32],
            public: None,
            acknowledged: true,
        },
    )?;
    let stage = destination.join(STAGING);
    let mut vault = crate::open_vault(&stage, keys)?;
    let identity::Prepared::Write(write) =
        identity::prepare(&mut vault, identity::Request::Set(profile))?
    else {
        return Err(refuse("migration-destination-profile"));
    };
    let head = write.publish(&mut vault)?;
    let new_id =
        identity::current(&vault)?.ok_or_else(|| refuse("migration-destination-profile"))?;
    let destination_position = Position::checked(vault.log(), head);
    let mut fields = json!({
        "source_kind": if identity_id.is_some() { "signed_inline" } else { "legacy_file" },
        "source": {
            "position": source, "identity_id": identity_id,
        },
        "destination": {
            "position": destination_position,
            "identity_id": new_id.record_id, "instance_id": new_id.instance_id,
        },
        "continuity": "new_instance",
    });
    fields.sort_all_objects();
    let at = deterministic_at(vault.last_received(), &[]);
    let log_id = vault.log().log_id();
    let mut record = json!({
        "v": "evidence/0", "op": "assert", "at": at, "prev": [],
        "schema": {"ref": RECEIPT, "hash": content_hash(RECEIPT_SCHEMA.as_bytes())},
        "subject": {"system": "pneuma", "type": "profile-migration", "key": log_id},
        "actor": {"kind": "service", "id": SERVICE},
        "content": {
            "media_type": "application/json", "hash": content_hash(fields.to_string().as_bytes()),
            "inline": fields,
        },
    });
    record.sort_all_objects();
    let id = content_hash(record.to_string().as_bytes());
    record["id"] = json!(id);
    let signer = vault
        .store_signer()?
        .ok_or_else(|| refuse("migration-destination-sponsor"))?;
    let author = signer
        .sign(&id, "author", &vault.log().genesis().signer, &at)
        .map_err(store_error)?;
    let raw = record.to_string();
    vault.publish(
        &CaptureBatch::default(),
        &[
            Item::Object {
                bytes: raw.as_bytes(),
                if_heads: Some(&[]),
            },
            Item::Attestation {
                line: author.as_bytes(),
            },
        ],
    )?;
    if !verify_store(vault.log().dir(), Default::default())
        .map_err(store_error)?
        .ok()
    {
        return Err(refuse("migration-destination-unverified"));
    }
    drop(vault);

    for name in [BLOBS, KEYS, KEYS_RECOVERY, RECOVERY_BINDING_FILE] {
        fs::rename(stage.join(name), destination.join(name))?;
    }
    fs::remove_file(stage.join(RECOVERY_INIT_LOCK))?; // DELETE-OK(migration: remove only the staging vault's init lock)
    sync_durable(&open_for_sync(destination)?)?;
    sync_durable(&open_for_sync(keys)?)?;
    publish_store(&stage, destination, keys)
}

fn claim_empty_destination(destination: &Path) -> Result<fs::File, BridgeError> {
    let lock = init_lock(destination)?;
    // Another startup can finish between create_dir and taking this lock.
    for entry in fs::read_dir(destination)? {
        if entry?.file_name() != RECOVERY_INIT_LOCK {
            return Err(refuse("migration-target-exists"));
        }
    }
    Ok(lock)
}

fn publish_store(stage: &Path, destination: &Path, keys: &Path) -> Result<(), BridgeError> {
    // The keys and ciphertext already exist when the final log appears.
    if exists(&destination.join(STORE))? {
        return Err(refuse("migration-target-exists"));
    }
    fs::rename(stage.join(STORE), destination.join(STORE))?;
    let cleanup = fs::remove_dir(stage); // DELETE-OK(migration: remove only the empty staging directory)
    let flush = (|| -> Result<(), BridgeError> {
        sync_durable(&open_for_sync(destination)?)?;
        for path in [destination, keys] {
            let parent = path
                .parent()
                .ok_or_else(|| refuse("migration-target-path"))?;
            sync_durable(&open_for_sync(parent)?)?;
        }
        Ok(())
    })();
    cleanup
        .map_err(BridgeError::from)
        .and(flush)
        .map_err(|_| refuse(PUBLISHED_UNCERTAIN))
}

fn store_error(error: StoreError) -> BridgeError {
    refuse(error.code_str())
}

fn refuse(code: &str) -> BridgeError {
    BridgeError::Capture(code.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pneuma_store::SqliteLog;
    use pneuma_vault::Vault;

    const CANARY: &str = "Proof bench uses an amber speaking card";
    const OLD_INSTANCE: &str = "did:pneuma:local:fb546fb08a1e129558a66f6d8dd6be71";

    type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

    fn profile() -> IdentityRecord {
        IdentityRecord {
            name: "Slate Desk".into(),
            purpose: CANARY.into(),
            personality: "Patient".into(),
        }
    }

    fn legacy_file(dir: &Path, record: &IdentityRecord) -> TestResult {
        fs::create_dir_all(dir)?;
        fs::write(dir.join("identity.json"), serde_json::to_vec(record)?)?;
        Ok(())
    }

    fn write_old(
        vault: &mut Vault<SqliteLog>,
        change: Value,
        prev: &[String],
    ) -> TestResult<String> {
        let signer = vault.store_signer()?.expect("source signer");
        let at = deterministic_at(vault.last_received(), &[]);
        let log_id = vault.log().log_id();
        let mut inline = json!({
            "vault": log_id, "instance_id": OLD_INSTANCE, "writer": DEFAULT_PERSON,
            "sponsor": signer.public_key(), "change": change,
        });
        inline.sort_all_objects();
        let mut object = json!({
            "v": "evidence/0", "op": "assert", "at": at, "prev": prev,
            "schema": {"ref": LEGACY, "hash": content_hash(LEGACY_SCHEMA.as_bytes())},
            "subject": {"system": "pneuma", "type": "identity", "key": log_id},
            "actor": {"kind": "human", "id": DEFAULT_PERSON},
            "content": {
                "media_type": "application/json", "hash": content_hash(inline.to_string().as_bytes()),
                "inline": inline,
            },
        });
        object.sort_all_objects();
        let id = content_hash(object.to_string().as_bytes());
        object["id"] = json!(id);
        let raw = object.to_string();
        let author = signer.sign(&id, "author", &vault.log().genesis().signer, &at)?;
        vault.publish(
            &CaptureBatch::default(),
            &[
                Item::Object {
                    bytes: raw.as_bytes(),
                    if_heads: Some(prev),
                },
                Item::Attestation {
                    line: author.as_bytes(),
                },
            ],
        )?;
        Ok(id)
    }

    fn version(profile: &IdentityRecord, prev: Option<&str>) -> Value {
        json!({
            "action": "version", "origin": "local_edit", "supersedes": prev,
            "name": profile.name, "purpose": profile.purpose, "personality": profile.personality,
            "values": ["Accuracy"], "operating_principles": ["Consult the original."],
        })
    }

    fn receipt(vault: &Vault<SqliteLog>) -> TestResult<Value> {
        let log = vault.log();
        assert!(verify_store(log.dir(), Default::default())?.ok());
        let mut receipt = None;
        for (seq, line) in log.lines(1, usize::try_from(log.head()?.seq)?)? {
            assert!(!line.contains(CANARY));
            let line: Value = serde_json::from_str(&line)?;
            let object = &line["object"];
            assert_ne!(object["schema"]["ref"], LEGACY);
            if object["schema"]["ref"] != RECEIPT {
                continue;
            }
            let fields = &object["content"]["inline"];
            let row = fields["destination"]["position"]["seq"]
                .as_str()
                .expect("bound position");
            assert_eq!(row.parse::<u64>()? + 1, seq);
            assert_eq!(
                fields["destination"]["position"]["entry_hash"],
                line["entry"]["prev"]
            );
            assert_eq!(fields["destination"]["position"]["log_id"], log.log_id());
            let id = object["id"].as_str().expect("receipt id");
            let attestations = log.attestations(id)?;
            assert_eq!(attestations.len(), 1);
            assert_eq!(attestations[0].seq, seq + 1);
            let author: Value = serde_json::from_str(&attestations[0].line)?;
            assert_eq!(author["key"], log.genesis().key);
            assert_eq!(author["purpose"], "author");
            assert!(receipt.replace(fields.clone()).is_none());
        }
        Ok(receipt.expect("one migration receipt"))
    }

    #[test]
    fn sidecar_only_import_seals_values_and_records_new_instance() -> TestResult {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        let source_keys = temp.path().join("old-keys");
        let destination = temp.path().join("new");
        let keys = temp.path().join("new-keys");
        legacy_file(&source, &profile())?;
        let original = fs::read(source.join("identity.json"))?;
        migrate(&source, &source_keys, &destination, &keys)?;
        assert_eq!(fs::read(source.join("identity.json"))?, original);
        assert!(!source_keys.exists());
        assert!(!destination.join(STAGING).exists());
        assert!(!destination.join("identity.json").exists());
        let vault = crate::open_vault(&destination, &keys)?;
        let imported = identity::current(&vault)?.expect("sealed profile");
        assert_eq!(imported.profile, profile());
        assert!(imported.operating_principles.is_empty());
        let receipt = receipt(&vault)?;
        assert_eq!(receipt["continuity"], "new_instance");
        assert_eq!(receipt["source_kind"], "legacy_file");
        assert!(receipt["source"]["position"].is_null());
        assert!(receipt["source"]["identity_id"].is_null());
        assert_eq!(receipt["destination"]["identity_id"], imported.record_id);
        assert_eq!(receipt["destination"]["instance_id"], imported.instance_id);
        assert!(migrate(&source, &source_keys, &destination, &keys).is_err());
        Ok(())
    }

    #[test]
    fn signed_inline_import_checks_lineage_and_binds_both_positions() -> TestResult {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        let source_keys = temp.path().join("old-keys");
        let destination = temp.path().join("new");
        let keys = temp.path().join("new-keys");
        let mut vault = crate::open_vault(&source, &source_keys)?;
        let first_profile = IdentityRecord {
            purpose: "Earlier purpose".into(),
            ..profile()
        };
        let first = write_old(&mut vault, version(&first_profile, None), &[])?;
        let latest = write_old(
            &mut vault,
            version(&profile(), Some(&first)),
            std::slice::from_ref(&first),
        )?;
        let old = identity::current(&vault)?.expect("old profile is also checked by the runtime");
        let old_head = vault.log().head()?;
        let old_log = vault.log().log_id().to_string();
        assert_eq!(old.record_id, latest);
        // The source lease must be available before any destination is claimed.
        assert!(
            matches!(migrate(&source, &source_keys, &destination, &keys),
            Err(BridgeError::Capture(code)) if code == "migration-source-in-use")
        );
        assert!(!destination.exists() && !keys.exists());
        drop(vault);
        let database = source.join(STORE).join(LOG);
        let original_db = fs::read(&database)?;
        let original_keys = fs::read(source.join(KEYS))?;
        let original_lock = fs::read(source.join(STORE).join("LOCK"))?;
        migrate(&source, &source_keys, &destination, &keys)?;
        assert_eq!(fs::read(database)?, original_db);
        assert_eq!(fs::read(source.join(KEYS))?, original_keys);
        assert_eq!(fs::read(source.join(STORE).join("LOCK"))?, original_lock);
        let vault = crate::open_vault(&destination, &keys)?;
        let imported = identity::current(&vault)?.expect("sealed profile");
        assert_eq!(imported.profile, profile());
        assert_eq!(imported.values, old.values);
        assert_eq!(imported.operating_principles, old.operating_principles);
        assert_ne!(imported.sponsor, old.sponsor);
        assert_ne!(imported.instance_id, OLD_INSTANCE);
        assert!(imported.supersedes.is_none());
        assert!(vault.log().object(&first)?.is_none());
        let receipt = receipt(&vault)?;
        assert_eq!(receipt["source_kind"], "signed_inline");
        assert_eq!(receipt["source"]["identity_id"], latest);
        assert_eq!(receipt["source"]["position"]["log_id"], old_log);
        assert_eq!(
            receipt["source"]["position"]["entry_hash"],
            old_head.entry_hash
        );
        assert_eq!(
            receipt["source"]["position"]["seq"],
            old_head.seq.to_string()
        );
        assert_eq!(receipt["destination"]["identity_id"], imported.record_id);
        Ok(())
    }

    #[test]
    fn ambiguity_and_withdrawal_refuse_without_sidecar_fallback() -> TestResult {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        let source_keys = temp.path().join("old-keys");
        let destination = temp.path().join("new");
        let keys = temp.path().join("new-keys");
        let mut vault = crate::open_vault(&source, &source_keys)?;
        let id = write_old(&mut vault, version(&profile(), None), &[])?;
        drop(vault);
        legacy_file(&source, &IdentityRecord::default())?;
        assert!(
            matches!(migrate(&source, &source_keys, &destination, &keys),
            Err(BridgeError::Capture(code)) if code == "migration-source-ambiguous")
        );
        assert!(!destination.exists() && !keys.exists());
        legacy_file(&source, &profile())?;
        let mut vault = crate::open_vault(&source, &source_keys)?;
        write_old(
            &mut vault,
            json!({"action": "withdrawal", "target": id}),
            std::slice::from_ref(&id),
        )?;
        drop(vault);
        assert!(
            matches!(migrate(&source, &source_keys, &destination, &keys),
            Err(BridgeError::Capture(code)) if code == "migration-source-withdrawn")
        );
        assert!(!destination.exists() && !keys.exists());
        Ok(())
    }

    #[test]
    fn paths_and_interrupted_destinations_are_refused() -> TestResult {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        let source_keys = temp.path().join("old-keys");
        let destination = temp.path().join("new");
        let keys = temp.path().join("new-keys");
        legacy_file(&source, &profile())?;
        assert!(migrate(&source, &source_keys, &destination, &destination).is_err());
        assert!(migrate(&source, &source_keys, &source, &keys).is_err());
        assert!(migrate(&source, &source_keys, &source.join("new"), &keys).is_err());
        assert!(migrate(
            &source,
            &source_keys,
            &destination,
            &destination.join("nested")
        )
        .is_err());
        assert!(!destination.exists() && !keys.exists());
        fs::create_dir(&destination)?;
        fs::create_dir(&keys)?;
        crate::save_recovery_binding(
            &destination,
            &RecoveryBinding {
                id: [0; 32],
                public: None,
                acknowledged: true,
            },
        )?;
        assert!(migrate(&source, &source_keys, &destination, &keys).is_err());
        assert!(crate::open_vault(&destination, &keys).is_err());
        assert!(!destination.join(STORE).join(LOG).exists());
        Ok(())
    }

    #[test]
    fn startup_winning_the_destination_lock_keeps_its_vault_intact() -> TestResult {
        let temp = tempfile::tempdir()?;
        let destination = temp.path().join("new");
        let keys = temp.path().join("new-keys");
        fs::create_dir(&keys)?;
        fs::create_dir(&destination)?;
        // Ordinary startup wins between migration's mkdir and its next step.
        drop(crate::open_vault(&destination, &keys)?);
        let binding = destination.join(RECOVERY_BINDING_FILE);
        let database = destination.join(STORE).join(LOG);
        let original_binding = fs::read(&binding)?;
        let original_database = fs::read(&database)?;
        assert!(matches!(claim_empty_destination(&destination),
            Err(BridgeError::Capture(code)) if code == "migration-target-exists"));
        assert_eq!(fs::read(binding)?, original_binding);
        assert_eq!(fs::read(database)?, original_database);
        assert!(!destination.join(STAGING).exists());
        Ok(())
    }

    #[test]
    fn sidecar_selection_holds_the_init_lock_and_rechecks_for_a_store() -> TestResult {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        let keys = temp.path().join("old-keys");
        legacy_file(&source, &profile())?;
        let original = fs::read(source.join("identity.json"))?;
        let import = checked_import(&source, &keys)?;
        assert!(import.source.is_none());
        assert!(matches!(crate::open_vault(&source, &keys),
            Err(BridgeError::Capture(code)) if code == "recovery setup already in progress"));
        assert!(!source.join(STORE).exists());
        assert_eq!(fs::read(source.join("identity.json"))?, original);
        drop(import);

        let mut vault = crate::open_vault(&source, &keys)?;
        let identity::Prepared::Write(write) =
            identity::prepare(&mut vault, identity::Request::Set(profile().into()))?
        else {
            panic!("expected a signed identity write");
        };
        write.publish(&mut vault)?;
        drop(vault);
        // The earlier absence check is stale by the time this helper runs.
        assert!(checked_sidecar(&source)?.is_none());
        assert!(matches!(checked_import(&source, &keys),
            Err(BridgeError::Capture(code)) if code == "migration-source-not-legacy"));
        Ok(())
    }

    #[test]
    fn cleanup_failure_after_store_rename_reports_publication_and_leaves_receipt() -> TestResult {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("old");
        let source_keys = temp.path().join("old-keys");
        let destination = temp.path().join("new");
        let keys = temp.path().join("new-keys");
        legacy_file(&source, &profile())?;
        migrate(&source, &source_keys, &destination, &keys)?;
        let stage = destination.join(STAGING);
        fs::create_dir(&stage)?;
        fs::rename(destination.join(STORE), stage.join(STORE))?;
        fs::write(stage.join("blocker"), b"synthetic cleanup obstruction")?;

        assert!(matches!(publish_store(&stage, &destination, &keys),
            Err(BridgeError::Capture(code)) if code == PUBLISHED_UNCERTAIN));
        assert!(destination.join(STORE).join(LOG).is_file());
        let vault = crate::open_vault(&destination, &keys)?;
        assert_eq!(receipt(&vault)?["continuity"], "new_instance");
        let identity = identity::current(&vault)?.expect("published identity");
        assert_eq!(identity.profile, profile());
        assert!(migrate(&source, &source_keys, &destination, &keys).is_err());
        Ok(())
    }
}
