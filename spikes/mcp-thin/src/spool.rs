//! The spool between the Code tab's hooks and the server: one file per hook
//! call, in a folder beside the vault, `<vault>.spool`, that the hook writes
//! and the server drains. The hook never opens the vault, since the running
//! server holds the log's writer lease.
//!
//! An entry is a JSON object, `pneuma-hook/0`, holding only what capture
//! takes from the hook's input: the event, the session id, the prompt id
//! when the client gives one, and the prompt, the reply or the end's
//! reason. A stop also holds what the hook read from the transcript at
//! hook time: the last assistant message's text and its model, or why it
//! read none. This module reads and writes entries and maps each to the
//! capturer's hook events.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use pneuma_capture::{Client, HookEvent, Label, Origin, Prior, SessionRef, Turn};
use serde_json::{json, Map, Value};

/// The entry format's name.
pub const FORMAT: &str = "pneuma-hook/0";

/// The subfolder of the spool where an entry that does not parse, or that
/// capture refuses, is moved aside.
pub const REJECTED: &str = "rejected";

/// The client every hook entry names.
pub const CLIENT: Client = Client::ClaudeCode;

/// The clients whose hooks this server's adapters read, each with a spool of
/// its own beside a shared vault.
pub const CAPTURING: [Client; 2] = [CLIENT, Client::CodexCli];

/// The spool folder of a vault folder: `<vault>.spool` beside it, never
/// inside it. None for a vault path with no last name.
pub fn spool_of(vault: &Path) -> Option<PathBuf> {
    let name = vault.file_name()?;
    let mut spool = name.to_os_string();
    spool.push(".spool");
    Some(vault.with_file_name(spool))
}

/// Keep the two adapters separate even when they use the same vault.
pub fn client_spool(vault: &Path, client: Client) -> Option<PathBuf> {
    let mut spool = spool_of(vault)?;
    if client == Client::CodexCli {
        spool.as_mut_os_string().push(".codex");
    }
    Some(spool)
}

/// What the hook read from the transcript for a stop: the last assistant
/// message's text, and its model when the transcript names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// The message's text blocks, joined by a blank line.
    pub text: String,
    /// The model the transcript names for the message.
    pub model: Option<String>,
}

/// One hook call, as the spool keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// `UserPromptSubmit`.
    Prompt {
        /// The client's session id.
        session: String,
        /// The client's prompt id, when given.
        prompt_id: Option<String>,
        /// The client supplies a stable turn id but no event id.
        by_turn: bool,
        /// The prompt's text.
        text: String,
    },
    /// `Stop`.
    Stop {
        /// The client's session id.
        session: String,
        /// The client's prompt id, when given.
        prompt_id: Option<String>,
        /// The client supplies a stable turn id but no event id.
        by_turn: bool,
        /// The hook's own copy of the reply, `last_assistant_message`.
        message: Option<String>,
        /// What the transcript gave, or the code of why it gave nothing.
        transcript: Result<Snapshot, String>,
    },
    /// `SessionEnd`.
    End {
        /// The client's session id.
        session: String,
        /// Why the session ended, as the client says.
        reason: Option<String>,
    },
}

fn text_of(v: &Value, field: &str) -> Option<String> {
    v.get(field).and_then(Value::as_str).map(str::to_string)
}

fn nonempty(v: &Value, field: &str) -> Option<String> {
    text_of(v, field).filter(|s| !s.is_empty())
}

impl Entry {
    /// The session id.
    pub fn session(&self) -> &str {
        match self {
            Entry::Prompt { session, .. }
            | Entry::Stop { session, .. }
            | Entry::End { session, .. } => session,
        }
    }

