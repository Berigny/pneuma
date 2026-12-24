//! Facts that last (E52-T04, RULE-52-04): a candidate policy, beside the
//! shipped decay, that says for a derived fact whether fade ticks apply.
//!
//! The shipped decay gives an Established record a fade tick at each age
//! that is a multiple of seven periods and takes it out of recall at
//! three, 84 days after its write (design section 5). [`fade`] reads the
//! same grade history with `pneuma-grade`'s own [`ticks`] and the same
//! windows, and changes one thing: a fact marked as lasting, standing at
//! Established or above, takes no fade tick until it is superseded,
//! withdrawn or erased.
//!
//! A fact is marked in two ways, each a [`Mark`]: its predicate is in
//! [`Lasting`], a closed list under a version id, or the person copied or
//! attached a record it rests on, which the fold already counts. Whether a
//! newer value has taken a fact's place is E52-T03's answer; the caller
//! states it through [`Superseding`].
//!
//! The policy lifts no grade. A fact below Established ages exactly as the
//! shipped decay ages it, so a Thin one still rolls off a period after its
//! write. It counts whole periods and whole ticks, and nothing else. It
//! reads the fold and writes nothing: no record, no file and no event.
//! README.md lists the readings taken here.

use std::collections::BTreeSet;

use pneuma_decide::skip_states;
use pneuma_grade::{ticks, Grade, History, Windows};
use pneuma_profile::{Period, RecordId, Seq};
use pneuma_state::{Counted, State};

use crate::derived::{Accepted, Fact, Predicates, Proposer};

/// The id of a result's text form, its first line.
pub const SHAPE: &str = "lasting-fade/0";

/// The ages the ticket probes, in periods of four days: three, twelve and
/// sixty months. They are the ages the assistant eval's rare-fact probes
/// use (`spikes/assistant-eval`, `RARE_AFTER`), so E52-T07 measures at the
/// same ones: a year is 92 periods (368 days), three months a quarter of
/// that, and sixty months 456 periods (1,824 days). The policy itself
/// counts periods only and has no month.
pub const PROBES: [(&str, i64); 3] = [("3m", 23), ("12m", 92), ("60m", 456)];

/// A closed list of the predicates whose facts last, under a version id.
/// It is written against one version of a predicate list, and a change to
/// either is a new version of this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lasting {
    /// The list's version id.
    pub version: &'static str,
    /// The version id of the predicate list its names come from.
    pub over: &'static str,
    /// The predicates whose facts last.
    pub names: &'static [&'static str],
}

/// The spike's list, over `lasting-facts-predicates/0`: what holds of a
/// person until something says otherwise. `leaves` and `visits` say what
/// someone does and are left out.
pub const LASTING: Lasting = Lasting {
    version: "lasting-facts-lasting/0",
    over: "lasting-facts-predicates/0",
    names: &["allergic-to", "born-in", "lives-in", "works-at"],
};

impl Lasting {
    /// Whether the list names this predicate.
    pub fn holds(&self, predicate: &str) -> bool {
        self.names.contains(&predicate)
    }

    /// Whether the list can be used with a predicate list: it has a
    /// version, it is written against that list's version, and each of its
    /// names is there once and is a predicate of that list.
    pub fn well_formed(&self, list: &Predicates) -> bool {
        let once: BTreeSet<&str> = self.names.iter().copied().collect();
        !self.version.is_empty()
            && self.over == list.version
            && once.len() == self.names.len()
            && self.names.iter().all(|n| list.entry(n).is_some())
    }
}

/// An act of the person's that marks a record's facts as lasting: the two
/// the design counts as the person's own when a model's record is to
/// stand (design section 5). Opening a record is not one, nor the next
/// prompt, nor the project's setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Act {
    /// The person attached the record to a prompt.
    Attach,
    /// The person copied the record, or pasted or imported a copy of it.
    Copy,
}

impl Act {
    /// The act's name, as the fold names the item it counts.
    pub fn name(self) -> &'static str {
        match self {
            Act::Attach => "attach",
            Act::Copy => "copy",
        }
    }

    /// The act an item the fold counted stands for, if it is one.
    pub fn of(item: Counted) -> Option<Act> {
        match item {
            Counted::Attach => Some(Act::Attach),
            Counted::Copy => Some(Act::Copy),
            _ => None,
        }
    }
}

/// Why a fact is lasting.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mark {
    /// Its predicate is in the list.
    Predicate,
    /// The person's act on a record it rests on: the first one the fold
    /// counted for that record, by the seq of the fact that gave it.
    Act {
        /// The record.
        record: RecordId,
        /// What the person did.
        act: Act,
        /// The seq of the logged fact.
        seq: Seq,
    },
}

