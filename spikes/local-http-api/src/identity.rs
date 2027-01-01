//! The spike's identity lane in the existing evidence log.
//!
//! Each application event is an evidence/0 object followed in the same
//! transaction by an author attestation from the vault's genesis key.

use crate::custody::{self, Binding};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pneuma_profile::{deterministic_at, FactLog, Kind, RecordId, SERVICE};
use pneuma_store::{
    Clock, Head, Item, LogRead, SeedSigner, Signer, SqliteLog, SqliteReader, StoreError,
    SystemClock,
};
use pneuma_vault::{
    content_hash, CaptureBatch, Entropy, FileKeyStore, Key, KeyStore, NoFaults, OsEntropy, Seams,
    SyncDurable, Vault, VaultError, STORE,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{BridgeError, DEFAULT_PERSON};
#[path = "anchors.rs"]
pub(crate) mod anchors;
use anchors::{AnchorEvent, AnchorHead, AnchorRequest};

const FORMAT: &str = "identity/0";
const SCHEMA: &str = "identity/0\ncommon: vault,instance_id,writer,sponsor\n\
                     version: supersedes,name,purpose,personality,values,operating_principles,origin\n\
                     withdrawal: target\n";
const SUBJECT: &str = "identity";
const DID_PREFIX: &str = "did:pneuma:local:";
const SEALED: &str = "identity/0@sealed-1";
const SEALED_SCHEMA: &str = concat!(
    "identity/0@sealed-1: vault,instance_id,writer,sponsor,",
    "change(sealed:origin,supersedes,payload(source,digest)|withdrawal:target)"
);
const ANCHOR: &str = "anchor/0";
const ANCHOR_SCHEMA: &str = concat!(
    "anchor/0: vault,instance_id,writer,sponsor,",
    "change(anchor:identity_id,scope,slot,operation,previous,payload(source,digest))"
);

fn schema(format: &str, definition: &str) -> Value {
    json!({"ref":format,"hash":content_hash(definition.as_bytes())})
}

/// The fields accepted and returned by the original profile editor.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct IdentityRecord {
    pub name: String,
    pub purpose: String,
    pub personality: String,
}

impl Default for IdentityRecord {
    fn default() -> Self {
        Self {
            name: "Pneumeral".into(),
            purpose: "A local assistant grounded in a personal ledger.".into(),
            personality: "Calm, precise and honest about what the record holds.".into(),
        }
    }
}

/// Editable fields. The bridge supplies the history links and attribution.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityUpdate {
    pub name: String,
    pub purpose: String,
    pub personality: String,
    pub values: Option<Vec<String>>,
    pub operating_principles: Option<Vec<String>>,
}

impl From<IdentityRecord> for IdentityUpdate {
    fn from(record: IdentityRecord) -> Self {
        Self {
            name: record.name,
            purpose: record.purpose,
            personality: record.personality,
            values: None,
            operating_principles: None,
        }
    }
}

/// Origin of the version now being served.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IdentityOrigin {
    Default,
    Legacy,
    LocalEdit,
}

/// One version obtained by checking the vault's identity history.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct VerifiedIdentity {
    #[serde(flatten)]
    pub profile: IdentityRecord,
    pub values: Vec<String>,
    pub operating_principles: Vec<String>,
    pub instance_id: String,
    pub record_id: String,
    pub supersedes: Option<String>,
    pub writer: String,
    pub sponsor: String,
    pub origin: IdentityOrigin,
}

#[derive(Debug, Deserialize, Serialize)]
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

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum IdentityChange {
    Version(Version),
    Sealed {
        origin: IdentityOrigin,
        #[serde(deserialize_with = "Deserialize::deserialize")]
        supersedes: Option<String>,
        payload: Binding,
    },
    Anchor(AnchorEvent),
    Withdrawal {
        target: String,
    },
}

