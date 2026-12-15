//! The hook-event model (contract section 1; foundation 3.3, "Events"):
//! what a client's hooks deliver, labelled unauthenticated. Ids are the
//! client's own, as bytes; captured bytes are held here only until the
//! turn they belong to is written.

use std::collections::BTreeSet;
use std::fmt;

use pneuma_match::Form;
use pneuma_profile::{RecordId, Timestamp};

/// The client a hook belongs to: the profile's `client` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Client {
    /// `claude-code`.
    ClaudeCode,
    /// `codex-cli`.
    CodexCli,
    /// `cursor`.
    Cursor,
    /// `desktop`.
    Desktop,
    /// `other`.
    Other,
}

impl Client {
    /// The five, in the profile's order.
    pub const ALL: [Client; 5] = [
        Client::ClaudeCode,
        Client::CodexCli,
        Client::Cursor,
        Client::Desktop,
        Client::Other,
    ];

    /// The profile's name.
    pub fn name(self) -> &'static str {
        match self {
            Client::ClaudeCode => "claude-code",
            Client::CodexCli => "codex-cli",
            Client::Cursor => "cursor",
            Client::Desktop => "desktop",
            Client::Other => "other",
        }
    }

    /// The client of this name.
    pub fn from_name(name: &str) -> Option<Client> {
        Client::ALL.into_iter().find(|c| c.name() == name)
    }
}

/// A provenance item the client's own data gave (design 5, "Intact"): a
/// turn's `labels`. Never typed by the person or passed by a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Label {
    /// `actor`.
    Actor,
    /// `client`.
    Client,
    /// `model`.
    Model,
    /// `prompt-origin`.
    PromptOrigin,
    /// `turn-id`.
    TurnId,
}

impl Label {
    /// The five, in the profile's order.
    pub const ALL: [Label; 5] = [
        Label::Actor,
        Label::Client,
        Label::Model,
        Label::PromptOrigin,
        Label::TurnId,
    ];

    /// The profile's name.
    pub fn name(self) -> &'static str {
        match self {
            Label::Actor => "actor",
            Label::Client => "client",
            Label::Model => "model",
            Label::PromptOrigin => "prompt-origin",
            Label::TurnId => "turn-id",
        }
    }

    /// The label of this name.
    pub fn from_name(name: &str) -> Option<Label> {
        Label::ALL.into_iter().find(|l| l.name() == name)
    }
}

/// Who wrote a prompt: the profile's `origin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// The person typed it.
    Person,
    /// A client or a tool sent it; it gives no care (MVP (l)).
    Automated,
}

impl Origin {
    /// The profile's name.
    pub fn name(self) -> &'static str {
        match self {
            Origin::Person => "person",
            Origin::Automated => "automated",
        }
    }

    /// The origin of this name.
    pub fn from_name(name: &str) -> Option<Origin> {
        [Origin::Person, Origin::Automated]
            .into_iter()
            .find(|o| o.name() == name)
    }
}

/// A client's session: its client and the client's own session id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionRef {
    /// The client.
    pub client: Client,
    /// The client's session id.
    pub id: Vec<u8>,
}

/// A prompt, a stopped reply or a displayed copy of one.
#[derive(Clone, PartialEq, Eq)]
pub struct Turn {
    /// The session.
    pub session: SessionRef,
    /// The client's turn id.
    pub turn: Vec<u8>,
    /// The client's own event or message id, when the hook gives one.
    pub event: Option<Vec<u8>>,
    /// The bytes, before the screen.
    pub bytes: Vec<u8>,
    /// The provenance items the client's data gave.
    pub labels: BTreeSet<Label>,
    /// Who wrote it: read for a prompt only.
    pub origin: Origin,
}

/// One part of a tool call, with the form it was declared in.
#[derive(Clone, PartialEq, Eq)]
pub struct ToolPart {
    /// Text, or JSON.
    pub form: Form,
    /// The bytes, before the screen.
    pub bytes: Vec<u8>,
}

/// A tool call of the open turn: its kind, which the evidence set lists,
/// its input and its output. The log never holds its content: the
/// turn's sealed blob does, screened (contract reading 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolUse {
    /// The session.
    pub session: SessionRef,
    /// The client's turn id.
    pub turn: Vec<u8>,
    /// The kind, one of the evidence set's `tool` names.
    pub kind: String,
    /// What the model passed the tool.
    pub input: ToolPart,
    /// What the tool returned.
    pub output: ToolPart,
}

