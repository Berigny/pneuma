//! The capturer (contract section 4): each session's open turn, kept until
//! the next prompt or the session's end closes it, then written as one
//! batch through the vault's idempotency lookup; and the fold of the log,
//! kept as each batch lands, which gives a capture's grade at once.

use std::collections::{BTreeMap, BTreeSet};

use evidence_log::clock::format_millis;
use evidence_store::Clock;
use pneuma_decide::{taint_sources, Shipped};
use pneuma_match::{witness_equal, Form};
use pneuma_place::PartKind;
use pneuma_profile::{seal, Content, Delivery, IdemParts, Kind, LogItem, Record, RecordId, Seq};
use pneuma_state::{RecordView, State};
use pneuma_vault::{BlobPlain, CaptureBatch, Entropy, IdemKey, Ledger, Vault, Written, SALT_LEN};
use zeroize::Zeroizing;

use crate::batch::{
    build_batch, CapturePath, Captured, ClosedTurn, Display, Head, NewPrompt, PromptRef, Reply,
};
use crate::body::encode_body;
use crate::error::CaptureError;
use crate::event::{HookEvent, Origin, SessionRef, ToolUse, Turn};
use crate::streams::{screen_streams, Stream};

/// A key's length in bytes: 32 lowercase hex.
pub const KEY_BYTES: usize = 16;

/// A session's open turn: what has arrived since the prompt that opened
/// it.
#[derive(Clone, Debug, Default)]
struct OpenTurn {
    prompt: Option<Turn>,
    stop: Option<Turn>,
    display: Option<Turn>,
    tools: Vec<ToolUse>,
}

impl OpenTurn {
    /// The client turn id of the open turn: its prompt's, else its
    /// stop's, its display copy's or its first tool's. Each of those names
    /// the same id (section 4.1).
    fn turn_id(&self) -> Option<&[u8]> {
        [&self.prompt, &self.stop, &self.display]
            .into_iter()
            .flatten()
            .map(|t| t.turn.as_slice())
            .chain(self.tools.iter().map(|t| t.turn.as_slice()))
            .next()
    }

    fn opened_by(prompt: Option<Turn>) -> OpenTurn {
        OpenTurn {
            prompt,
            ..OpenTurn::default()
        }
    }
}

/// What the capturer keeps of a session: its key, its turns' keys by the
/// client's turn id, its open turn, the record carried forward, and a
/// closing prompt whose close the vault or the fold refused, which opens
/// the next turn once that close is written.
#[derive(Clone, Debug)]
struct Session {
    key: String,
    turns: BTreeMap<Vec<u8>, String>,
    open: OpenTurn,
    previous: Option<RecordId>,
    waiting: Option<Turn>,
}

/// A blob record of a batch being built: its fields, its plaintext and its
/// idempotency key.
struct Sealing {
    captured: Captured,
    plain: BlobPlain,
}

/// The thin capturer over one vault.
pub struct Capturer<'v, L: Ledger> {
    vault: &'v mut Vault<L>,
    shipped: &'static Shipped,
    taint: BTreeSet<String>,
    scope: String,
    entropy: Box<dyn Entropy>,
    clock: Box<dyn Clock>,
    sessions: BTreeMap<SessionRef, Session>,
    state: State,
    folded: usize,
}

