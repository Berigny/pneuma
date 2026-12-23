//! `pneuma-mcp-thin hook --vault DIR`: one Claude Code hook call. It reads
//! the hook's input from standard input and writes it, as one spool entry,
//! into `<vault>.spool` beside the vault, through a temporary file and a
//! rename. It never opens the vault, which the running server holds.
//!
//! It writes nothing on standard output, which Claude Code reads as context
//! for a prompt, and never exits 2, which blocks the person: 0 when the
//! entry is written, 1 with one line on standard error otherwise.
//!
//! For a stop it reads the transcript at hook time: the client's own record
//! of the chat. It takes the last assistant message's text and its model,
//! and only when the transcript shows that message ends the turn of the
//! hook's prompt id; otherwise it records why it took nothing.

use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::held::outside_repository;
use crate::share::{sync_after, Share};
use crate::spool::{client_spool, Entry, Snapshot};

/// The usage line.
pub const USAGE: &str =
    "usage: pneuma-mcp-thin hook [--client codex-cli] --vault DIR  (reads one hook input on stdin)";

/// The most input the hook reads: a larger input is refused.
pub const MAX_INPUT: u64 = 32 << 20;

/// The most of the transcript's end the hook reads.
pub const TRANSCRIPT_TAIL: u64 = 8 << 20;

/// How many times, and how far apart, the hook reads a transcript that is
/// behind before it takes nothing: at most half a second in all.
const TRIES: u32 = 10;
const APART: Duration = Duration::from_millis(50);

/// Run one hook call with the arguments after `hook`. Never exit 2.
pub fn main(args: &[OsString]) -> ExitCode {
    match run(args, &mut io::stdin().lock()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("pneuma-mcp-thin hook: {why}");
            ExitCode::from(1)
        }
    }
}

/// The vault folder `--vault DIR` names, or a usage error.
pub fn vault_arg(args: &[OsString]) -> Result<PathBuf, String> {
    match args {
        [flag, v] if flag == "--vault" && !v.is_empty() => Ok(PathBuf::from(v)),
        _ => Err(USAGE.to_string()),
    }
}

/// Read the input, make the entry and write it into the spool; the path
/// written.
pub fn run(args: &[OsString], input: &mut impl Read) -> Result<PathBuf, String> {
    let (client, args) = match args {
        [flag, value, rest @ ..] if flag == "--client" && value == "codex-cli" => {
            (pneuma_capture::Client::CodexCli, rest)
        }
        _ => (crate::spool::CLIENT, args),
    };
    let vault = vault_arg(args)?;
    let spool = client_spool(&vault, client).ok_or("--vault names no folder")?;
    outside_repository(&spool).map_err(|r| format!("refused: {}: {}", r.code, r.detail))?;
    let mut bytes = Vec::new();
    input
        .take(MAX_INPUT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("stdin: {}", e.kind()))?;
    if bytes.len() as u64 > MAX_INPUT {
        return Err("the input is larger than the hook reads".into());
    }
    let value: Value =
        serde_json::from_slice(&bytes).map_err(|_| "the input is not JSON".to_string())?;
    let entry = if client == pneuma_capture::Client::CodexCli {
        desktop_entry(value)?
    } else {
        Entry::from_hook_input(&value, read_patiently).map_err(str::to_string)?
    };
    // A prompt goes with its reply, so one sync carries both.
    let prompt = matches!(entry, Entry::Prompt { .. });
    let entry = entry.to_json();
    let body = serde_json::to_vec(&entry).map_err(|_| "entry".to_string())?;
    let written = write_entry(&spool, &body).map_err(|e| format!("spool: {}", e.kind()))?;
    // A memory shared with other devices: a sealed copy for them, under the
    // same name.
    if let Some(share) = Share::of(&vault)? {
        let name = written.file_stem().and_then(|n| n.to_str());
        share.send(client, name.ok_or("entry")?, &entry)?;
        if !prompt {
            sync_after(&vault);
        }
    }
    Ok(written)
}

