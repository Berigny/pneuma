//! The events due as of the head (contract, section 7): each graded
//! record's lineage and age events, in log order of the record, then the
//! link events, by pair, then the events those link events make due once
//! logged, a relink's recount. Each is a record the service writes, read at
//! the head, with its `prev` and its deterministic `at`.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_decide::{Admission, How, LinkState, Outcome, Shipped};
use pneuma_evidence::json::Value;
use pneuma_evidence::time;
use pneuma_grade::{product, Grade, Graded, RecallState};
use pneuma_profile::{
    deterministic_at, parse_decimal, seal, Actor, Conclusion, Content, Data, Kind, LogItem, Period,
    Record, RecordId, RuleSetRef, RunStamp, Seq, Subject, SubjectType, Timestamp,
};

use crate::error::{Refusal, StateError};
use crate::fold::{every_order, Derived, Final, Fold};
use crate::json::{list, n, obj, s, strings, with};
use crate::log::{text, texts, Entry, Linked, Log, Pair};
use crate::order::in_order;
use crate::state::{RecordView, State};

/// The grade events that follow a change of grade (section 7.2).
pub(crate) const LINEAGE: [&str; 5] = [
    "written",
    "promoted",
    "demoted",
    "marked-disputed",
    "restored",
];

/// A link event's `because`, by the rule that decided it (decide
/// contract, reading 62).
const BECAUSE: [(&str, &str); 4] = [
    ("confirm-by-quote", "verified-quote"),
    ("confirm-by-joint-use", "joint-use"),
    ("confirm-by-shared-kind", "shared-kind"),
    ("retire-after-move", "moved"),
];

/// The sets a run stamp names.
#[derive(Clone, Copy)]
enum Set {
    Evidence,
    Links,
    Standing,
    Decay,
}

/// The log item every event of one `due_events` call reads at: the head
/// before the call, its seq, its `received_at` and that time's period.
#[derive(Clone, Copy)]
struct Read {
    seq: u64,
    time: Timestamp,
    period: Period,
}

/// An event's prev: the id and `at` of its subject's latest event in its
/// lane.
struct Prev {
    id: String,
    at: String,
}

/// A due event that cannot be written: a run gave what the fold cannot
/// read, which no shipped set does.
fn failed(head: u64, detail: impl Into<String>) -> Refusal {
    Refusal::at(StateError::RunFailed, head, detail)
}

impl State {
    /// The events due as of the head, read at the head in period `now`,
    /// which must be the period of the head's `received_at`
    /// (section 7.1); any other, or an empty fold, is `bad-period`. A list
    /// that holds a link event is followed by the events it makes due once
    /// logged, each read at the head too, so that the list written in one
    /// write batch leaves none due (section 7.4).
    pub fn due_events(&self, now: Period) -> Result<Vec<Record>, Refusal> {
        let Some(head) = self.log.entries.last() else {
            return Err(Refusal {
                error: StateError::BadPeriod,
                seq: None,
                detail: "an empty fold has no period".to_string(),
            });
        };
        let period = self.head_period().unwrap_or(Period(0));
        if now != period {
            return Err(Refusal::at(
                StateError::BadPeriod,
                head.seq,
                format!("the head's period is {}", period.0),
            ));
        }
        let read = Read {
            seq: head.seq,
            time: head.time,
            period,
        };
        let mut out = self.due_at(&read)?;
        // A list that holds a link event is folded over a copy of the fold,
        // in the write batch the writer writes the list in, here at the
        // head's time, and what is due then is listed too, still read at the
        // head. A link event takes its pair out of those a links run
        // decides, so this ends.
        let mut from = 0;
        let mut fold: Option<State> = None;
        while out[from..].iter().any(|e| e.kind == Kind::Link) {
            let base = fold.as_ref().unwrap_or(self);
            let next = base.written(&out[from..], &read, fold.is_none())?;
            from = out.len();
            out.extend(next.due_at(&read)?);
            fold = Some(next);
        }
        Ok(out)
    }

