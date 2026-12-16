//! Capture settings and recorded gaps (contract section 11; design 6,
//! "Gaps are recorded"): the person's switch of capture on or off for the
//! project's hooks or a chat, written as a `setting`, a hook event of a turn
//! dropped while the project's capture is off, and the turns a client's ids
//! show the capturer never met, written as a `not-captured` record with the
//! batch of the turn that showed them. A gap counts nothing: no fold reads
//! it.

use evidence_log::clock::format_millis;
use pneuma_profile::{
    seal, Actor, Content, Data, Kind, LogItem, Record, RecordId, Subject, SubjectType,
};
use pneuma_vault::{Ledger, Written};

use super::{nothing, Capturer, Session};
use crate::batch::{Gap, GapCause};
use crate::capturer::adapt::CaptureRule;
use crate::error::CaptureError;
use crate::event::{Applies, Client, HookEvent, Prior, SessionRef, Switch};

/// What the capturer reads of the project's capture setting from its log
/// (contract section 11): the latest `setting` of its scope for the
/// project, whether capture is on by it, how many times capture was off
/// while the capturer ran, counting a start while it was off, and whether
/// the log held a capture when the capturer started.
#[derive(Clone, Debug)]
pub(super) struct Project {
    setting: Option<RecordId>,
    on: bool,
    offs: u64,
    before: bool,
}

impl Default for Project {
    /// No setting: capture is on, as it was before settings were switched.
    fn default() -> Project {
        Project {
            setting: None,
            on: true,
            offs: 0,
            before: false,
        }
    }
}

impl Project {
    /// Take one item of the log: a project setting of `scope` replaces the
    /// one before, and an off counts.
    pub(super) fn read(&mut self, scope: &str, item: &LogItem) {
        let r = &item.record;
        if r.kind != Kind::Setting {
            return;
        }
        if r.subject.key != scope {
            return;
        }
        let Content::Inline(inline) = &r.content else {
            return;
        };
        let text = |m: &str| inline.get(m).and_then(Data::as_text);
        if text("applies-to") != Some("project") {
            return;
        }
        self.setting = Some(item.id.clone());
        self.on = text("capture") == Some("on");
        if !self.on {
            self.offs += 1;
        }
    }
}

/// What the capturer keeps of a turn's first meeting (contract section
/// 11): what its events gave of the turn before, the session's turn met
/// before it, and the cause a gap before it would have.
#[derive(Clone, Debug)]
pub(super) struct Met {
    prior: Prior,
    after: Option<Vec<u8>>,
    cause: GapCause,
}