/// The person's paste (contract section 8.2), as the app's paste box
/// reports it.
#[derive(Clone, PartialEq, Eq)]
pub struct Paste {
    /// The session it was pasted in.
    pub session: SessionRef,
    /// The app's own id for the paste.
    pub id: Vec<u8>,
    /// The bytes.
    pub bytes: Vec<u8>,
}

/// A capture card's call (contract section 8.3). It carries no
/// provenance item: what the model passes is never one (design 5,
/// "Intact").
#[derive(Clone, PartialEq, Eq)]
pub struct Card {
    /// The chat's session.
    pub session: SessionRef,
    /// The card's text.
    pub bytes: Vec<u8>,
}

/// A card's shown hash (contract section 8.3): what the chat rendered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The chat's session.
    pub session: SessionRef,
    /// The card's number under the session, from 1.
    pub card: u64,
    /// `sha256:` and the hex of the rendered text's SHA-256.
    pub hash: String,
}

/// The person's acts (design 5, "Adaptation").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActKind {
    /// Attached it to a prompt.
    Attach,
    /// Copied it.
    Copy,
    /// Opened it again.
    Reuse,
}

impl ActKind {
    /// Every act, in the order of its name.
    pub const ALL: [ActKind; 3] = [ActKind::Attach, ActKind::Copy, ActKind::Reuse];

    /// The act record's `act` name.
    pub fn name(self) -> &'static str {
        match self {
            ActKind::Attach => "attach",
            ActKind::Copy => "copy",
            ActKind::Reuse => "reuse",
        }
    }

    /// The act a name gives, if any.
    pub fn from_name(name: &str) -> Option<ActKind> {
        Self::ALL.into_iter().find(|a| a.name() == name)
    }
}

/// The person's copy, reuse or attach (contract section 8.4), as the app
/// reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    /// The session.
    pub session: SessionRef,
    /// The app's own id for the act.
    pub event: Vec<u8>,
    /// What the person did.
    pub act: ActKind,
    /// The record it names.
    pub record: RecordId,
    /// The records attached or copied with it.
    pub with: Vec<RecordId>,
}

/// A hook event (foundation 3.3, "Events").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HookEvent {
    /// The person, or a client, submitted a prompt.
    PromptSubmitted(Turn),
    /// The model's reply stopped.
    ReplyStopped(Turn),
    /// The person edited a reply, as the client reports it: a version of
    /// its own, written with the person as actor (contract reading 26).
    ReplyEdited(Turn),
    /// The client displayed a reply: the display hook's copy.
    ReplyDisplayed(Turn),
    /// The person pasted text.
    PasteReceived(Paste),
    /// The person turned capture mode on for a chat: its session id is
    /// minted (contract section 8.3).
    CaptureMode(SessionRef),
    /// A model called the capture card.
    CardCalled(Card),
    /// A chat rendered a capture card.
    CardShown(Shown),
    /// The person copied, reused or attached a record.
    ActTaken(Act),
    /// The model used a tool.
    ToolUsed(ToolUse),
    /// The session ended.
    SessionEnded(SessionRef),
    /// Time passed: a session idle for the timeout, a setting, is closed
    /// (contract section 4.6).
    Tick(Timestamp),
}

/// Bytes in Debug output, as their count only: what a person or a tool
/// wrote never reaches a panic message or a log line by way of Debug.
struct Count(usize);

impl fmt::Debug for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{} bytes>", self.0)
    }
}

impl fmt::Debug for Turn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Turn")
            .field("session", &self.session)
            .field("turn", &self.turn)
            .field("event", &self.event)
            .field("bytes", &Count(self.bytes.len()))
            .field("labels", &self.labels)
            .field("origin", &self.origin)
            .finish()
    }
}

impl fmt::Debug for ToolPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolPart")
            .field("form", &self.form)
            .field("bytes", &Count(self.bytes.len()))
            .finish()
    }
}

impl fmt::Debug for Paste {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Paste")
            .field("session", &self.session)
            .field("id", &self.id)
            .field("bytes", &Count(self.bytes.len()))
            .finish()
    }
}

impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Card")
            .field("session", &self.session)
            .field("bytes", &Count(self.bytes.len()))
            .finish()
    }
}