    /// The events due as of this fold's head, each read at `read`: the
    /// scratch fold asks each record, the layered fold only those it keeps
    /// as having an event due, in log order either way.
    fn due_at(&self, read: &Read) -> Result<Vec<Record>, Refusal> {
        let d = self
            .derived
            .as_ref()
            .ok_or_else(|| failed(read.seq, "an empty fold derives nothing"))?;
        let mut out = Vec::new();
        if self.scratch {
            for v in self.records() {
                self.grade_events(d, v, read, &mut out)?;
            }
        } else {
            for rid in self.layers.pending.values() {
                if let Some(v) = self.index.get(rid).and_then(|&i| self.views.get(i)) {
                    self.grade_events(d, v, read, &mut out)?;
                }
            }
        }
        self.link_events(d, read, &mut out)?;
        Ok(out)
    }

    /// A copy of the fold with `events` folded after its head at the read
    /// item's time, the first opening a write batch when `opens`. One it
    /// refuses is `run-failed` at the read seq, which no shipped set gives.
    fn written(&self, events: &[Record], read: &Read, opens: bool) -> Result<State, Refusal> {
        let mut fold = self.clone();
        for (i, e) in events.iter().enumerate() {
            let (id, _) = seal(e).map_err(|err| {
                failed(
                    read.seq,
                    format!("a due event does not seal: {}", err.code()),
                )
            })?;
            let item = LogItem {
                seq: Seq(fold.head().0 + 1),
                received_at: read.time,
                id,
                record: e.clone(),
            };
            fold.fold_item(&item, opens && i == 0).map_err(|r| {
                failed(
                    read.seq,
                    format!("a due event is refused: {} {}", r.error, r.detail),
                )
            })?;
        }
        Ok(fold)
    }

    /// The run stamp of an event read at `read`.
    fn stamp(
        &self,
        read: &Read,
        sets: &[Set],
        engine: bool,
        conclusions: Vec<Conclusion>,
    ) -> RunStamp {
        let sh = self.shipped;
        let rules = sets
            .iter()
            .map(|set| {
                let c = match set {
                    Set::Evidence => &sh.evidence,
                    Set::Links => &sh.links,
                    Set::Standing => &sh.standing,
                    Set::Decay => sh.decay.set(),
                };
                RuleSetRef {
                    set: c.id().to_string(),
                    hash: c.hash().to_string(),
                }
            })
            .collect();
        RunStamp {
            read: Seq(read.seq),
            period: read.period,
            rules,
            engine,
            conclusions,
            model: None,
        }
    }

    /// An event the service writes, read at `read`.
    fn event(
        read: &Read,
        kind: Kind,
        subject: Subject,
        prev: Option<&Prev>,
        inline: Data,
        stamp: &RunStamp,
    ) -> Result<Record, Refusal> {
        let head = read.seq;
        let mut ats = Vec::new();
        let mut ids = Vec::new();
        if let Some(p) = prev {
            ats.push(time::parse(&p.at).map_err(|_| failed(head, "a prev's at is no CER time"))?);
            ids.push(
                RecordId::parse(&p.id)
                    .ok_or_else(|| failed(head, "a prev's id is no record id"))?,
            );
        }
        Ok(Record {
            kind,
            subject,
            actor: Actor::Service,
            at: deterministic_at(read.time, &ats),
            prev: ids,
            content: Content::Inline(inline),
            data: stamp.to_data(),
        })
    }