/// What ends a lasting fact's exemption.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum End {
    /// A newer value took its place, known from this period on.
    Superseded {
        /// The period it was superseded in.
        since: Period,
    },
    /// The person withdrew a record it rests on.
    Withdrawn {
        /// The record.
        record: RecordId,
    },
    /// A record it rests on is erased.
    Erased {
        /// The record.
        record: RecordId,
    },
    /// A record it rests on is tainted, so it supports nothing.
    Tainted {
        /// The record.
        record: RecordId,
    },
}

/// What the policy reads of one record, at the log position folded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The period it was written in.
    pub written: Period,
    /// Its final grade.
    pub grade: Grade,
    /// Its final grade as each period starts, from its write: the history
    /// the shipped decay counts fade ticks from.
    pub history: History,
    /// For a paste or import, whether a captured turn matches it; none for
    /// any other record.
    pub matched: Option<bool>,
    /// An erasure names it.
    pub erased: bool,
    /// The person's latest withdrawal or restore of it is a withdrawal.
    pub withdrawn: bool,
    /// Its session's taint reaches it.
    pub tainted: bool,
    /// The person's copies and attaches of it that the fold counted, each
    /// with the seq of the logged fact, in seq order.
    pub acts: Vec<(Act, Seq)>,
}

/// Where the policy reads records: the log folded to one position.
pub trait Records {
    /// The position read: the seq of the last item folded.
    fn head(&self) -> Seq;
    /// The record as it stands there, or none when no graded record of
    /// that id is held.
    fn record(&self, record: &RecordId) -> Option<Kept>;
}

/// The fold grades replies, notes, decisions and supersessions, and counts
/// the person's copies and attaches of each as items of its own.
impl Records for State {
    fn head(&self) -> Seq {
        State::head(self)
    }

    fn record(&self, record: &RecordId) -> Option<Kept> {
        let v = State::record(self, record)?;
        let mut acts: Vec<(Act, Seq)> = v
            .items
            .iter()
            .filter_map(|(item, seq)| Act::of(*item).map(|act| (act, *seq)))
            .collect();
        acts.sort_by_key(|(act, seq)| (*seq, *act));
        Some(Kept {
            written: v.written,
            grade: v.graded.grade,
            history: v.history.clone(),
            matched: v.matched,
            erased: v.erased,
            withdrawn: v.withdrawn,
            tainted: v.tainted,
            acts,
        })
    }
}

/// Whether a newer value has taken a fact's place. E52-T03 decides it;
/// this policy only asks.
pub trait Superseding {
    /// The period from which the fact is known to be superseded, as known
    /// at the log position `read`, or none while its value holds. It is the
    /// period of the record that brought the newer value.
    fn superseded(&self, fact: &Fact, read: Seq) -> Option<Period>;
}

/// No fact is superseded: the answer before E52-T03's is wired in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoneSuperseded;

impl Superseding for NoneSuperseded {
    fn superseded(&self, _: &Fact, _: Seq) -> Option<Period> {
        None
    }
}

/// The policy's lists and windows.
#[derive(Clone, Copy)]
pub struct Rules<'a> {
    /// The predicates whose facts last.
    pub lasting: &'a Lasting,
    /// The predicate list the facts were made under.
    pub predicates: &'a Predicates,
    /// The decay windows: the shipped ones, for a result to compare with
    /// the shipped decay.
    pub windows: &'a Windows,
}

/// What the policy reads. Nothing here can be written through.
#[derive(Clone, Copy)]
pub struct Reads<'a> {
    /// Each record as the fold has it.
    pub records: &'a dyn Records,
    /// Whether a fact is superseded.
    pub superseded: &'a dyn Superseding,
}

/// Why the policy gives no answer for a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Why {
    /// The lasting list cannot be used with the predicate list given: it
    /// has no version, it is written against another version, or it names
    /// a predicate twice or one that list does not hold.
    BadList,
    /// The fact was made under a predicate list other than the one the
    /// lasting list is written against.
    UnknownList,
    /// The predicate list has no predicate of the fact's name.
    UnknownPredicate,
    /// The fact was checked at a log position after the one read here.
    CheckedLater,
    /// The fact rests on no record.
    NoSource,
    /// The fold holds no graded record of that id at the position read.
    UnknownRecord,
    /// The period asked is before the record's write, or too far from it
    /// to count. It is never read as age 0.
    NoAge,
}

