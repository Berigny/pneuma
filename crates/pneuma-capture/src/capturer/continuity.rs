//! Resume the numbered turns of the local trial after a cold open.
//! Only the vault's idempotency keys identify a saved session. The
//! caller cannot choose a stored session key, parent, or previous reply.
use pneuma_profile::{Data, FactLog, IdemParts, Kind, RecordId};
use pneuma_vault::{HitCheck, Ledger};

use super::{Capturer, Session};
use crate::{CaptureError, CapturePath, SessionRef};

// Each managed turn has two bodies. E80 caps a text scope at 4096.
const MAX_TURNS: usize = 2048;

fn field<'a>(data: &'a Data, name: &str) -> Result<&'a str, CaptureError> {
    data.get(name)
        .and_then(Data::as_text)
        .ok_or(CaptureError::Record)
}

fn edge(data: &Data, name: &str, expected: Option<&RecordId>) -> bool {
    match (data.get(name).and_then(Data::as_list), expected) {
        (Some([]), None) => true,
        (Some([value]), Some(id)) => value.as_text() == Some(id.as_str()),
        _ => false,
    }
}

impl<L: Ledger> Capturer<'_, L> {
    fn numbered_prompt(&self, s: &SessionRef, n: usize) -> Result<Option<RecordId>, CaptureError> {
        let key = self.vault.idem_key(&IdemParts::Prompt {
            client: s.client.name(),
            session: &s.id,
            prompt: format!("turn-{n}").as_bytes(),
        })?;
        Ok(self.vault.holder(&key))
    }

    /// Reconnect only a complete, linear, zero-timeout bridge history.
    /// This does not restore an unfinished reply, external context or an
    /// old return receipt. Refuse gaps and ambiguous version chains.
    pub fn next_numbered_turn(&mut self, s: &SessionRef) -> Result<usize, CaptureError> {
        if s.id.is_empty() || self.settings.idle_ms != Some(0) {
            return Err(CaptureError::Record);
        }
        let Some(anchor) = self.numbered_prompt(s, 1)? else {
            // Raw client turn names are intentionally absent from the
            // event log. Probe the supported range for a missing start.
            for n in 2..=MAX_TURNS {
                if self.numbered_prompt(s, n)?.is_some() {
                    return Err(CaptureError::Record);
                }
            }
            if self.sessions.contains_key(s) {
                return Err(CaptureError::Record);
            }
            return Ok(1);
        };
        let log = self.vault.facts();
        let first = log.by_id(&anchor).ok_or(CaptureError::Record)?;
        let key = field(&first.record.data, "session")?;
        let mut recovered = Session::new(key.to_string());
        let mut pending = None;
        let mut session_records = 0;
        for item in log.items() {
            let r = &item.record;
            if r.kind == Kind::Session && r.subject.key == key {
                session_records += 1;
            }
            if !matches!(r.kind, Kind::Prompt | Kind::Turn)
                || r.data.get("session").and_then(Data::as_text) != Some(key)
            {
                continue;
            }
            if field(&r.data, "scope")? != self.scope
                || field(&r.data, "client")? != s.client.name()
                || !matches!(self.vault.verify_hit(&item.id), Ok(HitCheck::Verified))
            {
                return Err(CaptureError::Record);
            }
            let turn = field(&r.data, "turn")?;
            if r.kind == Kind::Prompt {
                let next = recovered.turns.len() + 1;
                if pending.is_some()
                    || self.numbered_prompt(s, next)?.as_ref() != Some(&item.id)
                    || field(&r.data, "origin")? != "person"
                {
                    return Err(CaptureError::Record);
                }
                pending = Some((&item.id, turn));
            } else {
                let (prompt, expected) = pending.take().ok_or(CaptureError::Record)?;
                if turn != expected
                    || !edge(&r.data, "prompt", Some(prompt))
                    || !edge(&r.data, "previous", recovered.previous.as_ref())
                    || field(&r.data, "path")? != CapturePath::HookStop.name()
                {
                    return Err(CaptureError::Record);
                }
                let raw = format!("turn-{}", recovered.turns.len() + 1).into_bytes();
                recovered.turns.insert(raw, turn.to_string());
                recovered.previous = Some(item.id.clone());
            }
        }
        let next = recovered.turns.len() + 1;
        if next == 1 || next > MAX_TURNS || pending.is_some() || session_records != 1 {
            return Err(CaptureError::Record);
        }
        // A client may have reused this label through ordinary capture
        // after a restart. That suffix can have a different stored key
        // and a gap, so checking only the immediate successor misses it.
        for n in next..=MAX_TURNS {
            if self.numbered_prompt(s, n)?.is_some() {
                return Err(CaptureError::Record);
            }
        }
        if let Some(active) = self.sessions.get(s) {
            if active.key != key
                || active.turns != recovered.turns
                || active.previous != recovered.previous
                || active.open.turn_id().is_some()
                || active.waiting.is_some()
            {
                return Err(CaptureError::Record);
            }
        } else {
            recovered.recorded = true;
            self.sessions.insert(s.clone(), recovered);
        }
        Ok(next)
    }
}