/// Codex supplies a turn id. A missing id must never borrow the
/// previous turn's transcript. The hook and the saved reply are separate.
fn desktop_entry(mut value: Value) -> Result<Entry, String> {
    let session = value["session_id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("no-session")?
        .to_owned();
    value["prompt_id"] = value["turn_id"].clone();
    Entry::from_hook_input(&value, |path, turn| {
        let turn = turn.ok_or("no-turn-id")?;
        let reply = value["last_assistant_message"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("no-stop-copy")?;
        let mut result = Err("transcript-behind".to_string());
        for attempt in 0..TRIES {
            if attempt > 0 {
                std::thread::sleep(APART);
            }
            result = desktop_copy(path, &session, turn, reply);
            if !matches!(&result, Err(e) if e == "transcript-behind") {
                break;
            }
        }
        result
    })
    .map_err(str::to_string)
}

/// The trial accepts a bounded, complete rollout with one session header,
/// the requested last turn and a final assistant text. Fail closed on
/// ambiguous, truncated or stale copies. No tool or reasoning text is read
/// into the entry.
fn desktop_copy(path: &Path, session: &str, turn: &str, reply: &str) -> Result<Snapshot, String> {
    if !path.is_absolute() || path.extension().is_none_or(|e| e != "jsonl") {
        return Err("transcript-path".into());
    }
    let file = File::open(path).map_err(|_| "transcript-unread")?;
    if !file
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= TRANSCRIPT_TAIL)
    {
        return Err("transcript-size".into());
    }
    let mut bytes = Vec::new();
    file.take(TRANSCRIPT_TAIL + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "transcript-unread")?;
    if bytes.len() as u64 > TRANSCRIPT_TAIL {
        return Err("transcript-size".into());
    }
    let mut header = false;
    let mut active = false;
    let mut copy = None;
    for line in bytes.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
        let row: Value = serde_json::from_slice(line).map_err(|_| "transcript-malformed")?;
        let p = &row["payload"];
        match row["type"].as_str() {
            Some("session_meta") if !header && p["id"] == session => header = true,
            Some("session_meta") => return Err("transcript-session".into()),
            _ if !header => return Err("transcript-session".into()),
            Some("turn_context") => {
                active = p["turn_id"] == turn;
                copy = None;
            }
            Some("event_msg") if p["type"] == "task_started" || p["type"] == "turn_aborted" => {
                active = false;
                copy = None;
            }
            Some("event_msg") if p["type"] == "user_message" => copy = None,
            Some("response_item") if active => {
                copy = None;
                if p["type"] == "message"
                    && p["role"] == "assistant"
                    && p["phase"] == "final_answer"
                {
                    let blocks = p["content"].as_array().ok_or("transcript-shape")?;
                    if let [block] = blocks.as_slice() {
                        if block["type"] == "output_text" {
                            copy = block["text"].as_str().map(str::to_owned);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let text = copy.ok_or("transcript-behind")?;
    if text != reply {
        return Err("transcript-mismatch".into());
    }
    Ok(Snapshot { text, model: None })
}

/// The transcript's last assistant message for `prompt_id`, read again
/// while the transcript is behind, for at most half a second.
fn read_patiently(path: &Path, prompt_id: Option<&str>) -> Result<Snapshot, String> {
    let mut last = read_transcript(path, prompt_id);
    for _ in 1..TRIES {
        match &last {
            Err(why) if why == "transcript-behind" || why == "transcript-not-final" => {
                std::thread::sleep(APART);
                last = read_transcript(path, prompt_id);
            }
            _ => break,
        }
    }
    last
}

/// The last assistant message of a transcript, read from its last
/// [`TRANSCRIPT_TAIL`] bytes, and only when it ends the turn of
/// `prompt_id`: a user entry with that `promptId` comes before it and none
/// after it, and its `stop_reason` is given and is not `tool_use`. The
/// codes of why not: `no-prompt-id`, `transcript-unread`,
/// `transcript-behind`, `transcript-not-final`.
///
/// The transcript's lines are Claude Code's own JSONL, which its
/// documentation does not fix: an assistant line holds `message.id`,
/// `message.model`, `message.stop_reason` and `message.content` blocks,
/// one block a line, so a message's text is the text blocks of its lines.
pub fn read_transcript(path: &Path, prompt_id: Option<&str>) -> Result<Snapshot, String> {
    let Some(prompt_id) = prompt_id else {
        return Err("no-prompt-id".into());
    };
    let tail = tail_of(path, TRANSCRIPT_TAIL).map_err(|_| "transcript-unread".to_string())?;
    // The current message: its id, its text blocks from last to first,
    // its model and its stop reason.
    let mut id: Option<String> = None;
    let mut texts: Vec<String> = Vec::new();
    let mut model = None;
    let mut stop = None;
    for line in tail.split(|b| *b == b'\n').rev() {
        let Ok(v) = serde_json::from_slice::<Value>(line) else {
            continue;
        };
        match v.get("type").and_then(Value::as_str) {
            Some("assistant") => {
                let m = &v["message"];
                let this = m
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                match &id {
                    None => {
                        id = Some(this);
                        model = m.get("model").and_then(Value::as_str).map(str::to_string);
                        stop = m
                            .get("stop_reason")
                            .and_then(Value::as_str)
                            .map(str::to_string);
                    }
                    Some(current) if *current == this => {}
                    // An earlier message of the same turn: the current one
                    // is whole.
                    Some(_) => continue,
                }
                let blocks = m.get("content").and_then(Value::as_array);
                for b in blocks.into_iter().flatten().rev() {
                    if b.get("type").and_then(Value::as_str) == Some("text") {
                        if let Some(t) = b.get("text").and_then(Value::as_str) {
                            texts.push(t.to_string());
                        }
                    }
                }
            }
            Some("user") if v.get("promptId").and_then(Value::as_str) == Some(prompt_id) => {
                if id.is_none() {
                    return Err("transcript-behind".into());
                }
                if stop.is_none() || stop.as_deref() == Some("tool_use") {
                    return Err("transcript-not-final".into());
                }
                texts.reverse();
                return Ok(Snapshot {
                    text: texts.join("\n\n"),
                    model,
                });
            }
            Some("user") => {
                // A user line of another prompt after the last assistant
                // message, or before the prompt's own: the transcript does
                // not show this prompt's turn.
                return Err("transcript-behind".into());
            }
            _ => {}
        }
    }
    Err("transcript-behind".into())
}

/// The last `most` bytes of a file, from the first line that starts in
/// them.
fn tail_of(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    let from = len.saturating_sub(most);
    f.seek(SeekFrom::Start(from))?;
    let mut out = Vec::new();
    f.take(most).read_to_end(&mut out)?;
    if from > 0 {
        let cut = out
            .iter()
            .position(|b| *b == b'\n')
            .map_or(out.len(), |i| i + 1);
        out.drain(..cut);
    }
    Ok(out)
}

/// A name for the next entry: the wall clock in nanoseconds, twenty digits,
/// so names sort in the order they were written, then the process id.
fn entry_name() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!("{nanos:020}-{:010}", std::process::id())
}

/// Write one entry into the spool folder, made readable by its owner alone
/// when absent: a temporary file whose name starts with a dot, synced, then
/// renamed to `<name>.json`, so the server only ever sees a whole entry.
pub fn write_entry(spool: &Path, body: &[u8]) -> io::Result<PathBuf> {
    put(spool, &format!("{}.json", entry_name()), body)
}

/// Write a whole file into a folder, both readable by their owner alone,
/// through a temporary one, synced, whose name starts with a dot.
pub(crate) fn put(spool: &Path, name: &str, body: &[u8]) -> io::Result<PathBuf> {
    let mut dirs = DirBuilder::new();
    dirs.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut dirs, 0o700);
    dirs.create(spool)?;
    // Two processes may write one name, so each has a temporary of its own.
    let tmp = spool.join(format!(".tmp-{}", entry_name()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut f = options.open(&tmp)?;
    f.write_all(body)?;
    f.sync_all()?;
    drop(f);
    let to = spool.join(name);
    fs::rename(&tmp, &to)?;
    Ok(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn trial_requires_the_same_session_turn_and_final_reply() {
        let tmp = tempfile::tempdir().expect("scratch");
        let path = tmp.path().join("session.jsonl");
        let rows = [
            json!({"type":"session_meta","payload":{"id":"s"}}),
            json!({"type":"turn_context","payload":{"turn_id":"t"}}),
            json!({"type":"response_item","payload":{"type":"message","role":"assistant",
                "phase":"final_answer","content":[{"type":"output_text","text":"synthetic"}]}}),
        ];
        let body = rows
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&path, &body).expect("fixture");
        assert!(desktop_copy(&path, "s", "t", "synthetic").is_ok());
        assert!(desktop_copy(&path, "other", "t", "synthetic").is_err());
        assert!(desktop_copy(&path, "s", "other", "synthetic").is_err());
        assert!(desktop_copy(&path, "s", "t", "different").is_err());
        for bad in [
            body.replace("final_answer", "commentary"),
            format!("{body}\n{{"),
            format!(
                "{body}\n{}",
                json!({"type":"turn_context","payload":{"turn_id":"next"}})
            ),
        ] {
            fs::write(&path, bad).expect("fixture");
            assert!(desktop_copy(&path, "s", "t", "synthetic").is_err());
        }
    }

    fn line(v: Value) -> String {
        format!("{v}\n")
    }

    fn user(prompt: &str) -> String {
        line(
            json!({"type": "user", "promptId": prompt, "message": {"role": "user", "content": "synthetic"}}),
        )
    }

    fn assistant(id: &str, block: &str, text: &str, stop: Option<&str>) -> String {
        line(json!({"type": "assistant", "message": {
            "id": id, "model": "synthetic-model", "role": "assistant", "stop_reason": stop,
            "content": [{"type": block, "text": text}]}}))
    }

    fn transcript(lines: &[String]) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("a folder");
        let path = dir.path().join("t.jsonl");
        fs::write(&path, lines.concat()).expect("written");
        (dir, path)
    }

    #[test]
    fn the_last_message_of_the_prompts_turn_is_read() {
        let (_d, path) = transcript(&[
            user("p0"),
            assistant("m0", "text", "an earlier turn", Some("end_turn")),
            user("p1"),
            assistant("m1", "text", "looking", Some("tool_use")),
            user("p1"),
            assistant("m2", "thinking", "", Some("end_turn")),
            assistant("m2", "text", "first part", Some("end_turn")),
            assistant("m2", "text", "second part", Some("end_turn")),
            line(json!({"type": "system", "content": "synthetic"})),
        ]);
        assert_eq!(
            read_transcript(&path, Some("p1")),
            Ok(Snapshot {
                text: "first part\n\nsecond part".into(),
                model: Some("synthetic-model".into()),
            })
        );
        assert_eq!(
            read_transcript(&path, None),
            Err("no-prompt-id".to_string())
        );
        // Another prompt's turn last: the transcript is behind this one.
        assert_eq!(
            read_transcript(&path, Some("p2")),
            Err("transcript-behind".to_string())
        );
        assert_eq!(
            read_transcript(&path.with_extension("none"), Some("p1")),
            Err("transcript-unread".to_string())
        );
    }

    #[test]
    fn a_transcript_short_of_the_final_message_gives_nothing() {
        let (_d, behind) = transcript(&[
            user("p0"),
            assistant("m0", "text", "an earlier turn", Some("end_turn")),
            user("p1"),
        ]);
        assert_eq!(
            read_transcript(&behind, Some("p1")),
            Err("transcript-behind".to_string())
        );
        let (_d, mid) = transcript(&[
            user("p1"),
            assistant("m1", "text", "looking", Some("tool_use")),
        ]);
        assert_eq!(
            read_transcript(&mid, Some("p1")),
            Err("transcript-not-final".to_string())
        );
    }

    #[test]
    fn a_tail_starts_at_a_whole_line() {
        let (_d, path) = transcript(&["abc\n".into(), "def\n".into()]);
        assert_eq!(tail_of(&path, 5).expect("read"), b"def\n");
        assert_eq!(tail_of(&path, 100).expect("read"), b"abc\ndef\n");
        assert!(vault_arg(&[]).is_err());
        assert!(vault_arg(&["--vault".into(), "".into()]).is_err());
        assert_eq!(
            vault_arg(&["--vault".into(), "/v".into()]),
            Ok(PathBuf::from("/v"))
        );
    }
}
