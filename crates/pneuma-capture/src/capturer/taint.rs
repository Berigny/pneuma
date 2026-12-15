//! Taint sources (contract section 9): a tool of a taint source read, a
//! model's flag of a turn of its own session, each written at once as a
//! `taint` event of the session. The person's clearing is an act (section
//! 8.4), which the evidence set reads as an overturn condition on that
//! record's taint.

use evidence_log::clock::format_millis;
use pneuma_match::Form;
use pneuma_profile::{Actor, Content, Data, Kind, Record, RecordId, Subject, SubjectType};
use pneuma_vault::{Ledger, Written};

use super::{nothing, CaptureRule, Capturer, TextHash};
use crate::error::CaptureError;
use crate::event::{Flag, ToolPart, ToolUse};

/// A taint event's source for a model's flag (profile contract, section
/// 2.1).
const FLAG: &str = "flag";

impl<L: Ledger> Capturer<'_, L> {
    /// After a tool use's arrival, which `written` reports: for a tool of
    /// a taint source, the session's `taint` event, written at once, so
    /// every reply of the session closed after it is tainted and none
    /// closed before it. A second delivery of an equal tool use writes
    /// nothing, and returns the first's receipts when the arrival closed
    /// nothing.
    pub(super) fn read_taint(
        &mut self,
        t: &ToolUse,
        written: Written,
    ) -> Result<Written, CaptureError> {
        if !self.taint.contains(t.kind.name()) || self.rule_off == Some(CaptureRule::TaintRead) {
            return Ok(written);
        }
        let held = (t.session.clone(), self.tool_hash(t));
        if let Some(receipts) = self.reads.get(&held) {
            return Ok(match written {
                Written::New(r) if r.is_empty() => Written::Already(receipts.clone()),
                other => other,
            });
        }
        let key = self.session(&t.session).key.clone();
        let taint = self.taint_event(&key, t.kind.name(), None);
        let more = self.write_records(vec![taint], Vec::new())?.into_receipts();
        self.reads.insert(held, more.clone());
        let mut receipts = written.into_receipts();
        receipts.extend(more);
        Ok(Written::New(receipts))
    }

    /// A model's flag of a turn of its own session (contract section
    /// 9.2): a `taint` event of the session naming the turn, written at
    /// once, so the session is tainted from that turn on. `record` when
    /// the fold grades no such record; `not-own-session` when it is not
    /// the session's own. A second flag of the turn writes nothing and
    /// returns the first's receipts. A flag only adds taint: it clears
    /// none and writes no grade.
    pub(super) fn flag(&mut self, f: Flag) -> Result<Written, CaptureError> {
        if self.rule_off == Some(CaptureRule::Flag) {
            return Ok(nothing());
        }
        let held = (f.session.clone(), f.record.clone());
        if let Some(receipts) = self.flags.get(&held) {
            return Ok(Written::Already(receipts.clone()));
        }
        let view = self.state.record(&f.record).ok_or(CaptureError::Record)?;
        let key = self
            .sessions
            .get(&f.session)
            .map(|s| s.key.clone())
            .filter(|key| view.session.as_deref() == Some(key.as_str()))
            .ok_or(CaptureError::NotOwnSession)?;
        let taint = self.taint_event(&key, FLAG, Some(&f.record));
        let written = self.write_records(vec![taint], Vec::new())?;
        self.flags.insert(held, written.receipts().to_vec());
        Ok(written)
    }

    /// A `taint` event of the session keyed `session`, by the service, at
    /// the capture clock: its source and the record a flag names.
    fn taint_event(&mut self, session: &str, source: &str, record: Option<&RecordId>) -> Record {
        Record {
            kind: Kind::Taint,
            subject: Subject {
                kind: SubjectType::Session,
                key: session.to_string(),
            },
            actor: Actor::Service,
            at: format_millis(self.clock.now()),
            prev: Vec::new(),
            content: Content::Inline(Data::map([
                ("source", Data::text(source)),
                (
                    "record",
                    Data::List(record.iter().map(|id| Data::text(id.as_str())).collect()),
                ),
            ])),
            data: Data::Map(Default::default()),
        }
    }

    /// The keyed witness hash of a tool use's turn id, kind, input and
    /// output, each with its length: what the capturer keeps to know a
    /// second delivery, and no content.
    fn tool_hash(&self, t: &ToolUse) -> TextHash {
        let mut bytes = b"t".to_vec();
        let mut put = |b: &[u8]| {
            bytes.extend((b.len() as u64).to_be_bytes());
            bytes.extend(b);
        };
        put(&t.turn);
        put(t.kind.name().as_bytes());
        for part in [&t.input, &t.output] {
            put(form_name(part));
            put(&part.bytes);
        }
        self.vault.witness_hash(&bytes)
    }
}

fn form_name(part: &ToolPart) -> &'static [u8] {
    match part.form {
        Form::Text => b"text",
        Form::Json => b"json",
    }
}
