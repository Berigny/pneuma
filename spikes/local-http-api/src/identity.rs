//! The spike's identity lane in the existing evidence log.
//!
//! Each application event is an evidence/0 object followed in the same
//! transaction by an author attestation from the vault's genesis key.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use pneuma_profile::{deterministic_at, RecordId, SERVICE};
use pneuma_store::{
    open_for_sync, Clock, Head, Item, LogRead, LogWrite, SeedSigner, Signer, SqliteLog, StoreError,
    SystemClock,
};
use pneuma_vault::{content_hash, sync_durable, Entropy, OsEntropy, Vault, STORE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{BridgeError, DEFAULT_PERSON};

const FORMAT: &str = "identity/0";
const SCHEMA: &str = "identity/0\ncommon: vault,instance_id,writer,sponsor\n\
                     version: supersedes,name,purpose,personality,values,operating_principles,origin\n\
                     withdrawal: target\n";
const SUBJECT: &str = "identity";
const DID_PREFIX: &str = "did:pneuma:local:";
const WAL: &str = "log.db-wal";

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
    Withdrawal { target: String },
}

impl IdentityChange {
    fn writer(&self) -> &'static str {
        match self {
            Self::Version(Version {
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
    versions: Vec<VerifiedIdentity>,
    withdrawn: BTreeSet<String>,
}

impl History {
    fn live(&self) -> Option<&VerifiedIdentity> {
        self.versions
            .iter()
            .rev()
            .find(|v| !self.withdrawn.contains(&v.record_id))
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
            IdentityChange::Version(version) => {
                if version.supersedes.as_ref() != self.versions.last().map(|v| &v.record_id)
                    || (version.origin != IdentityOrigin::LocalEdit && self.head.is_some())
                {
                    return Err(refuse("identity-version"));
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
}

pub(crate) struct Prepared {
    pub(crate) current: Option<VerifiedIdentity>,
    pub(crate) write: Option<Write>,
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
}

impl Write {
    pub(crate) fn commit(self, vault_dir: &Path) -> Result<(), BridgeError> {
        let dir = vault_dir.join(STORE);
        let mut log = SqliteLog::open(&dir, Box::new(SystemClock)).map_err(store_error)?;
        if log.log_id() != self.log_id || log.head().map_err(store_error)? != self.expected_head {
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
        log.commit(&items).map_err(store_error)?;
        sync_durable(&open_for_sync(&dir.join(WAL))?)?;
        Ok(())
    }
}

pub(crate) fn prepare(vault: &Vault<SqliteLog>, req: Request) -> Result<Prepared, BridgeError> {
    let log = vault.log();
    // Anchor trust in the sealed signer held by this vault, even for reads.
    let signer = vault
        .store_signer()?
        .ok_or_else(|| refuse("identity-sponsor-unavailable"))?;
    if signer.public_key() != log.genesis().key {
        return Err(refuse("identity-sponsor"));
    }
    let (tip, mut history) = history(log)?;
    let bootstrap = if history.instance_id.is_none() && !matches!(req, Request::Withdraw(_)) {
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
        return Ok(Prepared {
            current: history.live().cloned(),
            write: None,
        });
    }
    let mut write = Write {
        log_id: log.log_id().into(),
        expected_head: tip,
        events: Vec::new(),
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
    Ok(Prepared {
        current: history.live().cloned(),
        write: Some(write),
    })
}

fn stage(
    vault: &Vault<SqliteLog>,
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
    inline.sort_all_objects();
    let prev: Vec<_> = history.head.iter().cloned().collect();
    let mut object = json!({
        "v": "evidence/0",
        "op": "assert",
        "schema": {"ref": FORMAT, "hash": content_hash(SCHEMA.as_bytes())},
        "subject": {"system": "pneuma", "type": SUBJECT, "key": write.log_id},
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
    history.apply(id, event)?;
    write.events.push(SignedEvent {
        bytes: object.to_string().into_bytes(),
        author,
        prev,
    });
    Ok(())
}

fn history(log: &SqliteLog) -> Result<(Head, History), BridgeError> {
    let report = pneuma_store::verify_log(log, Default::default()).map_err(store_error)?;
    let tip = log.head().map_err(store_error)?;
    if !report.ok()
        || report.log.as_deref() != Some(log.log_id())
        || report.head != Some((tip.seq, tip.entry_hash.clone()))
    {
        return Err(refuse("identity-log-unverified"));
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
                history.apply(id, event)?;
                continue;
            }
            let object = &line["object"];
            let subject = &object["subject"];
            if object["schema"]["ref"] != FORMAT
                && (subject["system"] != "pneuma" || subject["type"] != SUBJECT)
            {
                continue;
            }
            let id = object["id"]
                .as_str()
                .ok_or_else(|| refuse("identity-envelope"))?;
            let event: Event = serde_json::from_value(object["content"]["inline"].clone())
                .map_err(|_| refuse("identity-envelope"))?;
            let prev: Vec<_> = history.head.iter().collect();
            if object["schema"] != json!({"ref": FORMAT, "hash": content_hash(SCHEMA.as_bytes())})
                || object["op"] != "assert"
                || *subject != json!({"system": "pneuma", "type": SUBJECT, "key": log.log_id()})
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
    let operating_principles = if profile.purpose.is_empty() {
        Vec::new()
    } else {
        vec![profile.purpose.clone()]
    };
    Version {
        supersedes: None,
        name: profile.name,
        purpose: profile.purpose,
        personality: profile.personality,
        values: Vec::new(),
        operating_principles,
        origin,
    }
}

fn updated(update: IdentityUpdate, history: &History) -> Version {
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
            .unwrap_or_else(|| {
                if update.purpose.is_empty() {
                    Vec::new()
                } else {
                    vec![update.purpose.clone()]
                }
            }),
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
