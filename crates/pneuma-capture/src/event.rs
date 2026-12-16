//! The hook-event model (contract section 1; foundation 3.3, "Events"):
//! what a client's hooks deliver, labelled unauthenticated. Ids are the
//! client's own, as bytes; captured bytes are held here only until the
//! turn they belong to is written.

use std::collections::BTreeSet;
use std::fmt;

use pneuma_match::Form;
use pneuma_profile::{RecordId, Timestamp};

use crate::error::CaptureError;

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

/// What a client's hook gives of the session's turn before this one, from
/// its turn or prompt ids or its transcript (contract section 11): a
/// reported fact, which shows a turn the app did not capture.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Prior {
    /// The hook gives nothing of the turn before, so no gap can be seen.
    #[default]
    NotGiven,
    /// The client says no turn came before: the session's first.
    First,
    /// The client's id of the session's turn before this one.
    Turn(Vec<u8>),
}

impl Prior {
    /// Whether the hook gave the turn before, or said there was none.
    pub fn is_given(&self) -> bool {
        *self != Prior::NotGiven
    }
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
    /// The session's turn before, as the client's ids or transcript give
    /// it: read for the first event of a turn that gives it.
    pub prior: Prior,
}

/// One part of a tool call, with the form it was declared in.
#[derive(Clone, PartialEq, Eq)]
pub struct ToolPart {
    /// Text, or JSON.
    pub form: Form,
    /// The bytes, before the screen.
    pub bytes: Vec<u8>,
}

/// The six kinds of tool a hook reports, the evidence set's enum `tool`
/// (contract section 9.4): the kinds that bring outside content are its
/// `taint_sources`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ToolKind {
    /// `web-fetch`: a page fetched from the web.
    WebFetch,
    /// `web-search`: a web search's results.
    WebSearch,
    /// `outside-tool`: a tool of another program, such as an MCP server's.
    OutsideTool,
    /// `shell`: a command run in the project.
    Shell,
    /// `file-read`: a file of the project read or searched.
    FileRead,
    /// `file-edit`: a file of the project written or edited.
    FileEdit,
}

impl ToolKind {
    /// The six, in the evidence set's enum order.
    pub const ALL: [ToolKind; 6] = [
        ToolKind::WebFetch,
        ToolKind::WebSearch,
        ToolKind::OutsideTool,
        ToolKind::Shell,
        ToolKind::FileRead,
        ToolKind::FileEdit,
    ];

    /// The evidence set's name.
    pub fn name(self) -> &'static str {
        match self {
            ToolKind::WebFetch => "web-fetch",
            ToolKind::WebSearch => "web-search",
            ToolKind::OutsideTool => "outside-tool",
            ToolKind::Shell => "shell",
            ToolKind::FileRead => "file-read",
            ToolKind::FileEdit => "file-edit",
        }
    }

    /// The kind of this name.
    pub fn from_name(name: &str) -> Option<ToolKind> {
        ToolKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// The kind of a client's hook tool name (contract section 9.4):
    /// [`HOOK_TOOLS`]'s entry for the client and name; for any client, a
    /// tool of an MCP server named `mcp__<server>__<tool>` is an outside
    /// tool, but pneuma's own server's, which has no kind; for `other`,
    /// the kind's own name. A tool of no kind is `unknown-tool`.
    pub fn of_hook(client: Client, name: &str) -> Result<ToolKind, CaptureError> {
        if let Some((_, _, kind)) = HOOK_TOOLS
            .iter()
            .find(|(c, n, _)| *c == client && *n == name)
        {
            return Ok(*kind);
        }
        if let Some(rest) = name.strip_prefix(MCP_PREFIX) {
            return match rest.split_once("__") {
                Some((server, tool))
                    if !server.is_empty() && !tool.is_empty() && server != OWN_SERVER =>
                {
                    Ok(ToolKind::OutsideTool)
                }
                _ => Err(CaptureError::UnknownTool),
            };
        }
        match client {
            Client::Other => ToolKind::from_name(name).ok_or(CaptureError::UnknownTool),
            _ => Err(CaptureError::UnknownTool),
        }
    }
}

/// The prefix of an MCP server's tool in a hook's tool name, as Claude
/// Code's hooks give it: `mcp__<server>__<tool>`.
pub const MCP_PREFIX: &str = "mcp__";

/// pneuma's own MCP server's name: its tools read the vault, and recall
/// writes their taint itself, so they are no hook tool of any kind.
pub const OWN_SERVER: &str = "pneuma";

