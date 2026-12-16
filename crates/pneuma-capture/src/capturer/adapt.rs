//! The adaptation events (contract section 8): the person's pastes, a
//! chat's capture mode, capture cards and their shown hashes, the person's
//! acts, and the lineage events that follow a copy, reuse or attach.

use std::collections::BTreeSet;

use evidence_log::clock::format_millis;
use evidence_store::Receipt;
use pneuma_place::PartKind;
use pneuma_profile::{
    seal, Actor, Content, Data, Delivery, IdemParts, Kind, Record, RecordId, Subject, SubjectType,
};
use pneuma_vault::{content_hash, IdemKey, Ledger, Written};

use super::{nothing, text, turn_ids, Batch, Capturer, Session, TextHash};
use crate::batch::{build_batch, CapturePath, Ref, Reply};
use crate::error::CaptureError;
use crate::event::{Act, ActKind, Card, SessionRef, Shown};

/// The parts of capture a removal test leaves out (contract section 8.7;
/// foundation 2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CaptureRule {
    /// A prompt's origin is the client's: an automated prompt is not the
    /// person's.
    Automated,
    /// A paste and a capture of its text by another path join by a
    /// witness.
    PasteMatch,
    /// A second paste of a text joins the paste before it.
    PasteRepeat,
    /// A card names the session's card before it.
    CardChain,
    /// A card's shown hash, equal to its text's, is its witness.
    CardWitness,
    /// The lineage events due for the records an act or a paste names
    /// follow its batch.
    Lineage,
    /// A tool of a taint source writes its session's taint event (section
    /// 9.1).
    TaintRead,
    /// A model's flag of a turn of its own session writes its taint event
    /// (section 9.2).
    Flag,
    /// The person's clearing of a record's taint writes their act (section
    /// 9.3).
    Clear,
    /// A session's record names the parent its client reported (section
    /// 10).
    Parent,
    /// A turn the client's ids show the capturer never met writes its
    /// `not-captured` record (section 11).
    Gap,
    /// A hook event of a turn while the project's capture is off writes
    /// nothing (section 11).
    CaptureOff,
}

impl CaptureRule {
    /// The twelve, in the order of the contract's table.
    pub const ALL: [CaptureRule; 12] = [
        CaptureRule::Automated,
        CaptureRule::PasteMatch,
        CaptureRule::PasteRepeat,
        CaptureRule::CardChain,
        CaptureRule::CardWitness,
        CaptureRule::Lineage,
        CaptureRule::TaintRead,
        CaptureRule::Flag,
        CaptureRule::Clear,
        CaptureRule::Parent,
        CaptureRule::Gap,
        CaptureRule::CaptureOff,
    ];

    /// The rule's name, as the contract writes it.
    pub fn name(self) -> &'static str {
        match self {
            CaptureRule::Automated => "automated",
            CaptureRule::PasteMatch => "paste-match",
            CaptureRule::PasteRepeat => "paste-repeat",
            CaptureRule::CardChain => "card-chain",
            CaptureRule::CardWitness => "card-witness",
            CaptureRule::Lineage => "lineage",
            CaptureRule::TaintRead => "taint-read",
            CaptureRule::Flag => "flag",
            CaptureRule::Clear => "clear",
            CaptureRule::Parent => "parent",
            CaptureRule::Gap => "gap",
            CaptureRule::CaptureOff => "capture-off",
        }
    }

    /// The rule of this name.
    pub fn from_name(name: &str) -> Option<CaptureRule> {
        CaptureRule::ALL.into_iter().find(|r| r.name() == name)
    }
}

/// The grade events that follow a change of grade (state contract,
/// section 7.2).
const LINEAGE: [&str; 5] = [
    "written",
    "promoted",
    "demoted",
    "marked-disputed",
    "restored",
];

/// What the capturer keeps of a text, by its text hash (contract reading
/// 34): its latest paste, and its latest capture by another path.
#[derive(Clone, Debug, Default)]
pub(super) struct Copies {
    paste: Option<RecordId>,
    capture: Option<RecordId>,
}

