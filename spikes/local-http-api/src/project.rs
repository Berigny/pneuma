//! One request per local process. The caller supplies a private capability
//! through an inherited pipe. No project payload enters the HTTP router.
use super::{
    custody::invalid, identity, restore, session_read, AnchorRequest, AnchorView, BridgeError,
    Operation,
};
use pneuma_store::SqliteLog;
use pneuma_vault::{Vault, STORE};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

pub(crate) const MARKER: &str = "project-registration";
pub(crate) const VERSION: &str = "project-vault/1";
const INPUT_LIMIT: u64 = 8192;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    session: String,
    command: Command,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Command {
    Init {},
    Read {},
    Find {
        position: String,
        query: String,
    },
    Change {
        position: String,
        operation: Operation,
        kind: String,
        key: String,
        value: Option<String>,
    },
    Erase {
        position: String,
        record: String,
    },
    Witness {
        position: String,
        path: PathBuf,
    },
    Recover {
        path: PathBuf,
    },
}

pub fn run(dir: &Path, keys: &Path) -> Result<(), BridgeError> {
    let mut data = Vec::new();
    io::stdin()
        .lock()
        .take(INPUT_LIMIT + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > INPUT_LIMIT {
        return Err(invalid());
    }
    let req = serde_json::from_slice(&data).map_err(|_| invalid())?;
    let result = execute(dir, keys, req)?;
    #[expect(
        clippy::disallowed_methods,
        reason = "This mode owns the private protocol output pipe exclusively"
    )]
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, &result).map_err(|_| invalid())?;
    out.flush()?;
    Ok(())
}

fn publish(vault: &mut Vault<SqliteLog>, request: identity::Request) -> Result<(), BridgeError> {
    let identity::Prepared::Write(w) = identity::prepare(vault, request)? else {
        return Err(invalid());
    };
    w.publish(vault)?;
    Ok(())
}

// The bridge checks the inner value as well as the generic sealed envelope.
// A correction must identify the active version, including its logical kind.
#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    kind: String,
    text: String,
    commit: String,
    source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    previous: Option<String>,
}

fn checked_value(
    rows: &[AnchorView],
    operation: Operation,
    kind: &str,
    key: &str,
    value: Option<String>,
) -> Result<Option<String>, BridgeError> {
    let prior = rows.iter().find(|r| r.body.key == key);
    if prior.is_some_and(|r| r.body.kind != kind)
        || prior.is_some() == matches!(operation, Operation::Remember)
    {
        return Err(invalid());
    }
    if matches!(operation, Operation::Withdraw | Operation::Complete) {
        return if value.is_none() {
            Ok(None)
        } else {
            Err(invalid())
        };
    }
    let raw = value.ok_or_else(invalid)?;
    let entry: Entry = serde_json::from_str(&raw).map_err(|_| invalid())?;
    let expected = match entry.kind.as_str() {
        "decision" | "conflict" => "fact",
        "work" | "commitment" => &entry.kind,
        _ => return Err(invalid()),
    };
    if expected != kind
        || entry.previous.as_deref() != prior.map(|r| r.record_id.as_str())
        || !matches!(entry.commit.len(), 40 | 64)
        || !entry
            .commit
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        || entry.text.trim() != entry.text
        || entry.text.is_empty()
        || entry
            .text
            .chars()
            .any(|c| c.is_control() || c.escape_debug().to_string().starts_with("\\u{"))
        || !valid_reference(&entry.source)
    {
        return Err(invalid());
    }
    if let Some(r) = prior {
        let old: Entry = serde_json::from_str(&r.body.value).map_err(|_| invalid())?;
        if old.kind != entry.kind {
            return Err(invalid());
        }
    }
    Ok(Some(serde_json::to_string(&entry).map_err(|_| invalid())?))
}

// Short labels, issue references and relative file names with an optional line.
fn valid_reference(source: &str) -> bool {
    if source.is_empty() || source.trim() != source || source.len() > 160 {
        return false;
    }
    let lower = source.to_ascii_lowercase();
    let label = if let Some((file, line)) = lower.split_once(':') {
        if file.len() < 2
            || line.is_empty()
            || !line.bytes().all(|b| b.is_ascii_digit())
            || !file.contains('.')
        {
            return false;
        }
        file
    } else {
        &lower
    };
    if label.contains("..")
        || label.contains("www.")
        || label.contains("bearer ")
        || label.contains("-----")
        || [
            "password",
            "token",
            "credential",
            "secret",
            "key",
            "passphrase",
        ]
        .iter()
        .any(|p| label.contains(&format!("{p} is ")))
    {
        return false;
    }
    label.split('/').all(|part| {
        !part.trim().is_empty()
            && part.trim() == part
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b" _#.-".contains(&b))
            && part.split([' ', '.', '#']).all(|token| {
                token.len() < 32
                    && !(token.len() >= 15
                        && ["api", "sk", "token", "secret", "key"]
                            .iter()
                            .any(|prefix| {
                                token
                                    .strip_prefix(prefix)
                                    .is_some_and(|rest| rest.starts_with(['-', '_']))
                            }))
            })
    })
}

fn snapshot(
    vault: &Vault<SqliteLog>,
    session: &str,
) -> Result<(String, Vec<AnchorView>, super::VerifiedIdentity), BridgeError> {
    let (profile, mut rows) = identity::anchors::session(vault, session)?;
    let position = session_read::chat_position(vault, &profile, session)?;
    let marker = rows
        .iter()
        .position(AnchorView::project_marker)
        .ok_or_else(invalid)?;
    rows.remove(marker);
    Ok((position, rows, profile))
}