    /// A record's due lineage event, then its due age event (section 7.2).
    fn grade_events(
        &self,
        d: &Derived,
        v: &RecordView,
        read: &Read,
        out: &mut Vec<Record>,
    ) -> Result<(), Refusal> {
        let head = read.seq;
        let rid = v.record.as_str();
        let f = &d.finals[rid];
        let plan = plan(&self.log, self.shipped, f, v, read.period, head)?;
        let mut prev = plan.last.map(|e| Prev {
            id: e.id.clone(),
            at: e.record.at.clone(),
        });
        let c = v.counts;
        let inline = |event: &str| {
            Data::map([
                (
                    "counts",
                    Data::map([
                        ("adaptation", Data::decimal(u64::from(c.adaptation))),
                        ("intact", Data::decimal(u64::from(c.intact))),
                        ("linked", Data::decimal(u64::from(c.linked))),
                        ("constraint", Data::decimal(u64::from(c.constraint))),
                    ]),
                ),
                ("product", Data::text(product(&f.levels).to_string())),
                ("counted", Data::text(f.graded.counted.name())),
                ("capped", Data::text(f.graded.capped.name())),
                ("grade", Data::text(f.graded.grade.name())),
                ("ticks", Data::decimal(v.ticks)),
                ("event", Data::text(event)),
            ])
        };
        let subject = Subject {
            kind: SubjectType::Record,
            key: rid.to_string(),
        };
        if let Some(lineage) = plan.lineage {
            let mut conclusions = Vec::new();
            for (pred, on) in [("demoted", f.demoted), ("disputed", f.disputed)] {
                if !on {
                    continue;
                }
                let atom = vec![pred.to_string(), rid.to_string()];
                let rules = d
                    .standing
                    .as_ref()
                    .and_then(|s| s.stamp.conclusions.iter().find(|c| c.atom == atom))
                    .map(|c| c.rules.clone())
                    .unwrap_or_default();
                conclusions.push(Conclusion {
                    set: self.shipped.standing.id().to_string(),
                    atom,
                    rules,
                    overturns: Vec::new(),
                });
            }
            let stamp = self.stamp(
                read,
                &[Set::Evidence, Set::Links, Set::Standing, Set::Decay],
                true,
                conclusions,
            );
            let e = State::event(
                read,
                Kind::Grade,
                subject.clone(),
                prev.as_ref(),
                inline(lineage),
                &stamp,
            )?;
            let (id, _) = seal(&e).map_err(|err| {
                failed(
                    head,
                    format!("a due grade event does not seal: {}", err.code()),
                )
            })?;
            prev = Some(Prev {
                id: id.as_str().to_string(),
                at: e.at.clone(),
            });
            out.push(e);
        }
        if let Some(age) = plan.age.filter(|_| !plan.keyed) {
            let stamp = self.stamp(read, &[Set::Decay], false, Vec::new());
            out.push(State::event(
                read,
                Kind::Grade,
                subject,
                prev.as_ref(),
                inline(age),
                &stamp,
            )?);
        }
        Ok(())
    }

    /// The link events due (section 7.3): each pair a proposal names, once
    /// the links set confirms it, and each confirmed pair one of whose
    /// records moved after its latest event, confirmed again or retired.
    fn link_events(&self, d: &Derived, read: &Read, out: &mut Vec<Record>) -> Result<(), Refusal> {
        let head = read.seq;
        let links = &self.log.links;
        // The scratch fold reads the moved and proposed pairs from the log
        // and the moves; the layered fold keeps them as they change.
        let (moved, proposed) = if self.scratch {
            (moved_pairs(links, &self.moves), proposed_pairs(links))
        } else {
            (
                self.layers.moved.iter().collect(),
                self.log.proposed.iter().collect(),
            )
        };
        let pairs = decided(&moved, &proposed, |r| {
            d.places.get(r).is_some_and(Option::is_some)
        });
        if pairs.is_empty() {
            return Ok(());
        }
        let mut involved: Vec<&String> = pairs
            .iter()
            .flat_map(|(a, b)| [a, b])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        involved.sort_by_key(|r| d.recs.get(*r).map(|x| x.seq));
        let inside = |r: &str| involved.iter().any(|x| x.as_str() == r);
        let records = involved.iter().map(|rid| {
            let r = &d.recs[*rid];
            let place = d.places[*rid]
                .as_ref()
                .map(|p| p.place.clone())
                .unwrap_or_default();
            let e = obj([
                ("id", s(rid.as_str())),
                ("seq", n(r.seq)),
                ("kind", s(r.kind.name())),
                ("place", s(place)),
            ]);
            match &r.session {
                Some(session) => with(e, "session", s(session.as_str())),
                None => e,
            }
        });
        // The uses between the records, from the evidence batches that name
        // them, in batch order.
        let batches: BTreeSet<usize> = involved
            .iter()
            .flat_map(|r| d.evidence.naming(r).map(|(b, _, _)| b))
            .collect();
        let mut uses: Vec<(&str, &str)> = Vec::new();
        for b in batches {
            let Some((_, got)) = d.evidence.batches.get(&b) else {
                continue;
            };
            for u in &got.uses {
                let u = d.evidence.effective(u);
                let pair = (u.reply.as_str(), u.record.as_str());
                if verified(u) && inside(pair.0) && inside(pair.1) && !uses.contains(&pair) {
                    uses.push(pair);
                }
            }
        }
        // The acts that name the records, in log order.
        let acts: BTreeMap<u64, &Entry> = involved
            .iter()
            .flat_map(|r| self.log.acts_naming(r).map(|e| (e.seq, e)))
            .collect();
        let mut joint = Vec::new();
        for e in acts.into_values() {
            let i = e.inline();
            // Each record once: an act whose `with` names its own subject
            // names it once (reading 14).
            let mut group: Vec<&str> = Vec::new();
            for r in std::iter::once(e.subject()).chain(texts(i, "with")) {
                if inside(r) && !group.contains(&r) {
                    group.push(r);
                }
            }
            if text(i, "act") == Some("attach") && group.len() >= 2 {
                joint.push(obj([("seq", n(e.seq)), ("records", strings(group))]));
            }
        }
        let fold = Fold {
            log: &self.log,
            shipped: self.shipped,
            without: self.without,
            order: self.order,
            scratch: self.scratch,
            recount_uses: false,
        };
        let batch = obj([
            ("read_seq", n(head)),
            ("records", list(records)),
            (
                "links",
                list(pairs.iter().map(|pair| {
                    let l = &links[*pair];
                    obj([
                        ("records", strings([pair.0.as_str(), pair.1.as_str()])),
                        ("seq", n(l.seq)),
                        ("state", s(l.state.as_str())),
                    ])
                })),
            ),
            (
                "moves",
                list(
                    self.moves_of(&involved, d)
                        .into_iter()
                        .map(|(r, seq)| obj([("record", s(r)), ("seq", n(seq))])),
                ),
            ),
            (
                "proposed",
                list(
                    pairs
                        .iter()
                        .filter(|p| proposed.contains(*p))
                        .map(|(a, b)| strings([a.as_str(), b.as_str()])),
                ),
            ),
            (
                "uses",
                list(
                    uses.iter()
                        .map(|(x, y)| obj([("reply", s(*x)), ("record", s(*y))])),
                ),
            ),
            ("joint_uses", list(joint)),
            ("taints", fold.taints(None)),
        ]);
        self.decide_links(read, &batch, &moved, out)
    }

