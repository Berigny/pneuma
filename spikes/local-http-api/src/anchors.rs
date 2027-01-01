//! Explicit owner declarations. A declaration records what the person
//! chose to keep. It cannot corroborate a factual inference.
use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Remember,
    Correct,
    Withdraw,
    Complete,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnchorRequest {
    pub session_id: String,
    pub read_position: String,
    pub operation: Operation,
    pub kind: String,
    pub key: String,
    pub value: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AnchorEvent {
    identity_id: String,
    scope: String,
    slot: String,
    operation: Operation,
    previous: Option<String>,
    payload: Option<Binding>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declaration {
    pub(crate) kind: String,
    pub(crate) key: String,
    pub(crate) value: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AnchorView {
    pub record_id: String,
    pub source_id: String,
    pub support: &'static str,
    #[serde(flatten)]
    pub(crate) body: Declaration,
}

impl AnchorView {
    pub(crate) fn project_marker(&self) -> bool {
        self.body.kind == "fact"
            && self.body.key == crate::project::MARKER
            && self.body.value == crate::project::VERSION
    }
}

pub(super) struct AnchorHead {
    operation: Operation,
    id: String,
    scope: String,
    active: Option<AnchorView>,
}

fn permitted(old: Option<&AnchorHead>, action: Operation) -> bool {
    match action {
        Operation::Remember => old.is_none(),
        Operation::Correct => old.is_some_and(|a| a.operation != Operation::Complete),
        Operation::Withdraw | Operation::Complete => {
            old.is_some_and(|a| matches!(a.operation, Operation::Remember | Operation::Correct))
        }
    }
}

fn keyed(vault: &Vault<SqliteLog>, fields: Value) -> String {
    crate::hex32(&vault.witness_hash(fields.to_string().as_bytes()))
}

fn scope(vault: &Vault<SqliteLog>, session: &str) -> String {
    keyed(
        vault,
        json!(["anchor-session/0", DEFAULT_PERSON, crate::SCOPE, session]),
    )
}

fn slot(
    vault: &Vault<SqliteLog>,
    scope: &str,
    kind: &str,
    key: &str,
) -> Result<String, BridgeError> {
    if !matches!(
        kind,
        "fact" | "preference" | "relationship" | "commitment" | "work"
    ) || key.len() > 32
        || !key.starts_with(|c: char| c.is_ascii_lowercase())
        || !key
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(custody::invalid());
    }
    Ok(keyed(vault, json!(["anchor-slot/0", scope, kind, key])))
}

fn check_value(value: &str) -> Result<(), BridgeError> {
    if value.contains(['\u{2028}', '\u{2029}'])
        || value.trim() != value
        || value.is_empty()
        || value.len() > 512
        || value.chars().any(char::is_control)
    {
        return Err(custody::invalid());
    }
    Ok(())
}

impl History {
    pub(super) fn make_declaration(
        &self,
        vault: &mut Vault<SqliteLog>,
        batch: &mut CaptureBatch,
        req: AnchorRequest,
    ) -> Result<AnchorEvent, BridgeError> {
        let identity = self.live().ok_or_else(custody::invalid)?;
        if req.session_id.trim().is_empty()
            || crate::session_read::chat_position(vault, identity, &req.session_id)?
                != req.read_position
        {
            return Err(refuse("stale-anchor"));
        }
        let scope = scope(vault, &req.session_id);
        let slot = slot(vault, &scope, &req.kind, &req.key)?;
        let old = self.anchors.get(&slot);
        if !permitted(old, req.operation)
            || (matches!(req.operation, Operation::Withdraw | Operation::Complete)
                && old.is_none_or(|a| a.active.is_none()))
            || (req.operation == Operation::Complete
                && !matches!(req.kind.as_str(), "work" | "commitment"))
        {
            return Err(refuse("anchor-conflict"));
        }
        let payload = match (req.operation, req.value) {
            (Operation::Remember | Operation::Correct, Some(value)) => {
                check_value(&value)?;
                let body = Declaration {
                    kind: req.kind,
                    key: req.key,
                    value,
                };
                let at = deterministic_at(SystemClock.now().max(vault.last_received()), &[]);
                Some(custody::stage(vault, batch, &at, &json!(body))?)
            }
            (Operation::Withdraw | Operation::Complete, None) => None,
            _ => return Err(custody::invalid()),
        };
        Ok(AnchorEvent {
            identity_id: identity.record_id.clone(),
            scope,
            slot,
            operation: req.operation,
            previous: old.map(|a| a.id.clone()),
            payload,
        })
    }

    pub(super) fn replay_declaration(
        &mut self,
        vault: &Vault<SqliteLog>,
        id: &str,
        a: &AnchorEvent,
    ) -> Result<(), BridgeError> {
        if self.withdrawn.contains(&a.identity_id)
            || self
                .versions
                .last()
                .is_none_or(|v| v.record_id != a.identity_id)
        {
            return Err(custody::invalid());
        }
        let old = self.anchors.get(&a.slot);
        if old.map(|h| &h.id) != a.previous.as_ref()
            || old.is_some_and(|h| h.scope != a.scope)
            || !permitted(old, a.operation)
        {
            return Err(custody::invalid());
        }
        let active = match (&a.operation, &a.payload) {
            (Operation::Remember | Operation::Correct, Some(binding)) => {
                self.bind(id, binding)?;
                if let Some(value) = binding.open(vault)? {
                    let body: Declaration =
                        serde_json::from_value(value).map_err(|_| custody::invalid())?;
                    check_value(&body.value)?;
                    if slot(vault, &a.scope, &body.kind, &body.key)? != a.slot {
                        return Err(custody::invalid());
                    }
                    Some(AnchorView {
                        record_id: id.to_owned(),
                        source_id: binding.source.clone(),
                        support: "owner-declaration",
                        body,
                    })
                } else {
                    None
                }
            }
            (Operation::Complete | Operation::Withdraw, None) => None,
            _ => return Err(custody::invalid()),
        };
        self.anchors.insert(
            a.slot.clone(),
            AnchorHead {
                operation: a.operation,
                id: id.to_owned(),
                scope: a.scope.clone(),
                active,
            },
        );
        Ok(())
    }
}

pub(crate) fn session(
    vault: &Vault<SqliteLog>,
    session_id: &str,
) -> Result<(VerifiedIdentity, Vec<AnchorView>), BridgeError> {
    sponsor(vault)?;
    let (_, h) = history(vault, None)?;
    if h.instance_id.is_none() {
        return Err(refuse("identity-bootstrap-required"));
    }
    let identity = h
        .live()
        .cloned()
        .ok_or_else(|| refuse("identity-unavailable"))?;
    let scope = scope(vault, session_id);
    let anchors = h
        .anchors
        .into_values()
        .filter(|a| a.scope == scope)
        .filter_map(|a| a.active)
        .collect();
    Ok((identity, anchors))
}