impl<'v, L: Ledger> Capturer<'v, L> {
    /// A capturer for the project whose scope key is `scope`, drawing its
    /// keys and salts from `entropy` and reading `clock` once per batch for
    /// the batch's `at`. The fold starts from the vault's fact log.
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
            sessions: BTreeMap::new(),
            state: State::new(shipped),
            folded: 0,
        };
        capturer.fold()?;
        Ok(capturer)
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

    /// Take one hook event (contract section 4.1). An event that closes a
    /// turn writes its batch and returns the vault's `Written`; any other
    /// returns `Written::New` with no receipt. A refused event changes
    /// nothing. When the vault or the fold refused a close, its closing
    /// prompt waits: the session's next prompt, stop, display copy, tool
    /// use or end first closes the open turn again with it, and is refused
    /// with that close's error if it is refused again (section 4.2). The
    /// event then returns that close's `Written`: whatever the event closes
    /// itself is the waiting prompt's turn, whose prompt that batch already
    /// holds, so it writes nothing new.
    pub fn on_event(&mut self, e: HookEvent) -> Result<Written, CaptureError> {
        let settled = match event_session(&e) {
            Some(s) => self.settle(&s)?,
            None => None,
        };
        let written = self.take(e)?;
        Ok(settled.unwrap_or(written))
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
        match self.close(s, Some(p.clone())) {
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
            HookEvent::ReplyStopped(r) => self.reply(r, false),
            HookEvent::ReplyDisplayed(d) => self.reply(d, true),
            HookEvent::ToolUsed(t) => self.tool(t),
            HookEvent::SessionEnded(s) => match self.sessions.get(&s) {
                Some(_) => self.close(&s, None),
                None => Ok(nothing()),
            },
            HookEvent::PasteReceived(_) => Err(CaptureError::LaterStep("paste")),
            HookEvent::CardCalled(_) => Err(CaptureError::LaterStep("card")),
            HookEvent::ActTaken(_) => Err(CaptureError::LaterStep("act")),
            HookEvent::Tick(_) => Ok(nothing()),
        }
    }

    fn prompt(&mut self, p: Turn) -> Result<Written, CaptureError> {
        self.meet(&p.session, &p.turn)?;
        let session = p.session.clone();
        let open = &self.session(&session).open;
        match open.turn_id() {
            Some(id) if id == p.turn.as_slice() => {
                // The open turn's own prompt: kept if it had none, else a
                // second delivery, which changes nothing.
                let open = &mut self.session_mut(&session).open;
                if open.prompt.is_none() {
                    open.prompt = Some(p);
                }
                Ok(nothing())
            }
            Some(_) => self.close_by(&session, p),
            None => {
                self.session_mut(&session).open.prompt = Some(p);
                Ok(nothing())
            }
        }
    }

    fn reply(&mut self, r: Turn, display: bool) -> Result<Written, CaptureError> {
        self.same_turn(&r.session, &r.turn)?;
        self.meet(&r.session, &r.turn)?;
        let open = &mut self.session_mut(&r.session).open;
        let slot = if display {
            &mut open.display
        } else {
            &mut open.stop
        };
        match slot {
            Some(held) if *held == r => Ok(nothing()),
            Some(_) if display => Err(CaptureError::LaterStep("second-display")),
            Some(_) => Err(CaptureError::LaterStep("second-stop")),
            None => {
                *slot = Some(r);
                Ok(nothing())
            }
        }
    }

    fn tool(&mut self, t: ToolUse) -> Result<Written, CaptureError> {
        if !self.shipped.tool_kinds().contains(&t.kind) {
            return Err(CaptureError::UnknownTool);
        }
        if self.taint.contains(&t.kind) {
            return Err(CaptureError::LaterStep("taint-source"));
        }
        self.same_turn(&t.session, &t.turn)?;
        self.meet(&t.session, &t.turn)?;
        self.session_mut(&t.session).open.tools.push(t);
        Ok(nothing())
    }

    /// A stop, display copy or tool use names the open turn's id, or opens
    /// the session's turn; one that names another turn is a sibling or a
    /// late arrival, which full capture takes (F8).
    fn same_turn(&self, s: &SessionRef, turn: &[u8]) -> Result<(), CaptureError> {
        match self.sessions.get(s).and_then(|x| x.open.turn_id()) {
            Some(id) if id != turn => Err(CaptureError::LaterStep("other-turn")),
            _ => Ok(()),
        }
    }

    /// Mint the session's key and the turn's key, each the first time the
    /// capturer meets them, in that order.
    fn meet(&mut self, s: &SessionRef, turn: &[u8]) -> Result<(), CaptureError> {
        if !self.sessions.contains_key(s) {
            let key = self.draw_key()?;
            self.sessions.insert(
                s.clone(),
                Session {
                    key,
                    turns: BTreeMap::new(),
                    open: OpenTurn::default(),
                    previous: None,
                    waiting: None,
                },
            );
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

    /// Close the session's open turn (contract section 4.2), by `closing`
    /// or, with none, by the session's end. The session changes only once
    /// the batch is written or found held.
    fn close(&mut self, s: &SessionRef, closing: Option<Turn>) -> Result<Written, CaptureError> {
        let open = self.session(s).open.clone();
        let (reply, path, copy) = match (open.stop, open.display) {
            (Some(stop), Some(display)) if same_text(&stop.bytes, &display.bytes) => {
                (Some(stop), CapturePath::HookStop, Some(None))
            }
            (Some(stop), display) => (Some(stop), CapturePath::HookStop, display.map(Some)),
            (None, display) => (display, CapturePath::DisplayHook, None),
        };
        let prompt_key = open
            .prompt
            .as_ref()
            .map(|p| self.prompt_key(p))
            .transpose()?;
        let reply_key = reply.as_ref().map(|r| self.turn_key(r, path)).transpose()?;
        // The turn decides: once its key is held, its batch was written.
        let held = match (&reply_key, &prompt_key) {
            (Some(key), _) => Some(*key),
            (None, Some(key)) => Some(*key),
            (None, None) => None,
        };
        let Some(first) = held else {
            self.reopen(s, closing, None);
            return Ok(nothing());
        };
        if let Some(receipts) = self.vault.lookup(&[first])? {
            let previous = reply_key.and_then(|k| self.vault.holder(&k));
            self.reopen(s, closing, previous);
            return Ok(Written::Already(receipts));
        }
        let mut sealing = Vec::new();
        let prompt = self
            .new_prompt(open.prompt.as_ref(), prompt_key)?
            .map(|p| p.into_ref(&mut sealing));
        // A prompt with no reply is written alone; the closing prompt opens
        // the next turn.
        let (reply, display, closing_ref) = match reply {
            None => (None, Display::None, None),
            Some(reply) => {
                let reply =
                    self.new_reply(s, &reply, path, &open.tools, reply_key, &mut sealing)?;
                let display = match copy {
                    None => Display::None,
                    Some(None) => Display::Witness,
                    Some(Some(d)) => {
                        let key = self.turn_key(&d, CapturePath::DisplayHook)?;
                        match self.vault.holder(&key) {
                            Some(_) => Display::None,
                            None => Display::Differs(self.new_reply(
                                s,
                                &d,
                                CapturePath::DisplayHook,
                                &[],
                                Some(key),
                                &mut sealing,
                            )?),
                        }
                    }
                };
                let closing_ref = match &closing {
                    Some(c) => {
                        let key = self.prompt_key(c)?;
                        self.new_prompt(Some(c), Some(key))?
                            .map(|p| p.into_ref(&mut sealing))
                    }
                    None => None,
                };
                (Some(reply), display, closing_ref)
            }
        };
        let t = self.closed(s, prompt, reply, display, closing_ref)?;
        let records = build_batch(&t, self.shipped)?;
        let turn = records
            .iter()
            .find(|r| r.kind == Kind::Turn)
            .map(|r| seal(r).map(|(id, _)| id))
            .transpose()
            .map_err(|_| CaptureError::Record)?;
        let written = self.write_records(records, sealing)?;
        self.reopen(s, closing, turn);
        Ok(written)
    }

    /// After a close: the closing prompt opens the next turn, and the
    /// record carried forward is the reply's, when there is one.
    fn reopen(&mut self, s: &SessionRef, closing: Option<Turn>, previous: Option<RecordId>) {
        let session = self.session_mut(s);
        session.open = OpenTurn::opened_by(closing);
        if previous.is_some() {
            session.previous = previous;
        }
    }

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

    /// A prompt for the batch: held, by the record its key names, or new,
    /// screened and keyed with a fresh key and salt.
    fn new_prompt(
        &mut self,
        p: Option<&Turn>,
        key: Option<IdemKey>,
    ) -> Result<Option<PromptPlan>, CaptureError> {
        let (Some(p), Some(key)) = (p, key) else {
            return Ok(None);
        };
        if let Some(id) = self.vault.holder(&key) {
            return Ok(Some(PromptPlan::Held(id)));
        }
        let sealing = self.sealing(&p.session, p, &[text(&p.bytes)], key)?;
        Ok(Some(PromptPlan::New(Box::new(sealing), p.origin)))
    }

    fn new_reply(
        &mut self,
        s: &SessionRef,
        r: &Turn,
        path: CapturePath,
        tools: &[ToolUse],
        key: Option<IdemKey>,
        out: &mut Vec<Sealing>,
    ) -> Result<Reply, CaptureError> {
        let key = match key {
            Some(k) => k,
            None => self.turn_key(r, path)?,
        };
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
        let sealing = self.sealing(s, r, &streams, key)?;
        let captured = sealing.captured.clone();
        out.push(sealing);
        Ok(Reply {
            captured,
            path,
            parts,
        })
    }

    /// Screen a record's streams, then draw its key and salt and build its
    /// plaintext: the salt, the keyed witness hash of its own bytes before
    /// the screen, its idempotency key and its stored parts.
    fn sealing(
        &mut self,
        s: &SessionRef,
        t: &Turn,
        streams: &[Stream<'_>],
        key: IdemKey,
    ) -> Result<Sealing, CaptureError> {
        let (parts, screen) = screen_streams(streams);
        let body = Zeroizing::new(encode_body(&parts)?);
        let own = self.draw_key()?;
        let mut salt = [0; SALT_LEN];
        self.entropy.fill(&mut salt)?;
        let plain = BlobPlain {
            salt,
            witness: self.vault.witness_hash(&t.bytes),
            idem: vec![key],
            bytes: body,
        };
        let turn = self
            .session(s)
            .turns
            .get(&t.turn)
            .cloned()
            .unwrap_or_else(|| unreachable!("a turn is met before it is sealed"));
        Ok(Sealing {
            captured: Captured {
                key: own,
                hash: plain.content_hash()?,
                turn,
                labels: t.labels.clone(),
                screen,
            },
            plain,
        })
    }

    fn closed(
        &mut self,
        s: &SessionRef,
        prompt: Option<PromptRef>,
        reply: Option<Reply>,
        display: Display,
        closing: Option<PromptRef>,
    ) -> Result<ClosedTurn, CaptureError> {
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
            prompt,
            reply,
            display,
            previous: session.previous.clone(),
            closing,
        })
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

    /// Fold every item of the vault's fact log not yet folded, numbered
    /// from 1 in log order: the fold reads each seq one above its head, and
    /// the log's genesis and checkpoint lines hold no record (contract reading 4).
    fn fold(&mut self) -> Result<(), CaptureError> {
        let items = self.vault.facts().items();
        for (n, item) in items.iter().enumerate().skip(self.folded) {
            let numbered = LogItem {
                seq: Seq(u64::try_from(n).map_err(|_| CaptureError::Record)? + 1),
                ..item.clone()
            };
            self.state
                .apply(&numbered)
                .map_err(|r| CaptureError::from(r.error))?;
            self.folded = n + 1;
        }
        Ok(())
    }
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

/// The session an event of a turn or a session's end names; None for the
/// events the thin capture refuses or ignores.
fn event_session(e: &HookEvent) -> Option<SessionRef> {
    match e {
        HookEvent::PromptSubmitted(t)
        | HookEvent::ReplyStopped(t)
        | HookEvent::ReplyDisplayed(t) => Some(t.session.clone()),
        HookEvent::ToolUsed(t) => Some(t.session.clone()),
        HookEvent::SessionEnded(s) => Some(s.clone()),
        HookEvent::PasteReceived(_)
        | HookEvent::CardCalled(_)
        | HookEvent::ActTaken(_)
        | HookEvent::Tick(_) => None,
    }
}

fn nothing() -> Written {
    Written::New(Vec::new())
}
