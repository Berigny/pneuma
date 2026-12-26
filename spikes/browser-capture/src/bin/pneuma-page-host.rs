//! E50-T03: the page host. It reads native messages from the extension, one
//! per completed reply, each with the two copies the extension read: the
//! text of the response and the text the page rendered. It compares them as
//! the design compares a copy with its reply, after the witness
//! normalisation (`pneuma_match::witness_equal`), writes both to a throwaway
//! vault through the capturer's paste path, and answers each message with
//! one framed result.
//!
//! Standing. Both copies are written as pastes, by a made-up person's id,
//! under the client `other`. Nothing here writes a stop, a display copy or
//! a capture card, so no copy counts as a witness. Each paste is written
//! alone: the capturer's rule that joins a paste to an earlier paste of the
//! same text is left out, since that join is the person's own second paste
//! and the fold counts it as one adaptation item for each, which no act of
//! the person earned here. `--join-equal-copies` keeps the rule, to measure
//! that difference. Each result carries the fold's own counts and grade for
//! both records, so a test can hold them against a paste written with no
//! second copy.
//!
//! No network, no listener, no file outside the two folders it is given.
//! Only synthetic text: the vault and its keys must lie outside the
//! repository.

#![forbid(unsafe_code)]
#![deny(
    clippy::dbg_macro,
    clippy::float_arithmetic,
    clippy::print_stdout,
    clippy::todo,
    clippy::unwrap_used
)]

use std::collections::BTreeMap;
use std::io::{stdin, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pneuma_browser_capture::{read, write, LIMIT};
use pneuma_capture::{CaptureRule, Capturer, Client, HookEvent, Paste, SessionRef, Settings};
use pneuma_match::witness_equal;
use pneuma_profile::{FactLog, Kind, RecordId, Seq, Timestamp};
use pneuma_store::{SqliteLog, SystemClock};
use pneuma_vault::{
    Entropy, FileKeyStore, Key, NoFaults, OsEntropy, RecoverySecret, Seams, SyncDurable, Vault,
    Written, STORE,
};
use serde_json::{json, Map, Value};

/// The project scope key of every record the host writes: 32 lowercase hex,
/// made up for the spike. One per throwaway vault.
const SCOPE: &str = "e50e50e50e50e50e50e50e50e50e50e5";

/// The made-up person the pastes are written for. A paste is the person's
/// act (capture contract, section 8.2), and the spike has no person.
const PERSON: &str = "human:50505050505050505050505050505050";

/// The name the vault's log is made with.
const NAME: &str = "pneuma-page-host";

/// The log's file under the vault's store folder.
const LOG: &str = "log.db";

/// The one page the host takes replies from.
const PAGE: &str = "synthetic-chat";

/// A failure that ends the host: a short code, never a message's content.
struct Stop(String);

impl<E: std::fmt::Display> From<E> for Stop {
    fn from(e: E) -> Stop {
        Stop(e.to_string())
    }
}

/// The two folders: the vault's, and its key store's, which must not lie
/// under the vault. And whether a second paste of a text joins the first.
struct Paths {
    vault: PathBuf,
    keys: PathBuf,
    join: bool,
}

/// The flag that keeps the capturer's join of a paste to an earlier paste
/// of the same text.
const JOIN: &str = "--join-equal-copies";

fn arguments() -> Result<Paths, Stop> {
    let mut found: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut join = false;
    let mut args = std::env::args_os().skip(1);
    while let Some(name) = args.next() {
        let name = name.to_string_lossy().into_owned();
        if name == JOIN && !join {
            join = true;
            continue;
        }
        let value = args.next().ok_or_else(|| Stop("usage".into()))?;
        if !matches!(name.as_str(), "--vault" | "--keys") || found.contains_key(&name) {
            return Err(Stop("usage".into()));
        }
        found.insert(name, PathBuf::from(value));
    }
    match (found.remove("--vault"), found.remove("--keys")) {
        (Some(vault), Some(keys)) => Ok(Paths { vault, keys, join }),
        _ => Err(Stop("usage".into())),
    }
}

/// The path with its longest existing part resolved, so a folder not made
/// yet is still placed.
fn resolved(path: &Path) -> std::io::Result<PathBuf> {
    let absolute = std::path::absolute(path)?;
    let mut rest = Vec::new();
    let mut at = absolute.as_path();
    loop {
        if let Ok(real) = at.canonicalize() {
            return Ok(rest.iter().rev().fold(real, |p, part| p.join(part)));
        }
        match (at.parent(), at.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_os_string());
                at = parent;
            }
            _ => return Ok(absolute),
        }
    }
}

