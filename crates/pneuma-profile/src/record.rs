//! A record as typed values, the evidence/0 object it is written as, and
//! its seal: the canonical bytes and the id (contract sections 1 and 4).

use std::fmt;

use pneuma_evidence::canon;
use pneuma_evidence::json::Value;
use pneuma_evidence::object::{self, is_hash};

use crate::check::check_profile;
use crate::data::Data;
use crate::error::ProfileError;
use crate::kind::{ActorKind, Kind, SubjectType};
use crate::{BLOB_MEDIA, JSON_MEDIA, PROFILE, SERVICE, SYSTEM, VERSION};

/// A record id: `sha256:` and 64 lowercase hex, CER's id of the record's
/// object.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordId(String);

impl RecordId {
    /// The id a string spells, if it is in the form.
    pub fn parse(s: &str) -> Option<RecordId> {
        is_hash(s).then(|| RecordId(s.to_string()))
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RecordId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A record's subject: `subject.type` and `subject.key`. The system is
/// always `pneuma`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Subject {
    /// The subject type.
    pub kind: SubjectType,
    /// The key, in the subject type's form (contract section 2.2).
    pub key: String,
}

/// Who wrote a record (contract section 2.3).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Actor {
    /// `service:pneuma-ingester`, for captures and runs.
    Service,
    /// The person: `id` is `human:<32 hex>`, a random id.
    Human {
        /// The actor id.
        id: String,
    },
    /// A model acting for the person: `id` is `agent:<32 hex>` and
    /// `on_behalf_of` the person's `human:<32 hex>`.
    Agent {
        /// The actor id.
        id: String,
        /// The person the agent acts for.
        on_behalf_of: String,
    },
}

impl Actor {
    /// The actor's kind.
    pub fn kind(&self) -> ActorKind {
        match self {
            Actor::Service => ActorKind::Service,
            Actor::Human { .. } => ActorKind::Human,
            Actor::Agent { .. } => ActorKind::Agent,
        }
    }

    /// The actor id.
    pub fn id(&self) -> &str {
        match self {
            Actor::Service => SERVICE,
            Actor::Human { id } | Actor::Agent { id, .. } => id,
        }
    }

    fn to_value(&self) -> Value {
        let mut members = vec![
            (
                "kind".to_string(),
                Value::String(self.kind().name().to_string()),
            ),
            ("id".to_string(), Value::String(self.id().to_string())),
        ];
        if let Actor::Agent { on_behalf_of, .. } = self {
            members.push((
                "on_behalf_of".to_string(),
                Value::String(on_behalf_of.clone()),
            ));
        }
        Value::Object(members)
    }
}

/// A record's content, in its kind's form (contract section 1.2).
#[derive(Clone, Debug)]
pub enum Content {
    /// A blob kind's: the SHA-256 of the sealed blob's plaintext, which
    /// starts with a random salt.
    Blob {
        /// `sha256:<64 hex>`.
        hash: String,
    },
    /// A data kind's facts: codes, ids and counts only. `content.hash` is
    /// CER's digest of them.
    Inline(Data),
    /// The rule-set kind's normalised rule set (the reason contract,
    /// section 6), whose digest is the set's hash. It holds small integers
    /// and booleans of its own, so it is a JSON value, compared by its
    /// canonical bytes.
    RuleSet(Value),
}

impl PartialEq for Content {
    fn eq(&self, other: &Content) -> bool {
        match (self, other) {
            (Content::Blob { hash: a }, Content::Blob { hash: b }) => a == b,
            (Content::Inline(a), Content::Inline(b)) => a == b,
            (Content::RuleSet(a), Content::RuleSet(b)) => {
                canon::canonicalize(a) == canon::canonicalize(b)
            }
            _ => false,
        }
    }
}

impl Eq for Content {}

impl Content {
    fn to_value(&self) -> Value {
        let s = |t: &str| Value::String(t.to_string());
        match self {
            Content::Blob { hash } => Value::Object(vec![
                ("media_type".to_string(), s(BLOB_MEDIA)),
                ("hash".to_string(), s(hash)),
            ]),
            Content::Inline(data) => inline(data.to_value()),
            Content::RuleSet(value) => inline(value.clone()),
        }
    }
}

fn inline(value: Value) -> Value {
    Value::Object(vec![
        (
            "media_type".to_string(),
            Value::String(JSON_MEDIA.to_string()),
        ),
        ("hash".to_string(), Value::String(canon::digest(&value))),
        ("inline".to_string(), value),
    ])
}

/// One record of the `pneuma/0` profile: everything its evidence/0 object
/// holds but the fixed members and the id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The kind, which names the schema and the lane.
    pub kind: Kind,
    /// The subject.
    pub subject: Subject,
    /// Who wrote it.
    pub actor: Actor,
    /// `YYYY-MM-DDTHH:MM:SS.mmmZ`: the writer's clock, or an event's
    /// deterministic `at`.
    pub at: String,
    /// The ids it replaces, ascending, for a kind whose `prev` is
    /// `replaces`; otherwise empty. Never a citation.
    pub prev: Vec<RecordId>,
    /// The content.
    pub content: Content,
    /// The profile data, `ext["pneuma/0"]`.
    pub data: Data,
}

/// The evidence/0 object of a record, without its id. Nothing is checked:
/// [`seal`] checks.
pub fn to_object(r: &Record) -> Value {
    let s = |t: &str| Value::String(t.to_string());
    let schema = Value::Object(vec![
        ("ref".to_string(), s(r.kind.schema_ref())),
        ("hash".to_string(), s(r.kind.schema_hash())),
    ]);
    let subject = Value::Object(vec![
        ("system".to_string(), s(SYSTEM)),
        ("type".to_string(), s(r.subject.kind.name())),
        ("key".to_string(), s(&r.subject.key)),
    ]);
    let prev = Value::Array(r.prev.iter().map(|id| s(id.as_str())).collect());
    let ext = Value::Object(vec![(PROFILE.to_string(), r.data.to_value())]);
    Value::Object(vec![
        ("v".to_string(), s(VERSION)),
        ("op".to_string(), s("assert")),
        ("schema".to_string(), schema),
        ("subject".to_string(), subject),
        ("content".to_string(), r.content.to_value()),
        ("actor".to_string(), r.actor.to_value()),
        ("at".to_string(), s(&r.at)),
        ("prev".to_string(), prev),
        ("ext".to_string(), ext),
    ])
}

/// The record's id and the canonical bytes of its sealed object, the
/// bytes CER stores. CER's object check runs first, then the profile
/// check, so a record either seals to an object both accept or is refused.
pub fn seal(r: &Record) -> Result<(RecordId, Vec<u8>), ProfileError> {
    let sealed = object::seal(&to_object(r));
    let checked = object::check_value(sealed.clone()).map_err(ProfileError::Object)?;
    check_profile(&checked.value).map_err(ProfileError::Problems)?;
    Ok((
        RecordId(checked.id),
        canon::canonicalize(&sealed).into_bytes(),
    ))
}