    /// Runs the links set over a batch and writes an event for each pair it
    /// confirms or retires.
    fn decide_links(
        &self,
        read: &Read,
        batch: &Value,
        moved: &BTreeSet<&(String, String)>,
        out: &mut Vec<Record>,
    ) -> Result<(), Refusal> {
        let head = read.seq;
        let sh = self.shipped;
        let period = read.period;
        let order = self.order;
        let got = every_order(order, batch, |v| {
            let facts = sh.link_facts(&in_order(order, v)).map_err(|e| {
                (
                    StateError::RefusedBatch,
                    format!("the links set's builder: {e}"),
                )
            })?;
            sh.links(&facts, period)
                .map_err(|e| (StateError::RunFailed, format!("the links set: {e}")))
        })
        .map_err(|(error, detail)| Refusal::at(error, head, detail))?;
        for change in &got.value {
            let [a, b] = &change.pair;
            let pair = (a.clone(), b.clone());
            if matches!(change.state, LinkState::Refused | LinkState::Proposed) {
                if moved.contains(&pair) {
                    return Err(failed(
                        head,
                        format!(
                            "the links set left a moved link {}: {a},{b}",
                            change.state.name()
                        ),
                    ));
                }
                continue;
            }
            let mut because = Vec::new();
            for rule in &change.by {
                let Some((_, name)) = BECAUSE.iter().find(|(r, _)| r == rule) else {
                    return Err(failed(head, format!("no because for the rule {rule}")));
                };
                because.push(Data::text(*name));
            }
            let inline = Data::map([
                ("state", Data::text(change.state.name())),
                ("because", Data::set(because)),
            ]);
            let conclusion = Conclusion {
                set: sh.links.id().to_string(),
                atom: vec![change.state.name().to_string(), a.clone(), b.clone()],
                rules: change.by.clone(),
                overturns: Vec::new(),
            };
            let Some(Linked { id, at, .. }) = self.log.links.get(&pair) else {
                return Err(failed(
                    head,
                    format!("the links set decided a pair with no link: {a},{b}"),
                ));
            };
            let prev = Prev {
                id: id.clone(),
                at: at.clone(),
            };
            let stamp = self.stamp(read, &[Set::Links], true, vec![conclusion]);
            out.push(State::event(
                read,
                Kind::Link,
                Subject {
                    kind: SubjectType::Pair,
                    key: format!("{a},{b}"),
                },
                Some(&prev),
                inline,
                &stamp,
            )?);
        }
        Ok(())
    }
}