impl Why {
    /// The refusal's code.
    pub fn name(self) -> &'static str {
        match self {
            Why::BadList => "bad-list",
            Why::UnknownList => "unknown-list",
            Why::UnknownPredicate => "unknown-predicate",
            Why::CheckedLater => "checked-later",
            Why::NoSource => "no-source",
            Why::UnknownRecord => "unknown-record",
            Why::NoAge => "no-age",
        }
    }
}

/// One reason the policy gives no answer, and the citation it is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Refused {
    /// The citation, by its place in the fact's `rests_on`; none for the
    /// fact's own fields and the lists.
    pub source: Option<usize>,
    /// The reason.
    pub why: Why,
}

/// How one record a fact rests on has aged, under the shipped decay and
/// under the policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceFade {
    /// The record.
    pub record: RecordId,
    /// Its final grade as the fact reads it: at most Thin when a model
    /// proposed the fact.
    pub grade: Grade,
    /// Its age in periods: the period asked less the period of its write.
    pub age: u64,
    /// Its fade ticks under the shipped decay.
    pub shipped_ticks: u64,
    /// The fade ticks the policy counts.
    pub ticks: u64,
    /// The states recall skips it for under the shipped decay, with
    /// `tainted` added for a tainted record.
    pub shipped: Vec<&'static str>,
    /// The same under the policy's ticks.
    pub states: Vec<&'static str>,
}

/// How a fact has aged at one log position and one period.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fade {
    /// The fact's id.
    pub fact: String,
    /// The version id of the lasting list read.
    pub list: String,
    /// The log position read.
    pub read: Seq,
    /// The period asked.
    pub now: Period,
    /// The fact's grade at that position: the lowest among the records it
    /// rests on, and at most Thin when a model proposed it.
    pub grade: Grade,
    /// Why it is lasting, the list's mark first; empty when it is not.
    pub marks: Vec<Mark>,
    /// What has ended it, as of the period asked; empty while nothing has.
    pub ends: Vec<End>,
    /// Whether it takes no fade tick: it is marked, it stands at
    /// Established or above, and nothing has ended it.
    pub exempt: bool,
    /// The records it rests on, in the fact's order.
    pub sources: Vec<SourceFade>,
}

impl Fade {
    /// Whether the fact is in under the policy: no record it rests on is
    /// skipped.
    pub fn is_in(&self) -> bool {
        self.sources.iter().all(|s| s.states.is_empty())
    }

    /// Whether it is in under the shipped decay.
    pub fn shipped_in(&self) -> bool {
        self.sources.iter().all(|s| s.shipped.is_empty())
    }

    /// The result as text, the same bytes for the same result, with every
    /// number a decimal.
    pub fn text(&self) -> String {
        let mut out = format!(
            "{SHAPE}\nlist {}\nfact {}\nread {}\nnow {}\ngrade {}\nexempt {}\n",
            self.list,
            self.fact,
            self.read,
            self.now,
            self.grade.name(),
            u8::from(self.exempt)
        );
        for m in &self.marks {
            match m {
                Mark::Predicate => out.push_str("mark predicate\n"),
                Mark::Act { record, act, seq } => {
                    out.push_str(&format!("mark {} {record} {seq}\n", act.name()));
                }
            }
        }
        for e in &self.ends {
            let line = match e {
                End::Superseded { since } => format!("end superseded {since}\n"),
                End::Withdrawn { record } => format!("end withdrawn {record}\n"),
                End::Erased { record } => format!("end erased {record}\n"),
                End::Tainted { record } => format!("end tainted {record}\n"),
            };
            out.push_str(&line);
        }
        let listed = |states: &[&str]| match states {
            [] => "in".to_string(),
            some => some.join(","),
        };
        for s in &self.sources {
            out.push_str(&format!(
                "source {} {} {} {} {} {} {}\n",
                s.record,
                s.grade.name(),
                s.age,
                s.shipped_ticks,
                s.ticks,
                listed(&s.shipped),
                listed(&s.states)
            ));
        }
        out
    }
}

/// At most Thin, as E52-T02 caps a fact a model proposed.
fn capped(grade: Grade, by: Proposer) -> Grade {
    match (by, grade) {
        (Proposer::Model, Grade::Established | Grade::Durable) => Grade::Thin,
        (_, other) => other,
    }
}

