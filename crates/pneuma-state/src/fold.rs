//! Everything the fold derives from its items as of the head (contract,
//! sections 4 to 6): each graded record's own fields, the copy groups, one
//! evidence run per write batch, the links in force, the items each record
//! counts, its counts and cap, its place, and the standing run with the
//! final grades. Nothing here keeps state between seqs but the memo of runs
//! by their batch, which changes no answer.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_decide::{
    Admissions, Decision, How, Outcome, Places, Shipped, Standings, Stands, COPY_GROUP, COPY_PATHS,
    COUNTS,
};
use pneuma_evidence::canon;
use pneuma_evidence::json::Value;
use pneuma_grade::{
    counted_grade, final_grade, intact_count, levels, Counts, Graded, IntactChecks, Levels,
    Standing,
};
use pneuma_profile::{day_of, period_of, Actor, Kind, Period};

use crate::counted::Counted;
use crate::error::{Refusal, StateError};
use crate::json::{list, n, obj, s, strings, with};
use crate::log::{agent_session, text, texts, Entry, Log, AGENT, GRADED, MODEL, USES};
use crate::order::{first_differing, in_order, Order};

/// A turn's provenance: all five labels give its one intact item
/// (section 4.1).
const PROVENANCE: [&str; 5] = ["actor", "client", "model", "prompt-origin", "turn-id"];

/// A graded record's own fields (section 4.1).
#[derive(Clone, Debug)]
pub(crate) struct Rec {
    pub seq: u64,
    pub kind: Kind,
    pub batch: usize,
    pub written: Period,
    pub session: Option<String>,
    pub scope: Option<String>,
    pub client: Option<String>,
    pub turn: Option<String>,
    pub path: Option<String>,
    pub labels: Vec<String>,
    pub prompt: Vec<String>,
    pub previous: Vec<String>,
    pub target: Option<String>,
}

impl Rec {
    fn of(e: &Entry) -> Rec {
        let data = &e.record.data;
        let model = MODEL.contains(&e.kind());
        let owned = |v: Option<&str>| v.map(str::to_string);
        let all = |member: &str| {
            texts(data, member)
                .into_iter()
                .map(str::to_string)
                .collect()
        };
        Rec {
            seq: e.seq,
            kind: e.kind(),
            batch: e.batch,
            written: period_of(e.time),
            session: owned(
                model
                    .then(|| agent_session(&e.record.actor))
                    .flatten()
                    .or_else(|| text(data, "session")),
            ),
            scope: owned(text(data, "scope")),
            client: owned(text(data, "client")),
            turn: owned(text(data, "turn")),
            path: if model {
                None
            } else {
                owned(text(data, "path"))
            },
            labels: all("labels"),
            prompt: all("prompt"),
            previous: all("previous"),
            target: owned(text(data, "target")),
        }
    }

    pub fn is_model(&self) -> bool {
        MODEL.contains(&self.kind)
    }

    /// A paste or import: the person's copy, not the app's own capture.
    pub fn is_copy(&self) -> bool {
        self.path
            .as_deref()
            .is_some_and(|p| COPY_PATHS.contains(&p))
    }
}

/// A taint event of the log (decide contract, section 4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaintEvent {
    /// The session it taints.
    pub session: String,
    /// Its own seq.
    pub seq: u64,
    /// Its source: a tool kind, `received` or `flag`.
    pub source: String,
    /// For a model's flag, the seq it taints from, at or before its own.
    pub from: Option<u64>,
}

/// A taint event's source for a model's flag of a turn of its own session.
pub const FLAG: &str = "flag";

/// The person's act that clears a record's taint.
pub const CLEARED: &str = "taint-cleared";

/// The person's act that takes a record out of what is served (design 6,
/// "Withdrawal and erasure").
pub const WITHDRAW: &str = "withdraw";

/// The person's act that serves a withdrawn record again.
pub const RESTORE: &str = "restore";

/// A session record's `how` when its client named no parent.
const NOT_GIVEN: &str = "not-given";

/// The session records as of a seq: each session's parent, if it names one
/// (section 4.3, reading 56).
struct Families<'a> {
    known: BTreeMap<&'a str, Option<&'a str>>,
}

impl<'a> Families<'a> {
    /// A session's family: the oldest session its chain of parents reaches.
    /// The chain stops at a session whose record names no parent, or whose
    /// parent has no record; when it comes back to a session it passed, the
    /// session's parent is treated as not given and it is its own family.
    fn family<'s>(&self, session: &'s str) -> &'s str
    where
        'a: 's,
    {
        let mut cur = session;
        let mut passed = BTreeSet::from([session]);
        loop {
            let Some(Some(parent)) = self.known.get(cur) else {
                return cur;
            };
            if !self.known.contains_key(parent) {
                return cur;
            }
            if !passed.insert(*parent) {
                return session;
            }
            cur = parent;
        }
    }
}

/// A pair's latest link event: its seq, state, id and `at` (section 4.4).
#[derive(Clone, Debug)]
pub(crate) struct Linked {
    pub seq: u64,
    pub state: String,
    pub id: String,
    pub at: String,
}

/// A record's counts (section 4.2): intact, each factor's items, and adaptation
/// by item in [`Counted::ADAPTATION`]'s order.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Tally {
    pub counts: Counts,
    pub adaptation: [u32; 6],
}

impl Tally {
    /// A count by the name a standing batch writes it under
    /// ([`COUNTS`]).
    fn named(&self, name: &str) -> u32 {
        match name {
            "intact" => self.counts.intact,
            "linked" => self.counts.linked,
            "constraint" => self.counts.constraint,
            adaptation => Counted::ADAPTATION
                .iter()
                .position(|c| c.name() == adaptation)
                .map_or(0, |i| self.adaptation[i]),
        }
    }
}

/// A record's items, each with the seq of the fact that gives it.
pub(crate) type ItemList = Vec<(Counted, u64)>;

/// The standing run as of the head: each record's (demoted, disputed),
/// each supersession's and contradiction's state in log order, and the
/// decision, none when the log holds neither.
#[derive(Default)]
struct StandingRun {
    flags: BTreeMap<String, (bool, bool)>,
    made: Vec<MadeState>,
    decision: Option<Decision<Standings>>,
}

/// A record's place in force, as its place run decides it (section 5.3).
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    pub place: String,
    pub also: Vec<String>,
    pub source: String,
    pub claims: Vec<(String, pneuma_decide::State)>,
}

/// A record's three grades, levels and standing flags.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Final {
    pub levels: Levels,
    pub graded: Graded,
    pub demoted: bool,
    pub disputed: bool,
}

/// A supersession's or contradiction's state (section 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeState {
    /// The supersession or contradiction.
    pub id: String,
    /// Its state, as the standing run decides it.
    pub state: Stands,
}

