//! The lines of a log or an export read as the verifier reads them
//! (contract section 4): each line's `received_at`, every pneuma record
//! that passes CER's object check and the profile check into a fact log,
//! the records that break the profile, the tombstones, and the newest
//! checkpoint's size.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_evidence::object::check_value;
use pneuma_log::{parse_line, Body, Checkpoint, STORE_SYSTEM};
use pneuma_profile::{check_profile, Kind, LogItem, MemFactLog, RecordId, Seq, Timestamp};

use crate::finding::{Finding, Found};

/// What the verifier read from a log's lines up to a seq.
#[derive(Debug, Default)]
pub(crate) struct Read {
    /// Every pneuma record that passed both checks, by seq.
    pub facts: MemFactLog,
    /// Each line's `received_at`, by seq, CER's own lines included.
    pub received: BTreeMap<u64, Timestamp>,
    /// The records that break the profile.
    pub broken: Vec<Found>,
    /// How many pneuma objects were checked against the profile.
    pub records: u64,
    /// The records a tombstone names.
    pub erased: BTreeSet<RecordId>,
    /// The size of the newest checkpoint read, 0 with none.
    pub covered: u64,
}

impl Read {
    /// Read lines, in seq order, up to seq `as_of`. A line that does not
    /// parse, an object CER's check refuses or whose id is not its entry's
    /// ref, and an attestation, give nothing here: CER's verifier reports
    /// each (contract, reading 6).
    pub(crate) fn lines<'a>(lines: impl IntoIterator<Item = &'a [u8]>, as_of: u64) -> Read {
        let mut read = Read::default();
        for bytes in lines {
            let Ok(line) = parse_line(bytes) else {
                continue;
            };
            let seq = line.entry.seq;
            if seq > as_of {
                break;
            }
            if let Ok(at) = pneuma_evidence::time::parse(&line.entry.received_at) {
                read.received.insert(seq, at);
            }
            let Body::Object(value) = line.body else {
                continue;
            };
            let Ok(checked) = check_value(value) else {
                continue;
            };
            if checked.id != line.entry.reference {
                continue;
            }
            let system = checked
                .value
                .get("subject")
                .and_then(|s| s.get("system"))
                .and_then(|s| s.as_str());
            if system == Some(STORE_SYSTEM) {
                if let Ok(c) = Checkpoint::from_object(&checked) {
                    read.covered = c.size;
                }
                continue;
            }
            read.records += 1;
            read.record(seq, &checked.id, &checked.value);
        }
        read
    }

    /// A pneuma object at `seq`: into the fact log when the profile check
    /// passes, else a `profile-invalid` finding naming the first rule it
    /// breaks.
    fn record(&mut self, seq: u64, id: &str, value: &pneuma_evidence::json::Value) {
        let broken = |factor: &str| Found {
            finding: Finding::ProfileInvalid,
            seq: Some(Seq(seq)),
            record: Some(id.to_string()),
            factor: factor.to_string(),
        };
        let record = match check_profile(value) {
            Ok(record) => record,
            Err(problems) => {
                let rule = problems.first().map_or("profile", |p| p.code());
                self.broken.push(broken(rule));
                return;
            }
        };
        let (Some(rid), Some(&received_at)) = (RecordId::parse(id), self.received.get(&seq)) else {
            self.broken.push(broken("id"));
            return;
        };
        if record.kind == Kind::Erasure {
            self.erased.extend(RecordId::parse(&record.subject.key));
        }
        // CER's check refuses a line whose seq or time goes back, so the
        // fact log takes every record that reaches it.
        let pushed = self.facts.push(LogItem {
            seq: Seq(seq),
            received_at,
            id: rid,
            record,
        });
        if pushed.is_err() {
            self.broken.push(broken("seq-order"));
        }
    }
}