fn execute(dir: &Path, keys: &Path, req: Request) -> Result<Value, BridgeError> {
    super::refuse_inside_repo(dir)?;
    super::refuse_inside_repo(keys)?;
    if req.session.len() != 64
        || !req
            .session
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(invalid());
    }
    let session = format!("project/{}", req.session);
    if matches!(req.command, Command::Init {}) {
        // Never turn a damaged or foreign vault into a new project.
        fs::create_dir(dir)?;
        fs::create_dir(keys)?;
        let mut vault = super::open_vault(dir, keys)?;
        publish(&mut vault, identity::Request::Read)?;
        let profile = identity::current(&vault)?.ok_or_else(invalid)?;
        let read_position = session_read::chat_position(&vault, &profile, &session)?;
        publish(
            &mut vault,
            identity::Request::Anchor(AnchorRequest {
                session_id: session.clone(),
                read_position,
                operation: Operation::Remember,
                kind: "fact".into(),
                key: MARKER.into(),
                value: Some(VERSION.into()),
            }),
        )?;
        let (position, anchors, _) = snapshot(&vault, &session)?;
        return Ok(json!({"created":true, "next":{
            "version":VERSION, "position":position, "anchors":anchors
        }}));
    }
    if !fs::symlink_metadata(dir)?.is_dir()
        || !fs::symlink_metadata(keys)?.is_dir()
        || !fs::symlink_metadata(dir.join(STORE).join(super::LOG))?.is_file()
    {
        return Err(invalid());
    }
    let mut vault = match &req.command {
        Command::Recover { path } => {
            restore::open_verified(dir, keys, &restore::read_position(path)?)?.0
        }
        _ => super::open_vault(dir, keys)?,
    };
    let (current, rows, profile) = snapshot(&vault, &session)?;
    match req.command {
        Command::Init {} => return Err(invalid()),
        Command::Read {} | Command::Recover { .. } => {
            return Ok(
                json!({"version":VERSION,"position":current,"anchors":rows, "instanceId":profile.instance_id, "sponsorId":profile.sponsor}),
            );
        }
        Command::Find { position, query } => {
            if position != current || query.trim().is_empty() || query.len() > 2048 {
                return Err(invalid());
            }
            let texts = rows
                .iter()
                .map(|row| {
                    let entry: Entry =
                        serde_json::from_str(&row.body.value).map_err(|_| invalid())?;
                    Ok((
                        row.source_id.as_str(),
                        row.record_id.as_str(),
                        format!("{} {}", entry.kind, entry.text),
                    ))
                })
                .collect::<Result<Vec<_>, BridgeError>>()?;
            let ids = super::foundation::focus(&vault, &position, &query, texts)?;
            return Ok(json!({"position":position,"ids":ids}));
        }
        Command::Witness { path, position } => {
            if position != current {
                return Err(invalid());
            }
            super::refuse_inside_repo(&path)?;
            let parent = path.parent().ok_or_else(invalid)?.canonicalize()?;
            if parent.starts_with(dir.canonicalize()?) || parent.starts_with(keys.canonicalize()?) {
                return Err(invalid());
            }
            restore::save_open(&vault, &path)?;
        }
        Command::Erase { position, record } => {
            // Suppress only a live project version under the same writer lease.
            if current != position || !rows.iter().any(|row| row.record_id == record) {
                return Err(invalid());
            }
            identity::erase_checked(vault, &record)?;
        }
        Command::Change {
            position,
            operation,
            kind,
            key,
            value,
        } => {
            if current != position || key == MARKER {
                return Err(invalid());
            }
            let value = checked_value(&rows, operation, &kind, &key, value)?;
            publish(
                &mut vault,
                identity::Request::Anchor(AnchorRequest {
                    session_id: session.clone(),
                    read_position: position,
                    operation,
                    kind,
                    key,
                    value,
                }),
            )?;
            // Return the verified post-write snapshot under the same writer
            // lease. Never use it for a later read or another command.
            let (position, anchors, _) = snapshot(&vault, &session)?;
            return Ok(json!({"applied":true, "next":{
                "version":VERSION, "position":position, "anchors":anchors
            }}));
        }
    }
    Ok(json!({"applied":true}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_value_requires_a_typed_declaration_and_exact_predecessor() {
        let record = format!("sha256:{}", "b".repeat(64));
        let mut data = json!({"kind":"decision","commit":"a".repeat(40),"text":"Keep the draft.","source":"docs/sample.md:42"});
        let first = data.to_string();
        let check = |v: String| checked_value(&[], Operation::Remember, "fact", "sample", Some(v));
        assert!(check(first.clone()).is_ok());
        assert!(check("generic value".into()).is_err());
        assert!(check(json!({"kind":"decision"}).to_string()).is_err());
        let rows = [AnchorView {
            record_id: record.clone(),
            source_id: format!("sha256:{}", "d".repeat(64)),
            support: "owner-declaration",
            body: identity::anchors::Declaration {
                kind: "fact".into(),
                key: "sample".into(),
                value: first.clone(),
            },
        }];
        let correct =
            |v: String| checked_value(&rows, Operation::Correct, "fact", "sample", Some(v));
        assert!(correct(first).is_err());
        data["previous"] = json!("different");
        assert!(correct(data.to_string()).is_err());
        data["previous"] = json!(record);
        assert!(correct(data.to_string()).is_ok());
        data["kind"] = json!("conflict");
        assert!(correct(data.to_string()).is_err());
        data["kind"] = json!("decision");
        data["source"] = json!("../private");
        assert!(correct(data.to_string()).is_err());
    }
}
