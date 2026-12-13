//! The hook-event model (contract section 1; foundation 3.3, "Events"):
//! what a client's hooks deliver, labelled unauthenticated. Ids are the
//! client's own, as bytes; captured bytes are held here only until the
//! turn they belong to is written.

use std::collections::BTreeSet;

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
#[derive(Clone, Debug, PartialEq, Eq)]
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
#[derive(Clone, Debug, PartialEq, Eq)]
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

/// A paste, which full capture keeps (F8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paste {
    /// The session it was pasted in.
    pub session: SessionRef,
    /// The bytes.
    pub bytes: Vec<u8>,
}

/// A capture card's call, which full capture keeps (F8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    /// The chat's session.
    pub session: SessionRef,
    /// The card's text.
    pub bytes: Vec<u8>,
}

/// The person's copy, reuse or attach, which full capture keeps (F8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    /// The session.
    pub session: SessionRef,
    /// `copy`, `reuse` or `attach`.
    pub act: String,
    /// The record it names.
    pub record: RecordId,
}

/// A hook event (foundation 3.3, "Events").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HookEvent {
    /// The person, or a client, submitted a prompt.
    PromptSubmitted(Turn),
    /// The model's reply stopped.
    ReplyStopped(Turn),
    /// The client displayed a reply: the display hook's copy.
    ReplyDisplayed(Turn),
    /// The person pasted text.
    PasteReceived(Paste),
    /// A model called the capture card.
    CardCalled(Card),
    /// The person copied, reused or attached a record.
    ActTaken(Act),
    /// The model used a tool.
    ToolUsed(ToolUse),
    /// The session ended.
    SessionEnded(SessionRef),
    /// Time passed: an idle timeout is full capture's (F8).
    Tick(Timestamp),
}