/// What the fold derives as of the head.
#[derive(Clone, Debug)]
pub(crate) struct Derived {
    /// Every graded record's id, in log order.
    pub order: Vec<String>,
    pub recs: BTreeMap<String, Rec>,
    /// Each evidence batch's write batch, read seq and decision, in batch
    /// order.
    pub evidence: Vec<(usize, u64, Admissions)>,
    pub links: BTreeMap<(String, String), Linked>,
    /// Each record's items, each with the seq of the fact that gives it,
    /// in [`Counted`]'s order, then by seq.
    pub items: BTreeMap<String, ItemList>,
    pub matched: BTreeMap<String, bool>,
    pub places: BTreeMap<String, Option<Placed>>,
    pub tallies: BTreeMap<String, Tally>,
    pub caps: BTreeMap<String, bool>,
    pub finals: BTreeMap<String, Final>,
    pub made: Vec<MadeState>,
    pub standing: Option<Decision<Standings>>,
    pub tainted: BTreeSet<String>,
    pub erased: BTreeSet<String>,
    pub withdrawn: BTreeSet<String>,
}

/// A run's refusal, kept with its batch so a second ask refuses alike.
pub(crate) type Failure = (StateError, String);

/// The runs the fold has asked for, by their batch's canonical text: a
/// fold that asks the same of a set twice runs it once. Beside them, what
/// a fold one item at a time keeps whole between seqs (reading 52): each
/// write batch's evidence, and each record's place by the items it read.
#[derive(Clone, Debug, Default)]
pub(crate) struct Runs {
    place: BTreeMap<String, Result<Places, Failure>>,
    evidence: BTreeMap<String, Result<Admissions, Failure>>,
    standing: BTreeMap<String, Result<Decision<Standings>, Failure>>,
    /// Each write batch with graded records, in batch order, with its
    /// evidence as last derived.
    batches: Vec<KeptBatch>,
    /// Each record's place, with the items its place batch read: the
    /// record, its claims and their retractions, each by seq and id.
    placed: BTreeMap<String, (Vec<(u64, String)>, Placed)>,
    /// The evidence and place batches the last derive built.
    built: [usize; 2],
}

/// A write batch's evidence kept whole: the batch, its first and last
/// seq, its decision if it had a use or copy to decide, and the counted
/// uses it added. The log only grows, and a refused item's seq is
/// forgotten as it comes off ([`Runs::forget_from`]), so a batch whose
/// seqs are as they were holds the same items; its evidence reads only
/// items up to its last seq, so it is the same evidence.
#[derive(Clone, Debug)]
struct KeptBatch {
    batch: usize,
    first: u64,
    last: u64,
    decided: Option<Admissions>,
    added: Vec<(String, String)>,
}

impl Runs {
    /// The batches whose runs are kept, by set: place, evidence, standing,
    /// each with what is kept whole beside its runs.
    pub(crate) fn kept(&self) -> [usize; 3] {
        [
            self.place.len() + self.placed.len(),
            self.evidence.len() + self.batches.len(),
            self.standing.len(),
        ]
    }

    /// The evidence and place batches the last derive built: a fold one
    /// item at a time builds at most one of each (T17).
    pub(crate) fn built(&self) -> [usize; 2] {
        self.built
    }

    /// Forgets what is kept whole from items at `seq` or later: a refused
    /// item's fold may keep its write batch's evidence, or a place that
    /// read it, before the refusal, and the item comes off the log.
    pub(crate) fn forget_from(&mut self, seq: u64) {
        let held = self.batches.partition_point(|k| k.last < seq);
        self.batches.truncate(held);
        self.placed
            .retain(|_, (read, _)| read.iter().all(|(at, _)| *at < seq));
    }
}

/// One set's run over one batch, kept by the batch's text in log order:
/// from the memo or run now, or, with `keep` off, run now and kept for no
/// one, as the scratch fold runs every batch. A batch the builder refuses
/// is `refused-batch`, a run that fails `run-failed`, both at `seq`.
fn memo<T: Clone + PartialEq>(
    memo: &mut BTreeMap<String, Result<T, Failure>>,
    batch: &Value,
    seq: u64,
    (keep, order): (bool, Option<Order>),
    run: impl Fn(&Value) -> Result<T, Failure>,
) -> Result<T, Refusal> {
    let got = if keep {
        memo.entry(canon::canonicalize(batch))
            .or_insert_with(|| every_order(order, batch, &run))
            .clone()
    } else {
        every_order(order, batch, &run)
    };
    got.map_err(|(error, detail)| Refusal::at(error, seq, detail))
}

/// A set's run over a batch; under [`Order::Every`], `run-failed` unless
/// the batch in every other order the seam tries, its lists' orders
/// combined, decides as the batch does, or, where the batch is refused,
/// is refused with the same code. A refusal's detail may name where in
/// the batch it found what it refuses, which moves with the order, so the
/// refusal given is the batch's as built.
pub(crate) fn every_order<T: PartialEq>(
    order: Option<Order>,
    batch: &Value,
    run: impl Fn(&Value) -> Result<T, Failure>,
) -> Result<T, Failure> {
    let got = run(batch);
    if order == Some(Order::Every) {
        let alike = |v: &Value| match (run(v), &got) {
            (Ok(a), Ok(b)) => a == *b,
            (Err((e, _)), Err((f, _))) => e == *f,
            _ => false,
        };
        if let Some(path) = first_differing(batch, alike) {
            return Err((
                StateError::RunFailed,
                format!("the batch decides otherwise with `{path}` in another order"),
            ));
        }
    }
    got
}

fn refused(set: &str, e: impl std::fmt::Display) -> Failure {
    (
        StateError::RefusedBatch,
        format!("the {set} set's builder: {e}"),
    )
}

fn failed(set: &str, e: impl std::fmt::Display) -> Failure {
    (StateError::RunFailed, format!("the {set} set: {e}"))
}

/// A count of items: a log a process holds never reaches 2^32.
fn count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// The fold's inputs as of the head: its items, the shipped sets, the
/// item the removal seam leaves out, if any, the order the order seam
/// gives each batch, if any, and whether runs are kept between seqs.
pub(crate) struct Fold<'a> {
    pub log: &'a Log,
    pub shipped: &'static Shipped,
    pub without: Option<Counted>,
    pub order: Option<Order>,
    pub scratch: bool,
}