/// Refuse a folder inside the repository this host was built from: a vault
/// and its keys are never where a commit could take them.
fn outside_repository(path: &Path) -> Result<(), Stop> {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Ok(repository) = repository.canonicalize() {
        if resolved(path)?.starts_with(repository) {
            return Err(Stop("inside-repository".into()));
        }
    }
    Ok(())
}

/// The vault in `paths.vault`, opened when its log is there and made
/// otherwise, with the system's randomness and clock and the shipped rule
/// sets' records, as the thin MCP spike opens its own.
fn open_vault(paths: &Paths) -> Result<Vault<SqliteLog>, Stop> {
    outside_repository(&paths.vault)?;
    outside_repository(&paths.keys)?;
    let shipped = pneuma_decide::shipped().map_err(|e| Stop(e.code().to_string()))?;
    let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
    std::fs::create_dir_all(&paths.vault)?;
    let store = FileKeyStore::open(&paths.keys, &[&paths.vault], SyncDurable)?;
    let seams = Seams {
        keys: Box::new(store),
        entropy: Box::new(OsEntropy),
        durable: Box::new(SyncDurable),
        faults: Box::new(NoFaults),
    };
    if paths.vault.join(STORE).join(LOG).try_exists()? {
        return Ok(Vault::open(
            &paths.vault,
            seams,
            Box::new(SystemClock),
            &rules,
        )?);
    }
    // A throwaway vault: its store key's seed and its recovery secret are
    // drawn here and kept nowhere but the vault's own key file.
    let mut seed = [0u8; 32];
    OsEntropy.fill(&mut seed)?;
    let recovery = RecoverySecret::draw(&mut OsEntropy)?.public();
    Ok(Vault::init(
        &paths.vault,
        seams,
        Box::new(SystemClock),
        NAME,
        &Key::new(&seed)?,
        recovery,
        &rules,
    )?)
}

/// A message's text field.
fn field<'m>(message: &'m Map<String, Value>, name: &str) -> Option<&'m str> {
    message.get(name)?.as_str()
}

/// A refusal of a framed message that is not a reply the host takes: its
/// code alone, and nothing of what the message held.
fn refused(why: &str) -> Value {
    json!({"kind": "refused", "why": why})
}

/// What one paste gave: its turn's record id, and whether the batch was
/// new.
struct Pasted {
    id: RecordId,
    new: bool,
}

fn paste(
    capturer: &mut Capturer<'_, SqliteLog>,
    session: &SessionRef,
    id: String,
    text: &str,
) -> Result<Pasted, Stop> {
    let written = capturer.on_event(HookEvent::PasteReceived(Paste {
        session: session.clone(),
        id: id.into_bytes(),
        bytes: text.as_bytes().to_vec(),
    }))?;
    let turn = written
        .receipts()
        .iter()
        .filter_map(|r| RecordId::parse(&r.reference))
        .find(|id| {
            capturer
                .vault()
                .facts()
                .by_id(id)
                .is_some_and(|item| item.record.kind == Kind::Turn)
        })
        .ok_or_else(|| Stop("no-turn".into()))?;
    Ok(Pasted {
        id: turn,
        new: matches!(written, Written::New(_)),
    })
}