impl State {
    /// The moves of the records, in the order the fold made them: by seq,
    /// then in log order of the records. The scratch fold reads them from
    /// every move; the layered fold from each record's own.
    fn moves_of<'a>(&'a self, records: &[&'a String], d: &Derived) -> Vec<(&'a str, u64)> {
        if self.scratch {
            return self
                .moves
                .iter()
                .filter(|(r, _)| records.contains(&r))
                .map(|(r, seq)| (r.as_str(), *seq))
                .collect();
        }
        let mut out: Vec<(u64, u64, &str)> = Vec::new();
        for r in records {
            let at = d.recs.get(*r).map_or(0, |x| x.seq);
            for seq in self.layers.moves_of.get(*r).into_iter().flatten() {
                out.push((*seq, at, r.as_str()));
            }
        }
        out.sort_unstable();
        out.into_iter().map(|(seq, _, r)| (r, seq)).collect()
    }
}

/// What a record's grade events call for as of the head, in period `now`
/// (section 7.2): its latest grade event, the lineage event due, if any,
/// the age event its recall state or ticks call for, if any, and whether
/// an age event of the period holds that back (reading 25).
pub(crate) struct Plan<'a> {
    last: Option<&'a Entry>,
    lineage: Option<&'static str>,
    age: Option<&'static str>,
    keyed: bool,
}

impl Plan<'_> {
    /// Whether the record has an event due.
    pub(crate) fn due(&self) -> bool {
        self.lineage.is_some() || (self.age.is_some() && !self.keyed)
    }

    /// Whether the record's age event waits for the next period.
    pub(crate) fn held(&self) -> bool {
        self.age.is_some() && self.keyed
    }
}

/// A record's [`Plan`], read from its view, its grades and the grade
/// events the log holds of it: the latest, those since the latest lineage
/// event, and those stamped in the period.
pub(crate) fn plan<'a>(
    log: &'a Log,
    shipped: &Shipped,
    f: &Final,
    v: &RecordView,
    now: Period,
    head: u64,
) -> Result<Plan<'a>, Refusal> {
    let rid = v.record.as_str();
    let last = log.of_subject(Kind::Grade, rid).next_back();
    let was = last.map(|e| was_graded(e, head)).transpose()?;
    let lineage = lineage_name(was, f.graded, f.demoted, f.disputed);
    let name = |e: &'a Entry| text(e.inline(), "event").unwrap_or_default();
    // The age events since the latest lineage event, and the ticks the
    // latest grade event recorded, unless a lineage event is due.
    let (base_ticks, since): (u64, Vec<&str>) = if lineage.is_some() {
        (v.ticks, Vec::new())
    } else {
        let base = last
            .and_then(|e| text(e.inline(), "ticks"))
            .and_then(parse_decimal)
            .ok_or_else(|| failed(head, "the latest grade event's ticks are no decimal"))?;
        let since = log
            .of_subject(Kind::Grade, rid)
            .rev()
            .map(name)
            .take_while(|n| !LINEAGE.contains(n))
            .collect();
        (base, since)
    };
    let out_of_recall = [
        RecallState::RolledOff,
        RecallState::Expired,
        RecallState::Faded,
    ];
    let age = if out_of_recall.contains(&v.state) {
        Some(v.state.name()).filter(|name| !since.contains(name))
    } else if v.ticks > base_ticks {
        Some("fade-tick")
    } else {
        None
    };
    // An age event is keyed by its record, period and the decay set's
    // hash: one the log holds for this period holds back another until
    // the next (reading 25).
    let decay = shipped.decay.set();
    let keyed = log.aged(rid, now.0).any(|e| {
        RunStamp::from_data(&e.record.data).is_some_and(|s| {
            s.period == now
                && s.rules
                    .iter()
                    .any(|r| r.set == decay.id() && r.hash == decay.hash())
        })
    });
    Ok(Plan {
        last,
        lineage,
        age,
        keyed,
    })
}