impl<L: Ledger> Capturer<'_, L> {
    /// The capturer has read the log it starts on: the offs before it are
    /// not its own, but a start while capture is off is one; and whether
    /// the log holds a capture, which an earlier run may have made.
    pub(super) fn started(&mut self) {
        self.switch.offs = u64::from(!self.switch.on);
        self.switch.before = self
            .vault
            .facts()
            .items()
            .iter()
            .any(|i| matches!(i.record.kind, Kind::Turn | Kind::Prompt));
    }

    /// The person's switch (contract section 11). For the project's hooks,
    /// a `setting` of the capturer's scope replacing the one before, by the
    /// service at the capture clock, `{client, applies-to: project,
    /// capture, session: []}`; for a chat, on is its capture mode, which
    /// mints its session id, and off a `setting` of the chat's scope
    /// replacing the one that minted it. A switch to the state already in
    /// force, or a chat's off before its capture mode, writes nothing.
    pub(super) fn switch(&mut self, x: Switch) -> Result<Written, CaptureError> {
        match x.applies {
            Applies::Chat(s) if x.on => self.mode(s),
            Applies::Chat(s) => {
                let Some(session) = self.sessions.get(&s) else {
                    return Ok(nothing());
                };
                let Some(chat) = session.chat.clone().filter(|_| !session.off) else {
                    return Ok(nothing());
                };
                let key = session.key.clone();
                let record =
                    self.setting(s.client, &key, "chat", false, Some(key.clone()), Some(chat));
                let (id, _) = seal(&record).map_err(|_| CaptureError::Record)?;
                let written = self.write_records(vec![record], Vec::new())?;
                let session = self.session_mut(&s);
                session.chat = Some(id);
                session.off = true;
                Ok(written)
            }
            Applies::Project(client) => {
                if x.on == self.switch.on {
                    return Ok(nothing());
                }
                let prev = self.switch.setting.clone();
                let scope = self.scope.clone();
                let record = self.setting(client, &scope, "project", x.on, None, prev);
                self.write_records(vec![record], Vec::new())
            }
        }
    }

    /// A `setting` record of `scope` by the service at the capture clock,
    /// replacing `prev`, if any.
    fn setting(
        &mut self,
        client: Client,
        scope: &str,
        applies: &str,
        on: bool,
        session: Option<String>,
        prev: Option<RecordId>,
    ) -> Record {
        Record {
            kind: Kind::Setting,
            subject: Subject {
                kind: SubjectType::Scope,
                key: scope.to_string(),
            },
            actor: Actor::Service,
            at: format_millis(self.clock.now()),
            prev: prev.into_iter().collect(),
            content: Content::Inline(Data::map([
                ("client", Data::text(client.name())),
                ("applies-to", Data::text(applies)),
                ("capture", Data::text(if on { "on" } else { "off" })),
                (
                    "session",
                    Data::List(session.into_iter().map(Data::text).collect()),
                ),
            ])),
            data: Data::Map(Default::default()),
        }
    }

    /// Whether a hook event of a turn is dropped: the project's capture is
    /// off, and the event is not the session's end.
    pub(super) fn dropped(&self, e: &HookEvent) -> bool {
        !self.switch.on
            && self.rule_off != Some(CaptureRule::CaptureOff)
            && !matches!(e, HookEvent::SessionEnded(_))
    }

    /// Meet a turn id, as `meet` does, and keep what its first meeting
    /// gives for a gap before it: the session's turn met before it and the
    /// likely cause. The first event of the turn that gives the turn
    /// before decides it.
    pub(super) fn notice(
        &mut self,
        s: &SessionRef,
        turn: &[u8],
        prior: &Prior,
    ) -> Result<(), CaptureError> {
        let fresh = !self.sessions.contains_key(s);
        let new = fresh || !self.session(s).turns.contains_key(turn);
        self.meet(s, turn)?;
        let (offs, before) = (self.switch.offs, self.switch.before);
        let session = self.session_mut(s);
        session.ids |= prior.is_given();
        if new {
            let cause = match (fresh, offs > session.offs) {
                (false, true) | (true, true) => GapCause::CaptureOff,
                (false, false) => GapCause::HookLost,
                (true, false) if before => GapCause::Unknown,
                (true, false) => GapCause::AppNotRunning,
            };
            let met = Met {
                prior: prior.clone(),
                after: session.newest.replace(turn.to_vec()),
                cause,
            };
            session.met.insert(turn.to_vec(), met);
            session.offs = offs;
        } else if let Some(m) = session.met.get_mut(turn) {
            if !m.prior.is_given() {
                m.prior = prior.clone();
            }
        }
        Ok(())
    }

    /// The gap a turn's ids show before it, at its first close: the turn
    /// before it, as its client gave it, is one the capturer never met.
    pub(super) fn gap_of(&self, s: &SessionRef, turn: &[u8]) -> Option<Gap> {
        if self.rule_off == Some(CaptureRule::Gap) {
            return None;
        }
        let session: &Session = self.session(s);
        if session.seen.contains_key(turn) {
            return None;
        }
        let m = session.met.get(turn)?;
        let Prior::Turn(p) = &m.prior else {
            return None;
        };
        if session.turns.contains_key(p) {
            return None;
        }
        Some(Gap {
            cause: m.cause,
            after: m.after.as_ref().and_then(|a| session.turns.get(a)).cloned(),
            before: session.turns.get(turn)?.clone(),
        })
    }
}