    /// The entry as the spool keeps it.
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("spool".into(), json!(FORMAT));
        let (event, session, by_turn) = match self {
            Entry::Prompt {
                session, by_turn, ..
            } => ("UserPromptSubmit", session, *by_turn),
            Entry::Stop {
                session, by_turn, ..
            } => ("Stop", session, *by_turn),
            Entry::End { session, .. } => ("SessionEnd", session, false),
        };
        o.insert("event".into(), json!(event));
        o.insert("session_id".into(), json!(session));
        if by_turn {
            o.insert("delivery".into(), json!("turn"));
        }
        match self {
            Entry::Prompt {
                prompt_id, text, ..
            } => {
                if let Some(p) = prompt_id {
                    o.insert("prompt_id".into(), json!(p));
                }
                o.insert("prompt".into(), json!(text));
            }
            Entry::Stop {
                prompt_id,
                message,
                transcript,
                ..
            } => {
                if let Some(p) = prompt_id {
                    o.insert("prompt_id".into(), json!(p));
                }
                if let Some(m) = message {
                    o.insert("message".into(), json!(m));
                }
                let t = match transcript {
                    Ok(s) => {
                        let mut t = json!({ "text": s.text });
                        if let Some(m) = &s.model {
                            t["model"] = json!(m);
                        }
                        t
                    }
                    Err(why) => json!({ "why_not": why }),
                };
                o.insert("transcript".into(), t);
            }
            Entry::End { reason, .. } => {
                if let Some(r) = reason {
                    o.insert("reason".into(), json!(r));
                }
            }
        }
        Value::Object(o)
    }

    /// An entry from the spool's bytes, or the code of why it is not one:
    /// `not-json`, `not-an-entry` or `bad-entry`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Entry, &'static str> {
        let v: Value = serde_json::from_slice(bytes).map_err(|_| "not-json")?;
        if v.get("spool").and_then(Value::as_str) != Some(FORMAT) {
            return Err("not-an-entry");
        }
        let session = nonempty(&v, "session_id").ok_or("bad-entry")?;
        let prompt_id = nonempty(&v, "prompt_id");
        // Old entries can still be waiting after an upgrade. They must
        // keep using their own filenames to find their original receipts.
        let by_turn = match v.get("delivery") {
            None => false,
            Some(key) if key == "turn" && prompt_id.is_some() => true,
            _ => return Err("bad-entry"),
        };
        match v.get("event").and_then(Value::as_str) {
            Some("UserPromptSubmit") => Ok(Entry::Prompt {
                session,
                prompt_id,
                by_turn,
                text: text_of(&v, "prompt").ok_or("bad-entry")?,
            }),
            Some("Stop") => {
                let t = v.get("transcript").ok_or("bad-entry")?;
                let transcript = match (text_of(t, "text"), text_of(t, "why_not")) {
                    (Some(text), None) => Ok(Snapshot {
                        text,
                        model: nonempty(t, "model"),
                    }),
                    (None, Some(why)) => Err(why),
                    _ => return Err("bad-entry"),
                };
                Ok(Entry::Stop {
                    session,
                    prompt_id,
                    by_turn,
                    message: text_of(&v, "message"),
                    transcript,
                })
            }
            Some("SessionEnd") if !by_turn => Ok(Entry::End {
                session,
                reason: text_of(&v, "reason"),
            }),
            _ => Err("bad-entry"),
        }
    }

    /// The entry a Claude Code hook input gives, with the transcript read
    /// by `read` for a stop; or the code of why it gives none:
    /// `not-a-hook-input`, or `event-not-taken` for an event capture does
    /// not take.
    pub fn from_hook_input(
        input: &Value,
        read: impl FnOnce(&Path, Option<&str>) -> Result<Snapshot, String>,
    ) -> Result<Entry, &'static str> {
        Self::from_client_input(CLIENT, input, read)
    }

    pub(crate) fn from_client_input(
        client: Client,
        input: &Value,
        read: impl FnOnce(&Path, Option<&str>) -> Result<Snapshot, String>,
    ) -> Result<Entry, &'static str> {
        let event = text_of(input, "hook_event_name").ok_or("not-a-hook-input")?;
        let session = nonempty(input, "session_id").ok_or("not-a-hook-input")?;
        let desktop = client == Client::CodexCli;
        let prompt_id = nonempty(input, if desktop { "turn_id" } else { "prompt_id" });
        let by_turn = desktop && prompt_id.is_some();
        match event.as_str() {
            "UserPromptSubmit" => Ok(Entry::Prompt {
                session,
                prompt_id,
                by_turn,
                text: text_of(input, "prompt").ok_or("not-a-hook-input")?,
            }),
            "Stop" => {
                let transcript = match nonempty(input, "transcript_path") {
                    Some(p) => read(Path::new(&p), prompt_id.as_deref()),
                    None => Err("no-transcript".to_string()),
                };
                Ok(Entry::Stop {
                    session,
                    prompt_id,
                    by_turn,
                    message: nonempty(input, "last_assistant_message"),
                    transcript,
                })
            }
            "SessionEnd" => Ok(Entry::End {
                session,
                reason: nonempty(input, "reason"),
            }),
            _ => Err("event-not-taken"),
        }
    }
}

