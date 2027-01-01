//! Private application bodies. The profile's non-indexed prompt carrier has
//! no chat idempotency key, session lineage, human origin or text framing.
use super::*;
use pneuma_capture::ScreenCounts;
use pneuma_profile::{seal, Actor, Data, Record, Subject, SubjectType};
use pneuma_vault::{BlobState, CaptureBatch, HitCheck};

pub(crate) const PRIVATE: &str = "ac86ac86ac86ac86ac86ac86ac86ac86";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
    pub source: String,
    digest: String,
}

pub(crate) fn invalid() -> BridgeError {
    BridgeError::Capture("invalid-private-payload".into())
}

pub(crate) fn stage(
    vault: &mut Vault<SqliteLog>,
    batch: &mut CaptureBatch,
    at: &str,
    payload: &Value,
) -> Result<Binding, BridgeError> {
    let bytes = payload.to_string().into_bytes();
    let plain = vault.plain(&bytes, Vec::new(), &bytes)?;
    let digest = plain.content_hash()?;
    let mut nonce = [0u8; 16];
    OsEntropy.fill(&mut nonce)?;
    let key: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
    let record = Record {
        kind: Kind::Prompt,
        subject: Subject {
            kind: SubjectType::SelfKey,
            key: key.clone(),
        },
        actor: Actor::Service,
        at: at.to_owned(),
        prev: Vec::new(),
        content: Content::Blob {
            hash: digest.clone(),
        },
        data: Data::map([
            ("client", Data::text("other")),
            ("scope", Data::text(PRIVATE)),
            ("session", Data::text(key.clone())),
            ("turn", Data::text(key)),
            ("origin", Data::text("automated")),
            ("labels", Data::set([])),
            ("screen", ScreenCounts::default().data()),
            ("flags", Data::set([])),
        ]),
    };
    let (id, _) = seal(&record).map_err(|_| invalid())?;
    let blob = vault.seal_blob(&plain, &id)?;
    batch.records.push(record);
    batch.blobs.push((id.clone(), blob));
    Ok(Binding {
        source: id.to_string(),
        digest,
    })
}

impl Binding {
    pub(crate) fn open(&self, vault: &Vault<SqliteLog>) -> Result<Option<Value>, BridgeError> {
        let id = RecordId::parse(&self.source).ok_or_else(invalid)?;
        let item = vault.facts().by_id(&id).ok_or_else(invalid)?;
        let r = &item.record;
        if r.kind != Kind::Prompt
            || r.data.get("scope").and_then(Data::as_text) != Some(PRIVATE)
            || r.data.get("session").and_then(Data::as_text) != Some(r.subject.key.as_str())
            || r.data.get("turn").and_then(Data::as_text) != Some(r.subject.key.as_str())
            || r.data.get("origin").and_then(Data::as_text) != Some("automated")
            || !matches!(&r.content, Content::Blob{hash} if *hash==self.digest)
        {
            return Err(invalid());
        }
        if vault.is_erased(&id) {
            return Ok(None);
        }
        if vault.verify_hit(&id)? != HitCheck::Verified {
            return Err(invalid());
        }
        let (BlobState::Live, Some(bytes)) = vault.open_blob(&id)? else {
            return Err(invalid());
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| invalid())
    }
}
