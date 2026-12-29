//! The capturer (contract section 4): each session's open turn, kept until
//! the next prompt, the session's end or the idle timeout closes it, then
//! written as one batch through the vault's idempotency lookup; each turn
//! already closed, whose later deliveries are written at once; the
//! adaptation events of section 8, in [`adapt`]; and the fold of the log,
//! kept as each batch lands, which gives a capture's grade at once.

mod adapt;
mod continuity;
mod gaps;
mod taint;

use std::collections::{BTreeMap, BTreeSet};

use pneuma_decide::{taint_sources, Shipped};
use pneuma_log::clock::format_millis;
use pneuma_match::{witness_equal, witness_normalise, Form};
use pneuma_place::PartKind;
use pneuma_profile::{seal, Content, Delivery, IdemParts, Kind, Record, RecordId, Timestamp};
use pneuma_state::{RecordView, State};
use pneuma_store::{Clock, Receipt};
use pneuma_vault::{
    BlobPlain, CaptureBatch, Entropy, IdemKey, Ledger, Vault, Written, SALT_LEN, WITNESS_LEN,
};
use zeroize::Zeroizing;

use crate::batch::{
    build_batch, CapturePath, Captured, ClosedTurn, Gap, Head, Lineage, NewPrompt, NotGiven,
    PromptRef, Ref, Reply,
};
use crate::body::encode_body;
use crate::error::CaptureError;
use crate::event::{
    Act, Card, Flag, HookEvent, Label, Origin, Parent, Paste, Prior, SessionRef, Shown, Start,
    Switch, ToolUse, Turn,
};
use crate::streams::{screen_streams, Stream};

pub use adapt::{Acted, CaptureRule};
use adapt::{CardSeen, Copies};
use gaps::{Met, Project};

/// A key's length in bytes: 32 lowercase hex.
pub const KEY_BYTES: usize = 16;

/// What closes a turn (contract section 4.7; foundation 3.3, "Turn close"
/// and "Late and out-of-order deliveries").
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CloseCause {
    /// The next prompt, or another event of a new turn id.
    NextPrompt,
    /// The session's end.
    SessionEnd,
    /// The idle timeout, a setting.
    IdleTimeout,
    /// A delivery for a turn already closed, written at once as its own
    /// capture.
    Late,
}

impl CloseCause {
    /// The four, in the order of the contract's table.
    pub const ALL: [CloseCause; 4] = [
        CloseCause::NextPrompt,
        CloseCause::SessionEnd,
        CloseCause::IdleTimeout,
        CloseCause::Late,
    ];

    /// The cause's name, as the contract writes it.
    pub fn name(self) -> &'static str {
        match self {
            CloseCause::NextPrompt => "next-prompt",
            CloseCause::SessionEnd => "session-end",
            CloseCause::IdleTimeout => "idle-timeout",
            CloseCause::Late => "late",
        }
    }

    /// The cause of this name.
    pub fn from_name(name: &str) -> Option<CloseCause> {
        CloseCause::ALL.into_iter().find(|c| c.name() == name)
    }

    /// Whether a delivery after a close by this cause is flagged `late`.
    fn flags_late(self) -> bool {
        matches!(self, CloseCause::SessionEnd | CloseCause::IdleTimeout)
    }
}

/// The capturer's settings (contract section 4.6 and reading 26): never a
/// rule input. They decide when a turn closes and who wrote an edit, never
/// what a batch counts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The idle timeout in milliseconds; none closes no turn by time.
    pub idle_ms: Option<u64>,
    /// The person's id, `human:<32 hex>`: the actor of their edits.
    pub person: Option<String>,
}

/// How a reply's version or copy arrived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    Stop,
    Edit,
    Display,
}

/// A stop, edit, display copy or tool use of a turn.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Arrival {
    Reply(By, Turn),
    Tool(ToolUse),
}

impl Arrival {
    fn turn(&self) -> &[u8] {
        match self {
            Arrival::Reply(_, t) => &t.turn,
            Arrival::Tool(u) => &u.turn,
        }
    }

    /// Whether `self` is a second delivery of `other`: a stop or an edit of
    /// one equal stop or edit, a tool use of one equal tool use. Display
    /// copies are kept, and the close keeps one per text (section 4.2), so
    /// a second delivery of one changes nothing there.
    fn repeats(&self, other: &Arrival) -> bool {
        match (self, other) {
            (Arrival::Reply(By::Display, _), _) | (_, Arrival::Reply(By::Display, _)) => false,
            (Arrival::Reply(_, a), Arrival::Reply(_, b)) => a == b,
            (Arrival::Tool(a), Arrival::Tool(b)) => a == b,
            _ => false,
        }
    }
}

/// A session's open turn: its prompt and what has arrived since, in
/// arrival order.
#[derive(Clone, Debug, Default)]
struct OpenTurn {
    prompt: Option<Turn>,
    arrivals: Vec<Arrival>,
}

impl OpenTurn {
    /// The client turn id of the open turn: its prompt's, else its first
    /// arrival's.
    fn turn_id(&self) -> Option<&[u8]> {
        match (&self.prompt, self.arrivals.first()) {
            (Some(p), _) => Some(&p.turn),
            (None, Some(a)) => Some(a.turn()),
            (None, None) => None,
        }
    }
}

/// What the keyed witness hash of a text's witness normalisation gives: two
/// texts share a text hash just when [`same_text`] holds, and no text is kept.
type TextHash = [u8; WITNESS_LEN];

/// What the capturer keeps of a closed turn (contract reading 28).
#[derive(Clone, Debug, Default)]
struct Seen {
    cause: Option<CloseCause>,
    prompt: Option<RecordId>,
    previous: Option<RecordId>,
    closing: Option<Turn>,
    carried: Option<RecordId>,
    versions: Vec<(RecordId, TextHash)>,
    copies: Vec<TextHash>,
    shown: BTreeSet<RecordId>,
    tools: Vec<ToolUse>,
}

/// What the capturer keeps of a session: its key, its turns' keys by the
/// client's turn id, its open turn, the record carried forward, a closing
/// prompt whose close the vault or the fold refused, when it was last
/// heard, its closed turns and the last of them, its capture cards
/// (contract section 8.3), whether its record is written (section 10),
/// and what section 11 keeps: what each turn's first events gave of the
/// turn before, the turn last met, the count of offs when it was met,
/// whether any event gave the turn before, and a chat's setting and
/// whether its capture is off.
#[derive(Clone, Debug)]
struct Session {
    key: String,
    recorded: bool,
    turns: BTreeMap<Vec<u8>, String>,
    open: OpenTurn,
    previous: Option<RecordId>,
    waiting: Option<Turn>,
    heard: Option<Timestamp>,
    seen: BTreeMap<Vec<u8>, Seen>,
    last: Option<Vec<u8>>,
    cards: Vec<CardSeen>,
    met: BTreeMap<Vec<u8>, Met>,
    newest: Option<Vec<u8>>,
    offs: u64,
    ids: bool,
    chat: Option<RecordId>,
    off: bool,
}

impl Session {
    /// A session met for the first time, with its key.
    fn new(key: String) -> Session {
        Session {
            key,
            recorded: false,
            turns: BTreeMap::new(),
            open: OpenTurn::default(),
            previous: None,
            waiting: None,
            heard: None,
            seen: BTreeMap::new(),
            last: None,
            cards: Vec::new(),
            met: BTreeMap::new(),
            newest: None,
            offs: 0,
            ids: false,
            chat: None,
            off: false,
        }
    }
}