/// Each client's hook tool names and their kinds (contract section 9.4;
/// `docs/decisions.md`, 2026-12-16): a name not listed, and not an MCP
/// server's tool, is of no kind.
pub const HOOK_TOOLS: [(Client, &str, ToolKind); 32] = [
    (Client::ClaudeCode, "WebFetch", ToolKind::WebFetch),
    (Client::ClaudeCode, "WebSearch", ToolKind::WebSearch),
    (Client::ClaudeCode, "Bash", ToolKind::Shell),
    (Client::ClaudeCode, "BashOutput", ToolKind::Shell),
    (Client::ClaudeCode, "KillShell", ToolKind::Shell),
    (Client::ClaudeCode, "Read", ToolKind::FileRead),
    (Client::ClaudeCode, "Grep", ToolKind::FileRead),
    (Client::ClaudeCode, "Glob", ToolKind::FileRead),
    (Client::ClaudeCode, "LS", ToolKind::FileRead),
    (Client::ClaudeCode, "NotebookRead", ToolKind::FileRead),
    (Client::ClaudeCode, "Edit", ToolKind::FileEdit),
    (Client::ClaudeCode, "MultiEdit", ToolKind::FileEdit),
    (Client::ClaudeCode, "Write", ToolKind::FileEdit),
    (Client::ClaudeCode, "NotebookEdit", ToolKind::FileEdit),
    (Client::CodexCli, "web_search", ToolKind::WebSearch),
    (Client::CodexCli, "shell", ToolKind::Shell),
    (Client::CodexCli, "local_shell", ToolKind::Shell),
    (Client::CodexCli, "view_image", ToolKind::FileRead),
    (Client::CodexCli, "apply_patch", ToolKind::FileEdit),
    (Client::Cursor, "web_search", ToolKind::WebSearch),
    (Client::Cursor, "run_terminal_cmd", ToolKind::Shell),
    (Client::Cursor, "read_file", ToolKind::FileRead),
    (Client::Cursor, "list_dir", ToolKind::FileRead),
    (Client::Cursor, "grep_search", ToolKind::FileRead),
    (Client::Cursor, "file_search", ToolKind::FileRead),
    (Client::Cursor, "codebase_search", ToolKind::FileRead),
    (Client::Cursor, "edit_file", ToolKind::FileEdit),
    (Client::Cursor, "search_replace", ToolKind::FileEdit),
    (Client::Cursor, "delete_file", ToolKind::FileEdit),
    (Client::Desktop, "web_fetch", ToolKind::WebFetch),
    (Client::Desktop, "web_search", ToolKind::WebSearch),
    (Client::Desktop, "repl", ToolKind::Shell),
];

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
    pub kind: ToolKind,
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

/// The person's acts (design 5, "Adaptation"; design 6, "Withdrawal and
/// erasure").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActKind {
    /// Attached it to a prompt.
    Attach,
    /// Copied it.
    Copy,
    /// Served it again after a withdrawal (contract section 8.4): the
    /// person's act alone.
    Restore,
    /// Opened it again.
    Reuse,
    /// Cleared its taint (contract section 9.3): the person's act alone,
    /// an overturn condition on that record's taint.
    TaintCleared,
    /// Withdrew it from what recall, `get` and the brief serve (contract
    /// section 8.4): the person's act alone, which changes no byte
    /// written before it and no count.
    Withdraw,
}

impl ActKind {
    /// Every act, in the order of its name.
    pub const ALL: [ActKind; 6] = [
        ActKind::Attach,
        ActKind::Copy,
        ActKind::Restore,
        ActKind::Reuse,
        ActKind::TaintCleared,
        ActKind::Withdraw,
    ];

    /// The act record's `act` name.
    pub fn name(self) -> &'static str {
        match self {
            ActKind::Attach => "attach",
            ActKind::Copy => "copy",
            ActKind::Restore => "restore",
            ActKind::Reuse => "reuse",
            ActKind::TaintCleared => "taint-cleared",
            ActKind::Withdraw => "withdraw",
        }
    }

    /// Whether the act names its record alone, with none `with` it: a
    /// clearing, a withdrawal or a restore.
    pub fn alone(self) -> bool {
        matches!(
            self,
            ActKind::TaintCleared | ActKind::Withdraw | ActKind::Restore
        )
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

/// A model's `flag_turn` (contract section 9.2): it flags a turn of its
/// own session as suspected injected content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag {
    /// The model's session.
    pub session: SessionRef,
    /// The turn it flags.
    pub record: RecordId,
}

/// How a session was made from its parent, as the client reports it
/// (contract section 10; design 6, "Session lineage").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum How {
    /// The session continues its parent, as a compaction does.
    Continued,
    /// The session is a fork of its parent, a new identity with its
    /// parent's history.
    Forked,
    /// The session resumes its parent under a new id.
    Resumed,
}

impl How {
    /// The three, in the order of their names.
    pub const ALL: [How; 3] = [How::Continued, How::Forked, How::Resumed];

    /// The session record's `how` name.
    pub fn name(self) -> &'static str {
        match self {
            How::Continued => "continued",
            How::Forked => "forked",
            How::Resumed => "resumed",
        }
    }

    /// The relation of this name.
    pub fn from_name(name: &str) -> Option<How> {
        How::ALL.into_iter().find(|h| h.name() == name)
    }
}

/// The session a client names as a new session's parent: a reported fact
/// the app cannot check (design 9, "Reported facts").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parent {
    /// The client's id of the parent session, of the same client.
    pub id: Vec<u8>,
    /// How the session was made from it.
    pub how: How,
}

/// A session's start, as a client's hook reports it (contract section
/// 10): its parent when the client names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    /// The session.
    pub session: SessionRef,
    /// The parent the client names, if any.
    pub parent: Option<Parent>,
}

/// What a capture setting applies to (contract section 11): a project's
/// hooks, by their client, or one chat's capture mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Applies {
    /// The project's hooks of this client: the capturer's scope.
    Project(Client),
    /// One chat, by its session.
    Chat(SessionRef),
}

/// The person turned capture on or off (contract section 11; design 6,
/// "Gaps are recorded"): an input the app records as a `setting`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switch {
    /// The project's hooks, or a chat.
    pub applies: Applies,
    /// On, or off.
    pub on: bool,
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
    /// The person turned capture on or off for the project's hooks or a
    /// chat (contract section 11).
    CaptureSwitched(Switch),
    /// A model called the capture card.
    CardCalled(Card),
    /// A chat rendered a capture card.
    CardShown(Shown),
    /// The person copied, reused or attached a record.
    ActTaken(Act),
    /// The model used a tool.
    ToolUsed(ToolUse),
    /// A model flagged a turn of its own session (contract section 9.2).
    TurnFlagged(Flag),
    /// The session started, with the parent the client names, if any
    /// (contract section 10).
    SessionStarted(Start),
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
            .field("prior", &self.prior)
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