/// The fold's own account of a record: its grade, its four counts and, for
/// a paste, whether a capture by another path matches it. Counts are
/// decimal strings, as every count the app hands a client is.
fn standing(capturer: &Capturer<'_, SqliteLog>, id: &RecordId) -> Result<Value, Stop> {
    let view = capturer.view(id).ok_or_else(|| Stop("not-folded".into()))?;
    Ok(json!({
        "path": "paste",
        "grade": view.graded.grade.name(),
        "intact": view.counts.intact.to_string(),
        "linked": view.counts.linked.to_string(),
        "constraint": view.counts.constraint.to_string(),
        "adaptation": view.counts.adaptation.to_string(),
        "matched": view.matched,
    }))
}

/// One reply: compare the two copies, write both, and say what was done.
fn reply(
    capturer: &mut Capturer<'_, SqliteLog>,
    message: &Map<String, Value>,
    frame_bytes: usize,
) -> Result<Value, Stop> {
    let (Some(chat), Some(turn), Some(response), Some(rendered)) = (
        field(message, "chat"),
        field(message, "turn"),
        field(message, "response"),
        field(message, "rendered"),
    ) else {
        return Ok(refused("bad-message"));
    };
    if field(message, "page") != Some(PAGE) {
        return Ok(refused("unknown-page"));
    }
    let plain = |id: &str| {
        !id.is_empty()
            && id.len() <= 64
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    if !plain(chat) || !plain(turn) {
        return Ok(refused("bad-id"));
    }
    // The design's compare: equal in bytes after the witness normalisation,
    // read before anything is screened or stored.
    let agree = witness_equal(response, rendered);
    let session = SessionRef {
        client: Client::Other,
        id: chat.as_bytes().to_vec(),
    };
    // The response copy is the reply's record and the rendered copy a
    // second paste, equal or not. Neither names the other in the vault: the
    // comparison is in this answer alone, unless the join is kept.
    let first = paste(capturer, &session, format!("{turn}-response"), response)?;
    let second = paste(capturer, &session, format!("{turn}-rendered"), rendered)?;
    Ok(json!({
        "kind": "result",
        "chat": chat,
        "turn": turn,
        "compare": if agree { "agree" } else { "differ" },
        "response_bytes": response.len().to_string(),
        "rendered_bytes": rendered.len().to_string(),
        "frame_bytes": frame_bytes.to_string(),
        "frame_limit": LIMIT.to_string(),
        "written": if first.new || second.new { "new" } else { "already" },
        "reply": first.id.as_str(),
        "copy": second.id.as_str(),
        "standing": standing(capturer, &first.id)?,
        "copy_standing": standing(capturer, &second.id)?,
    }))
}

fn serve(paths: &Paths) -> Result<(), Stop> {
    let mut vault = open_vault(paths)?;
    let shipped = pneuma_decide::shipped().map_err(|e| Stop(e.code().to_string()))?;
    let capturer = Capturer::new(
        &mut vault,
        shipped,
        SCOPE,
        Box::new(OsEntropy),
        Box::new(SystemClock),
    )?
    .with_settings(Settings {
        idle_ms: None,
        person: Some(PERSON.to_string()),
    })?;
    let mut capturer = if paths.join {
        capturer
    } else {
        capturer.without_rule(CaptureRule::PasteRepeat)
    };
    let mut input = stdin().lock();
    #[expect(
        clippy::disallowed_methods,
        reason = "the binary pipe carries only checked native messages"
    )]
    let mut output = stdout().lock();
    // A frame the framing refuses ends the host with nothing written for
    // it, as E50-T02's host ends.
    while let Some(frame) = read(&mut input)? {
        let answer = match serde_json::from_slice::<Value>(&frame)? {
            Value::Object(message) if field(&message, "kind") == Some("reply") => {
                reply(&mut capturer, &message, frame.len())?
            }
            _ => refused("unknown-kind"),
        };
        write(&mut output, answer.to_string().as_bytes())?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match arguments().and_then(|paths| serve(&paths)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Stop(code)) => {
            // The code of what failed. Never a frame's bytes.
            eprintln!("pneuma-page-host: {code}");
            ExitCode::FAILURE
        }
    }
}