/// A blob record of a batch being built: its fields, its plaintext and its
/// idempotency key.
struct Sealing {
    captured: Captured,
    plain: BlobPlain,
}

/// The capturer over one vault.
pub struct Capturer<'v, L: Ledger> {
    vault: &'v mut Vault<L>,
    shipped: &'static Shipped,
    taint: BTreeSet<String>,
    scope: String,
    entropy: Box<dyn Entropy>,
    clock: Box<dyn Clock>,
    settings: Settings,
    without: Option<CloseCause>,
    rule_off: Option<CaptureRule>,
    sessions: BTreeMap<SessionRef, Session>,
    copies: BTreeMap<TextHash, Copies>,
    acts: BTreeMap<(SessionRef, Vec<u8>), Vec<Receipt>>,
    follows: BTreeMap<String, Vec<Receipt>>,
    reads: BTreeMap<(SessionRef, TextHash), Vec<Receipt>>,
    flags: BTreeMap<(SessionRef, RecordId), Vec<Receipt>>,
    starts: BTreeMap<SessionRef, Option<Parent>>,
    switch: Project,
    state: State,
    folded: usize,
}

/// What a detached capturer keeps while its vault is lent elsewhere: all
/// of it but the vault.
pub struct Memory {
    shipped: &'static Shipped,
    taint: BTreeSet<String>,
    scope: String,
    entropy: Box<dyn Entropy>,
    clock: Box<dyn Clock>,
    settings: Settings,
    without: Option<CloseCause>,
    rule_off: Option<CaptureRule>,
    sessions: BTreeMap<SessionRef, Session>,
    copies: BTreeMap<TextHash, Copies>,
    acts: BTreeMap<(SessionRef, Vec<u8>), Vec<Receipt>>,
    follows: BTreeMap<String, Vec<Receipt>>,
    reads: BTreeMap<(SessionRef, TextHash), Vec<Receipt>>,
    flags: BTreeMap<(SessionRef, RecordId), Vec<Receipt>>,
    starts: BTreeMap<SessionRef, Option<Parent>>,
    switch: Project,
    state: State,
    folded: usize,
}