/// The pairs whose latest link event is `confirmed` and one of whose
/// records moved after it (section 7.3).
fn moved_pairs<'l>(
    links: &'l BTreeMap<Pair, Linked>,
    moves: &[(String, u64)],
) -> BTreeSet<&'l Pair> {
    links
        .iter()
        .filter(|((a, b), l)| {
            l.state == "confirmed"
                && moves
                    .iter()
                    .any(|(r, seq)| (r == a || r == b) && *seq > l.seq)
        })
        .map(|(pair, _)| pair)
        .collect()
}

/// The pairs whose latest link event is `proposed`.
fn proposed_pairs(links: &BTreeMap<Pair, Linked>) -> BTreeSet<&Pair> {
    links
        .iter()
        .filter(|(_, l)| l.state == "proposed")
        .map(|(pair, _)| pair)
        .collect()
}

/// The pairs one links run decides, by pair: the moved and the proposed
/// whose two records both have a place (section 7.3).
fn decided<'l>(
    moved: &BTreeSet<&'l Pair>,
    proposed: &BTreeSet<&'l Pair>,
    placed: impl Fn(&str) -> bool,
) -> Vec<&'l Pair> {
    moved
        .union(proposed)
        .copied()
        .filter(|(a, b)| placed(a) && placed(b))
        .collect()
}

/// A use a links batch lists: a quote, or a use by id whose citation the
/// evidence set verified, whatever its outcome then (section 7.3).
fn verified(u: &Admission) -> bool {
    u.how == How::Quote || u.citation.state != Outcome::NotVerified
}

/// The counted, capped and final grades a logged grade event records.
fn was_graded(e: &Entry, head: u64) -> Result<Graded, Refusal> {
    let grade = |name: &str| -> Result<Grade, Refusal> {
        text(e.inline(), name)
            .and_then(Grade::from_name)
            .ok_or_else(|| failed(head, format!("the latest grade event's {name} is no grade")))
    };
    Ok(Graded {
        counted: grade("counted")?,
        capped: grade("capped")?,
        grade: grade("grade")?,
    })
}