/// The turn ids of each session: the client's prompt id when it gives one,
/// otherwise a number minted per session in spool order, where each prompt
/// opens the next.
#[derive(Clone, Debug, Default)]
pub struct Turns {
    minted: BTreeMap<String, u64>,
    /// Each session's latest prompt under a turn id its client gave: the
    /// id and the prompt's text.
    asked: BTreeMap<String, (String, String)>,
}

impl Turns {
    /// The turn id of an entry and whether the client gave it. A prompt
    /// with no prompt id opens the session's next minted turn; a stop with
    /// none takes the session's current one, or opens the first.
    fn turn(&mut self, session: &str, prompt_id: Option<&str>, opens: bool) -> (Vec<u8>, bool) {
        if let Some(p) = prompt_id {
            return (p.as_bytes().to_vec(), true);
        }
        let n = self.minted.entry(session.to_string()).or_insert(0);
        if opens || *n == 0 {
            *n += 1;
        }
        (n.to_string().into_bytes(), false)
    }

    /// The capturer's hook events for one entry. Older entries and clients
    /// without a stable turn delivery use the spool filename for their event.
    /// `no-reply-text` for a stop with no text from
    /// either source.
    ///
    /// The capturer keeps one prompt for a turn and takes any other under
    /// the same turn id as a second delivery, which writes nothing. So a
    /// prompt whose text differs from the session's latest prompt under
    /// the same client turn id is `second-prompt-in-turn`: the drain moves
    /// it aside and counts it, where it would otherwise go unrecorded and
    /// unreported. The same text again is a retry and passes.
    ///
    /// A prompt is the person's. A stop's version is the hook's own copy
    /// when it has one, else the transcript's text; the transcript's text
    /// is the display copy, the witness, only beside the hook's own copy,
    /// so no witness is ever made from one source twice. A turn's labels
    /// are those the client's data gave: `actor` and `client` from the
    /// hook's input, `turn-id` when the client gave the prompt id, and
    /// `model` when the transcript named the reply's model.
    pub fn events(&mut self, entry: &Entry, event: &str) -> Result<Vec<HookEvent>, &'static str> {
        self.events_for(CLIENT, entry, event)
    }

    /// Use the configured adapter as the source of client identity.
    pub fn events_for(
        &mut self,
        client: Client,
        entry: &Entry,
        event: &str,
    ) -> Result<Vec<HookEvent>, &'static str> {
        if client != Client::CodexCli
            && matches!(
                entry,
                Entry::Prompt { by_turn: true, .. } | Entry::Stop { by_turn: true, .. }
            )
        {
            return Err("bad-entry");
        }
        let session = SessionRef {
            client,
            id: entry.session().as_bytes().to_vec(),
        };
        let labels = |given: bool, model: bool| -> BTreeSet<Label> {
            let mut l = BTreeSet::from([Label::Actor, Label::Client]);
            if given {
                l.insert(Label::TurnId);
            }
            if model {
                l.insert(Label::Model);
            }
            l
        };
        match entry {
            Entry::Prompt {
                prompt_id,
                text,
                by_turn,
                ..
            } => {
                if let Some(id) = prompt_id {
                    let latest = self.asked.get(entry.session());
                    if latest.is_some_and(|(turn, first)| turn == id && first != text) {
                        return Err("second-prompt-in-turn");
                    }
                    self.asked
                        .insert(entry.session().to_string(), (id.clone(), text.clone()));
                }
                let (turn, given) = self.turn(entry.session(), prompt_id.as_deref(), true);
                Ok(vec![HookEvent::PromptSubmitted(Turn {
                    session,
                    turn,
                    event: (!by_turn).then(|| event.as_bytes().to_vec()),
                    bytes: text.as_bytes().to_vec(),
                    labels: labels(given, false),
                    // The trial cannot tell who submitted a prompt.
                    origin: if client == Client::CodexCli {
                        Origin::Automated
                    } else {
                        Origin::Person
                    },
                    prior: Prior::NotGiven,
                })])
            }
            Entry::Stop {
                prompt_id,
                message,
                transcript,
                by_turn,
                ..
            } => {
                let snap = transcript.as_ref().ok();
                let (stop, copy) = match (message, snap) {
                    (Some(m), s) => (m.clone(), s.map(|s| s.text.clone())),
                    (None, Some(s)) => (s.text.clone(), None),
                    (None, None) => return Err("no-reply-text"),
                };
                if stop.is_empty() {
                    return Err("no-reply-text");
                }
                let model = snap.is_some_and(|s| s.model.is_some());
                let (turn, given) = self.turn(entry.session(), prompt_id.as_deref(), false);
                let make = |bytes: String, id: String| Turn {
                    session: session.clone(),
                    turn: turn.clone(),
                    // No event id lets capture key this delivery by client,
                    // session, turn, path and the exact bytes before screening.
                    event: (!by_turn).then(|| id.into_bytes()),
                    bytes: bytes.into_bytes(),
                    labels: labels(given, model),
                    // The trial cannot tell who submitted a prompt.
                    origin: if client == Client::CodexCli {
                        Origin::Automated
                    } else {
                        Origin::Person
                    },
                    prior: Prior::NotGiven,
                };
                let mut out = vec![HookEvent::ReplyStopped(make(stop, event.to_string()))];
                if let Some(c) = copy {
                    out.push(HookEvent::ReplyDisplayed(make(
                        c,
                        format!("{event}#transcript"),
                    )));
                }
                Ok(out)
            }
            Entry::End { .. } => Ok(vec![HookEvent::SessionEnded(session)]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stop(message: Option<&str>, transcript: Result<Snapshot, String>) -> Entry {
        Entry::Stop {
            session: "s".into(),
            prompt_id: Some("p1".into()),
            by_turn: false,
            message: message.map(str::to_string),
            transcript,
        }
    }

    fn snap(text: &str) -> Result<Snapshot, String> {
        Ok(Snapshot {
            text: text.into(),
            model: Some("synthetic-model".into()),
        })
    }

    #[test]
    fn entries_read_back_as_written() {
        for e in [
            Entry::Prompt {
                session: "s".into(),
                prompt_id: None,
                by_turn: false,
                text: "a prompt".into(),
            },
            stop(Some("a reply"), snap("a reply")),
            stop(None, Err("transcript-behind".into())),
            Entry::End {
                session: "s".into(),
                reason: Some("other".into()),
            },
        ] {
            let bytes = serde_json::to_vec(&e.to_json()).expect("json");
            assert_eq!(Entry::from_bytes(&bytes), Ok(e));
        }
        assert_eq!(Entry::from_bytes(b"{not json"), Err("not-json"));
        assert_eq!(Entry::from_bytes(b"{}"), Err("not-an-entry"));
        let no_session = json!({"spool": FORMAT, "event": "SessionEnd"});
        assert_eq!(
            Entry::from_bytes(no_session.to_string().as_bytes()),
            Err("bad-entry")
        );
        let other = json!({"spool": FORMAT, "event": "PreToolUse", "session_id": "s"});
        assert_eq!(
            Entry::from_bytes(other.to_string().as_bytes()),
            Err("bad-entry")
        );
    }

    #[test]
    fn a_witness_comes_only_from_a_second_source() {
        let mut t = Turns::default();
        let two = t
            .events(&stop(Some("a reply"), snap("a reply")), "e1")
            .expect("events");
        assert!(matches!(
            two.as_slice(),
            [HookEvent::ReplyStopped(_), HookEvent::ReplyDisplayed(_)]
        ));
        // The transcript as the only source is the version, with no copy.
        let one = t
            .events(&stop(None, snap("a reply")), "e2")
            .expect("events");
        let [HookEvent::ReplyStopped(s)] = one.as_slice() else {
            panic!("not one stop: {one:?}");
        };
        assert_eq!(s.bytes, b"a reply");
        assert!(s.labels.contains(&Label::Model));
        // The hook's copy alone: no copy and no model.
        let alone = t
            .events(
                &stop(Some("a reply"), Err("transcript-behind".into())),
                "e3",
            )
            .expect("events");
        let [HookEvent::ReplyStopped(s)] = alone.as_slice() else {
            panic!("not one stop: {alone:?}");
        };
        assert!(!s.labels.contains(&Label::Model));
        assert_eq!(
            t.events(&stop(None, Err("no-transcript".into())), "e4"),
            Err("no-reply-text")
        );
    }

    #[test]
    fn turn_ids_are_the_clients_or_minted_in_spool_order() {
        let mut t = Turns::default();
        let prompt = |id: Option<&str>| Entry::Prompt {
            session: "s".into(),
            prompt_id: id.map(str::to_string),
            by_turn: false,
            text: "p".into(),
        };
        let turn_of = |events: Vec<HookEvent>| match events.as_slice() {
            [HookEvent::PromptSubmitted(x)] | [HookEvent::ReplyStopped(x), ..] => {
                (x.turn.clone(), x.labels.contains(&Label::TurnId))
            }
            other => panic!("{other:?}"),
        };
        let bare_stop = Entry::Stop {
            session: "s".into(),
            prompt_id: None,
            by_turn: false,
            message: Some("r".into()),
            transcript: Err("no-prompt-id".into()),
        };
        // A stop before any prompt opens the first minted turn; the next
        // prompt opens the second, and its stop stays in it.
        assert_eq!(
            turn_of(t.events(&bare_stop, "a").expect("e")),
            (b"1".to_vec(), false)
        );
        assert_eq!(
            turn_of(t.events(&prompt(None), "b").expect("e")),
            (b"2".to_vec(), false)
        );
        assert_eq!(
            turn_of(t.events(&bare_stop, "c").expect("e")),
            (b"2".to_vec(), false)
        );
        assert_eq!(
            turn_of(t.events(&prompt(Some("uuid-1")), "d").expect("e")),
            (b"uuid-1".to_vec(), true)
        );
        assert_eq!(
            spool_of(Path::new("/x/trial")),
            Some(PathBuf::from("/x/trial.spool"))
        );
        assert_eq!(spool_of(Path::new("/")), None);
    }

    #[test]
    fn a_second_different_prompt_under_one_turn_id_is_refused() {
        let mut t = Turns::default();
        let prompt = |session: &str, id: Option<&str>, text: &str| Entry::Prompt {
            session: session.into(),
            prompt_id: id.map(str::to_string),
            by_turn: id.is_some(),
            text: text.into(),
        };
        let client = Client::CodexCli;
        let mut feed = |e: Entry| t.events_for(client, &e, "x").map(|events| events.len());
        assert_eq!(feed(prompt("s", Some("t1"), "first")), Ok(1));
        // The same text again is a retry.
        assert_eq!(feed(prompt("s", Some("t1"), "first")), Ok(1));
        assert_eq!(
            feed(prompt("s", Some("t1"), "second")),
            Err("second-prompt-in-turn")
        );
        // The refusal changes nothing: the first text still passes, and
        // the other still does not.
        assert_eq!(feed(prompt("s", Some("t1"), "first")), Ok(1));
        assert_eq!(
            feed(prompt("s", Some("t1"), "second")),
            Err("second-prompt-in-turn")
        );
        // Another session, another turn and a prompt with no id of the
        // client's are each their own.
        assert_eq!(feed(prompt("other", Some("t1"), "second")), Ok(1));
        assert_eq!(feed(prompt("s", Some("t2"), "second")), Ok(1));
        assert_eq!(feed(prompt("s", None, "third")), Ok(1));
        assert_eq!(feed(prompt("s", None, "fourth")), Ok(1));
    }
}