/// How a fact has aged as of period `now`, at the log position the fold is
/// at, under the shipped decay and under the policy; or every reason no
/// answer is given.
///
/// The fact must have passed E52-T02's check at that position or an
/// earlier one. Each record it rests on is read again here, so one
/// withdrawn, erased or tainted since ends it. The check's own reading of
/// the bytes is not repeated: a caller serves a fact only after checking
/// it at the position served.
///
/// A marked fact at Established or above, which nothing has ended, takes
/// no fade tick. Once superseded it takes each tick that falls in a period
/// after the one it was superseded in, and none it passed while it lasted.
/// Every other fact takes the shipped ticks in full. The same fact against
/// the same log, lists, windows and period gives the same answer. It
/// writes nothing.
pub fn fade(
    accepted: &Accepted,
    rules: &Rules<'_>,
    from: &Reads<'_>,
    now: Period,
) -> Result<Fade, Vec<Refused>> {
    let fact = &accepted.fact;
    let read = from.records.head();
    let mut out = Vec::new();
    let mut refuse = |source: Option<usize>, why: Why| out.push(Refused { source, why });
    let usable = rules.lasting.well_formed(rules.predicates);
    if !usable {
        refuse(None, Why::BadList);
    }
    if fact.predicates != rules.lasting.over {
        refuse(None, Why::UnknownList);
    } else if usable && rules.predicates.entry(&fact.predicate).is_none() {
        refuse(None, Why::UnknownPredicate);
    }
    if accepted.read > read {
        refuse(None, Why::CheckedLater);
    }
    if fact.rests_on.is_empty() {
        refuse(None, Why::NoSource);
    }
    let mut held = Vec::new();
    for (n, c) in fact.rests_on.iter().enumerate() {
        let Some(kept) = from.records.record(&c.record) else {
            refuse(Some(n), Why::UnknownRecord);
            continue;
        };
        // The shipped count refuses a period before the write, which has
        // no age and is never read as 0. An age past what a period's
        // number can hold is refused here.
        let all = ticks(&kept.history, now.0, rules.windows).ok();
        let age = now.0.checked_sub(kept.written.0);
        let (Some(all), Some(age)) = (all, age) else {
            refuse(Some(n), Why::NoAge);
            continue;
        };
        held.push((&c.record, kept, age, all));
    }
    let Some(grade) = held
        .iter()
        .map(|(_, kept, ..)| capped(kept.grade, accepted.by))
        .min()
        .filter(|_| out.is_empty())
    else {
        return Err(out);
    };
    let mut marks = Vec::new();
    if rules.lasting.holds(&fact.predicate) {
        marks.push(Mark::Predicate);
    }
    let mut ends = Vec::new();
    let since = from
        .superseded
        .superseded(fact, read)
        .filter(|since| *since <= now);
    if let Some(since) = since {
        ends.push(End::Superseded { since });
    }
    for (id, kept, ..) in &held {
        let record = || (*id).clone();
        if let Some((act, seq)) = kept.acts.first() {
            marks.push(Mark::Act {
                record: record(),
                act: *act,
                seq: *seq,
            });
        }
        if kept.withdrawn {
            ends.push(End::Withdrawn { record: record() });
        }
        if kept.erased {
            ends.push(End::Erased { record: record() });
        }
        if kept.tainted {
            ends.push(End::Tainted { record: record() });
        }
    }
    // The claim's floor: only a fact at Established or above is spared.
    let lasts = !marks.is_empty() && grade >= Grade::Established;
    let exempt = lasts && ends.is_empty();
    // A fact that lasted until a newer value came keeps the ticks it was
    // spared. One a withdrawal, an erasure or a taint ended is out by that
    // alone, and its ticks are the shipped ones.
    let lasted_until = since.filter(|_| lasts && ends.len() == 1);
    let w = rules.windows;
    let mut sources = Vec::new();
    for (id, kept, age, all) in held {
        // The ticks up to the period it was superseded in are never taken.
        // One superseded before its own write never lasted, and takes them
        // all.
        let spared = match lasted_until {
            _ if exempt => all,
            Some(since) => ticks(&kept.history, since.0, w).unwrap_or(0),
            None => 0,
        };
        let taken = all.saturating_sub(spared);
        let own = capped(kept.grade, accepted.by);
        let states = |t: u64| {
            let mut s = skip_states(own, age, t, kept.matched, kept.erased, kept.withdrawn, w);
            if kept.tainted {
                s.push("tainted");
            }
            s
        };
        sources.push(SourceFade {
            record: id.clone(),
            grade: own,
            age: age.unsigned_abs(),
            shipped_ticks: all,
            ticks: taken,
            shipped: states(all),
            states: states(taken),
        });
    }
    Ok(Fade {
        fact: fact.id(),
        list: rules.lasting.version.to_string(),
        read,
        now,
        grade,
        marks,
        ends,
        exempt,
        sources,
    })
}