/// The lineage event a record's grades now call for after its latest grade
/// event, which recorded `was`, or none (section 7.2; reading 24).
fn lineage_name(
    was: Option<Graded>,
    now: Graded,
    demoted: bool,
    disputed: bool,
) -> Option<&'static str> {
    let Some(was) = was else {
        return Some("written");
    };
    if was == now {
        return None;
    }
    let was_disputed = was.grade == Grade::Disputed && was.capped == Grade::Thin;
    let was_demoted = was.grade != was.capped && !was_disputed;
    // The flag that was on is off; at most one was.
    let lifted = if was_demoted {
        !demoted
    } else {
        was_disputed && !disputed
    };
    Some(if demoted && !was_demoted {
        "demoted"
    } else if disputed && !was_disputed {
        "marked-disputed"
    } else if lifted {
        "restored"
    } else if now.capped > was.capped || now.grade > was.grade {
        "promoted"
    } else {
        "demoted"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference's `_lineage_name` (`tools/ref/state.py`) for every
    /// pair of a latest grade event's grades and a record's grades now, each
    /// as `final_grade` gives them: `was>now` as counted, capped and final
    /// grade, each a letter (c, t, d, e, u for collapsed, thin, disputed,
    /// established, durable); then `d` for demoted, `x` for disputed or `-`;
    /// then the event, or `none`.
    const REFERENCE: &str = "
ccc>ccc-=none ccc>cccd=none ccc>ttt-=promoted ccc>ttcd=demoted
ccc>ttdx=marked-disputed ccc>eee-=promoted ccc>eedd=demoted
ccc>ett-=promoted ccc>etcd=demoted ccc>etdx=marked-disputed
ccc>uuu-=promoted ccc>uued=demoted ccc>utt-=promoted ccc>utcd=demoted
ccc>utdx=marked-disputed
ttc>ccc-=restored ttc>cccd=demoted ttc>ttt-=restored ttc>ttcd=none
ttc>ttdx=marked-disputed ttc>eee-=restored ttc>eedd=promoted
ttc>ett-=restored ttc>etcd=demoted ttc>etdx=marked-disputed
ttc>uuu-=restored ttc>uued=promoted ttc>utt-=restored ttc>utcd=demoted
ttc>utdx=marked-disputed
ttt>ccc-=demoted ttt>cccd=demoted ttt>ttt-=none ttt>ttcd=demoted
ttt>ttdx=marked-disputed ttt>eee-=promoted ttt>eedd=demoted
ttt>ett-=demoted ttt>etcd=demoted ttt>etdx=marked-disputed
ttt>uuu-=promoted ttt>uued=demoted ttt>utt-=demoted ttt>utcd=demoted
ttt>utdx=marked-disputed
ttd>ccc-=restored ttd>cccd=demoted ttd>ttt-=restored ttd>ttcd=demoted
ttd>ttdx=none ttd>eee-=restored ttd>eedd=demoted ttd>ett-=restored
ttd>etcd=demoted ttd>etdx=demoted ttd>uuu-=restored ttd>uued=demoted
ttd>utt-=restored ttd>utcd=demoted ttd>utdx=demoted
etc>ccc-=restored etc>cccd=demoted etc>ttt-=restored etc>ttcd=demoted
etc>ttdx=marked-disputed etc>eee-=restored etc>eedd=promoted
etc>ett-=restored etc>etcd=none etc>etdx=marked-disputed
etc>uuu-=restored etc>uued=promoted etc>utt-=restored etc>utcd=demoted
etc>utdx=marked-disputed
ett>ccc-=demoted ett>cccd=demoted ett>ttt-=demoted ett>ttcd=demoted
ett>ttdx=marked-disputed ett>eee-=promoted ett>eedd=demoted
ett>ett-=none ett>etcd=demoted ett>etdx=marked-disputed
ett>uuu-=promoted ett>uued=demoted ett>utt-=demoted ett>utcd=demoted
ett>utdx=marked-disputed
etd>ccc-=restored etd>cccd=demoted etd>ttt-=restored etd>ttcd=demoted
etd>ttdx=demoted etd>eee-=restored etd>eedd=demoted etd>ett-=restored
etd>etcd=demoted etd>etdx=none etd>uuu-=restored etd>uued=demoted
etd>utt-=restored etd>utcd=demoted etd>utdx=demoted
eed>ccc-=restored eed>cccd=demoted eed>ttt-=restored eed>ttcd=demoted
eed>ttdx=marked-disputed eed>eee-=restored eed>eedd=none
eed>ett-=restored eed>etcd=demoted eed>etdx=marked-disputed
eed>uuu-=restored eed>uued=promoted eed>utt-=restored eed>utcd=demoted
eed>utdx=marked-disputed
eee>ccc-=demoted eee>cccd=demoted eee>ttt-=demoted eee>ttcd=demoted
eee>ttdx=marked-disputed eee>eee-=none eee>eedd=demoted eee>ett-=demoted
eee>etcd=demoted eee>etdx=marked-disputed eee>uuu-=promoted
eee>uued=demoted eee>utt-=demoted eee>utcd=demoted
eee>utdx=marked-disputed
utc>ccc-=restored utc>cccd=demoted utc>ttt-=restored utc>ttcd=demoted
utc>ttdx=marked-disputed utc>eee-=restored utc>eedd=promoted
utc>ett-=restored utc>etcd=demoted utc>etdx=marked-disputed
utc>uuu-=restored utc>uued=promoted utc>utt-=restored utc>utcd=none
utc>utdx=marked-disputed
utt>ccc-=demoted utt>cccd=demoted utt>ttt-=demoted utt>ttcd=demoted
utt>ttdx=marked-disputed utt>eee-=promoted utt>eedd=demoted
utt>ett-=demoted utt>etcd=demoted utt>etdx=marked-disputed
utt>uuu-=promoted utt>uued=demoted utt>utt-=none utt>utcd=demoted
utt>utdx=marked-disputed
utd>ccc-=restored utd>cccd=demoted utd>ttt-=restored utd>ttcd=demoted
utd>ttdx=demoted utd>eee-=restored utd>eedd=demoted utd>ett-=restored
utd>etcd=demoted utd>etdx=demoted utd>uuu-=restored utd>uued=demoted
utd>utt-=restored utd>utcd=demoted utd>utdx=none
uue>ccc-=restored uue>cccd=demoted uue>ttt-=restored uue>ttcd=demoted
uue>ttdx=marked-disputed uue>eee-=restored uue>eedd=demoted
uue>ett-=restored uue>etcd=demoted uue>etdx=marked-disputed
uue>uuu-=restored uue>uued=none uue>utt-=restored uue>utcd=demoted
uue>utdx=marked-disputed
uuu>ccc-=demoted uuu>cccd=demoted uuu>ttt-=demoted uuu>ttcd=demoted
uuu>ttdx=marked-disputed uuu>eee-=demoted uuu>eedd=demoted
uuu>ett-=demoted uuu>etcd=demoted uuu>etdx=marked-disputed uuu>uuu-=none
uuu>uued=demoted uuu>utt-=demoted uuu>utcd=demoted
uuu>utdx=marked-disputed
";

    fn grades(letters: &str) -> Graded {
        let g: Vec<Grade> = letters
            .chars()
            .map(|c| match c {
                'c' => Grade::Collapsed,
                't' => Grade::Thin,
                'd' => Grade::Disputed,
                'e' => Grade::Established,
                'u' => Grade::Durable,
                other => panic!("no grade {other}"),
            })
            .collect();
        Graded {
            counted: g[0],
            capped: g[1],
            grade: g[2],
        }
    }

    fn linked(seq: u64, state: &str) -> Linked {
        Linked {
            seq,
            state: state.to_string(),
            id: String::new(),
            at: String::new(),
        }
    }

    fn pair(a: &str, b: &str) -> Pair {
        (a.to_string(), b.to_string())
    }

    #[test]
    fn a_confirmed_pair_moved_after_its_event_and_a_proposed_pair_are_decided() {
        let links: BTreeMap<Pair, Linked> = [
            (pair("a", "b"), linked(5, "confirmed")),
            (pair("c", "d"), linked(5, "confirmed")),
            (pair("e", "f"), linked(5, "retired")),
            (pair("g", "h"), linked(5, "proposed")),
            (pair("i", "j"), linked(5, "proposed")),
            (pair("k", "l"), linked(5, "confirmed")),
        ]
        .into_iter()
        .collect();
        // a moves after its pair's event, d at it, e after a retired pair's,
        // l after its pair's and x outside every pair.
        let moves: Vec<(String, u64)> = [("a", 6), ("d", 5), ("e", 7), ("x", 9), ("l", 8)]
            .into_iter()
            .map(|(r, s)| (r.to_string(), s))
            .collect();
        let moved = moved_pairs(&links, &moves);
        assert_eq!(
            moved,
            [&pair("a", "b"), &pair("k", "l")].into_iter().collect()
        );
        let proposed = proposed_pairs(&links);
        assert_eq!(
            proposed,
            [&pair("g", "h"), &pair("i", "j")].into_iter().collect()
        );
        // h has no place, so its pair waits.
        let got = decided(&moved, &proposed, |r| r != "h");
        assert_eq!(got, [&pair("a", "b"), &pair("i", "j"), &pair("k", "l")]);
    }

    #[test]
    fn a_links_batch_lists_quotes_and_verified_uses_by_id() {
        let judged = |state| pneuma_decide::Judged {
            state,
            by: Vec::new(),
        };
        let used = |how, citation| Admission {
            reply: "r".to_string(),
            record: "y".to_string(),
            how,
            citation: judged(citation),
            later_citation: judged(Outcome::Admitted),
            quote_constraint: None,
        };
        for (how, citation, want) in [
            (How::Quote, Outcome::NotVerified, true),
            (How::Quote, Outcome::Admitted, true),
            (How::Id, Outcome::Admitted, true),
            (How::Id, Outcome::Refused, true),
            (How::Id, Outcome::Outranked, true),
            (How::Id, Outcome::NotVerified, false),
        ] {
            assert_eq!(verified(&used(how, citation)), want, "{how:?} {citation:?}");
        }
    }

    #[test]
    fn each_lineage_event_is_the_references() {
        let rows: Vec<&str> = REFERENCE.split_whitespace().collect();
        assert_eq!(rows.len(), 210);
        for row in rows {
            let (change, want) = row.split_once('=').expect("a row");
            let (was, now) = change.split_once('>').expect("a change");
            let (now, flag) = now.split_at(3);
            let got = lineage_name(Some(grades(was)), grades(now), flag == "d", flag == "x");
            assert_eq!(got.unwrap_or("none"), want, "{row}");
        }
        let any = grades("eee");
        assert_eq!(lineage_name(None, any, false, false), Some("written"));
    }
}