impl Fold<'_> {
    /// Everything derived as of the head, or the refusal of the first run
    /// or builder that refuses: the evidence runs in batch order, then
    /// each record's place run, then the standing run.
    pub fn derive(&self, runs: &mut Runs) -> Result<Derived, Refusal> {
        runs.built = [0, 0];
        let head = self.log.head();
        let graded: Vec<&Entry> = self
            .log
            .entries
            .iter()
            .filter(|e| GRADED.contains(&e.kind()))
            .collect();
        let order: Vec<String> = graded.iter().map(|e| e.id.clone()).collect();
        let recs: BTreeMap<String, Rec> =
            graded.iter().map(|e| (e.id.clone(), Rec::of(e))).collect();
        let groups = self.groups(&recs, None);
        let evidence = self.evidence(&order, &recs, runs)?;
        let links = self.links_in_force();
        let (items, matched) = self.items(&order, &recs, &groups, &evidence, &links);
        let mut places = BTreeMap::new();
        for rid in &order {
            places.insert(rid.clone(), self.place(rid, &recs[rid], runs)?);
        }
        let mut tallies = BTreeMap::new();
        let mut caps = BTreeMap::new();
        for rid in &order {
            let mine = items.get(rid).map(Vec::as_slice).unwrap_or_default();
            tallies.insert(rid.clone(), tally(&recs[rid], mine));
            caps.insert(rid.clone(), self.capped(&recs[rid], mine));
        }
        let standing = self.standing(&order, &recs, &tallies, &caps, &mut runs.standing)?;
        let mut finals = BTreeMap::new();
        for rid in &order {
            let lv = levels(&tallies[rid].counts);
            let (demoted, disputed) = standing.flags.get(rid).copied().unwrap_or_default();
            let graded = final_grade(
                counted_grade(&lv),
                &Standing {
                    cap: caps[rid],
                    demoted,
                    disputed,
                },
            )
            .map_err(|e| {
                Refusal::at(
                    StateError::RunFailed,
                    head,
                    format!("{rid}'s final grade: {}", e.code()),
                )
            })?;
            finals.insert(
                rid.clone(),
                Final {
                    levels: lv,
                    graded,
                    demoted,
                    disputed,
                },
            );
        }
        let taints = self.taint_list(None);
        let cleared: BTreeSet<String> = self.cleared(None).into_iter().map(|(x, _)| x).collect();
        let tainted = order
            .iter()
            .filter(|rid| {
                let r = &recs[*rid];
                !cleared.contains(*rid)
                    && r.session.as_ref().is_some_and(|s| {
                        taints.iter().any(|t| {
                            &t.session == s
                                && match t.from {
                                    Some(from) => from <= r.seq,
                                    None => t.seq < r.seq,
                                }
                        })
                    })
            })
            .cloned()
            .collect();
        let erased = self.erased().into_keys().collect();
        let withdrawn = self.withdrawn();
        Ok(Derived {
            order,
            recs,
            evidence,
            links,
            items,
            matched,
            places,
            tallies,
            caps,
            finals,
            made: standing.made,
            standing: standing.decision,
            tainted,
            erased,
            withdrawn,
        })
    }

    /// The period of the item at a seq, the period a run read at it takes.
    fn period_at(&self, seq: u64) -> Period {
        self.log.at(seq).map_or(Period(0), |e| period_of(e.time))
    }

    // -- Taint and erasure

    /// Every taint event up to `upto`, or all of them, each with the seq
    /// a model's flag taints from: the seq of the turn it flagged, or its
    /// own when it names none (decide contract, section 4.1).
    pub fn taint_list(&self, upto: Option<u64>) -> Vec<TaintEvent> {
        self.log
            .of(Kind::Taint)
            .filter(|e| upto.is_none_or(|u| e.seq <= u))
            .map(|e| {
                let source = text(e.inline(), "source").unwrap_or_default().to_string();
                let from = (source == FLAG).then(|| {
                    texts(e.inline(), "record")
                        .first()
                        .and_then(|id| self.log.get(id))
                        .map_or(e.seq, |f| f.seq)
                });
                TaintEvent {
                    session: e.subject().to_string(),
                    seq: e.seq,
                    source,
                    from,
                }
            })
            .collect()
    }

    /// The taints as a batch lists them.
    pub fn taints(&self, upto: Option<u64>) -> Value {
        list(self.taint_list(upto).into_iter().map(|t| {
            let v = obj([
                ("session", s(t.session)),
                ("seq", n(t.seq)),
                ("source", s(t.source)),
            ]);
            match t.from {
                Some(from) => with(v, "from", n(from)),
                None => v,
            }
        }))
    }

    /// The person's clearings of a record's taint up to `upto`, or all of
    /// them: (record, seq) each.
    pub fn cleared(&self, upto: Option<u64>) -> Vec<(String, u64)> {
        self.log
            .of(Kind::Act)
            .filter(|e| upto.is_none_or(|u| e.seq <= u))
            .filter(|e| text(e.inline(), "act") == Some(CLEARED))
            .map(|e| (e.subject().to_string(), e.seq))
            .collect()
    }

    /// Each session's record as of seq `upto`, the first of its key
    /// (section 4.3, reading 56).
    fn families(&self, upto: u64) -> Families<'_> {
        let mut known = BTreeMap::new();
        for e in self.log.of(Kind::Session) {
            if e.seq > upto {
                continue;
            }
            let given = text(e.inline(), "how") != Some(NOT_GIVEN);
            let parent = texts(e.inline(), "parent")
                .first()
                .copied()
                .filter(|_| given);
            known.entry(e.subject()).or_insert(parent);
        }
        Families { known }
    }

    /// The records withdrawn as of the head: each whose latest withdrawal
    /// or restore, by seq, is a withdrawal (reading 58). No count reads
    /// it.
    pub fn withdrawn(&self) -> BTreeSet<String> {
        let mut latest: BTreeMap<&str, bool> = BTreeMap::new();
        for e in self.log.of(Kind::Act) {
            match text(e.inline(), "act") {
                Some(WITHDRAW) => latest.insert(e.subject(), true),
                Some(RESTORE) => latest.insert(e.subject(), false),
                _ => continue,
            };
        }
        latest
            .into_iter()
            .filter(|(_, withdrawn)| *withdrawn)
            .map(|(rid, _)| rid.to_string())
            .collect()
    }

    /// Each erased record with the seq of its first erasure.
    pub fn erased(&self) -> BTreeMap<String, u64> {
        let mut out = BTreeMap::new();
        for e in self.log.of(Kind::Erasure) {
            out.entry(e.subject().to_string()).or_insert(e.seq);
        }
        out
    }

    // -- Copy groups

    /// Each turn's copy group as of the head, or of seq `upto`: the turns
    /// the witness events join, a display witness (a turn's own) left out,
    /// each group in log order.
    pub fn groups(
        &self,
        recs: &BTreeMap<String, Rec>,
        upto: Option<u64>,
    ) -> BTreeMap<String, Vec<String>> {
        // Each turn a witness has joined, with its group's label: a turn of
        // the group. Joining two groups relabels the second's turns.
        let mut label: BTreeMap<String, String> = BTreeMap::new();
        for e in self.log.of(Kind::Witness) {
            let a = e.subject();
            let Some(b) = text(e.inline(), "copy") else {
                continue;
            };
            if a == b || upto.is_some_and(|u| e.seq > u) {
                continue;
            }
            let la = label
                .entry(a.to_string())
                .or_insert_with(|| a.to_string())
                .clone();
            let lb = label
                .entry(b.to_string())
                .or_insert_with(|| b.to_string())
                .clone();
            for l in label.values_mut() {
                if *l == lb {
                    l.clone_from(&la);
                }
            }
        }
        let mut by_label: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (x, l) in label {
            by_label.entry(l).or_default().push(x);
        }
        let mut out = BTreeMap::new();
        for mut g in by_label.into_values() {
            g.sort_by_key(|v| recs.get(v).map(|r| r.seq));
            for x in &g {
                out.insert(x.clone(), g.clone());
            }
        }
        out
    }

    // -- The evidence set, one batch per write batch (section 4.3)

    fn evidence(
        &self,
        order: &[String],
        recs: &BTreeMap<String, Rec>,
        runs: &mut Runs,
    ) -> Result<Vec<(usize, u64, Admissions)>, Refusal> {
        let keep = !self.scratch;
        let mut out = Vec::new();
        let mut counted: Vec<(String, String)> = Vec::new();
        // The batches kept whole, while each holds the items it held.
        let mut from = 0;
        if keep {
            let mut same = 0;
            for k in &runs.batches {
                let held = self
                    .log
                    .batches
                    .get(k.batch)
                    .is_some_and(|b| (b.first, b.last) == (k.first, k.last));
                if !held {
                    break;
                }
                if let Some(got) = &k.decided {
                    out.push((k.batch, k.last, got.clone()));
                }
                counted.extend(k.added.iter().cloned());
                from = k.batch + 1;
                same += 1;
            }
            runs.batches.truncate(same);
        }
        let erased = self.erased();
        let start = order.partition_point(|rid| recs[rid].batch < from);
        let mut owned: BTreeMap<usize, Vec<&String>> = BTreeMap::new();
        for rid in &order[start..] {
            owned.entry(recs[rid].batch).or_default().push(rid);
        }
        for (b, own) in owned {
            runs.built[1] += 1;
            let batch = &self.log.batches[b];
            let before = counted.len();
            let decided = match self.evidence_batch(b, &own, recs, &counted, &erased)? {
                None => None,
                Some(value) => {
                    let period = self.period_at(batch.last);
                    let shipped = self.shipped;
                    let order = self.order;
                    let got = memo(&mut runs.evidence, &value, batch.last, (keep, order), |v| {
                        let facts = shipped
                            .evidence_facts(&in_order(order, v))
                            .map_err(|e| refused("evidence", e))?;
                        shipped
                            .admit(&facts, period)
                            .map(|d| d.value)
                            .map_err(|e| failed("evidence", e))
                    })?;
                    let families = self.families(batch.last);
                    for u in &got.uses {
                        if u.later_citation.state != Outcome::Admitted {
                            continue;
                        }
                        let Some(session) = recs.get(&u.reply).and_then(|r| r.session.as_ref())
                        else {
                            continue;
                        };
                        let entry = (u.record.clone(), families.family(session).to_string());
                        if !counted.contains(&entry) {
                            counted.push(entry);
                        }
                    }
                    out.push((b, batch.last, got.clone()));
                    Some(got)
                }
            };
            if keep {
                runs.batches.push(KeptBatch {
                    batch: b,
                    first: batch.first,
                    last: batch.last,
                    decided,
                    added: counted[before..].to_vec(),
                });
            }
        }
        Ok(out)
    }

    /// The evidence batch of write batch `b`, or none when it has no use
    /// or copy to decide.
    fn evidence_batch(
        &self,
        b: usize,
        own: &[&String],
        recs: &BTreeMap<String, Rec>,
        counted: &[(String, String)],
        erased: &BTreeMap<String, u64>,
    ) -> Result<Option<Value>, Refusal> {
        let batch = &self.log.batches[b];
        let (first, last) = (batch.first, batch.last);
        let here: Vec<&Entry> = self.log.batch(b).iter().collect();
        let gone = |rid: &str| erased.get(rid).is_some_and(|seq| *seq < first);
        let mut uses: Vec<(String, String, &str)> = Vec::new();
        let mut verifies = BTreeSet::new();
        for e in &here {
            if e.kind() != Kind::Check {
                continue;
            }
            let check = text(e.inline(), "check").unwrap_or_default();
            if check == "verified" {
                verifies.insert(e.subject().to_string());
            }
            let Some((_, how)) = USES.iter().find(|(c, _)| *c == check) else {
                continue;
            };
            let Some(used) = texts(e.inline(), "record").first().copied() else {
                continue;
            };
            if !gone(used) {
                uses.push((e.subject().to_string(), used.to_string(), how));
            }
        }
        let groups = self.groups(recs, Some(last));
        let mut copies: Vec<Vec<String>> = Vec::new();
        let mut seen = BTreeSet::new();
        for rid in own {
            let g: Vec<&String> = groups
                .get(*rid)
                .map(|g| g.iter().filter(|v| !gone(v)).collect())
                .unwrap_or_default();
            let Some(key) = g.first() else {
                continue;
            };
            if !seen.insert((*key).clone()) {
                continue;
            }
            let member = |v: &&String| -> (String, u64, String) {
                let r = &recs[*v];
                ((*v).clone(), r.seq, r.path.clone().unwrap_or_default())
            };
            let mine: Vec<_> = g
                .iter()
                .filter(|v| recs[**v].batch == b)
                .map(member)
                .collect();
            let older: Vec<_> = g
                .iter()
                .filter(|v| recs[**v].batch < b)
                .map(member)
                .collect();
            if !older.is_empty() || mine.len() > 1 {
                copies.push(
                    cut_turns(mine, older)
                        .map_err(|detail| Refusal::at(StateError::RefusedBatch, last, detail))?,
                );
            }
        }
        if uses.is_empty() && copies.is_empty() {
            return Ok(None);
        }
        let mut named: BTreeSet<&String> = uses.iter().map(|(_, y, _)| y).collect();
        named.extend(copies.iter().flatten());
        let families = self.families(last);
        let entry = |rid: &String| {
            let r = &recs[rid];
            let mut v = obj([
                ("id", s(rid.as_str())),
                ("seq", n(r.seq)),
                ("kind", s(r.kind.name())),
                ("verifies", Value::Bool(verifies.contains(rid))),
            ]);
            if let Some(path) = &r.path {
                v = with(v, "path", s(path.as_str()));
            }
            if let Some(session) = &r.session {
                v = with(v, "session", s(session.as_str()));
                let family = families.family(session);
                if family != session {
                    v = with(v, "family", s(family));
                }
            }
            v
        };
        let mut earlier: Vec<&String> = named
            .iter()
            .filter(|v| !own.contains(*v))
            .copied()
            .collect();
        earlier.sort_by_key(|v| recs[*v].seq);
        let known = |y: &String| own.contains(&y) || named.contains(y);
        Ok(Some(obj([
            ("read_seq", n(last)),
            ("records", list(own.iter().map(|rid| entry(rid)))),
            ("earlier", list(earlier.into_iter().map(entry))),
            (
                "uses",
                list(uses.iter().map(|(x, y, how)| {
                    obj([
                        ("reply", s(x.as_str())),
                        ("record", s(y.as_str())),
                        ("how", s(*how)),
                    ])
                })),
            ),
            (
                "copies",
                list(copies.iter().map(|g| strings(g.iter().map(String::as_str)))),
            ),
            (
                "counted",
                list(
                    counted
                        .iter()
                        .filter(|(y, _)| known(y))
                        .map(|(y, session)| {
                            obj([("record", s(y.as_str())), ("session", s(session.as_str()))])
                        }),
                ),
            ),
            ("taints", self.taints(Some(last))),
            (
                "cleared",
                list(
                    self.cleared(Some(last))
                        .into_iter()
                        .filter(|(x, _)| known(x))
                        .map(|(x, seq)| obj([("record", s(x)), ("seq", n(seq))])),
                ),
            ),
        ])))
    }

    // -- Links in force (section 4.4)

    /// Each pair's latest link event.
    pub fn links_in_force(&self) -> BTreeMap<(String, String), Linked> {
        let mut out = BTreeMap::new();
        for e in self.log.of(Kind::Link) {
            let Some((a, b)) = e.subject().split_once(',') else {
                continue;
            };
            out.insert(
                (a.to_string(), b.to_string()),
                Linked {
                    seq: e.seq,
                    state: text(e.inline(), "state").unwrap_or_default().to_string(),
                    id: e.id.clone(),
                    at: e.record.at.clone(),
                },
            );
        }
        out
    }

    // -- Items (section 4.2)

    /// Every record's items as of the head, and each paste's or import's
    /// match.
    #[allow(clippy::too_many_lines)]
    fn items(
        &self,
        order: &[String],
        recs: &BTreeMap<String, Rec>,
        groups: &BTreeMap<String, Vec<String>>,
        evidence: &[(usize, u64, Admissions)],
        links: &BTreeMap<(String, String), Linked>,
    ) -> (BTreeMap<String, ItemList>, BTreeMap<String, bool>) {
        let mut t = Items {
            items: order.iter().map(|rid| (rid.clone(), Vec::new())).collect(),
            gone: self.erased(),
            without: self.without,
        };
        let settings: Vec<&Entry> = self.log.of(Kind::Setting).collect();
        // A card's session resolves at the first chat setting with capture
        // on that names it (reading 15).
        let mut resolved: BTreeMap<&str, u64> = BTreeMap::new();
        for e in &settings {
            let i = e.inline();
            if text(i, "applies-to") == Some("chat") && text(i, "capture") == Some("on") {
                if let Some(session) = texts(i, "session").first() {
                    resolved.entry(session).or_insert(e.seq);
                }
            }
        }
        let turns: Vec<&Rec> = order
            .iter()
            .map(|rid| &recs[rid])
            .filter(|r| r.kind == Kind::Turn)
            .collect();
        let ids: BTreeMap<u64, &String> = order.iter().map(|rid| (recs[rid].seq, rid)).collect();
        for rid in order {
            let r = &recs[rid];
            let card = r.path.as_deref() == Some("card");
            let when = if card {
                r.session.as_deref().and_then(|s| resolved.get(s)).copied()
            } else {
                None
            };
            let from = r.seq.max(when.unwrap_or(0));
            if r.kind == Kind::Turn {
                let earlier = |id: Option<&String>, kind: Kind| {
                    id.and_then(|id| self.log.get(id))
                        .is_some_and(|e| e.kind() == kind && e.seq < r.seq)
                };
                if earlier(r.prompt.first(), Kind::Prompt) {
                    t.add(rid, Counted::Prompt, r.seq);
                }
                if earlier(r.previous.first(), Kind::Turn) && (!card || when.is_some()) {
                    t.add(rid, Counted::PreviousTurn, from);
                }
                if r.labels.iter().any(|l| l == "turn-id") || (card && when.is_some()) {
                    let clash = turns.iter().any(|u| {
                        ids.get(&u.seq).is_some_and(|id| *id != rid)
                            && (&u.client, &u.session, &u.turn) == (&r.client, &r.session, &r.turn)
                            && u.prompt != r.prompt
                    });
                    if !clash {
                        t.add(rid, Counted::TurnId, from);
                    }
                }
            }
            if card {
                if let Some(w) = when {
                    t.add(rid, Counted::Setting, r.seq.max(w));
                }
            } else if r.is_model() || !r.is_copy() {
                let project = settings.iter().rev().find(|e| {
                    e.seq < r.seq
                        && Some(e.subject()) == r.scope.as_deref()
                        && text(e.inline(), "applies-to") == Some("project")
                });
                if project.is_some_and(|e| text(e.inline(), "capture") == Some("on")) {
                    t.add(rid, Counted::Setting, r.seq);
                }
            }
        }
        for e in self.log.of(Kind::NextPrompt) {
            let rid = e.subject();
            let person = text(e.inline(), "prompt")
                .and_then(|p| self.log.get(p))
                .is_some_and(|p| text(&p.record.data, "origin") == Some("person"));
            if person && !t.has(rid, Counted::NextPrompt) {
                t.add(rid, Counted::NextPrompt, e.seq);
            }
        }
        for e in self.log.of(Kind::Witness) {
            let a = e.subject();
            if text(e.inline(), "copy") == Some(a) && !t.has(a, Counted::DisplayWitness) {
                t.add(a, Counted::DisplayWitness, e.seq);
            }
        }
        for (_, read, got) in evidence {
            let read = *read;
            for u in &got.uses {
                let quote = u.how == How::Quote;
                if u.citation.state == Outcome::Admitted {
                    t.add(&u.reply, Counted::Citation, read);
                    if quote {
                        t.add(&u.reply, Counted::QuotedCitation, read);
                    }
                }
                if u.later_citation.state == Outcome::Admitted {
                    t.add(&u.record, Counted::LaterCitation, read);
                    if quote {
                        t.add(&u.record, Counted::QuotedLaterCitation, read);
                    }
                }
                if u.quote_constraint
                    .as_ref()
                    .is_some_and(|q| q.state == Outcome::Admitted)
                {
                    t.add(&u.record, Counted::QuoteConstraint, read);
                }
            }
            for c in &got.copies {
                if c.witness.state == Outcome::Admitted {
                    t.add(&c.reply, Counted::Witness, read);
                }
            }
        }
        for ((a, b), l) in links {
            let kept = |r: &String| t.gone.get(r).is_none_or(|g| l.seq <= *g);
            if l.state == "confirmed" && kept(a) && kept(b) {
                t.add(a, Counted::Link, l.seq);
                t.add(b, Counted::Link, l.seq);
            }
        }
        // The person's acts, and the pastes and imports of a record: once
        // per record per UTC day (design 5), the first seq of each day.
        // The acts come first, then the copies in their group's order.
        let mut days: BTreeMap<String, [BTreeMap<i64, u64>; 3]> = BTreeMap::new();
        for e in self.log.of(Kind::Act) {
            let i = e.inline();
            let slot = match text(i, "act") {
                Some("copy") => 0,
                Some("attach") => 1,
                Some("reuse") => 2,
                _ => continue,
            };
            let day = day_of(e.time);
            for rid in std::iter::once(e.subject()).chain(texts(i, "with")) {
                days.entry(rid.to_string()).or_default()[slot]
                    .entry(day)
                    .or_insert(e.seq);
            }
        }
        let mut matched = BTreeMap::new();
        for rid in order {
            let r = &recs[rid];
            let g = groups.get(rid).map(Vec::as_slice).unwrap_or_default();
            for w in g {
                if w == rid || !recs.get(w).is_some_and(Rec::is_copy) {
                    continue;
                }
                if let Some(we) = self.log.get(w) {
                    days.entry(rid.clone()).or_default()[0]
                        .entry(day_of(we.time))
                        .or_insert(we.seq);
                }
            }
            if r.is_copy() {
                matched.insert(
                    rid.clone(),
                    g.iter().any(|v| recs.get(v).is_some_and(|k| !k.is_copy())),
                );
            }
        }
        for rid in order {
            let Some([copy, attach, reuse]) = days.get(rid) else {
                continue;
            };
            for seq in copy.values() {
                t.add(rid, Counted::Copy, *seq);
            }
            for (day, seq) in reuse {
                if !attach.contains_key(day) {
                    t.add(rid, Counted::Open, *seq);
                }
            }
            for seq in attach.values() {
                t.add(rid, Counted::Attach, *seq);
            }
        }
        let mut items = t.items;
        for list in items.values_mut() {
            list.sort();
        }
        (items, matched)
    }

    /// The model-written cap: no item of the record comes from a fact
    /// after its write batch (section 4.5; reading 18).
    fn capped(&self, r: &Rec, items: &[(Counted, u64)]) -> bool {
        if !r.is_model() {
            return false;
        }
        let end = self.log.batches.get(r.batch).map_or(0, |b| b.last);
        items.iter().all(|(_, seq)| *seq <= end)
    }

    // -- Place (section 5.3)

    /// The place set's decision for one record as of the head, or none
    /// before its stored default is logged.
    fn place(&self, rid: &str, r: &Rec, runs: &mut Runs) -> Result<Option<Placed>, Refusal> {
        let claims: Vec<&Entry> = self.log.of_subject(Kind::PlaceClaim, rid).collect();
        let Some(default) = claims
            .iter()
            .find(|e| matches!(e.record.actor, Actor::Service))
        else {
            return Ok(None);
        };
        let ids: BTreeSet<&str> = claims
            .iter()
            .filter(|e| !matches!(e.record.actor, Actor::Service))
            .map(|e| e.id.as_str())
            .collect();
        let mut retracting: Vec<&Entry> = ids
            .iter()
            .flat_map(|id| self.log.of_subject(Kind::Retraction, id))
            .collect();
        retracting.sort_by_key(|e| e.seq);
        // What the batch reads, each item by seq and id: the same items
        // give the same batch, so a fold one item at a time keeps the place.
        let keep = !self.scratch;
        let read_items: Vec<(u64, String)> = std::iter::once((r.seq, rid.to_string()))
            .chain(
                claims
                    .iter()
                    .chain(&retracting)
                    .map(|e| (e.seq, e.id.clone())),
            )
            .collect();
        if keep {
            if let Some((was, placed)) = runs.placed.get(rid) {
                if *was == read_items {
                    return Ok(Some(placed.clone()));
                }
            }
        }
        runs.built[0] += 1;
        let address = texts(default.inline(), "address");
        let [place] = address.as_slice() else {
            return Err(Refusal::at(
                StateError::RefusedBatch,
                default.seq,
                "a stored default names one place",
            ));
        };
        let mut rec = obj([
            ("id", s(rid)),
            (
                "default",
                obj([
                    ("place", s(*place)),
                    ("also", strings(texts(default.inline(), "also"))),
                ]),
            ),
        ]);
        if let Some(session) = &r.session {
            rec = with(rec, "session", s(session.as_str()));
        }
        // The stored default is an item of the batch, so a refusal of it
        // names its seq.
        let mut seqs = vec![r.seq, default.seq];
        let mut batch_claims = Vec::new();
        for e in &claims {
            let source = match &e.record.actor {
                Actor::Service => continue,
                Actor::Agent { .. } => "model",
                Actor::Human { .. } => "person",
            };
            let i = e.inline();
            let mut c = obj([
                ("id", s(e.id.as_str())),
                ("seq", n(e.seq)),
                ("source", s(source)),
                ("record", s(rid)),
                ("address", strings(texts(i, "address"))),
                ("also", strings(texts(i, "also"))),
            ]);
            if let Actor::Agent { id, .. } = &e.record.actor {
                c = with(c, "session", s(id.get(AGENT.len()..).unwrap_or_default()));
            }
            batch_claims.push(c);
            seqs.push(e.seq);
        }
        let mut retractions = Vec::new();
        for e in retracting {
            retractions.push(obj([("seq", n(e.seq)), ("of", s(e.subject()))]));
            seqs.push(e.seq);
        }
        let read = seqs.into_iter().max().unwrap_or_default();
        let batch = obj([
            ("read_seq", n(read)),
            ("open", list([])),
            ("records", list([rec])),
            ("claims", list(batch_claims)),
            ("retractions", list(retractions)),
        ]);
        let period = self.period_at(read);
        let shipped = self.shipped;
        let order = self.order;
        let got = memo(&mut runs.place, &batch, read, (keep, order), |v| {
            let facts = shipped
                .place_facts(&in_order(order, v))
                .map_err(|e| refused("place", e))?;
            shipped
                .place_in_force(&facts, period)
                .map(|d| d.value)
                .map_err(|e| failed("place", e))
        })?;
        let Some(d) = got.records.first() else {
            return Err(Refusal::at(
                StateError::RunFailed,
                read,
                "the place set placed no record",
            ));
        };
        let placed = Placed {
            place: d.place.clone(),
            also: d.also.clone(),
            source: d.source.clone(),
            claims: got
                .claims
                .iter()
                .map(|c| (c.claim.clone(), c.state))
                .collect(),
        };
        if keep {
            runs.placed
                .insert(rid.to_string(), (read_items, placed.clone()));
        }
        Ok(Some(placed))
    }

    // -- Standing (section 6)

    /// The standing set's run as of the head over every supersession and
    /// contradiction.
    fn standing(
        &self,
        order: &[String],
        recs: &BTreeMap<String, Rec>,
        tallies: &BTreeMap<String, Tally>,
        caps: &BTreeMap<String, bool>,
        memo_of: &mut BTreeMap<String, Result<Decision<Standings>, Failure>>,
    ) -> Result<StandingRun, Refusal> {
        let contradictions: Vec<&Entry> = self.log.of(Kind::Contradiction).collect();
        let sups: Vec<&String> = order
            .iter()
            .filter(|rid| recs[*rid].kind == Kind::Supersession)
            .collect();
        if sups.is_empty() && contradictions.is_empty() {
            return Ok(StandingRun::default());
        }
        let mut involved: BTreeSet<&str> = BTreeSet::new();
        for rid in &sups {
            involved.insert(rid.as_str());
            if let Some(t) = &recs[*rid].target {
                involved.insert(t.as_str());
            }
        }
        for e in &contradictions {
            involved.insert(e.subject());
            if let Some(note) = text(e.inline(), "note") {
                involved.insert(note);
            }
        }
        let mut involved: Vec<(&str, &Rec)> = involved
            .into_iter()
            .filter_map(|rid| recs.get(rid).map(|r| (rid, r)))
            .collect();
        involved.sort_by_key(|(_, r)| r.seq);
        let mut seqs = Vec::new();
        let mut records = Vec::new();
        for (rid, r) in &involved {
            let tally = tallies.get(*rid).copied().unwrap_or_default();
            let counts = Value::Object(
                COUNTS
                    .iter()
                    .map(|name| (name.to_string(), n(u64::from(tally.named(name)))))
                    .collect(),
            );
            let mut e = obj([
                ("id", s(*rid)),
                ("seq", n(r.seq)),
                ("kind", s(r.kind.name())),
                ("counts", counts),
            ]);
            if r.kind == Kind::Supersession {
                if let Some(t) = &r.target {
                    e = with(e, "target", s(t.as_str()));
                }
            }
            if r.is_model() {
                e = with(
                    e,
                    "cap",
                    Value::Bool(caps.get(*rid).copied().unwrap_or_default()),
                );
            }
            if let Some(session) = &r.session {
                e = with(e, "session", s(session.as_str()));
            }
            records.push(e);
            seqs.push(r.seq);
        }
        let cs = contradictions.iter().map(|e| {
            obj([
                ("id", s(e.id.as_str())),
                ("seq", n(e.seq)),
                ("note", s(text(e.inline(), "note").unwrap_or_default())),
                ("target", s(e.subject())),
            ])
        });
        let cs: Vec<Value> = cs.collect();
        seqs.extend(contradictions.iter().map(|e| e.seq));
        let mut made: BTreeSet<&str> = sups.iter().map(|rid| rid.as_str()).collect();
        made.extend(contradictions.iter().map(|e| e.id.as_str()));
        let mut retractions = Vec::new();
        for e in self.log.of(Kind::Retraction) {
            if made.contains(e.subject()) {
                retractions.push(obj([("seq", n(e.seq)), ("of", s(e.subject()))]));
                seqs.push(e.seq);
            }
        }
        seqs.extend(self.taint_list(None).iter().map(|t| t.seq));
        let read = seqs.into_iter().max().unwrap_or_default();
        let batch = obj([
            ("read_seq", n(read)),
            ("records", list(records)),
            ("contradictions", list(cs)),
            ("retractions", list(retractions)),
            ("taints", self.taints(None)),
        ]);
        let period = self.period_at(read);
        let shipped = self.shipped;
        let order = self.order;
        let got = memo(
            memo_of,
            &batch,
            self.log.head(),
            (!self.scratch, order),
            |v| {
                let facts = shipped
                    .standing_facts(&in_order(order, v))
                    .map_err(|e| refused("standing", e))?;
                shipped
                    .standing(&facts, period)
                    .map_err(|e| failed("standing", e))
            },
        )?;
        let flags = got
            .value
            .records
            .iter()
            .map(|x| (x.record.clone(), (x.standing.demoted, x.standing.disputed)))
            .collect();
        let at = |id: &str| self.log.get(id).map(|e| e.seq);
        let mut states: Vec<MadeState> = got
            .value
            .supersessions
            .iter()
            .chain(&got.value.contradictions)
            .map(|m| MadeState {
                id: m.id.clone(),
                state: m.state,
            })
            .collect();
        states.sort_by_key(|m| at(&m.id));
        Ok(StandingRun {
            flags,
            made: states,
            decision: Some(got),
        })
    }
}