impl IdentityChange {
    fn schema(&self) -> Value {
        match self {
            Self::Version(_) => schema(FORMAT, SCHEMA),
            Self::Anchor(_) => schema(ANCHOR, ANCHOR_SCHEMA),
            _ => schema(SEALED, SEALED_SCHEMA),
        }
    }
    fn writer(&self) -> &'static str {
        match self {
            Self::Sealed {
                origin: IdentityOrigin::Default | IdentityOrigin::Legacy,
                ..
            }
            | Self::Version(Version {
                origin: IdentityOrigin::Default | IdentityOrigin::Legacy,
                ..
            }) => SERVICE,
            _ => DEFAULT_PERSON,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Event {
    vault: String,
    instance_id: String,
    writer: String,
    sponsor: String,
    change: IdentityChange,
}

#[derive(Default)]
struct History {
    instance_id: Option<String>,
    head: Option<String>,
    declaration_head: Option<String>,
    versions: Vec<VerifiedIdentity>,
    withdrawn: BTreeSet<String>,
    erased: BTreeSet<String>,
    sources: BTreeSet<String>,
    carriers: BTreeMap<String, String>,
    anchors: BTreeMap<String, AnchorHead>,
    sealed: bool,
}

impl History {
    fn lane(&self, change: &IdentityChange) -> (&'static str, Vec<String>) {
        if matches!(change, IdentityChange::Anchor(_)) {
            ("anchor", self.declaration_head.iter().cloned().collect())
        } else {
            (SUBJECT, self.head.iter().cloned().collect())
        }
    }
    fn live(&self) -> Option<&VerifiedIdentity> {
        // Withdrawing the version head leaves the identity unavailable.
        // Historical versions remain part of the verified chain.
        self.versions.last().filter(|v| {
            !self.withdrawn.contains(&v.record_id) && !self.erased.contains(&v.record_id)
        })
    }

    fn replay(
        &mut self,
        vault: &Vault<SqliteLog>,
        id: String,
        mut event: Event,
    ) -> Result<(), BridgeError> {
        if !valid_instance(&event.instance_id)
            || self
                .instance_id
                .as_ref()
                .is_some_and(|did| *did != event.instance_id)
        {
            return Err(refuse("identity-instance"));
        }
        match &event.change {
            IdentityChange::Version(_) if self.sealed => return Err(refuse("identity-downgrade")),
            IdentityChange::Sealed {
                origin,
                supersedes,
                payload,
            } => {
                if supersedes.as_ref() != self.versions.last().map(|v| &v.record_id) {
                    return Err(refuse("identity-version"));
                }
                self.sealed = true;
                self.bind(&id, payload)?;
                let version = if let Some(value) = payload.open(vault)? {
                    let v: Version =
                        serde_json::from_value(value).map_err(|_| custody::invalid())?;
                    if v.origin != *origin || v.supersedes != *supersedes {
                        return Err(custody::invalid());
                    }
                    v
                } else {
                    // Retain only the predecessor link. No old profile may take its place.
                    self.erased.insert(id.clone());
                    Version {
                        origin: *origin,
                        supersedes: supersedes.clone(),
                        name: String::new(),
                        purpose: String::new(),
                        personality: String::new(),
                        values: vec![],
                        operating_principles: vec![],
                    }
                };
                event.change = IdentityChange::Version(version);
            }
            IdentityChange::Anchor(a) => {
                if self.versions.is_empty() || event.writer != DEFAULT_PERSON {
                    return Err(custody::invalid());
                }
                self.replay_declaration(vault, &id, a)?;
                self.declaration_head = Some(id);
                return Ok(());
            }
            _ => {}
        }
        self.apply(id, event)
    }

    fn bind(&mut self, id: &str, payload: &Binding) -> Result<(), BridgeError> {
        if !self.sources.insert(payload.source.clone()) {
            return Err(custody::invalid());
        }
        self.carriers.insert(id.to_owned(), payload.source.clone());
        Ok(())
    }

    fn apply(&mut self, id: String, event: Event) -> Result<(), BridgeError> {
        if !valid_instance(&event.instance_id)
            || self
                .instance_id
                .as_ref()
                .is_some_and(|did| *did != event.instance_id)
        {
            return Err(refuse("identity-instance"));
        }
        if event.writer != event.change.writer() {
            return Err(refuse("identity-writer"));
        }
        match event.change {
            IdentityChange::Sealed { .. } | IdentityChange::Anchor(_) => {
                return Err(custody::invalid())
            }
            IdentityChange::Version(mut version) => {
                if version.supersedes.as_ref() != self.versions.last().map(|v| &v.record_id)
                    || (version.origin != IdentityOrigin::LocalEdit && self.head.is_some())
                {
                    return Err(refuse("identity-version"));
                }
                // Early default and legacy records copied purpose into this
                // list. Neither origin accepted an explicit list from the user.
                if version.origin != IdentityOrigin::LocalEdit
                    && version.operating_principles.as_slice()
                        == std::slice::from_ref(&version.purpose)
                {
                    version.operating_principles.clear();
                }
                self.versions.push(VerifiedIdentity {
                    profile: IdentityRecord {
                        name: version.name,
                        purpose: version.purpose,
                        personality: version.personality,
                    },
                    values: version.values,
                    operating_principles: version.operating_principles,
                    instance_id: event.instance_id.clone(),
                    record_id: id.clone(),
                    supersedes: version.supersedes,
                    writer: event.writer,
                    sponsor: event.sponsor,
                    origin: version.origin,
                });
            }
            IdentityChange::Withdrawal { target } => {
                if !self.versions.iter().any(|v| v.record_id == target)
                    || !self.withdrawn.insert(target)
                {
                    return Err(refuse("identity-withdrawal"));
                }
            }
        }
        self.head = Some(id);
        self.instance_id = Some(event.instance_id);
        Ok(())
    }
}

pub(crate) enum Request {
    Read,
    Set(IdentityUpdate),
    Withdraw(String),
    Anchor(AnchorRequest),
}

pub(crate) enum Prepared {
    Read(Option<VerifiedIdentity>),
    Write(Write),
}

struct SignedEvent {
    bytes: Vec<u8>,
    author: String,
    prev: Vec<String>,
}

pub(crate) struct Write {
    log_id: String,
    expected_head: Head,
    events: Vec<SignedEvent>,
    batch: CaptureBatch,
}

impl Write {
    #[cfg(test)]
    fn commit(&self, vault_dir: &Path, keys: &Path) -> Result<Head, BridgeError> {
        let (mut vault, _) = self.reopen(vault_dir, keys, None).map_err(|e| match e {
            BridgeError::Capture(ref code) if code == "identity-log-prefix" => {
                refuse("identity-log-advanced")
            }
            other => other,
        })?;
        self.publish(&mut vault)
    }
    pub(crate) fn publish(&self, vault: &mut Vault<SqliteLog>) -> Result<Head, BridgeError> {
        if vault.log().log_id() != self.log_id
            || vault.log().head().map_err(store_error)? != self.expected_head
        {
            return Err(refuse("identity-log-advanced"));
        }
        let items: Vec<_> = self
            .events
            .iter()
            .flat_map(|event| {
                [
                    Item::Object {
                        bytes: &event.bytes,
                        if_heads: Some(&event.prev),
                    },
                    Item::Attestation {
                        line: event.author.as_bytes(),
                    },
                ]
            })
            .collect();
        vault.publish(&self.batch, &items)?;
        vault.log().head().map_err(store_error)
    }

    pub(crate) fn reopen(
        &self,
        vault_dir: &Path,
        keys_dir: &Path,
        committed: Option<&Head>,
    ) -> Result<(Vault<SqliteLog>, Option<VerifiedIdentity>), BridgeError> {
        // A successful commit already compared its pre-write head against
        // expected_head. Its receipt therefore pins both the detached
        // prefix and the acknowledged write.
        let boundary = committed.unwrap_or(&self.expected_head);
        let keys = ReopenKeys {
            inner: FileKeyStore::open(keys_dir, &[vault_dir], SyncDurable)?,
            store_dir: vault_dir.join(STORE),
            log_id: self.log_id.clone(),
            boundary: boundary.clone(),
            checked: Cell::new(false),
        };
        let shipped = pneuma_decide::shipped().map_err(|e| refuse(e.code()))?;
        let seams = Seams {
            keys: Box::new(keys),
            entropy: Box::new(OsEntropy),
            durable: Box::new(SyncDurable),
            faults: Box::new(NoFaults),
        };
        let vault =
            Vault::<SqliteLog>::open(vault_dir, seams, Box::new(SystemClock), &|seq, at| {
                shipped.records(seq, at)
            })
            .map_err(|e| match e {
                VaultError::Store(code) => refuse(code),
                _ => e.into(),
            })?;
        sponsor(&vault)?;
        let (_, history) = history(&vault, Some((&self.log_id, boundary)))?;
        Ok((vault, history.live().cloned()))
    }
}

// Vault::open holds the writer lease before its first key-store call.
// Check the pinned log before startup recovery can sweep any blobs.
struct ReopenKeys {
    inner: FileKeyStore<SyncDurable>,
    store_dir: PathBuf,
    log_id: String,
    boundary: Head,
    checked: Cell<bool>,
}

impl KeyStore for ReopenKeys {
    fn generations(&self) -> Result<Vec<u64>, VaultError> {
        if !self.checked.get() {
            let log =
                SqliteReader::open(&self.store_dir).map_err(|e| VaultError::Store(e.code_str()))?;
            let tip = verified_head(&log).map_err(VaultError::Store)?;
            check_prefix(&log, &tip, &self.log_id, &self.boundary).map_err(VaultError::Store)?;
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

fn sponsor(vault: &Vault<SqliteLog>) -> Result<SeedSigner, BridgeError> {
    // Anchor trust in the sealed signer held by this vault, even for reads.
    let signer = vault
        .store_signer()?
        .ok_or_else(|| refuse("identity-sponsor-unavailable"))?;
    if signer.public_key() != vault.log().genesis().key {
        return Err(refuse("identity-sponsor"));
    }
    Ok(signer)
}

pub fn erase_payload(vault_dir: &Path, keys_dir: &Path, record: &str) -> Result<(), BridgeError> {
    crate::refuse_inside_repo(vault_dir)?;
    crate::refuse_inside_repo(keys_dir)?;
    if !vault_dir.join(STORE).join(crate::LOG).is_file() {
        return Err(custody::invalid());
    }
    erase_checked(crate::open_vault(vault_dir, keys_dir)?, record)
}

pub(crate) fn erase_checked(vault: Vault<SqliteLog>, record: &str) -> Result<(), BridgeError> {
    sponsor(&vault)?;
    let (_, h) = history(&vault, None)?;
    let carrier = h
        .carriers
        .get(record)
        .and_then(|id| RecordId::parse(id))
        .ok_or_else(custody::invalid)?;
    if vault.is_erased(&carrier) {
        return Ok(());
    }
    let result = vault.erase(
        &carrier,
        &pneuma_vault::ErasureReason {
            by: DEFAULT_PERSON.into(),
            kept: None,
        },
        &pneuma_vault::X25519Seal,
        &mut [],
    );
    result.result?;
    let vault = result.vault.ok_or_else(custody::invalid)?;
    if !vault.is_erased(&carrier) {
        return Err(custody::invalid());
    }
    history(&vault, None)?;
    Ok(())
}

pub(crate) fn current(vault: &Vault<SqliteLog>) -> Result<Option<VerifiedIdentity>, BridgeError> {
    sponsor(vault)?;
    Ok(history(vault, None)?.1.live().cloned())
}

pub(crate) fn prepare(vault: &mut Vault<SqliteLog>, req: Request) -> Result<Prepared, BridgeError> {
    let log = vault.log();
    let signer = sponsor(vault)?;
    let (tip, mut history) = history(vault, None)?;
    let bootstrap = if history.instance_id.is_none()
        && !matches!(req, Request::Withdraw(_) | Request::Anchor(_))
    {
        if let Some(legacy) = legacy_identity(vault.dir())? {
            Some(initial(legacy, IdentityOrigin::Legacy))
        } else if matches!(req, Request::Read) {
            Some(initial(IdentityRecord::default(), IdentityOrigin::Default))
        } else {
            None
        }
    } else {
        None
    };
    if (bootstrap.is_none() && matches!(req, Request::Read))
        || matches!(&req, Request::Withdraw(target) if history.withdrawn.contains(target))
    {
        return Ok(Prepared::Read(history.live().cloned()));
    }
    let mut write = Write {
        log_id: log.log_id().into(),
        expected_head: tip,
        events: Vec::new(),
        batch: CaptureBatch::default(),
    };
    let instance_id = match &history.instance_id {
        Some(id) => id.clone(),
        None if matches!(req, Request::Withdraw(_)) => return Err(refuse("identity-withdrawal")),
        None => new_instance()?,
    };
    if let Some(version) = bootstrap {
        stage(
            vault,
            &mut history,
            &mut write,
            &signer,
            &instance_id,
            IdentityChange::Version(version),
        )?;
    }
    let action = match req {
        Request::Read => None,
        Request::Anchor(request) => Some(IdentityChange::Anchor(history.make_declaration(
            vault,
            &mut write.batch,
            request,
        )?)),
        Request::Set(update) => Some(IdentityChange::Version(updated(update, &history))),
        Request::Withdraw(target) => Some(IdentityChange::Withdrawal { target }),
    };
    if let Some(action) = action {
        stage(
            vault,
            &mut history,
            &mut write,
            &signer,
            &instance_id,
            action,
        )?;
    }
    Ok(Prepared::Write(write))
}

fn stage(
    vault: &mut Vault<SqliteLog>,
    history: &mut History,
    write: &mut Write,
    signer: &SeedSigner,
    instance_id: &str,
    change: IdentityChange,
) -> Result<(), BridgeError> {
    let at = deterministic_at(SystemClock.now().max(vault.last_received()), &[]);
    let writer = change.writer();
    let event = Event {
        vault: write.log_id.clone(),
        instance_id: instance_id.to_string(),
        writer: writer.to_string(),
        sponsor: signer.public_key(),
        change,
    };
    let mut inline = json!(event);
    let schema = if let IdentityChange::Version(v) = &event.change {
        let payload = custody::stage(vault, &mut write.batch, &at, &json!(v))?;
        inline["change"] = json!(IdentityChange::Sealed {
            origin: v.origin,
            supersedes: v.supersedes.clone(),
            payload
        });
        schema(SEALED, SEALED_SCHEMA)
    } else {
        event.change.schema()
    };
    inline.sort_all_objects();
    let (subject_type, prev) = history.lane(&event.change);
    let mut object = json!({
        "v": "evidence/0",
        "op": "assert",
        "schema": schema,
        "subject": {"system": "pneuma", "type": subject_type, "key": write.log_id},
        "actor": {"kind": actor_kind(writer), "id": writer},
        "at": at,
        "prev": prev,
        "content": {"media_type": "application/json", "hash": content_hash(inline.to_string().as_bytes()),
                    "inline": inline},
    });
    // All member names are ASCII and this envelope has no JSON numbers.
    object.sort_all_objects();
    let id = content_hash(object.to_string().as_bytes());
    let author = signer
        .sign(&id, "author", &vault.log().genesis().signer, &at)
        .map_err(store_error)?;
    object["id"] = json!(id);
    if !matches!(event.change, IdentityChange::Anchor(_)) {
        history.apply(id, event)?;
    }
    write.events.push(SignedEvent {
        bytes: object.to_string().into_bytes(),
        author,
        prev,
    });
    Ok(())
}

fn verified_head(log: &dyn LogRead) -> Result<Head, &'static str> {
    let report = pneuma_store::verify_log(log, Default::default()).map_err(|e| e.code_str())?;
    let tip = log.head().map_err(|e| e.code_str())?;
    if !report.ok()
        || report.log.as_deref() != Some(log.log_id())
        || report.head != Some((tip.seq, tip.entry_hash.clone()))
    {
        return Err("identity-log-unverified");
    }
    Ok(tip)
}

fn check_prefix(
    log: &dyn LogRead,
    tip: &Head,
    log_id: &str,
    prefix: &Head,
) -> Result<(), &'static str> {
    const CHANGED: &str = "identity-log-prefix";
    if log.log_id() != log_id || tip.seq < prefix.seq {
        return Err(CHANGED);
    }
    if tip.seq == prefix.seq {
        return if tip == prefix { Ok(()) } else { Err(CHANGED) };
    }
    // The store verifier has checked this contiguous chain. The next entry
    // names the exact hash at the pinned position.
    let next = prefix.seq + 1;
    let lines = log.lines(next, 1).map_err(|e| e.code_str())?;
    let [(seq, raw)] = lines.as_slice() else {
        return Err(CHANGED);
    };
    let line: Value = serde_json::from_str(raw).map_err(|_| CHANGED)?;
    if *seq != next || line["entry"]["prev"].as_str() != Some(&prefix.entry_hash) {
        return Err(CHANGED);
    }
    Ok(())
}

fn history(
    vault: &Vault<SqliteLog>,
    prefix: Option<(&str, &Head)>,
) -> Result<(Head, History), BridgeError> {
    let log = vault.log();
    let tip = verified_head(log).map_err(refuse)?;
    if let Some((log_id, head)) = prefix {
        check_prefix(log, &tip, log_id, head).map_err(refuse)?;
    }
    let mut history = History::default();
    let mut awaiting: Option<(String, Event, Value)> = None;
    for from in (1..=tip.seq).step_by(256) {
        for (seq, raw) in log.lines(from, 256).map_err(store_error)? {
            // verify_log checked the exact chain, object hashes and signatures.
            let line: Value =
                serde_json::from_str(&raw).map_err(|_| refuse("identity-log-unverified"))?;
            if seq == 1 {
                let genesis = &line["object"]["content"]["inline"];
                if genesis["key"] != log.genesis().key || genesis["signer"] != log.genesis().signer
                {
                    return Err(refuse("identity-sponsor"));
                }
            }
            if let Some((id, event, at)) = awaiting.take() {
                let author = &line["attestation"];
                if author["object"] != id
                    || author["purpose"] != "author"
                    || author["key"] != log.genesis().key
                    || author["signer"] != log.genesis().signer
                    || author["at"] != at
                {
                    return Err(refuse("identity-attestation"));
                }
                history.replay(vault, id, event)?;
                continue;
            }
            let object = &line["object"];
            let subject = &object["subject"];
            if !matches!(
                object["schema"]["ref"].as_str(),
                Some(FORMAT | SEALED | ANCHOR)
            ) && (subject["system"] != "pneuma"
                || !matches!(subject["type"].as_str(), Some(SUBJECT | "anchor")))
            {
                continue;
            }
            let id = object["id"]
                .as_str()
                .ok_or_else(|| refuse("identity-envelope"))?;
            let event: Event = serde_json::from_value(object["content"]["inline"].clone())
                .map_err(|_| refuse("identity-envelope"))?;
            let (subject_type, prev) = history.lane(&event.change);
            let legacy_withdrawal = matches!(event.change, IdentityChange::Withdrawal { .. })
                && !history.sealed
                && object["schema"] == schema(FORMAT, SCHEMA);
            if (object["schema"] != event.change.schema() && !legacy_withdrawal)
                || object["op"] != "assert"
                || *subject
                    != json!({"system": "pneuma", "type": subject_type, "key": log.log_id()})
                || object["actor"] != json!({"kind": actor_kind(&event.writer), "id": event.writer})
                || object["prev"] != json!(prev)
                || event.vault != log.log_id()
                || event.sponsor != log.genesis().key
            {
                return Err(refuse("identity-envelope"));
            }
            awaiting = Some((id.to_string(), event, object["at"].clone()));
        }
    }
    if awaiting.is_some() {
        return Err(refuse("identity-attestation"));
    }
    // Private declarations do not earn grades through chat. A flag on
    // their synthetic session, or any competing act, blocks release.
    let mut private_sessions = BTreeSet::new();
    for source in &history.sources {
        let id = RecordId::parse(source).ok_or_else(custody::invalid)?;
        let item = vault.facts().by_id(&id).ok_or_else(custody::invalid)?;
        private_sessions.insert(&item.record.subject.key);
    }
    if !private_sessions.is_empty()
        && vault.facts().items().iter().any(|i| match i.record.kind {
            Kind::Taint => private_sessions.contains(&i.record.subject.key),
            Kind::Act => history.sources.contains(&i.record.subject.key),
            _ => false,
        })
    {
        return Err(custody::invalid());
    }
    Ok((tip, history))
}

fn legacy_identity(vault: &Path) -> Result<Option<IdentityRecord>, BridgeError> {
    let path = vault.join("identity.json");
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if !meta.is_file() {
        return Err(refuse("identity-legacy-file"));
    }
    serde_json::from_slice(&fs::read(path)?)
        .map(Some)
        .map_err(|_| refuse("identity-legacy-invalid"))
}

fn initial(profile: IdentityRecord, origin: IdentityOrigin) -> Version {
    Version {
        supersedes: None,
        name: profile.name,
        purpose: profile.purpose,
        personality: profile.personality,
        values: Vec::new(),
        operating_principles: Vec::new(),
        origin,
    }
}

fn updated(update: IdentityUpdate, history: &History) -> Version {
    // An explicit edit still extends the signed version chain after withdrawal.
    // Only a current version can supply omitted values or principles.
    let live = history.live();
    Version {
        supersedes: history.versions.last().map(|v| v.record_id.clone()),
        name: update.name,
        personality: update.personality,
        values: update
            .values
            .or_else(|| live.map(|v| v.values.clone()))
            .unwrap_or_default(),
        operating_principles: update
            .operating_principles
            .or_else(|| live.map(|v| v.operating_principles.clone()))
            .unwrap_or_default(),
        purpose: update.purpose,
        origin: IdentityOrigin::LocalEdit,
    }
}

fn actor_kind(writer: &str) -> &'static str {
    if writer == DEFAULT_PERSON {
        "human"
    } else {
        "service"
    }
}

fn new_instance() -> Result<String, BridgeError> {
    let mut bytes = [0u8; 16];
    OsEntropy.fill(&mut bytes)?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{DID_PREFIX}{hex}"))
}

fn valid_instance(did: &str) -> bool {
    did.strip_prefix(DID_PREFIX).is_some_and(|hex| {
        hex.len() == 32
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

pub(crate) fn withdrawal_target(record_id: &str) -> Result<(), BridgeError> {
    RecordId::parse(record_id)
        .map(|_| ())
        .ok_or_else(|| refuse("identity-withdrawal"))
}

fn store_error(e: StoreError) -> BridgeError {
    refuse(e.code_str())
}

fn refuse(code: &str) -> BridgeError {
    BridgeError::Capture(code.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{open_vault, CaptureBridge, RecordTurnRequest, LOG};
    use pneuma_store::LogWrite;

    fn planned(vault: &Path, keys: &Path, req: Request) -> Result<Write, BridgeError> {
        let mut opened = open_vault(vault, keys)?;
        let Prepared::Write(write) = prepare(&mut opened, req)? else {
            panic!("fixture should prepare a write");
        };
        Ok(write)
    }

    fn edit(purpose: &str) -> Request {
        Request::Set(
            IdentityRecord {
                purpose: purpose.into(),
                ..IdentityRecord::default()
            }
            .into(),
        )
    }

    #[test]
    fn failed_publication_leaves_no_private_record_and_lost_ack_replays_once(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let dir = root.path().join("vault");
        let keys = root.path().join("keys");
        let mut opened = open_vault(&dir, &keys)?;
        let Prepared::Write(mut bad) = prepare(&mut opened, edit("RejectedCanary443"))? else {
            panic!("missing write")
        };
        let head = opened.log().head()?;
        bad.events[0].author = "{}".to_string();
        assert!(bad.publish(&mut opened).is_err());
        assert_eq!(opened.log().head()?, head);
        drop(opened);
        let mut opened = open_vault(&dir, &keys)?;
        assert!(history(&opened, None)?.1.live().is_none());
        let Prepared::Write(good) = prepare(&mut opened, edit("ApprovedCanary991"))? else {
            panic!("missing write")
        };
        let head = good.publish(&mut opened)?;
        drop(opened);
        let opened = open_vault(&dir, &keys)?;
        assert_eq!(opened.log().head()?, head);
        let (_, h) = history(&opened, None)?;
        assert_eq!(h.versions.len(), 1);
        assert_eq!(h.live().expect("live").profile.purpose, "ApprovedCanary991");
        opened.export(
            &root.path().join("export"),
            &pneuma_vault::RecordCodes::new(),
        )?;
        for file in fs::read_dir(root.path().join("export"))? {
            let path = file?.path();
            if path.is_file() {
                assert!(!String::from_utf8_lossy(&fs::read(path)?).contains("ApprovedCanary991"));
            }
        }
        Ok(())
    }

    #[test]
    fn identity_genesis_requires_an_empty_predecessor() -> Result<(), BridgeError> {
        let mut history = History::default();
        let mut version = initial(IdentityRecord::default(), IdentityOrigin::Default);
        version.supersedes = Some(content_hash(b"earlier identity"));
        let event = Event {
            vault: "synthetic vault".into(),
            instance_id: new_instance()?,
            writer: SERVICE.into(),
            sponsor: "synthetic sponsor".into(),
            change: IdentityChange::Version(version),
        };
        assert!(matches!(
            history.apply(content_hash(b"malformed genesis"), event),
            Err(BridgeError::Capture(code)) if code == "identity-version"
        ));
        assert!(history.head.is_none());
        assert!(history.live().is_none());
        Ok(())
    }

    #[test]
    fn identity_edit_prepared_before_head_withdrawal_is_refused(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let vault = dir.path().join("vault");
        let keys = dir.path().join("keys");
        let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
        let current = bridge.identity()?;
        bridge.shutdown()?;

        let stale = planned(&vault, &keys, edit("Prepared before the withdrawal."))?;
        let withdrawal = planned(&vault, &keys, Request::Withdraw(current.record_id))?;
        let committed = withdrawal.commit(&vault, &keys)?;
        assert!(matches!(
            stale.commit(&vault,&keys),
            Err(BridgeError::Capture(code)) if code == "identity-log-advanced"
        ));
        let (_, live) = withdrawal.reopen(&vault, &keys, Some(&committed))?;
        assert!(live.is_none());
        Ok(())
    }

    #[tokio::test]
    async fn identity_reopen_refuses_a_shorter_detached_log_before_blob_sweep(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let vault = dir.path().join("vault");
        let keys = dir.path().join("keys");
        let log_file = vault.join(STORE).join(LOG);
        let older = dir.path().join("older.db");
        let intact = dir.path().join("intact.db");

        let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
        bridge.identity()?;
        bridge.shutdown()?;
        fs::copy(&log_file, &older)?;

        let bridge = CaptureBridge::start(vault.clone(), keys.clone())?;
        let capture = bridge
            .record_turn(RecordTurnRequest {
                session_id: "prefix-check".into(),
                turn_id: "first".into(),
                model: "fixture-worker".into(),
                prompt: "Keep this record.".into(),
                reply: "The record stays readable.".into(),
            })
            .await?;
        let id = RecordId::parse(&capture.prompt_id.expect("captured prompt")).expect("record id");
        bridge.shutdown()?;
        fs::copy(&log_file, &intact)?;
        let write = planned(&vault, &keys, edit("Revise the purpose."))?;

        fs::copy(&older, &log_file)?;
        let result = write.commit(&vault, &keys);
        assert!(
            matches!(result, Err(BridgeError::Capture(code)) if code == "identity-log-advanced")
        );
        assert!(matches!(write.reopen(&vault, &keys, None),
            Err(BridgeError::Capture(code)) if code == "identity-log-prefix"));

        fs::copy(&intact, &log_file)?;
        let restored = open_vault(&vault, &keys)?;
        assert_eq!(restored.open_blob(&id)?.0, pneuma_vault::BlobState::Live);
        Ok(())
    }

    #[test]
    fn identity_reopen_refuses_a_missing_or_replaced_committed_tail(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let vault = dir.path().join("vault");
        let keys = dir.path().join("keys");
        let log_file = vault.join(STORE).join(LOG);
        let previous = dir.path().join("previous.db");
        drop(open_vault(&vault, &keys)?);
        let first = planned(&vault, &keys, Request::Read)?;
        first.commit(&vault, &keys)?;
        fs::copy(&log_file, &previous)?;

        let edit_a = planned(&vault, &keys, edit("Check the original."))?;
        let committed_a = edit_a.commit(&vault, &keys)?;
        fs::copy(&previous, &log_file)?;
        assert!(matches!(edit_a.reopen(&vault, &keys, Some(&committed_a)),
            Err(BridgeError::Capture(code)) if code == "identity-log-prefix"));

        let edit_b = planned(&vault, &keys, edit("Describe what is visible."))?;
        let committed_b = edit_b.commit(&vault, &keys)?;
        assert_eq!(committed_a.seq, committed_b.seq);
        assert_ne!(committed_a.entry_hash, committed_b.entry_hash);
        assert!(matches!(edit_a.reopen(&vault, &keys, Some(&committed_a)),
            Err(BridgeError::Capture(code)) if code == "identity-log-prefix"));
        let (reopened, current) = edit_b.reopen(&vault, &keys, Some(&committed_b))?;
        assert_eq!(
            current.expect("checked identity").profile.purpose,
            "Describe what is visible."
        );
        drop(reopened);
        let next = planned(&vault, &keys, edit("Add another version."))?;
        next.commit(&vault, &keys)?;
        assert!(matches!(edit_a.reopen(&vault, &keys, Some(&committed_a)),
            Err(BridgeError::Capture(code)) if code == "identity-log-prefix"));
        Ok(())
    }

    #[test]
    fn identity_reopen_replays_another_writers_valid_extension(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let vault = dir.path().join("vault");
        let keys = dir.path().join("keys");
        drop(open_vault(&vault, &keys)?);
        let first = planned(&vault, &keys, edit("First version."))?;
        let first_commit = first.commit(&vault, &keys)?;
        let later = planned(&vault, &keys, edit("Later version."))?;
        later.commit(&vault, &keys)?;

        let (_, current) = first.reopen(&vault, &keys, Some(&first_commit))?;
        let current = current.expect("checked identity");
        assert_eq!(current.profile.purpose, "Later version.");
        assert!(current.supersedes.is_some());
        assert!(current.operating_principles.is_empty());
        Ok(())
    }

    #[test]
    fn identity_reopen_refuses_an_unsigned_identity_in_the_extension(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let vault = dir.path().join("vault");
        let keys = dir.path().join("keys");
        drop(open_vault(&vault, &keys)?);
        let first = planned(&vault, &keys, edit("First version."))?;
        let committed = first.commit(&vault, &keys)?;
        let later = planned(&vault, &keys, edit("Missing its author."))?;
        let mut log = SqliteLog::open(&vault.join(STORE), Box::new(SystemClock))?;
        let event = later.events.first().expect("planned event");
        log.commit(&[Item::Object {
            bytes: &event.bytes,
            if_heads: Some(&event.prev),
        }])?;
        assert!(pneuma_store::verify_log(&log, Default::default())?.ok());
        drop(log);

        assert!(matches!(first.reopen(&vault, &keys, Some(&committed)),
            Err(BridgeError::Capture(code)) if code == "identity-attestation"));
        Ok(())
    }

    #[test]
    fn identity_replay_drops_the_derived_principle_from_older_default_and_legacy_versions(
    ) -> Result<(), Box<dyn std::error::Error>> {
        for origin in [IdentityOrigin::Default, IdentityOrigin::Legacy] {
            let dir = tempfile::tempdir()?;
            let vault = dir.path().join("vault");
            let keys = dir.path().join("keys");
            let mut opened = open_vault(&vault, &keys)?;
            let signer = sponsor(&opened)?;
            let mut historical = Write {
                log_id: opened.log().log_id().into(),
                expected_head: opened.log().head()?,
                events: Vec::new(),
                batch: CaptureBatch::default(),
            };
            let mut version = initial(IdentityRecord::default(), origin);
            version.operating_principles.push(version.purpose.clone());
            stage(
                &mut opened,
                &mut History::default(),
                &mut historical,
                &signer,
                &new_instance()?,
                IdentityChange::Version(version),
            )?;
            // Rebuild an actual old inline fixture. New writes must never
            // use this encoding, but their predecessor may still use it.
            let old = &mut historical.events[0];
            let mut object: Value = serde_json::from_slice(&old.bytes)?;
            let mut v = initial(IdentityRecord::default(), origin);
            v.operating_principles.push(v.purpose.clone());
            object["schema"] = schema(FORMAT, SCHEMA);
            object["content"]["inline"]["change"] = json!(IdentityChange::Version(v));
            object.as_object_mut().expect("object").remove("id");
            object.sort_all_objects();
            object["content"]["hash"] = json!(content_hash(
                object["content"]["inline"].to_string().as_bytes()
            ));
            let id = content_hash(object.to_string().as_bytes());
            old.author = signer.sign(
                &id,
                "author",
                &opened.log().genesis().signer,
                object["at"].as_str().expect("at"),
            )?;
            object["id"] = json!(id);
            old.bytes = object.to_string().into_bytes();
            historical.batch = CaptureBatch::default();
            drop(opened);
            historical.commit(&vault, &keys)?;

            let change = planned(&vault, &keys, edit("The new purpose."))?;
            let committed = change.commit(&vault, &keys)?;
            let (_, current) = change.reopen(&vault, &keys, Some(&committed))?;
            let current = current.expect("checked identity");
            assert_eq!(current.profile.purpose, "The new purpose.");
            assert!(current.operating_principles.is_empty());
        }
        Ok(())
    }
}