impl<'v, L: Ledger> Capturer<'v, L> {
    /// A capturer for the project whose scope key is `scope`, drawing its
    /// keys and salts from `entropy` and reading `clock` once per batch for
    /// the batch's `at`, with no settings. The fold starts from the vault's
    /// fact log.
    pub fn new(
        vault: &'v mut Vault<L>,
        shipped: &'static Shipped,
        scope: &str,
        entropy: Box<dyn Entropy>,
        clock: Box<dyn Clock>,
    ) -> Result<Capturer<'v, L>, CaptureError> {
        let taint = taint_sources(shipped.evidence.rule_set()).map_err(|_| CaptureError::Record)?;
        let mut capturer = Capturer {
            vault,
            shipped,
            taint,
            scope: scope.to_string(),
            entropy,
            clock,
            settings: Settings::default(),
            without: None,
            rule_off: None,
            sessions: BTreeMap::new(),
            copies: BTreeMap::new(),
            acts: BTreeMap::new(),
            follows: BTreeMap::new(),
            reads: BTreeMap::new(),
            flags: BTreeMap::new(),
            starts: BTreeMap::new(),
            switch: Project::default(),
            state: State::new(shipped),
            folded: 0,
        };
        capturer.fold()?;
        capturer.started();
        Ok(capturer)
    }

    /// Select the trial or original view. If the mode changes, rebuild
    /// from the vault before switching. Never expose a partially replayed
    /// view when the fold refuses an item.
    pub fn set_use_recount(&mut self, enabled: bool) -> Result<(), CaptureError> {
        if self.state.recounts_uses() != enabled {
            let mut replay = if enabled {
                State::recounting(self.shipped)
            } else {
                State::new(self.shipped)
            };
            for item in self.vault.facts().items() {
                replay
                    .apply(item)
                    .map_err(|r| CaptureError::from(r.error))?;
            }
            self.state = replay;
        }
        Ok(())
    }

    /// The capturer with these settings. `record` when the person's id is
    /// not `human:` and 32 lowercase hex.
    pub fn with_settings(mut self, settings: Settings) -> Result<Capturer<'v, L>, CaptureError> {
        if let Some(id) = &settings.person {
            let hex = id.strip_prefix("human:").unwrap_or_default();
            let lower = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
            if hex.len() != 32 || !hex.chars().all(lower) {
                return Err(CaptureError::Record);
            }
        }
        self.settings = settings;
        Ok(self)
    }

    /// The capturer with one close cause left out (foundation 2.5): the
    /// event that would close by it changes nothing. A removal test's seam.
    pub fn without(mut self, cause: CloseCause) -> Capturer<'v, L> {
        self.without = Some(cause);
        self
    }

    /// The capturer with one capture rule left out (contract section
    /// 8.7): a removal test's seam.
    pub fn without_rule(mut self, rule: CaptureRule) -> Capturer<'v, L> {
        self.rule_off = Some(rule);
        self
    }

    /// Give the vault back and keep the rest (contract reading 36): the
    /// sessions, the copy index and the fold, for [`Capturer::resume`].
    pub fn detach(self) -> Memory {
        Memory {
            shipped: self.shipped,
            taint: self.taint,
            scope: self.scope,
            entropy: self.entropy,
            clock: self.clock,
            settings: self.settings,
            without: self.without,
            rule_off: self.rule_off,
            sessions: self.sessions,
            copies: self.copies,
            acts: self.acts,
            follows: self.follows,
            reads: self.reads,
            flags: self.flags,
            starts: self.starts,
            switch: self.switch,
            state: self.state,
            folded: self.folded,
        }
    }

    /// A detached capturer over its vault again, its fold caught up with
    /// what the log gained meanwhile.
    pub fn resume(vault: &'v mut Vault<L>, m: Memory) -> Result<Capturer<'v, L>, CaptureError> {
        let mut c = Capturer {
            vault,
            shipped: m.shipped,
            taint: m.taint,
            scope: m.scope,
            entropy: m.entropy,
            clock: m.clock,
            settings: m.settings,
            without: m.without,
            rule_off: m.rule_off,
            sessions: m.sessions,
            copies: m.copies,
            acts: m.acts,
            follows: m.follows,
            reads: m.reads,
            flags: m.flags,
            starts: m.starts,
            switch: m.switch,
            state: m.state,
            folded: m.folded,
        };
        c.fold()?;
        c.forget_erased();
        Ok(c)
    }

    /// The person's act, as `on_event` takes it, with a withdrawal's
    /// matching copies still served (contract section 8.4, reading 58).
    pub fn on_act(&mut self, a: Act) -> Result<Acted, CaptureError> {
        self.act(a)
    }

    /// The vault, for reading.
    pub fn vault(&self) -> &Vault<L> {
        self.vault
    }

    /// The fold of the log, as of the last batch read.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// A graded record's view in the fold: its counts, grade and place.
    pub fn view(&self, id: &RecordId) -> Option<&RecordView> {
        self.state.record(id)
    }

    /// Take one hook event (contract section 4). An event that closes a
    /// turn, or a late delivery, writes its batch and returns the vault's
    /// `Written`; a tick returns the receipts of every batch it wrote; any
    /// other returns `Written::New` with no receipt. A refused event
    /// changes nothing. When the vault or the fold refused a close, its
    /// closing prompt waits: the session's next prompt, stop, edit, display
    /// copy, tool use or end first closes the open turn again with it, and
    /// is refused with that close's error if it is refused again (section
    /// 4.2). The event then returns that close's `Written`: whatever the
    /// event closes itself is the waiting prompt's turn, whose prompt that
    /// batch already holds, so it writes nothing new.
    pub fn on_event(&mut self, e: HookEvent) -> Result<Written, CaptureError> {
        // The adaptation events close no turn and settle no waiting prompt
        // (contract section 8).
        let e = match e {
            HookEvent::PasteReceived(p) => return self.paste(p),
            HookEvent::CaptureMode(s) => return self.mode(s),
            HookEvent::CaptureSwitched(x) => return self.switch(x),
            HookEvent::CardCalled(c) => return self.card(c),
            HookEvent::CardShown(x) => return self.shown(&x),
            HookEvent::ActTaken(a) => return self.act(a).map(|acted| acted.written),
            HookEvent::TurnFlagged(f) => return self.flag(f),
            HookEvent::SessionStarted(st) => return Ok(self.start(st)),
            other => other,
        };
        let read = match &e {
            HookEvent::ToolUsed(t) => Some(t.clone()),
            _ => None,
        };
        let s = match &e {
            HookEvent::Tick(now) => return self.tick(*now),
            HookEvent::ToolUsed(t) => {
                if !self.shipped.tool_kinds().contains(t.kind.name()) {
                    return Err(CaptureError::UnknownTool);
                }
                t.session.clone()
            }
            HookEvent::ReplyEdited(t) => {
                if self.settings.person.is_none() {
                    return Err(CaptureError::Record);
                }
                t.session.clone()
            }
            HookEvent::PromptSubmitted(t)
            | HookEvent::ReplyStopped(t)
            | HookEvent::ReplyDisplayed(t) => t.session.clone(),
            HookEvent::SessionEnded(s) | HookEvent::CaptureMode(s) => s.clone(),
            HookEvent::CaptureSwitched(Switch { .. }) => return Ok(nothing()),
            HookEvent::SessionStarted(Start { session, .. }) => session.clone(),
            HookEvent::PasteReceived(Paste { session, .. })
            | HookEvent::CardCalled(Card { session, .. })
            | HookEvent::CardShown(Shown { session, .. })
            | HookEvent::ActTaken(Act { session, .. })
            | HookEvent::TurnFlagged(Flag { session, .. }) => session.clone(),
        };
        // While the project's capture is off, a hook event of a turn writes
        // nothing and is not met; its turn is a gap (contract section 11).
        if self.dropped(&e) {
            return Ok(nothing());
        }
        let settled = self.settle(&s)?;
        let written = self.take(e)?;
        if let Some(session) = self.sessions.get_mut(&s) {
            session.heard = None;
        }
        let written = settled.unwrap_or(written);
        match read {
            // A tool of a taint source taints its session from here on
            // (contract section 9.1), after any turn its arrival closed.
            Some(t) => self.read_taint(&t, written),
            None => Ok(written),
        }
    }

    /// Close the session's open turn again with the prompt that waits, if
    /// one does.
    fn settle(&mut self, s: &SessionRef) -> Result<Option<Written>, CaptureError> {
        let waiting = self.sessions.get_mut(s).and_then(|x| x.waiting.take());
        match waiting {
            Some(p) => self.close_by(s, p).map(Some),
            None => Ok(None),
        }
    }

    /// Close the open turn by a prompt of another turn. When the vault or
    /// the fold refuses the close, the prompt waits for the next event of
    /// the session; any other refusal is the prompt's own, and drops it.
    fn close_by(&mut self, s: &SessionRef, p: Turn) -> Result<Written, CaptureError> {
        match self.close(s, Some(p.clone()), CloseCause::NextPrompt) {
            Err(e @ (CaptureError::Vault(_) | CaptureError::Fold(_))) => {
                self.session_mut(s).waiting = Some(p);
                Err(e)
            }
            other => other,
        }
    }

    fn take(&mut self, e: HookEvent) -> Result<Written, CaptureError> {
        match e {
            HookEvent::PromptSubmitted(p) => self.prompt(p),
            HookEvent::ReplyStopped(r) => self.route(Arrival::Reply(By::Stop, r)),
            HookEvent::ReplyEdited(r) => self.route(Arrival::Reply(By::Edit, r)),
            HookEvent::ReplyDisplayed(d) => self.route(Arrival::Reply(By::Display, d)),
            HookEvent::ToolUsed(t) => self.route(Arrival::Tool(t)),
            HookEvent::SessionEnded(s) => {
                if !self.sessions.contains_key(&s) || self.without == Some(CloseCause::SessionEnd) {
                    return Ok(nothing());
                }
                self.close(&s, None, CloseCause::SessionEnd)
            }
            HookEvent::PasteReceived(_)
            | HookEvent::CaptureMode(_)
            | HookEvent::CaptureSwitched(_)
            | HookEvent::CardCalled(_)
            | HookEvent::CardShown(_)
            | HookEvent::ActTaken(_)
            | HookEvent::TurnFlagged(_)
            | HookEvent::SessionStarted(_)
            | HookEvent::Tick(_) => Ok(nothing()),
        }
    }

    // -- 4.1 Events of a turn

    fn prompt(&mut self, p: Turn) -> Result<Written, CaptureError> {
        let s = p.session.clone();
        self.notice(&s, &p.turn, &p.prior)?;
        let session = self.session(&s);
        let open_id = session.open.turn_id().map(<[u8]>::to_vec);
        if open_id.as_deref() == Some(p.turn.as_slice()) {
            // The open turn's own prompt: kept if it had none, else a
            // second delivery, which changes nothing.
            let open = &mut self.session_mut(&s).open;
            if open.prompt.is_none() {
                open.prompt = Some(p);
            }
            return Ok(nothing());
        }
        if session
            .seen
            .get(&p.turn)
            .is_some_and(|seen| seen.prompt.is_none())
        {
            return self.late_prompt(&s, p);
        }
        if open_id.is_none() {
            self.opened_by(&s, Some(p));
            return Ok(nothing());
        }
        if self.without == Some(CloseCause::NextPrompt) {
            return Ok(nothing());
        }
        self.close_by(&s, p)
    }

    /// A stop, edit, display copy or tool use: of the open turn, of a turn
    /// already closed (a late delivery), or of a new turn id, which closes
    /// the open turn as a prompt would, with no closing prompt.
    fn route(&mut self, a: Arrival) -> Result<Written, CaptureError> {
        let (s, tid, prior) = match &a {
            Arrival::Reply(_, t) => (t.session.clone(), t.turn.clone(), t.prior.clone()),
            Arrival::Tool(u) => (u.session.clone(), u.turn.clone(), Prior::NotGiven),
        };
        self.notice(&s, &tid, &prior)?;
        let session = self.session(&s);
        let open_id = session.open.turn_id().map(<[u8]>::to_vec);
        if open_id.as_deref() != Some(tid.as_slice()) && session.seen.contains_key(&tid) {
            return self.late(&s, &tid, a);
        }
        if open_id.is_some_and(|id| id != tid) {
            if self.without == Some(CloseCause::NextPrompt) {
                return Ok(nothing());
            }
            let written = self.close(&s, None, CloseCause::NextPrompt)?;
            self.arrive(&s, a);
            return Ok(written);
        }
        self.arrive(&s, a);
        Ok(nothing())
    }

    /// An arrival of the open turn: a second delivery changes nothing.
    fn arrive(&mut self, s: &SessionRef, a: Arrival) {
        let open = &mut self.session_mut(s).open;
        if !open.arrivals.iter().any(|x| a.repeats(x)) {
            open.arrivals.push(a);
        }
    }

    /// A prompt opens the next turn; the last turn closed, when it has no
    /// reply, keeps it as its closing prompt. When that turn was closed by
    /// a prompt, this is that prompt.
    fn opened_by(&mut self, s: &SessionRef, p: Option<Turn>) {
        let session = self.session_mut(s);
        let last = session.last.clone();
        if let (Some(p), Some(seen)) = (&p, last.and_then(|l| session.seen.get_mut(&l))) {
            if seen.carried.is_none() {
                seen.closing = Some(p.clone());
            }
        }
        session.open = OpenTurn {
            prompt: p,
            arrivals: Vec::new(),
        };
    }

    /// Mint the session's key and the turn's key, each the first time the
    /// capturer meets them, in that order.
    fn meet(&mut self, s: &SessionRef, turn: &[u8]) -> Result<(), CaptureError> {
        if !self.sessions.contains_key(s) {
            let key = self.draw_key()?;
            self.sessions.insert(s.clone(), Session::new(key));
        }
        if !self.session(s).turns.contains_key(turn) {
            let key = self.draw_key()?;
            self.session_mut(s).turns.insert(turn.to_vec(), key);
        }
        Ok(())
    }

    fn session(&self, s: &SessionRef) -> &Session {
        // Every caller met the session first.
        self.sessions
            .get(s)
            .unwrap_or_else(|| unreachable!("a session is met before it is read"))
    }

    fn session_mut(&mut self, s: &SessionRef) -> &mut Session {
        self.sessions
            .get_mut(s)
            .unwrap_or_else(|| unreachable!("a session is met before it is changed"))
    }

    fn draw_key(&mut self) -> Result<String, CaptureError> {
        let mut bytes = [0; KEY_BYTES];
        self.entropy.fill(&mut bytes)?;
        Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    // -- 4.2 Closing a turn

    /// Close the session's open turn (contract section 4.2), by `closing`
    /// or, with none, by another event of a new turn id, the session's end
    /// or the idle timeout. The session changes only once the batch is
    /// written or found held.
    fn close(
        &mut self,
        s: &SessionRef,
        closing: Option<Turn>,
        cause: CloseCause,
    ) -> Result<Written, CaptureError> {
        self.close_with_returns(s, closing, cause, &[])
    }

    /// Close a zero-timeout bridge turn with the application's own return set.
    /// A receipt is valid only for this open prompt and one stopped reply.
    /// Other capture paths retain the ordinary close behaviour.
    pub fn finish_returned(
        &mut self,
        s: &SessionRef,
        turn: &[u8],
        returned: &[(RecordId, String)],
    ) -> Result<Written, CaptureError> {
        let session = self.sessions.get(s).ok_or(CaptureError::Record)?;
        if self.settings.idle_ms != Some(0)
            || self.without == Some(CloseCause::IdleTimeout)
            || session.waiting.is_some()
            || session.open.prompt.as_ref().is_none_or(|p| p.turn != turn)
            || !matches!(&session.open.arrivals[..], [Arrival::Reply(By::Stop, r)] if r.turn == turn)
        {
            return Err(CaptureError::Record);
        }
        self.close_with_returns(s, None, CloseCause::IdleTimeout, returned)
    }

    fn close_with_returns(
        &mut self,
        s: &SessionRef,
        closing: Option<Turn>,
        cause: CloseCause,
        returned: &[(RecordId, String)],
    ) -> Result<Written, CaptureError> {
        let session = self.session(s);
        let open = session.open.clone();
        let Some(tid) = open.turn_id().map(<[u8]>::to_vec) else {
            self.opened_by(s, closing);
            return Ok(nothing());
        };
        let seen = session.seen.get(&tid).cloned().unwrap_or_default();
        // The versions are the stops and edits; with none, the display
        // copies, one per text after the witness normalisation.
        let mut displays: Vec<(usize, &Turn, TextHash)> = Vec::new();
        for (n, a) in open.arrivals.iter().enumerate() {
            if let Arrival::Reply(By::Display, d) = a {
                let p = self.text_hash(&d.bytes);
                if !displays.iter().any(|x| x.2 == p) {
                    displays.push((n, d, p));
                }
            }
        }
        let stops: Vec<(usize, &Turn, bool)> = open
            .arrivals
            .iter()
            .enumerate()
            .filter_map(|(n, a)| match a {
                Arrival::Reply(By::Stop, t) => Some((n, t, false)),
                Arrival::Reply(By::Edit, t) => Some((n, t, true)),
                _ => None,
            })
            .collect();
        let (versions, copies, path) = if stops.is_empty() {
            let versions = displays.iter().map(|&(n, d, _)| (n, d, false)).collect();
            (versions, Vec::new(), CapturePath::DisplayHook)
        } else {
            (stops, displays, CapturePath::HookStop)
        };
        let at: Vec<usize> = versions.iter().map(|v| v.0).collect();
        let (tools, left) = tools_of(&open.arrivals, &at);
        let prompt_key = open
            .prompt
            .as_ref()
            .map(|p| self.prompt_key(p))
            .transpose()?;
        if versions.is_empty() {
            return self.close_alone(s, tid, seen, &open, prompt_key, closing, cause, left);
        }
        let keys = versions
            .iter()
            .map(|v| self.turn_key(v.1, path))
            .collect::<Result<Vec<IdemKey>, CaptureError>>()?;
        let held: Vec<Option<RecordId>> = keys.iter().map(|k| self.vault.holder(k)).collect();
        let hashes: Vec<TextHash> = versions
            .iter()
            .map(|v| self.text_hash(&v.1.bytes))
            .collect();
        // Display copies: each one equal to a version is its witness, the
        // last such version to arrive before it, else the first after it;
        // the others are kept as their own captures.
        let mut shown = Vec::new();
        let mut kept: Vec<(&Turn, TextHash)> = Vec::new();
        for &(n, d, p) in &copies {
            let equal: Vec<usize> = (0..versions.len()).filter(|&i| hashes[i] == p).collect();
            let before = equal.iter().rev().find(|&&i| versions[i].0 < n);
            match (before, equal.first()) {
                (Some(&i), _) | (None, Some(&i)) => shown.push(i),
                (None, None) => kept.push((d, p)),
            }
        }
        let mut new_copies = Vec::new();
        for &(d, _) in &kept {
            let key = self.turn_key(d, CapturePath::DisplayHook)?;
            if self.vault.holder(&key).is_none() {
                new_copies.push((d, key));
            }
        }
        let carried = versions.len() - 1;
        let kept_hashes: Vec<TextHash> = kept.iter().map(|k| k.1).collect();
        if new_copies.is_empty() {
            if let Some(ids) = held.iter().cloned().collect::<Option<Vec<RecordId>>>() {
                let receipts = self
                    .vault
                    .lookup(&[keys[carried]])?
                    .ok_or(CaptureError::Vault("store"))?;
                let witnessed = shown.iter().map(|&i| ids[i].clone()).collect();
                let closed = Closed {
                    open_prompt: open.prompt.as_ref(),
                    ids,
                    hashes,
                    kept: kept_hashes,
                    shown: witnessed,
                };
                self.closed_turn(s, tid, seen, cause, closed, closing)?;
                return Ok(self.already(&keys[carried], receipts));
            }
        }
        let mut sealing = Vec::new();
        let prompt = self
            .new_prompt(open.prompt.as_ref(), prompt_key, false)?
            .map(|p| p.into_ref(&mut sealing));
        let mut index: BTreeMap<usize, usize> = BTreeMap::new();
        let mut new = Vec::new();
        for (i, v) in versions.iter().enumerate() {
            if held[i].is_none() {
                index.insert(i, new.len());
                let person = v.2.then(|| self.settings.person.clone()).flatten();
                let reply = self.new_reply(
                    s,
                    v.1,
                    path,
                    &tools[i],
                    keys[i],
                    person,
                    false,
                    &mut sealing,
                )?;
                new.push(reply);
            }
        }
        let refer = |i: usize| match (index.get(&i), &held[i]) {
            (Some(&n), _) => Ref::In(n),
            (None, Some(id)) => Ref::Held(id.clone()),
            (None, None) => unreachable!("a version is new or held"),
        };
        let mut witnesses = Vec::new();
        let mut earlier: Vec<(Ref, TextHash)> = seen
            .versions
            .iter()
            .map(|(id, p)| (Ref::Held(id.clone()), *p))
            .collect();
        // A new version joins the latest equal paste no capture matched
        // before it, here or earlier in the batch (section 8.2).
        let mut joined = Vec::new();
        let mut fresh = BTreeSet::new();
        for (i, &p) in hashes.iter().enumerate() {
            if index.contains_key(&i) {
                if shown.contains(&i) {
                    witnesses.push((refer(i), refer(i)));
                }
                if let Some((twin, _)) = earlier.iter().find(|e| e.1 == p) {
                    witnesses.push((refer(i), twin.clone()));
                }
                if let Some(paste) = self.paste_of(&p, &fresh) {
                    witnesses.push((refer(i), Ref::Held(paste.clone())));
                    joined.push(paste);
                }
                fresh.insert(p);
            }
            earlier.push((refer(i), p));
        }
        let mut copy_replies = Vec::new();
        for (d, key) in new_copies {
            let copy = self.new_reply(
                s,
                d,
                CapturePath::DisplayHook,
                &[],
                key,
                None,
                false,
                &mut sealing,
            )?;
            copy_replies.push(copy);
        }
        let closing_ref = match &closing {
            Some(c) if index.contains_key(&carried) => {
                let key = self.prompt_key(c)?;
                self.new_prompt(Some(c), Some(key), false)?
                    .map(|p| p.into_ref(&mut sealing))
            }
            _ => None,
        };
        let previous = self.session(s).previous.clone();
        let gap = self.gap_of(s, &tid);
        let t = self.hooked(
            s,
            Batch {
                prompt,
                versions: new,
                copies: copy_replies,
                witnesses,
                carried: Some(refer(carried)),
                previous,
                closing: closing_ref,
                gap,
            },
        )?;
        let mut records = build_batch(&t, self.shipped)?;
        let written_ids = turn_ids(&records)?;
        if let ([reply], [version]) = (&written_ids[..], &t.versions[..]) {
            if !returned.is_empty() {
                if let Some(body) = sealing.iter().find(|b| b.captured == version.captured) {
                    records.extend(crate::verified::checks(
                        self,
                        &t,
                        reply,
                        &body.plain.bytes,
                        returned,
                    ));
                }
            }
        }
        let written = self.write_turn(s, &t, records, sealing)?;
        let ids: Vec<RecordId> = (0..versions.len())
            .map(|i| match (&held[i], index.get(&i)) {
                (Some(id), _) => id.clone(),
                (None, Some(&n)) => written_ids[n].clone(),
                (None, None) => unreachable!("a version is new or held"),
            })
            .collect();
        for &i in index.keys() {
            self.captured(hashes[i], &ids[i]);
        }
        let witnessed = shown.iter().map(|&i| ids[i].clone()).collect();
        let closed = Closed {
            open_prompt: open.prompt.as_ref(),
            ids,
            hashes,
            kept: kept_hashes,
            shown: witnessed,
        };
        self.closed_turn(s, tid, seen, cause, closed, closing)?;
        self.followed(written, &joined)
    }

    /// A turn with no reply: its prompt alone, if new, else nothing
    /// (reading 18). Its tool uses wait with it for a late reply.
    #[allow(clippy::too_many_arguments)]
    fn close_alone(
        &mut self,
        s: &SessionRef,
        tid: Vec<u8>,
        mut seen: Seen,
        open: &OpenTurn,
        prompt_key: Option<IdemKey>,
        closing: Option<Turn>,
        cause: CloseCause,
        left: Vec<ToolUse>,
    ) -> Result<Written, CaptureError> {
        let mut out = nothing();
        let mut prompt = seen.prompt.clone();
        if let Some(key) = prompt_key {
            if let Some(id) = self.vault.holder(&key) {
                prompt = Some(id);
                out = self.already(
                    &key,
                    self.vault
                        .lookup(&[key])?
                        .ok_or(CaptureError::Vault("store"))?,
                );
            } else {
                let mut sealing = Vec::new();
                let p = self
                    .new_prompt(open.prompt.as_ref(), Some(key), false)?
                    .map(|p| p.into_ref(&mut sealing));
                let previous = self.session(s).previous.clone();
                let mut batch = Batch::of_prompt(p, previous);
                batch.gap = self.gap_of(s, &tid);
                let t = self.hooked(s, batch)?;
                let records = build_batch(&t, self.shipped)?;
                prompt = prompt_id(&records)?;
                out = self.write_turn(s, &t, records, sealing)?;
            }
        }
        let session = self.session_mut(s);
        seen.cause = Some(cause);
        seen.prompt = prompt;
        seen.previous = session.previous.clone();
        seen.closing.clone_from(&closing);
        seen.tools.extend(left);
        session.seen.insert(tid.clone(), seen);
        session.last = Some(tid);
        self.opened_by(s, closing);
        Ok(out)
    }

    /// After a close with a reply: what the capturer keeps of the turn,
    /// and the version carried forward.
    fn closed_turn(
        &mut self,
        s: &SessionRef,
        tid: Vec<u8>,
        mut seen: Seen,
        cause: CloseCause,
        closed: Closed<'_>,
        closing: Option<Turn>,
    ) -> Result<(), CaptureError> {
        let mut prompt = seen.prompt.clone();
        if let Some(p) = closed.open_prompt {
            let key = self.prompt_key(p)?;
            if let Some(id) = self.vault.holder(&key) {
                prompt = Some(id);
            }
        }
        // A turn closed again lists its held versions again: a repeat
        // changes no lookup, which finds by text hash.
        seen.versions
            .extend(closed.ids.iter().cloned().zip(closed.hashes));
        seen.copies.extend(closed.kept);
        seen.shown.extend(closed.shown);
        let carried = closed.ids.last().cloned();
        let session = self.session_mut(s);
        seen.cause = Some(cause);
        seen.prompt = prompt;
        seen.previous = session.previous.clone();
        seen.closing = None;
        seen.carried.clone_from(&carried);
        seen.tools.clear();
        session.seen.insert(tid.clone(), seen);
        session.last = Some(tid);
        session.previous = carried;
        self.opened_by(s, closing);
        Ok(())
    }

    // -- 4.5 Late deliveries

    /// A prompt for a turn already closed that has no prompt: written alone
    /// at once, flagged late when the session's end or the idle timeout
    /// closed the turn.
    fn late_prompt(&mut self, s: &SessionRef, p: Turn) -> Result<Written, CaptureError> {
        if self.without == Some(CloseCause::Late) {
            return Ok(nothing());
        }
        let mut seen = self.session(s).seen[&p.turn].clone();
        let late = seen.cause.is_some_and(CloseCause::flags_late);
        let key = self.prompt_key(&p)?;
        let written = if let Some(id) = self.vault.holder(&key) {
            seen.prompt = Some(id);
            self.already(
                &key,
                self.vault
                    .lookup(&[key])?
                    .ok_or(CaptureError::Vault("store"))?,
            )
        } else {
            let mut sealing = Vec::new();
            let prompt = self
                .new_prompt(Some(&p), Some(key), late)?
                .map(|x| x.into_ref(&mut sealing));
            let t = self.hooked(s, Batch::of_prompt(prompt, seen.previous.clone()))?;
            let records = build_batch(&t, self.shipped)?;
            seen.prompt = first_id(&records)?;
            self.write_turn(s, &t, records, sealing)?
        };
        self.session_mut(s).seen.insert(p.turn, seen);
        Ok(written)
    }

    /// A stop, edit, display copy or tool use for a turn already closed:
    /// written at once as its own capture, never into the batch that closed
    /// the turn (contract section 4.5).
    fn late(&mut self, s: &SessionRef, tid: &[u8], a: Arrival) -> Result<Written, CaptureError> {
        if self.without == Some(CloseCause::Late) {
            return Ok(nothing());
        }
        let mut seen = self.session(s).seen[tid].clone();
        let late = seen.cause.is_some_and(CloseCause::flags_late);
        let (by, t) = match a {
            Arrival::Tool(u) => {
                if !seen.tools.contains(&u) {
                    seen.tools.push(u);
                }
                self.session_mut(s).seen.insert(tid.to_vec(), seen);
                return Ok(nothing());
            }
            Arrival::Reply(by, t) => (by, t),
        };
        let path = match by {
            By::Display => CapturePath::DisplayHook,
            By::Stop | By::Edit => CapturePath::HookStop,
        };
        let key = self.turn_key(&t, path)?;
        if let Some(receipts) = self.vault.lookup(&[key])? {
            return Ok(self.already(&key, receipts));
        }
        let p = self.text_hash(&t.bytes);
        let prompt = seen.prompt.clone().map(PromptRef::Held);
        let previous = seen.previous.clone();
        let mut sealing = Vec::new();
        let written = match (by, seen.carried.clone()) {
            (By::Display, Some(carried)) => {
                if let Some((twin, _)) = seen.versions.iter().rev().find(|v| v.1 == p) {
                    if seen.shown.contains(twin) {
                        return Ok(nothing());
                    }
                    let twin = twin.clone();
                    let mut batch = Batch::of_prompt(None, previous);
                    batch.witnesses = vec![(Ref::Held(twin.clone()), Ref::Held(twin.clone()))];
                    let t = self.closed(s, batch)?;
                    let written = self.write_records(build_batch(&t, self.shipped)?, sealing)?;
                    seen.shown.insert(twin);
                    written
                } else {
                    if seen.copies.contains(&p) {
                        return Ok(nothing());
                    }
                    let path = CapturePath::DisplayHook;
                    let copy = self.new_reply(s, &t, path, &[], key, None, late, &mut sealing)?;
                    let mut batch = Batch::of_prompt(prompt, previous);
                    batch.copies = vec![copy];
                    batch.carried = Some(Ref::Held(carried));
                    let t = self.hooked(s, batch)?;
                    let written =
                        self.write_turn(s, &t, build_batch(&t, self.shipped)?, sealing)?;
                    seen.copies.push(p);
                    written
                }
            }
            _ => {
                // A reply: the turn's first, which its closing prompt
                // follows, or a sibling of the reply written before.
                let first = seen.carried.is_none();
                let person = (by == By::Edit)
                    .then(|| self.settings.person.clone())
                    .flatten();
                let tools = seen.tools.clone();
                let reply = self.new_reply(s, &t, path, &tools, key, person, late, &mut sealing)?;
                let twin = seen.versions.iter().find(|v| v.1 == p).map(|v| v.0.clone());
                let paste = self.paste_of(&p, &BTreeSet::new());
                let closing = match &seen.closing {
                    Some(c) if first => {
                        let key = self.prompt_key(c)?;
                        self.new_prompt(Some(c), Some(key), false)?
                            .map(|x| x.into_ref(&mut sealing))
                    }
                    _ => None,
                };
                let mut batch = Batch::of_prompt(prompt, previous);
                batch.versions = vec![reply];
                batch.witnesses = twin
                    .into_iter()
                    .chain(paste.clone())
                    .map(|id| (Ref::In(0), Ref::Held(id)))
                    .collect();
                batch.carried = Some(Ref::In(0));
                batch.closing = closing;
                let t = self.hooked(s, batch)?;
                let records = build_batch(&t, self.shipped)?;
                let rid = turn_ids(&records)?
                    .into_iter()
                    .next()
                    .ok_or(CaptureError::Record)?;
                let written = self.write_turn(s, &t, records, sealing)?;
                self.captured(p, &rid);
                seen.versions.push((rid.clone(), p));
                seen.tools.clear();
                if first {
                    seen.carried = Some(rid.clone());
                    seen.closing = None;
                    let session = self.session_mut(s);
                    if session.last.as_deref() == Some(tid) {
                        session.previous = Some(rid);
                    }
                }
                self.session_mut(s).seen.insert(tid.to_vec(), seen);
                return self.followed(written, &Vec::from_iter(paste));
            }
        };
        self.session_mut(s).seen.insert(tid.to_vec(), seen);
        Ok(written)
    }

    // -- 4.6 The idle timeout

    /// Time passed (contract section 4.6). The first tick after a
    /// session's last event marks when it was last heard; a session whose
    /// open turn was last heard the idle timeout or more before `now` is
    /// closed by it, in session order, a waiting closing prompt first.
    /// Gives the receipts of every batch written or found held: `New` when
    /// any was written.
    fn tick(&mut self, now: Timestamp) -> Result<Written, CaptureError> {
        let mut receipts = Vec::new();
        let mut new = false;
        let refs: Vec<SessionRef> = self.sessions.keys().cloned().collect();
        for s in refs {
            let session = self.session_mut(&s);
            let heard = *session.heard.get_or_insert(now);
            let open = session.open.turn_id().is_some() || session.waiting.is_some();
            let Some(idle) = self.settings.idle_ms else {
                continue;
            };
            if self.without == Some(CloseCause::IdleTimeout)
                || !open
                || elapsed_ms(heard, now) < i128::from(idle)
            {
                continue;
            }
            let settled = self.settle(&s)?;
            let closed = self.close(&s, None, CloseCause::IdleTimeout)?;
            for w in settled.into_iter().chain([closed]) {
                new |= matches!(&w, Written::New(r) if !r.is_empty());
                receipts.extend(w.into_receipts());
            }
        }
        Ok(match new || receipts.is_empty() {
            true => Written::New(receipts),
            false => Written::Already(receipts),
        })
    }

    // -- 4.3 Keys and hashes

    /// A prompt's key: by the client's event id, else its turn id.
    fn prompt_key(&self, p: &Turn) -> Result<IdemKey, CaptureError> {
        let prompt = p.event.as_deref().unwrap_or(&p.turn);
        Ok(self.vault.idem_key(&IdemParts::Prompt {
            client: p.session.client.name(),
            session: &p.session.id,
            prompt,
        })?)
    }

    /// A reply's key: by the client's event id, else the keyed witness
    /// hash of its bytes before the screen.
    fn turn_key(&self, r: &Turn, path: CapturePath) -> Result<IdemKey, CaptureError> {
        let witness = self.vault.witness_hash(&r.bytes);
        let delivery = match &r.event {
            Some(id) => Delivery::Event(id),
            None => Delivery::Witness(&witness),
        };
        Ok(self.vault.idem_key(&IdemParts::Turn {
            client: r.session.client.name(),
            session: &r.session.id,
            turn: &r.turn,
            path: path.name(),
            delivery,
        })?)
    }

    /// What the capturer keeps of a reply's text to compare it later: the
    /// keyed witness hash of its witness normalisation, tagged `u`, or of
    /// its bytes, tagged `b`, when they are not UTF-8 (contract reading 28).
    fn text_hash(&self, bytes: &[u8]) -> TextHash {
        match std::str::from_utf8(bytes) {
            Ok(text) => self
                .vault
                .witness_hash(&[b"u", witness_normalise(text).as_bytes()].concat()),
            Err(_) => self.vault.witness_hash(&[b"b", bytes].concat()),
        }
    }

    // -- Sealing

    /// A prompt for the batch: held, by the record its key names, or new,
    /// screened and keyed with a fresh key and salt.
    fn new_prompt(
        &mut self,
        p: Option<&Turn>,
        key: Option<IdemKey>,
        late: bool,
    ) -> Result<Option<PromptPlan>, CaptureError> {
        let (Some(p), Some(key)) = (p, key) else {
            return Ok(None);
        };
        if let Some(id) = self.vault.holder(&key) {
            return Ok(Some(PromptPlan::Held(id)));
        }
        let mut sealing = self.sealing(&p.session, p, &[text(&p.bytes)], key)?;
        sealing.captured.late = late;
        // Without the rule, an automated prompt is written as the
        // person's (contract section 8.1).
        let origin = match self.rule_off {
            Some(CaptureRule::Automated) => Origin::Person,
            _ => p.origin,
        };
        Ok(Some(PromptPlan::New(Box::new(sealing), origin)))
    }

    #[allow(clippy::too_many_arguments)]
    fn new_reply(
        &mut self,
        s: &SessionRef,
        r: &Turn,
        path: CapturePath,
        tools: &[ToolUse],
        key: IdemKey,
        person: Option<String>,
        late: bool,
        out: &mut Vec<Sealing>,
    ) -> Result<Reply, CaptureError> {
        let mut streams = vec![text(&r.bytes)];
        for t in tools {
            streams.push(Stream {
                kind: PartKind::ToolUse,
                form: t.input.form,
                bytes: &t.input.bytes,
            });
            streams.push(Stream {
                kind: PartKind::ToolResult,
                form: t.output.form,
                bytes: &t.output.bytes,
            });
        }
        let parts = streams.iter().map(|st| st.kind).collect();
        let mut sealing = self.sealing(s, r, &streams, key)?;
        sealing.captured.late = late;
        let captured = sealing.captured.clone();
        out.push(sealing);
        Ok(Reply {
            captured,
            path,
            parts,
            person,
        })
    }

    /// Screen a turn's streams and seal them under the session's key for
    /// its turn id, with the turn's provenance items.
    fn sealing(
        &mut self,
        s: &SessionRef,
        t: &Turn,
        streams: &[Stream<'_>],
        key: IdemKey,
    ) -> Result<Sealing, CaptureError> {
        let turn = self
            .session(s)
            .turns
            .get(&t.turn)
            .cloned()
            .unwrap_or_else(|| unreachable!("a turn is met before it is sealed"));
        self.seal_streams(&t.bytes, streams, key, turn, t.labels.clone())
    }

    /// Screen a record's streams, then draw its key and salt and build its
    /// plaintext: the salt, the keyed witness hash of its own bytes before
    /// the screen, its idempotency key and its stored parts. `turn` is its
    /// turn key and `labels` its provenance items.
    fn seal_streams(
        &mut self,
        bytes: &[u8],
        streams: &[Stream<'_>],
        key: IdemKey,
        turn: String,
        labels: BTreeSet<Label>,
    ) -> Result<Sealing, CaptureError> {
        let (parts, screen) = screen_streams(streams);
        let body = Zeroizing::new(encode_body(&parts)?);
        let own = self.draw_key()?;
        let mut salt = [0; SALT_LEN];
        self.entropy.fill(&mut salt)?;
        let plain = BlobPlain {
            salt,
            witness: self.vault.witness_hash(bytes),
            idem: vec![key],
            bytes: body,
        };
        Ok(Sealing {
            captured: Captured {
                key: own,
                hash: plain.content_hash()?,
                turn,
                labels,
                screen,
                late: false,
            },
            plain,
        })
    }

    /// The closed turn a batch is built from: the session's client, scope
    /// and key, one clock reading and the fact log's head.
    fn closed(&mut self, s: &SessionRef, b: Batch) -> Result<ClosedTurn, CaptureError> {
        let head = self
            .vault
            .facts()
            .items()
            .last()
            .map(|item| Head {
                seq: item.seq,
                received_at: item.received_at,
            })
            .ok_or(CaptureError::Vault("store"))?;
        let session = self.session(s);
        Ok(ClosedTurn {
            client: s.client,
            scope: self.scope.clone(),
            session: session.key.clone(),
            at: format_millis(self.clock.now()),
            head,
            prompt: b.prompt,
            versions: b.versions,
            copies: b.copies,
            witnesses: b.witnesses,
            carried: b.carried,
            previous: b.previous,
            closing: b.closing,
            lineage: None,
            gap: b.gap,
        })
    }

    /// The closed turn of a hook capture: with the session's record when
    /// the batch writes the session's first hook capture (contract section
    /// 10).
    fn hooked(&mut self, s: &SessionRef, b: Batch) -> Result<ClosedTurn, CaptureError> {
        let mut t = self.closed(s, b)?;
        let new = matches!(t.prompt, Some(PromptRef::New(_)))
            || !t.versions.is_empty()
            || !t.copies.is_empty();
        if new && !self.session(s).recorded {
            t.lineage = Some(self.lineage_of(s));
        }
        Ok(t)
    }

    /// A hook capture's batch written: the session's record with it, when
    /// the batch holds one.
    fn write_turn(
        &mut self,
        s: &SessionRef,
        t: &ClosedTurn,
        records: Vec<Record>,
        sealing: Vec<Sealing>,
    ) -> Result<Written, CaptureError> {
        let written = self.write_records(records, sealing)?;
        if t.lineage.is_some() {
            self.session_mut(s).recorded = true;
        }
        Ok(written)
    }

    // -- 10. Session lineage

    /// A session's start (contract section 10): the parent its client
    /// names, kept until the session's first hook capture writes it. The
    /// first start of a session decides; a later one changes nothing.
    fn start(&mut self, st: Start) -> Written {
        self.starts.entry(st.session).or_insert(st.parent);
        nothing()
    }

    /// The session's record: the relation its start reported, and the
    /// parent's key when the capturer wrote that session's record before.
    /// A parent is treated as not given, with the reason, when the chain of
    /// parents the starts report comes back to a session it passed, or when
    /// the capturer wrote no record of it, the session itself among them.
    fn lineage_of(&self, s: &SessionRef) -> Lineage {
        let named = match self.rule_off {
            Some(CaptureRule::Parent) => None,
            _ => self.starts.get(s).cloned().flatten(),
        };
        let gaps = self.session(s).ids;
        let Some(first) = named else {
            return Lineage {
                how: None,
                parent: None,
                why_not: None,
                gaps,
            };
        };
        let of = |p: &Parent| SessionRef {
            client: s.client,
            id: p.id.clone(),
        };
        let mut passed = BTreeSet::from([s.clone()]);
        let mut next = Some(first.clone());
        while let Some(p) = next {
            let r = of(&p);
            if !passed.insert(r.clone()) {
                return Lineage {
                    how: Some(first.how),
                    parent: None,
                    why_not: Some(NotGiven::Loop),
                    gaps,
                };
            }
            next = self.starts.get(&r).cloned().flatten();
        }
        match self.sessions.get(&of(&first)).filter(|x| x.recorded) {
            Some(parent) => Lineage {
                how: Some(first.how),
                parent: Some(parent.key.clone()),
                why_not: None,
                gaps,
            },
            None => Lineage {
                how: Some(first.how),
                parent: None,
                why_not: Some(NotGiven::NeverCaptured),
                gaps,
            },
        }
    }

    /// Seal each blob record's plaintext for its record, write the batch,
    /// then fold what the log gained.
    fn write_records(
        &mut self,
        records: Vec<Record>,
        sealing: Vec<Sealing>,
    ) -> Result<Written, CaptureError> {
        let mut blobs = Vec::new();
        for record in &records {
            let Content::Blob { hash } = &record.content else {
                continue;
            };
            let plain = sealing
                .iter()
                .find(|s| &s.captured.hash == hash)
                .map(|s| &s.plain)
                .ok_or(CaptureError::Record)?;
            let (id, _) = seal(record).map_err(|_| CaptureError::Record)?;
            let blob = self.vault.seal_blob(plain, &id)?;
            blobs.push((id, blob));
        }
        let written = self.vault.write_capture(&CaptureBatch { blobs, records })?;
        self.fold()?;
        Ok(written)
    }

    /// Fold every item of the vault's fact log not yet folded, at its own
    /// seq: the fold takes the gaps CER's own lines leave (contract
    /// reading 30).
    fn fold(&mut self) -> Result<(), CaptureError> {
        let items = self.vault.facts().items();
        for (n, item) in items.iter().enumerate().skip(self.folded) {
            self.state
                .apply(item)
                .map_err(|r| CaptureError::from(r.error))?;
            self.switch.read(&self.scope, item);
            self.folded = n + 1;
        }
        Ok(())
    }
}

/// What a batch holds beside the session's fields: [`ClosedTurn`]'s parts.
struct Batch {
    prompt: Option<PromptRef>,
    versions: Vec<Reply>,
    copies: Vec<Reply>,
    witnesses: Vec<(Ref, Ref)>,
    carried: Option<Ref>,
    previous: Option<RecordId>,
    closing: Option<PromptRef>,
    gap: Option<Gap>,
}

impl Batch {
    /// A batch of a prompt, if any, alone.
    fn of_prompt(prompt: Option<PromptRef>, previous: Option<RecordId>) -> Batch {
        Batch {
            prompt,
            versions: Vec::new(),
            copies: Vec::new(),
            witnesses: Vec::new(),
            carried: None,
            previous,
            closing: None,
            gap: None,
        }
    }
}

/// What a close with a reply leaves the capturer to keep: the open turn's
/// prompt, each version's id and text hash, the kept copies' hashes and the
/// versions a display copy witnessed.
struct Closed<'a> {
    open_prompt: Option<&'a Turn>,
    ids: Vec<RecordId>,
    hashes: Vec<TextHash>,
    kept: Vec<TextHash>,
    shown: Vec<RecordId>,
}

/// A prompt planned for a batch, before its records are built.
enum PromptPlan {
    Held(RecordId),
    New(Box<Sealing>, Origin),
}

impl PromptPlan {
    fn into_ref(self, out: &mut Vec<Sealing>) -> PromptRef {
        match self {
            PromptPlan::Held(id) => PromptRef::Held(id),
            PromptPlan::New(sealing, origin) => {
                let captured = sealing.captured.clone();
                out.push(*sealing);
                PromptRef::New(NewPrompt { captured, origin })
            }
        }
    }
}

/// Each version's tool uses: those that arrived after the version before
/// it and before it; the last version also takes those after it. With no
/// version, they are left over. `at` gives each version's arrival index.
fn tools_of(arrivals: &[Arrival], at: &[usize]) -> (Vec<Vec<ToolUse>>, Vec<ToolUse>) {
    let mut out: Vec<Vec<ToolUse>> = vec![Vec::new(); at.len()];
    let mut pending = Vec::new();
    for (n, a) in arrivals.iter().enumerate() {
        match a {
            Arrival::Tool(u) => pending.push(u.clone()),
            Arrival::Reply(..) => {
                if let Some(i) = at.iter().position(|&x| x == n) {
                    out[i] = std::mem::take(&mut pending);
                }
            }
        }
    }
    match out.last_mut() {
        Some(last) => {
            last.append(&mut pending);
            (out, pending)
        }
        None => (out, pending),
    }
}

/// The ids of a batch's turn records, in batch order.
fn turn_ids(records: &[Record]) -> Result<Vec<RecordId>, CaptureError> {
    records
        .iter()
        .filter(|r| r.kind == Kind::Turn)
        .map(|r| seal(r).map(|(id, _)| id).map_err(|_| CaptureError::Record))
        .collect()
}

/// The id of a batch's first record.
fn first_id(records: &[Record]) -> Result<Option<RecordId>, CaptureError> {
    records
        .first()
        .map(|r| seal(r).map(|(id, _)| id).map_err(|_| CaptureError::Record))
        .transpose()
}

/// The id of a batch's prompt: a gap's record may come before it (contract
/// section 11).
fn prompt_id(records: &[Record]) -> Result<Option<RecordId>, CaptureError> {
    records
        .iter()
        .find(|r| r.kind == Kind::Prompt)
        .map(|r| seal(r).map(|(id, _)| id).map_err(|_| CaptureError::Record))
        .transpose()
}

/// Whole milliseconds from `a` to `b`, rounded down.
fn elapsed_ms(a: Timestamp, b: Timestamp) -> i128 {
    let nanos = |t: Timestamp| i128::from(t.secs) * 1_000_000_000 + i128::from(t.nanos);
    (nanos(b) - nanos(a)).div_euclid(1_000_000)
}

/// A text stream.
fn text(bytes: &[u8]) -> Stream<'_> {
    Stream {
        kind: PartKind::Text,
        form: Form::Text,
        bytes,
    }
}

/// Whether a display copy is the stopped reply: equal after the witness
/// normalisation, compared before the screen; bytes that are not both
/// UTF-8 only when equal (contract reading 11).
pub fn same_text(reply: &[u8], copy: &[u8]) -> bool {
    match (std::str::from_utf8(reply), std::str::from_utf8(copy)) {
        (Ok(a), Ok(b)) => witness_equal(a, b),
        _ => reply == copy,
    }
}

fn nothing() -> Written {
    Written::New(Vec::new())
}