/// The items being counted: each record's, the erased records with their
/// erasure's seq, and the item the removal seam leaves out.
struct Items {
    items: BTreeMap<String, ItemList>,
    gone: BTreeMap<String, u64>,
    without: Option<Counted>,
}

impl Items {
    /// Counts an item for a graded record at a seq, unless the removal seam
    /// leaves it out or the record was erased before the seq (reading 30).
    fn add(&mut self, rid: &str, item: Counted, seq: u64) {
        if self.without == Some(item) || self.gone.get(rid).is_some_and(|g| seq > *g) {
            return;
        }
        if let Some(list) = self.items.get_mut(rid) {
            list.push((item, seq));
        }
    }

    fn has(&self, rid: &str, item: Counted) -> bool {
        self.items
            .get(rid)
            .is_some_and(|l| l.iter().any(|(i, _)| *i == item))
    }
}

/// A record's counts: intact (section 4.1), then each factor's items, and
/// adaptation by item.
fn tally(r: &Rec, items: &[(Counted, u64)]) -> Tally {
    let turn = r.kind == Kind::Turn;
    let provenance = turn && PROVENANCE.iter().all(|l| r.labels.iter().any(|x| x == l));
    let intact = intact_count(&IntactChecks {
        object: true,
        hash: true,
        decrypts: true,
        schema: true,
        provenance,
        capture_path: turn,
    });
    let of = |f: pneuma_grade::Factor| count(items.iter().filter(|(i, _)| i.factor() == f).count());
    let mut adaptation = [0u32; 6];
    for (slot, c) in adaptation.iter_mut().zip(Counted::ADAPTATION) {
        *slot = count(items.iter().filter(|(i, _)| *i == c).count());
    }
    Tally {
        counts: Counts {
            intact,
            linked: of(pneuma_grade::Factor::Linked),
            constraint: of(pneuma_grade::Factor::Constraint),
            adaptation: of(pneuma_grade::Factor::Adaptation),
        },
        adaptation,
    }
}