/// What the person's act gave (section 8.4): what it wrote or found held,
/// and for a withdrawal, new or held, its record's matching copies the
/// fold still serves, neither withdrawn nor erased, in id order, for the
/// app to offer to withdraw each (reading 58). Nothing withdraws them with
/// it. Any other act lists none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acted {
    /// The act's receipts, as `on_event` returns them.
    pub written: Written,
    /// A withdrawal's matching copies still served; `None` for any other
    /// act.
    pub copies: Option<Vec<RecordId>>,
}

/// What the capturer keeps of a capture card: its record id, the keyed
/// hash of its text's content hash, whether its witness is written, and
/// whether the vault erased it while the capturer was detached.
#[derive(Clone, Debug)]
pub(super) struct CardSeen {
    id: RecordId,
    shown: TextHash,
    witnessed: bool,
    erased: bool,
}

impl<L: Ledger> Capturer<'_, L> {
    // -- 8.2 Pastes

    /// A paste: written at once as a turn of the paste path by the person,
    /// with no prompt, previous turn or provenance item. Equal to a capture
    /// by another path written before it, it joins the latest such capture
    /// by a witness; else, equal to an earlier paste, it joins the latest.
    pub(super) fn paste(&mut self, p: crate::event::Paste) -> Result<Written, CaptureError> {
        let Some(person) = self.settings.person.clone() else {
            return Err(CaptureError::Record);
        };
        let s = p.session.clone();
        self.meet(&s, &p.id)?;
        let witness = self.vault.witness_hash(&p.bytes);
        let key = self.vault.idem_key(&IdemParts::Turn {
            client: s.client.name(),
            session: &s.id,
            turn: &p.id,
            path: CapturePath::Paste.name(),
            delivery: Delivery::Witness(&witness),
        })?;
        if let Some(receipts) = self.vault.lookup(&[key])? {
            return Ok(self.already(&key, receipts));
        }
        let h = self.text_hash(&p.bytes);
        let turn = self.session(&s).turns[&p.id].clone();
        let sealing = self.seal_streams(&p.bytes, &[text(&p.bytes)], key, turn, BTreeSet::new())?;
        let reply = Reply {
            captured: sealing.captured.clone(),
            path: CapturePath::Paste,
            parts: vec![PartKind::Text],
            person: Some(person),
        };
        let entry = self.copies.get(&h).cloned().unwrap_or_default();
        let joined: Vec<RecordId> = match (entry.capture, entry.paste) {
            (Some(capture), _) => match self.rule_off {
                Some(CaptureRule::PasteMatch) => Vec::new(),
                _ => vec![capture],
            },
            (None, Some(paste)) => match self.rule_off {
                Some(CaptureRule::PasteRepeat) => Vec::new(),
                _ => vec![paste],
            },
            (None, None) => Vec::new(),
        };
        let mut batch = Batch::of_prompt(None, None);
        batch.versions = vec![reply];
        batch.witnesses = joined
            .iter()
            .map(|j| (Ref::In(0), Ref::Held(j.clone())))
            .collect();
        batch.carried = Some(Ref::In(0));
        let t = self.closed(&s, batch)?;
        let records = build_batch(&t, self.shipped)?;
        let id = first_turn(&records)?;
        let written = self.write_records(records, vec![sealing])?;
        self.copies.entry(h).or_default().paste = Some(id);
        self.followed(written, &joined)
    }

    /// The paste a new capture of text hash `h` joins: the latest paste of
    /// its text, when no capture of it came before, here or in `fresh`,
    /// its own batch's.
    pub(super) fn paste_of(&self, h: &TextHash, fresh: &BTreeSet<TextHash>) -> Option<RecordId> {
        let entry = self.copies.get(h)?;
        if entry.capture.is_some() || fresh.contains(h) {
            return None;
        }
        match self.rule_off {
            Some(CaptureRule::PasteMatch) => None,
            _ => entry.paste.clone(),
        }
    }

    /// A capture by another path of text hash `h`: the latest a paste of
    /// its text joins.
    pub(super) fn captured(&mut self, h: TextHash, id: &RecordId) {
        self.copies.entry(h).or_default().capture = Some(id.clone());
    }

    /// Forget the records the vault erased while the capturer was
    /// detached (reading 57), so that nothing it writes after names one:
    /// the copy index's captures and pastes, each session's previous turn,
    /// each closed turn's prompt, previous turn, carried record, versions
    /// and witnessed versions, and its cards, which keep their numbers.
    pub(super) fn forget_erased(&mut self) {
        let vault = &*self.vault;
        let forget = |id: &mut Option<RecordId>| {
            if id.as_ref().is_some_and(|r| vault.is_erased(r)) {
                *id = None;
            }
        };
        self.copies.retain(|_, entry| {
            forget(&mut entry.capture);
            forget(&mut entry.paste);
            entry.capture.is_some() || entry.paste.is_some()
        });
        for session in self.sessions.values_mut() {
            forget(&mut session.previous);
            for seen in session.seen.values_mut() {
                forget(&mut seen.prompt);
                forget(&mut seen.previous);
                forget(&mut seen.carried);
                seen.versions.retain(|(id, _)| !vault.is_erased(id));
                seen.shown.retain(|id| !vault.is_erased(id));
            }
            for card in &mut session.cards {
                card.erased = card.erased || vault.is_erased(&card.id);
            }
        }
    }

    // -- 8.3 Capture cards

    /// A chat's capture mode turned on: the chat's new session id, minted
    /// here, and its setting naming it, written alone. The chat's cards
    /// are numbered again from the first.
    pub(super) fn mode(&mut self, s: SessionRef) -> Result<Written, CaptureError> {
        let key = self.draw_key()?;
        match self.sessions.get_mut(&s) {
            Some(session) => {
                session.key.clone_from(&key);
                session.cards.clear();
                session.recorded = false;
            }
            None => {
                self.sessions.insert(s.clone(), Session::new(key.clone()));
            }
        }
        let record = Record {
            kind: Kind::Setting,
            subject: Subject {
                kind: SubjectType::Scope,
                key: key.clone(),
            },
            actor: Actor::Service,
            at: format_millis(self.clock.now()),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("client", Data::text(s.client.name())),
                ("applies-to", Data::text("chat")),
                ("capture", Data::text("on")),
                ("session", Data::List(vec![Data::text(key)])),
            ])),
            data: Data::Map(Default::default()),
        };
        // The chat's off replaces this setting (section 11).
        let (id, _) = seal(&record).map_err(|_| CaptureError::Record)?;
        let written = self.write_records(vec![record], Vec::new())?;
        let session = self.session_mut(&s);
        session.chat = Some(id);
        session.off = false;
        Ok(written)
    }

    /// A capture card's call: written at once as the next card of its
    /// chat's session, by the card path with no prompt or provenance item,
    /// its previous turn the session's card before it. It joins an equal
    /// paste no capture matched, as a capture by another path does.
    pub(super) fn card(&mut self, c: Card) -> Result<Written, CaptureError> {
        let s = c.session.clone();
        // A chat whose capture mode is off writes no card (section 11).
        if self.sessions.get(&s).is_some_and(|x| x.off)
            && self.rule_off != Some(CaptureRule::CaptureOff)
        {
            return Ok(nothing());
        }
        if !self.sessions.contains_key(&s) {
            let key = self.draw_key()?;
            self.sessions.insert(s.clone(), Session::new(key));
        }
        let number = (self.session(&s).cards.len() + 1).to_string();
        let witness = self.vault.witness_hash(&c.bytes);
        let key = self.vault.idem_key(&IdemParts::Turn {
            client: s.client.name(),
            session: &s.id,
            turn: number.as_bytes(),
            path: CapturePath::Card.name(),
            delivery: Delivery::Witness(&witness),
        })?;
        if let Some(receipts) = self.vault.lookup(&[key])? {
            return Ok(self.already(&key, receipts));
        }
        let turn = self.draw_key()?;
        let h = self.text_hash(&c.bytes);
        let sealing = self.seal_streams(&c.bytes, &[text(&c.bytes)], key, turn, BTreeSet::new())?;
        let reply = Reply {
            captured: sealing.captured.clone(),
            path: CapturePath::Card,
            parts: vec![PartKind::Text],
            person: None,
        };
        let previous = match self.rule_off {
            Some(CaptureRule::CardChain) => None,
            _ => self
                .session(&s)
                .cards
                .last()
                .filter(|card| !card.erased)
                .map(|card| card.id.clone()),
        };
        let paste = self.paste_of(&h, &BTreeSet::new());
        let mut batch = Batch::of_prompt(None, previous);
        batch.versions = vec![reply];
        batch.witnesses = paste
            .iter()
            .map(|p| (Ref::In(0), Ref::Held(p.clone())))
            .collect();
        batch.carried = Some(Ref::In(0));
        let t = self.closed(&s, batch)?;
        let records = build_batch(&t, self.shipped)?;
        let id = first_turn(&records)?;
        let written = self.write_records(records, vec![sealing])?;
        self.captured(h, &id);
        let shown = self.card_hash(&content_hash(&c.bytes));
        self.session_mut(&s).cards.push(CardSeen {
            id,
            shown,
            witnessed: false,
            erased: false,
        });
        self.followed(written, &Vec::from_iter(paste))
    }

    /// What the capturer keeps of a card's text to match its shown hash:
    /// the keyed witness hash of the content hash of its bytes, tagged `c`.
    fn card_hash(&self, digest: &str) -> TextHash {
        self.vault.witness_hash(&[b"c", digest.as_bytes()].concat())
    }

    /// A card's shown hash: equal to its own text's, its witness, written
    /// alone. Any other, a second one, or one of a card not met writes
    /// nothing.
    pub(super) fn shown(&mut self, x: &Shown) -> Result<Written, CaptureError> {
        if self.rule_off == Some(CaptureRule::CardWitness) {
            return Ok(nothing());
        }
        let hash = self.card_hash(&x.hash);
        let Some(session) = self.sessions.get(&x.session) else {
            return Ok(nothing());
        };
        let found = usize::try_from(x.card)
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| session.cards.get(i).map(|card| (i, card)));
        let Some((i, card)) = found else {
            return Ok(nothing());
        };
        if card.witnessed || card.erased || card.shown != hash {
            return Ok(nothing());
        }
        let id = card.id.clone();
        let mut batch = Batch::of_prompt(None, None);
        batch.witnesses = vec![(Ref::Held(id.clone()), Ref::Held(id))];
        let t = self.closed(&x.session, batch)?;
        let written = self.write_records(build_batch(&t, self.shipped)?, Vec::new())?;
        self.session_mut(&x.session).cards[i].witnessed = true;
        Ok(written)
    }

    // -- 8.4 Acts

    /// The person's copy, reuse or attach, their clearing of a record's
    /// taint (section 9.3), or their withdrawal or restore of a record
    /// (section 8.4): an act by the person, naming graded records only,
    /// written at once and followed by the lineage events due for the
    /// records it names, but a withdrawal or a restore, which is written
    /// alone. A clearing, a withdrawal and a restore name one record, with
    /// none `with` it. A withdrawal or a restore of an erased
    /// record is `erased`; a withdrawal of a withdrawn record is
    /// `already-withdrawn`, and a restore of one not withdrawn
    /// `not-withdrawn`. The app's id for the act keeps a second delivery
    /// from writing it again. A withdrawal lists its record's matching
    /// copies still served (reading 58).
    pub(super) fn act(&mut self, a: Act) -> Result<Acted, CaptureError> {
        let withdraw = a.act == ActKind::Withdraw;
        let record = a.record.clone();
        let written = self.act_written(a)?;
        let copies = if withdraw {
            Some(self.served_copies(&record)?)
        } else {
            None
        };
        Ok(Acted { written, copies })
    }

    /// A record's matching copies (vault contract, section 15.2) the fold
    /// still serves: graded, neither withdrawn nor erased.
    fn served_copies(&self, record: &RecordId) -> Result<Vec<RecordId>, CaptureError> {
        let copies = self
            .vault
            .matching_copies(record)
            .map_err(|_| CaptureError::Record)?;
        Ok(copies
            .into_iter()
            .filter(|id| {
                self.state
                    .record(id)
                    .is_some_and(|v| !v.withdrawn && !v.erased)
            })
            .collect())
    }

    /// The act written, or found held.
    fn act_written(&mut self, a: Act) -> Result<Written, CaptureError> {
        let Some(person) = self.settings.person.clone() else {
            return Err(CaptureError::Record);
        };
        if a.act.alone() && !a.with.is_empty() {
            return Err(CaptureError::Record);
        }
        if a.act == ActKind::TaintCleared && self.rule_off == Some(CaptureRule::Clear) {
            return Ok(nothing());
        }
        let held = (a.session.clone(), a.event.clone());
        if let Some(receipts) = self.acts.get(&held) {
            return Ok(Written::Already(receipts.clone()));
        }
        let named: Vec<RecordId> = std::iter::once(a.record.clone())
            .chain(a.with.iter().cloned())
            .collect();
        if named.iter().any(|id| self.state.record(id).is_none()) {
            return Err(CaptureError::Record);
        }
        if let Some(v) = self.state.record(&a.record) {
            match a.act {
                ActKind::Withdraw | ActKind::Restore if v.erased => {
                    return Err(CaptureError::Erased);
                }
                ActKind::Withdraw if v.withdrawn => return Err(CaptureError::AlreadyWithdrawn),
                ActKind::Restore if !v.withdrawn => return Err(CaptureError::NotWithdrawn),
                _ => {}
            }
        }
        let record = Record {
            kind: Kind::Act,
            subject: Subject {
                kind: SubjectType::Record,
                key: a.record.as_str().to_string(),
            },
            actor: Actor::Human { id: person },
            at: format_millis(self.clock.now()),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("act", Data::text(a.act.name())),
                (
                    "with",
                    Data::set(a.with.iter().map(|id| Data::text(id.as_str()))),
                ),
            ])),
            data: Data::Map(Default::default()),
        };
        let written = self.write_records(vec![record], Vec::new())?;
        // A withdrawal or a restore changes what is served, never a grade,
        // so it is written alone, with no lineage event after it.
        let written = match a.act {
            ActKind::Withdraw | ActKind::Restore => written,
            _ => self.followed(written, &named)?,
        };
        self.acts.insert(held, written.receipts().to_vec());
        Ok(written)
    }

    // -- 8.5 Lineage events

    /// A batch found held under `key`: its receipts, then those of the
    /// lineage events written after it, `Erased` when a tombstone names the
    /// record the key names (question 26's default) and `Already` otherwise.
    pub(super) fn already(&self, key: &IdemKey, mut receipts: Vec<Receipt>) -> Written {
        if let Some(more) = receipts
            .first()
            .and_then(|r| self.follows.get(&r.reference))
        {
            receipts.extend(more.iter().cloned());
        }
        match self.vault.holder(key) {
            Some(record) if self.vault.is_erased(&record) => Written::Erased(receipts),
            _ => Written::Already(receipts),
        }
    }

    /// A written batch, then the lineage events due for the records of
    /// earlier batches it named, in a batch of their own.
    pub(super) fn followed(
        &mut self,
        written: Written,
        named: &[RecordId],
    ) -> Result<Written, CaptureError> {
        let mut receipts = written.into_receipts();
        let more = self.lineage(named)?;
        if let (Some(first), false) = (receipts.first(), more.is_empty()) {
            self.follows.insert(first.reference.clone(), more.clone());
        }
        receipts.extend(more);
        Ok(Written::New(receipts))
    }

    /// The lineage events the fold lists as due at the head for the
    /// records named, written as one batch.
    fn lineage(&mut self, named: &[RecordId]) -> Result<Vec<Receipt>, CaptureError> {
        if self.rule_off == Some(CaptureRule::Lineage) || named.is_empty() {
            return Ok(Vec::new());
        }
        let Some(period) = self.state.head_period() else {
            return Ok(Vec::new());
        };
        let due = self
            .state
            .due_events(period)
            .map_err(|r| CaptureError::from(r.error))?;
        let events: Vec<Record> = due
            .into_iter()
            .filter(|e| {
                e.kind == Kind::Grade
                    && named.iter().any(|id| id.as_str() == e.subject.key)
                    && lineage_event(e)
            })
            .collect();
        if events.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self.write_records(events, Vec::new())?.into_receipts())
    }
}

/// Whether a grade event is a lineage event, not an age event.
fn lineage_event(e: &Record) -> bool {
    let Content::Inline(d) = &e.content else {
        return false;
    };
    d.get("event")
        .and_then(Data::as_text)
        .is_some_and(|name| LINEAGE.contains(&name))
}

/// The id of a batch's first turn record.
fn first_turn(records: &[Record]) -> Result<RecordId, CaptureError> {
    turn_ids(records)?
        .into_iter()
        .next()
        .ok_or(CaptureError::Record)
}