/// The copy group plain code lists for one batch (decide contract, reading
/// 74), from the batch's own turns, `own`, and the log's, `older`, each
/// (id, seq, path): every turn of `own`, the two earliest of `older` of
/// each capture path, then the earliest others of `older`, [`COPY_GROUP`]
/// turns at most, as ids in log order. Refused when `own` and those two of
/// each path pass [`COPY_GROUP`] (reading 32).
fn cut_turns(
    own: Vec<(String, u64, String)>,
    mut older: Vec<(String, u64, String)>,
) -> Result<Vec<String>, String> {
    older.sort_by_key(|t| t.1);
    let (mut firsts, mut others) = (Vec::new(), Vec::new());
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for t in older {
        let k = seen.entry(t.2.clone()).or_default();
        *k += 1;
        if *k <= 2 {
            firsts.push(t);
        } else {
            others.push(t);
        }
    }
    let Some(room) = COPY_GROUP.checked_sub(own.len() + firsts.len()) else {
        return Err(format!(
            "{} of the batch's own turns and {} of the log's pass {COPY_GROUP}",
            own.len(),
            firsts.len()
        ));
    };
    others.truncate(room);
    let mut all: Vec<(String, u64, String)> = own.into_iter().chain(firsts).chain(others).collect();
    all.sort_by_key(|t| t.1);
    Ok(all.into_iter().map(|t| t.0).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Turns (id, seq, path) of one path at the seqs given.
    fn turns(path: &str, seqs: impl IntoIterator<Item = u64>) -> Vec<(String, u64, String)> {
        seqs.into_iter()
            .map(|q| (format!("t{q}"), q, path.to_string()))
            .collect()
    }

    fn ids(seqs: impl IntoIterator<Item = u64>) -> Vec<String> {
        seqs.into_iter().map(|q| format!("t{q}")).collect()
    }

    #[test]
    fn a_long_cut_keeps_its_own_turns_two_of_each_path_then_the_earliest() {
        assert_eq!(COPY_GROUP, 128);
        let own = turns("hook-stop", [1000]);
        let mut older = turns("import", 101..=170);
        older.extend(turns("paste", 1..=70));
        // 1 own, 4 firsts, then 123 of the others in log order: paste 3 to
        // 70, then import 103 to 157.
        let want: Vec<String> = ids((1..=70).chain(101..=157).chain([1000]));
        assert_eq!(cut_turns(own, older), Ok(want));
    }

    #[test]
    fn only_the_every_order_seam_tries_each_list_in_other_orders() {
        let batch = Value::Object(vec![(
            "records".to_string(),
            Value::Array(vec![Value::String("a".into()), Value::String("b".into())]),
        )]);
        // A run that decides by its list's order.
        let run = |v: &Value| -> Result<String, Failure> { Ok(canon::canonicalize(v)) };
        let as_built = Ok(r#"{"records":["a","b"]}"#.to_string());
        assert_eq!(every_order(None, &batch, run), as_built);
        assert_eq!(every_order(Some(Order::Reversed), &batch, run), as_built);
        assert_eq!(every_order(Some(Order::Seeded(1)), &batch, run), as_built);
        assert_eq!(
            every_order(Some(Order::Every), &batch, run),
            Err((
                StateError::RunFailed,
                "the batch decides otherwise with `records` in another order".to_string()
            ))
        );
        // A run that does not is taken under every seam.
        let count = |v: &Value| -> Result<usize, Failure> { Ok(canon::canonicalize(v).len()) };
        assert_eq!(every_order(Some(Order::Every), &batch, count), Ok(21));
        // A refusal whose detail names the batch's order is the batch's as
        // built, since every other order is refused with its code.
        let refuse = |v: &Value| -> Result<usize, Failure> {
            Err((StateError::RefusedBatch, canon::canonicalize(v)))
        };
        assert_eq!(
            every_order(Some(Order::Every), &batch, refuse),
            Err((
                StateError::RefusedBatch,
                r#"{"records":["a","b"]}"#.to_string()
            ))
        );
        // One whose code, or whether it decides at all, depends on the
        // order fails the run.
        let first = |v: &Value| canon::canonicalize(v).starts_with(r#"{"records":["a""#);
        let code = |v: &Value| -> Result<usize, Failure> {
            let error = if first(v) {
                StateError::RefusedBatch
            } else {
                StateError::RunFailed
            };
            Err((error, String::new()))
        };
        let decides = |v: &Value| -> Result<usize, Failure> {
            if first(v) {
                Ok(1)
            } else {
                Err((StateError::RefusedBatch, String::new()))
            }
        };
        for got in [
            every_order(Some(Order::Every), &batch, code),
            every_order(Some(Order::Every), &batch, decides),
        ] {
            assert_eq!(
                got,
                Err((
                    StateError::RunFailed,
                    "the batch decides otherwise with `records` in another order".to_string()
                ))
            );
        }
        assert_eq!(every_order(None, &batch, decides), Ok(1));
    }

    #[test]
    fn a_refused_item_s_seq_takes_what_was_kept_whole_from_it() {
        let kept = |batch: usize, first: u64, last: u64| KeptBatch {
            batch,
            first,
            last,
            decided: None,
            added: Vec::new(),
        };
        let placed = |read: &[u64]| {
            (
                read.iter().map(|q| (*q, format!("r{q}"))).collect(),
                Placed {
                    place: "b1".to_string(),
                    also: Vec::new(),
                    source: "default".to_string(),
                    claims: Vec::new(),
                },
            )
        };
        let mut runs = Runs {
            batches: vec![kept(0, 1, 2), kept(1, 3, 5), kept(2, 6, 6)],
            ..Runs::default()
        };
        runs.placed.insert("a".to_string(), placed(&[1, 4]));
        runs.placed.insert("b".to_string(), placed(&[2, 5]));
        runs.placed.insert("c".to_string(), placed(&[3, 6]));
        // Seq 5 came off: the batch that ends at it and every one after go,
        // and each place that read it or a later item.
        runs.forget_from(5);
        let left: Vec<_> = runs.batches.iter().map(|k| (k.first, k.last)).collect();
        assert_eq!(left, [(1, 2)]);
        assert_eq!(runs.placed.keys().collect::<Vec<_>>(), ["a"]);
        assert_eq!(runs.kept(), [1, 1, 0]);
        // Past every kept seq, nothing goes.
        runs.forget_from(7);
        assert_eq!(runs.kept(), [1, 1, 0]);
    }

    #[test]
    fn own_turns_and_firsts_past_the_bound_are_refused() {
        let older = || {
            let mut o = turns("paste", [1, 2, 3]);
            o.extend(turns("import", [4, 5]));
            o
        };
        let full = cut_turns(turns("hook-stop", 1001..=1124), older());
        assert_eq!(full, Ok(ids([1, 2, 4, 5].into_iter().chain(1001..=1124))));
        assert_eq!(
            cut_turns(turns("hook-stop", 1001..=1125), older()),
            Err("125 of the batch's own turns and 4 of the log's pass 128".to_string())
        );
    }
}
