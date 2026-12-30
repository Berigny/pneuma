//! Everything the fold derives from its items as of the head (contract,
//! sections 4 to 6): each graded record's own fields, one evidence run per
//! write batch, the items each record counts, its counts and cap, its
//! place, and the standing run with the final grades. The scratch fold
//! derives all of it at every seq from the log alone ([`Fold::derive`]);
//! the layered fold (`layers.rs`) derives, for each item, only what the
//! item can change, through the same functions for one record or one
//! batch. Nothing here keeps state between seqs but the memo of runs by
//! their batch, which changes no answer.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_decide::{
    Admission, Admissions, Decision, How, Outcome, Places, Shipped, Standings, Stands, COPY_GROUP,
    COPY_PATHS, COUNTS,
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
    pub fn of(e: &Entry) -> Rec {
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

/// The session records as of a seq, each session's parent if its first
/// record names one (section 4.3, reading 57), read from the log's index
/// of each session's records.
pub(crate) struct Families<'a> {
    pub log: &'a Log,
    pub upto: u64,
}

impl<'a> Families<'a> {
    /// A session's first record up to the seq: none when it has none, else
    /// the parent it names, if given.
    fn known(&self, session: &str) -> Option<Option<&'a str>> {
        let e = self
            .log
            .of_subject(Kind::Session, session)
            .next()
            .filter(|e| e.seq <= self.upto)?;
        let given = text(e.inline(), "how") != Some(NOT_GIVEN);
        Some(
            texts(e.inline(), "parent")
                .first()
                .copied()
                .filter(|_| given),
        )
    }

    /// A session's family: the oldest session its chain of parents reaches.
    /// The chain stops at a session whose record names no parent, or whose
    /// parent has no record; when it comes back to a session it passed, the
    /// session's parent is treated as not given and it is its own family.
    pub fn family(&self, session: &str) -> String {
        let mut cur = session.to_string();
        let mut passed = BTreeSet::from([session.to_string()]);
        loop {
            let Some(Some(parent)) = self.known(&cur) else {
                return cur;
            };
            if self.known(parent).is_none() {
                return cur;
            }
            if !passed.insert(parent.to_string()) {
                return session.to_string();
            }
            cur = parent.to_string();
        }
    }
}

/// A record's counts (section 4.2): intact, each factor's items, and adaptation
/// by item in [`Counted::ADAPTATION`]'s order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
pub(crate) struct StandingRun {
    pub flags: BTreeMap<String, (bool, bool)>,
    pub made: Vec<MadeState>,
    pub decision: Option<Decision<Standings>>,
}

/// A record's place in force, as its place run decides it (section 5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    pub place: String,
    pub also: Vec<String>,
    pub source: String,
    pub claims: Vec<(String, pneuma_decide::State)>,
}

/// Whether a record whose place in force was `old` and is `new` moves: its
/// place differs, whatever its "also" entries (reading 20).
pub(crate) fn moves(old: &Placed, new: &Placed) -> bool {
    old.place != new.place
}

/// A record's three grades, levels and standing flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// A write batch's evidence decision and the later citations it counted,
/// each with the citing session's family.
pub(crate) type Decided = (Admissions, Vec<(String, String)>);

/// The evidence batches' decisions as of the head (section 4.3): each
/// with its write batch's last seq, by write batch; the batches whose
/// decision names each record, as a use's reply or used record or a
/// copy's reply; and the later citations counted, each with the citing
/// session's family, in the order they were counted.
#[derive(Clone, Debug, Default)]
pub(crate) struct Evidence {
    pub batches: BTreeMap<usize, (u64, Admissions)>,
    frozen: BTreeMap<String, Vec<Admission>>,
    naming: BTreeMap<String, BTreeSet<usize>>,
    counted: BTreeMap<String, Vec<(u64, String)>>,
    added: BTreeMap<usize, Vec<(String, u64)>>,
    next: u64,
}

impl Evidence {
    /// Use the admission that was in force just before either participant
    /// was erased. Reconsidering its old match could otherwise create new
    /// items after a later flag displaced a family's first citation.
    pub fn effective<'a>(&'a self, u: &'a Admission) -> &'a Admission {
        self.frozen
            .get(&u.reply)
            .and_then(|list| {
                list.iter()
                    .find(|old| old.record == u.record && old.how == u.how)
            })
            .unwrap_or(u)
    }

    fn preserve(&mut self, log: &Log, recs: &BTreeMap<String, Rec>, prior: &Evidence) {
        for (last, got) in prior.batches.values() {
            let families = Families { log, upto: *last };
            for raw in &got.uses {
                let u = prior.effective(raw);
                if erased_at(log, &u.reply).is_none() && erased_at(log, &u.record).is_none() {
                    continue;
                }
                self.frozen
                    .entry(u.reply.clone())
                    .or_default()
                    .push(u.clone());
                // A previously counted erased reply still occupies its
                // slot, even if a newly cleared sibling was written first.
                if u.later_citation.state == Outcome::Admitted {
                    if let Some(session) = recs.get(&u.reply).and_then(|r| r.session.as_ref()) {
                        let family = families.family(session);
                        if !self.has_counted(&u.record, &family) {
                            self.counted
                                .entry(u.record.clone())
                                .or_default()
                                .push((self.next, family));
                            self.next += 1;
                        }
                    }
                }
            }
        }
    }

    /// The records a decision names.
    pub fn named(got: &Admissions) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for u in &got.uses {
            out.insert(u.reply.clone());
            out.insert(u.record.clone());
        }
        for c in &got.copies {
            out.insert(c.reply.clone());
        }
        out
    }

    /// Puts write batch `b`'s decision in, read at its last seq, with the
    /// later citations it counted.
    pub fn insert(&mut self, b: usize, last: u64, decided: Option<Decided>) {
        let Some((got, added)) = decided else {
            return;
        };
        for rid in Evidence::named(&got) {
            self.naming.entry(rid).or_default().insert(b);
        }
        let mut mine = Vec::new();
        for (rid, family) in added {
            self.counted
                .entry(rid.clone())
                .or_default()
                .push((self.next, family));
            mine.push((rid, self.next));
            self.next += 1;
        }
        self.added.insert(b, mine);
        self.batches.insert(b, (last, got));
    }

    /// Takes write batch `b`'s decision out, with the later citations it
    /// counted, and gives the records it named.
    pub fn remove(&mut self, b: usize) -> BTreeSet<String> {
        let Some((_, got)) = self.batches.remove(&b) else {
            return BTreeSet::new();
        };
        let named = Evidence::named(&got);
        for rid in &named {
            if let Some(set) = self.naming.get_mut(rid) {
                set.remove(&b);
                if set.is_empty() {
                    self.naming.remove(rid);
                }
            }
        }
        for (rid, at) in self.added.remove(&b).unwrap_or_default() {
            if let Some(list) = self.counted.get_mut(&rid) {
                list.retain(|(n, _)| *n != at);
                if list.is_empty() {
                    self.counted.remove(&rid);
                }
            }
        }
        named
    }

    /// The decisions that name a record, each with its read seq, in batch
    /// order.
    pub fn naming<'a>(
        &'a self,
        rid: &str,
    ) -> impl Iterator<Item = (usize, u64, &'a Admissions)> + 'a {
        self.naming
            .get(rid)
            .into_iter()
            .flatten()
            .filter_map(|b| self.batches.get(b).map(|(read, got)| (*b, *read, got)))
    }

    /// Whether a later citation of a record by a family is counted.
    fn has_counted(&self, rid: &str, family: &str) -> bool {
        self.counted
            .get(rid)
            .is_some_and(|l| l.iter().any(|(_, f)| f == family))
    }

    /// The later citations counted of the records `known` gives, in the
    /// order they were counted.
    fn counted_of<'a>(&'a self, known: &BTreeSet<&String>) -> Vec<(&'a str, &'a str)> {
        let mut out: Vec<(u64, &str, &str)> = Vec::new();
        for rid in known {
            if let Some((r, list)) = self.counted.get_key_value(rid.as_str()) {
                out.extend(list.iter().map(|(n, f)| (*n, r.as_str(), f.as_str())));
            }
        }
        out.sort_unstable();
        out.into_iter().map(|(_, r, f)| (r, f)).collect()
    }
}

/// What the fold derives as of the head.
#[derive(Clone, Debug, Default)]
pub(crate) struct Derived {
    /// Every graded record's id, in log order.
    pub order: Vec<String>,
    pub recs: BTreeMap<String, Rec>,
    pub evidence: Evidence,
    /// Each record's items, each with the seq of the fact that gives it,
    /// in [`Counted`]'s order, then by seq.
    pub items: BTreeMap<String, ItemList>,
    pub matched: BTreeMap<String, bool>,
    pub places: BTreeMap<String, Option<Placed>>,
    pub tallies: BTreeMap<String, Tally>,
    pub caps: BTreeMap<String, bool>,
    /// The standing set's (demoted, disputed) of each record it decides.
    pub flags: BTreeMap<String, (bool, bool)>,
    pub finals: BTreeMap<String, Final>,
    pub made: Vec<MadeState>,
    pub standing: Option<Decision<Standings>>,
    pub tainted: BTreeSet<String>,
    pub erased: BTreeSet<String>,
    pub withdrawn: BTreeSet<String>,
}

impl Derived {
    /// Keeps what one record's own items give.
    pub fn keep(&mut self, rid: &str, own: Own) {
        let set = |s: &mut BTreeSet<String>, on: bool| {
            if on {
                s.insert(rid.to_string());
            } else {
                s.remove(rid);
            }
        };
        set(&mut self.tainted, own.tainted);
        set(&mut self.erased, own.erased);
        set(&mut self.withdrawn, own.withdrawn);
        match own.matched {
            Some(m) => self.matched.insert(rid.to_string(), m),
            None => self.matched.remove(rid),
        };
        self.items.insert(rid.to_string(), own.items);
        self.tallies.insert(rid.to_string(), own.tally);
        self.caps.insert(rid.to_string(), own.cap);
    }
}

/// What a record's own items give as of the head: the items, a paste's or
/// import's match, the counts, the cap, and whether its session's taint
/// reaches it, it is erased, or it is withdrawn.
pub(crate) struct Own {
    pub items: ItemList,
    pub matched: Option<bool>,
    pub tally: Tally,
    pub cap: bool,
    pub tainted: bool,
    pub erased: bool,
    pub withdrawn: bool,
}

/// A run's refusal, kept with its batch so a second ask refuses alike.
pub(crate) type Failure = (StateError, String);

/// What the last item's fold did, counted, never timed: the records whose
/// own items it derived, the views it built, the evidence and place
/// batches it built, the standing runs it asked for, of the views those
/// of records whose view changed by itself as the head's period came, and
/// the records whose due events it asked again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Work {
    pub derived: usize,
    pub views: usize,
    pub evidence: usize,
    pub places: usize,
    pub standing: usize,
    pub timed: usize,
    pub asked: usize,
}

/// The runs the fold has asked for, by their batch's canonical text: a
/// fold that asks the same of a set twice runs it once. Beside them, the
/// last item's work.
#[derive(Clone, Debug, Default)]
pub(crate) struct Runs {
    place: BTreeMap<String, Result<Places, Failure>>,
    evidence: BTreeMap<String, Result<Admissions, Failure>>,
    pub standing: BTreeMap<String, Result<Decision<Standings>, Failure>>,
    pub work: Work,
}

impl Runs {
    /// The batches whose runs are kept, by set: place, evidence, standing.
    pub(crate) fn kept(&self) -> [usize; 3] {
        [self.place.len(), self.evidence.len(), self.standing.len()]
    }

    /// The evidence and place batches the last item's fold built: a fold
    /// one item at a time builds at most one of each (T17).
    pub(crate) fn built(&self) -> [usize; 2] {
        [self.work.evidence, self.work.places]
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

/// The seq of a record's first erasure, from which no item of its own
/// counts (reading 30).
pub(crate) fn erased_at(log: &Log, rid: &str) -> Option<u64> {
    log.of_subject(Kind::Erasure, rid).map(|e| e.seq).min()
}

/// A record's three grades from its counts, cap and standing flags.
pub(crate) fn final_of(
    rid: &str,
    tally: &Tally,
    cap: bool,
    (demoted, disputed): (bool, bool),
    head: u64,
) -> Result<Final, Refusal> {
    let lv = levels(&tally.counts);
    let graded = final_grade(
        counted_grade(&lv),
        &Standing {
            cap,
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
    Ok(Final {
        levels: lv,
        graded,
        demoted,
        disputed,
    })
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
    /// Keep the original match and family cut. Only the evidence about
    /// which uses count can come from a later prefix.
    pub recount_uses: bool,
}

impl Fold<'_> {
    /// Everything derived as of the head from the log alone, or the
    /// refusal of the first run or builder that refuses: the evidence runs
    /// in batch order, each as of its own last seq, then each record's
    /// place run, then each record's own items, then the standing run.
    pub fn derive(&self, runs: &mut Runs, previous: Option<&Evidence>) -> Result<Derived, Refusal> {
        runs.work = Work::default();
        let head = self.log.head();
        let mut d = Derived::default();
        for e in self
            .log
            .entries
            .iter()
            .filter(|e| GRADED.contains(&e.kind()))
        {
            d.order.push(e.id.clone());
            d.recs.insert(e.id.clone(), Rec::of(e));
        }
        if self.recount_uses && self.log.of(Kind::Erasure).next().is_some() {
            if let Some(prior) = previous {
                d.evidence.preserve(self.log, &d.recs, prior);
            }
        }
        // Matches, family and copy groups come from the original batch.
        let mut owned: BTreeMap<usize, Vec<&String>> = BTreeMap::new();
        for rid in &d.order {
            owned.entry(d.recs[rid].batch).or_default().push(rid);
        }
        for (b, own) in owned {
            let last = self.log.batches.get(b).map_or(0, |w| w.last);
            let groups = self.groups(&d.recs, Some(last));
            let group = |rid: &str| groups.get(rid).cloned().unwrap_or_default();
            let decided = self.evidence_one(b, &own, &d.recs, &d.evidence, &group, runs)?;
            d.evidence.insert(b, last, decided);
        }
        for rid in &d.order {
            let placed = self.place(rid, &d.recs[rid], runs)?;
            d.places.insert(rid.clone(), placed);
        }
        for rid in d.order.clone() {
            let own = self.own(&rid, &d.recs[&rid], &d.recs, &d.evidence);
            d.keep(&rid, own);
            runs.work.derived += 1;
        }
        let sups: Vec<String> = d
            .order
            .iter()
            .filter(|rid| d.recs[*rid].kind == Kind::Supersession)
            .cloned()
            .collect();
        let standing = self.standing(&sups, &d.recs, &d.tallies, &d.caps, runs)?;
        for rid in &d.order {
            let flags = standing.flags.get(rid).copied().unwrap_or_default();
            let f = final_of(rid, &d.tallies[rid], d.caps[rid], flags, head)?;
            d.finals.insert(rid.clone(), f);
        }
        d.flags = standing.flags;
        d.made = standing.made;
        d.standing = standing.decision;
        Ok(d)
    }

    /// The period of the item at a seq, the period a run read at it takes.
    fn period_at(&self, seq: u64) -> Period {
        self.log.at(seq).map_or(Period(0), |e| period_of(e.time))
    }

    // -- Taint and erasure

    /// A taint event, with the seq a model's flag taints from: the seq of
    /// the turn it flagged, or its own when it names none (decide
    /// contract, section 4.1).
    pub fn taint_event(&self, e: &Entry) -> TaintEvent {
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
    }

    /// Every taint event up to `upto`, or all of them.
    pub fn taint_list(&self, upto: Option<u64>) -> Vec<TaintEvent> {
        self.log
            .of(Kind::Taint)
            .filter(|e| upto.is_none_or(|u| e.seq <= u))
            .map(|e| self.taint_event(e))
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

    /// The person's clearings of a record's taint up to `upto`: their
    /// seqs.
    fn cleared(&self, rid: &str, upto: u64) -> impl Iterator<Item = u64> + '_ {
        self.log
            .of_subject(Kind::Act, rid)
            .filter(move |e| e.seq <= upto)
            .filter(|e| text(e.inline(), "act") == Some(CLEARED))
            .map(|e| e.seq)
    }

    /// Whether a record's session's taint reaches it as of the head: a
    /// taint event before it, or a model's flag of it or of an earlier
    /// turn of its session, and no clearing of the person names it
    /// (reading 55).
    fn tainted(&self, rid: &str, r: &Rec) -> bool {
        let head = self.log.head();
        self.cleared(rid, head).next().is_none()
            && r.session.as_ref().is_some_and(|session| {
                self.log
                    .of_subject(Kind::Taint, session)
                    .map(|e| self.taint_event(e))
                    .any(|t| match t.from {
                        Some(from) => from <= r.seq,
                        None => t.seq < r.seq,
                    })
            })
    }

    /// Whether the person's latest withdrawal or restore of a record, by
    /// seq, is a withdrawal (reading 58). No count reads it.
    fn withdrawn(&self, rid: &str) -> bool {
        let mut withdrawn = false;
        for e in self.log.of_subject(Kind::Act, rid) {
            match text(e.inline(), "act") {
                Some(WITHDRAW) => withdrawn = true,
                Some(RESTORE) => withdrawn = false,
                _ => {}
            }
        }
        withdrawn
    }

    // -- Copy groups

    /// Each turn's copy group as of seq `upto`, or the head: the turns the
    /// witness events join, a display witness (a turn's own) left out,
    /// each group in log order. The scratch fold reads each evidence
    /// batch's groups so, as of its last seq; the layered fold reads the
    /// log's groups as of the head.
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

    /// Write batch `b`'s evidence run, read at its last seq, with the
    /// later citations it counts, or none when it has no use or copy to
    /// decide. `own` are its graded records, `ev` the decisions of the
    /// batches before it, and `group` each turn's copy group as of its
    /// last seq.
    pub fn evidence_one(
        &self,
        b: usize,
        own: &[&String],
        recs: &BTreeMap<String, Rec>,
        ev: &Evidence,
        group: &dyn Fn(&str) -> Vec<String>,
        runs: &mut Runs,
    ) -> Result<Option<Decided>, Refusal> {
        runs.work.evidence += 1;
        let Some(batch) = self.log.batches.get(b) else {
            return Ok(None);
        };
        let last = batch.last;
        let Some(value) = self.evidence_batch(b, own, recs, ev, group)? else {
            return Ok(None);
        };
        let period = self.period_at(last);
        let shipped = self.shipped;
        let order = self.order;
        let got = memo(
            &mut runs.evidence,
            &value,
            last,
            (!self.scratch, order),
            |v| {
                let facts = shipped
                    .evidence_facts(&in_order(order, v))
                    .map_err(|e| refused("evidence", e))?;
                shipped
                    .admit(&facts, period)
                    .map(|d| d.value)
                    .map_err(|e| failed("evidence", e))
            },
        )?;
        let families = Families {
            log: self.log,
            upto: last,
        };
        let mut added: Vec<(String, String)> = Vec::new();
        for u in &got.uses {
            let u = ev.effective(u);
            if u.later_citation.state != Outcome::Admitted {
                continue;
            }
            let Some(session) = recs.get(&u.reply).and_then(|r| r.session.as_ref()) else {
                continue;
            };
            let entry = (u.record.clone(), families.family(session));
            if !ev.has_counted(&entry.0, &entry.1) && !added.contains(&entry) {
                added.push(entry);
            }
        }
        Ok(Some((got, added)))
    }

    /// The evidence batch of write batch `b`, or none when it has no use
    /// or copy to decide.
    fn evidence_batch(
        &self,
        b: usize,
        own: &[&String],
        recs: &BTreeMap<String, Rec>,
        ev: &Evidence,
        group: &dyn Fn(&str) -> Vec<String>,
    ) -> Result<Option<Value>, Refusal> {
        let batch = &self.log.batches[b];
        let (first, last) = (batch.first, batch.last);
        let here: Vec<&Entry> = self.log.batch(b).iter().collect();
        let gone = |rid: &str| erased_at(self.log, rid).is_some_and(|seq| seq < first);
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
        let mut copies: Vec<Vec<String>> = Vec::new();
        let mut seen = BTreeSet::new();
        for rid in own {
            let g: Vec<String> = group(rid).into_iter().filter(|v| !gone(v)).collect();
            let Some(key) = g.first() else {
                continue;
            };
            if !seen.insert(key.clone()) {
                continue;
            }
            let member = |v: &String| -> (String, u64, String) {
                let r = &recs[v];
                (v.clone(), r.seq, r.path.clone().unwrap_or_default())
            };
            let mine: Vec<_> = g
                .iter()
                .filter(|v| recs[*v].batch == b)
                .map(member)
                .collect();
            let older: Vec<_> = g
                .iter()
                .filter(|v| recs[*v].batch < b)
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
        let families = Families {
            log: self.log,
            upto: last,
        };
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
                if family != *session {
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
        let mut known: BTreeSet<&String> = named.clone();
        known.extend(own.iter().copied());
        let read = if self.recount_uses && !uses.is_empty() {
            self.log.head()
        } else {
            last
        };
        let mut cleared: Vec<(u64, &String)> = known
            .iter()
            .flat_map(|x| self.cleared(x, read).map(move |seq| (seq, *x)))
            .collect();
        cleared.sort_unstable();
        Ok(Some(obj([
            ("read_seq", n(read)),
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
                    ev.counted_of(&known)
                        .into_iter()
                        .map(|(y, session)| obj([("record", s(y)), ("session", s(session))])),
                ),
            ),
            ("taints", self.taints(Some(read))),
            (
                "cleared",
                list(
                    cleared
                        .into_iter()
                        .map(|(seq, x)| obj([("record", s(x.as_str())), ("seq", n(seq))])),
                ),
            ),
        ])))
    }

    // -- Items (section 4.2)

    /// A record's own items as of the head, its counts, cap, taint,
    /// erasure and withdrawal: everything of its view that its items give.
    pub fn own(&self, rid: &str, r: &Rec, recs: &BTreeMap<String, Rec>, ev: &Evidence) -> Own {
        let (items, matched) = self.items(rid, r, recs, ev);
        Own {
            tally: tally(r, &items),
            cap: self.capped(r, &items),
            tainted: self.tainted(rid, r),
            erased: erased_at(self.log, rid).is_some(),
            withdrawn: self.withdrawn(rid),
            items,
            matched,
        }
    }

    /// A record's items as of the head, and a paste's or import's match.
    #[allow(clippy::too_many_lines)]
    fn items(
        &self,
        rid: &str,
        r: &Rec,
        recs: &BTreeMap<String, Rec>,
        ev: &Evidence,
    ) -> (ItemList, Option<bool>) {
        let mut t = Items {
            items: BTreeMap::from([(rid.to_string(), Vec::new())]),
            gone: erased_at(self.log, rid)
                .map(|g| (rid.to_string(), g))
                .into_iter()
                .collect(),
            without: self.without,
        };
        let card = r.path.as_deref() == Some("card");
        // A card's session resolves at the first chat setting with capture
        // on that names it (reading 15).
        let when = if card {
            r.session.as_deref().and_then(|s| self.log.chat_on(s))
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
                // Another turn of its client, session and turn names
                // another prompt (reading 16).
                let key = (r.client.clone(), r.session.clone(), r.turn.clone());
                let clash = self.log.keyed(&key).is_some_and(|k| k.prompts.len() > 1);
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
            let project = r.scope.as_deref().and_then(|scope| {
                self.log
                    .of_subject(Kind::Setting, scope)
                    .rfind(|e| e.seq < r.seq && text(e.inline(), "applies-to") == Some("project"))
            });
            if project.is_some_and(|e| text(e.inline(), "capture") == Some("on")) {
                t.add(rid, Counted::Setting, r.seq);
            }
        }
        for e in self.log.of_subject(Kind::NextPrompt, rid) {
            let person = text(e.inline(), "prompt")
                .and_then(|p| self.log.get(p))
                .is_some_and(|p| text(&p.record.data, "origin") == Some("person"));
            if person && !t.has(rid, Counted::NextPrompt) {
                t.add(rid, Counted::NextPrompt, e.seq);
            }
        }
        for e in self.log.of_subject(Kind::Witness, rid) {
            if text(e.inline(), "copy") == Some(rid) && !t.has(rid, Counted::DisplayWitness) {
                t.add(rid, Counted::DisplayWitness, e.seq);
            }
        }
        for (_, read, got) in ev.naming(rid) {
            for u in &got.uses {
                let u = ev.effective(u);
                let quote = u.how == How::Quote;
                if u.reply == rid && u.citation.state == Outcome::Admitted {
                    t.add(rid, Counted::Citation, read);
                    if quote {
                        t.add(rid, Counted::QuotedCitation, read);
                    }
                }
                if u.record != rid {
                    continue;
                }
                if u.later_citation.state == Outcome::Admitted {
                    t.add(rid, Counted::LaterCitation, read);
                    if quote {
                        t.add(rid, Counted::QuotedLaterCitation, read);
                    }
                }
                if u.quote_constraint
                    .as_ref()
                    .is_some_and(|q| q.state == Outcome::Admitted)
                {
                    t.add(rid, Counted::QuoteConstraint, read);
                }
            }
            for c in &got.copies {
                if c.reply == rid && c.witness.state == Outcome::Admitted {
                    t.add(rid, Counted::Witness, read);
                }
            }
        }
        // Each confirmed pair the record is in, the other record never the
        // record itself: a pair's ids are distinct, the lower first.
        for ((a, b), l) in self.log.pairs_of(rid) {
            let kept = |r: &String| erased_at(self.log, r).is_none_or(|g| l.seq <= g);
            if l.state == "confirmed" && kept(a) && kept(b) {
                t.add(rid, Counted::Link, l.seq);
            }
        }
        // The person's acts, and the pastes and imports of the record: once
        // per UTC day (design 5), the first seq of each day. The acts come
        // first, then the copies in their group's order.
        let mut days: [BTreeMap<i64, u64>; 3] = Default::default();
        for e in self.log.acts_naming(rid) {
            let slot = match text(e.inline(), "act") {
                Some("copy") => 0,
                Some("attach") => 1,
                Some("reuse") => 2,
                _ => continue,
            };
            days[slot].entry(day_of(e.time)).or_insert(e.seq);
        }
        let g = self.log.copies(rid);
        for w in g {
            if w == rid || !recs.get(w).is_some_and(Rec::is_copy) {
                continue;
            }
            if let Some(we) = self.log.get(w) {
                days[0].entry(day_of(we.time)).or_insert(we.seq);
            }
        }
        let matched = r
            .is_copy()
            .then(|| g.iter().any(|v| recs.get(v).is_some_and(|k| !k.is_copy())));
        let [copy, attach, reuse] = &days;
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
        let mut items = t.items.remove(rid).unwrap_or_default();
        items.sort();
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
    pub fn place(&self, rid: &str, r: &Rec, runs: &mut Runs) -> Result<Option<Placed>, Refusal> {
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
        runs.work.places += 1;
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
        let got = memo(&mut runs.place, &batch, read, (!self.scratch, order), |v| {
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
        Ok(Some(Placed {
            place: d.place.clone(),
            also: d.also.clone(),
            source: d.source.clone(),
            claims: got
                .claims
                .iter()
                .map(|c| (c.claim.clone(), c.state))
                .collect(),
        }))
    }

    // -- Standing (section 6)

    /// The records the standing batch lists for the supersessions `sups`
    /// and the log's contradictions: each supersession and its target,
    /// each contradiction's target and note.
    pub fn involved(&self, sups: &[String], recs: &BTreeMap<String, Rec>) -> BTreeSet<String> {
        let mut involved: BTreeSet<String> = BTreeSet::new();
        for rid in sups {
            involved.insert(rid.clone());
            if let Some(t) = recs.get(rid).and_then(|r| r.target.as_ref()) {
                involved.insert(t.clone());
            }
        }
        for e in self.log.of(Kind::Contradiction) {
            involved.insert(e.subject().to_string());
            if let Some(note) = text(e.inline(), "note") {
                involved.insert(note.to_string());
            }
        }
        involved
    }

    /// The standing set's run as of the head over every supersession and
    /// contradiction, `sups` the supersessions in log order.
    pub fn standing(
        &self,
        sups: &[String],
        recs: &BTreeMap<String, Rec>,
        tallies: &BTreeMap<String, Tally>,
        caps: &BTreeMap<String, bool>,
        runs: &mut Runs,
    ) -> Result<StandingRun, Refusal> {
        let contradictions: Vec<&Entry> = self.log.of(Kind::Contradiction).collect();
        if sups.is_empty() && contradictions.is_empty() {
            return Ok(StandingRun::default());
        }
        runs.work.standing += 1;
        let involved = self.involved(sups, recs);
        let mut involved: Vec<(&str, &Rec)> = involved
            .iter()
            .filter_map(|rid| recs.get(rid).map(|r| (rid.as_str(), r)))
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
        let mut made: BTreeSet<&str> = sups.iter().map(String::as_str).collect();
        made.extend(contradictions.iter().map(|e| e.id.as_str()));
        let mut retractions = Vec::new();
        for id in &made {
            for e in self.log.of_subject(Kind::Retraction, id) {
                retractions.push((e.seq, obj([("seq", n(e.seq)), ("of", s(e.subject()))])));
                seqs.push(e.seq);
            }
        }
        retractions.sort_by_key(|(seq, _)| *seq);
        seqs.extend(self.taint_list(None).iter().map(|t| t.seq));
        let read = seqs.into_iter().max().unwrap_or_default();
        let batch = obj([
            ("read_seq", n(read)),
            ("records", list(records)),
            ("contradictions", list(cs)),
            ("retractions", list(retractions.into_iter().map(|(_, v)| v))),
            ("taints", self.taints(None)),
        ]);
        let period = self.period_at(read);
        let shipped = self.shipped;
        let order = self.order;
        let got = memo(
            &mut runs.standing,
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
    fn a_batch_taken_out_takes_its_decision_and_the_citations_it_counted() {
        let judged = |state| pneuma_decide::Judged {
            state,
            by: Vec::new(),
        };
        let used = |reply: &str, record: &str| pneuma_decide::Admission {
            reply: reply.to_string(),
            record: record.to_string(),
            how: How::Quote,
            citation: judged(Outcome::Admitted),
            later_citation: judged(Outcome::Admitted),
            quote_constraint: None,
        };
        let decided = |uses| Admissions {
            uses,
            copies: Vec::new(),
            items: Vec::new(),
        };
        let pair = |r: &str, f: &str| (r.to_string(), f.to_string());
        let mut ev = Evidence::default();
        ev.insert(
            0,
            3,
            Some((decided(vec![used("b", "a")]), vec![pair("a", "s1")])),
        );
        // A batch with nothing to decide keeps nothing.
        ev.insert(1, 5, None);
        ev.insert(
            2,
            9,
            Some((
                decided(vec![used("c", "a"), used("c", "b")]),
                vec![pair("b", "s2"), pair("a", "s2")],
            )),
        );
        let batches = |ev: &Evidence, rid: &str| {
            ev.naming(rid)
                .map(|(b, read, _)| (b, read))
                .collect::<Vec<_>>()
        };
        assert_eq!(batches(&ev, "a"), [(0, 3), (2, 9)]);
        assert_eq!(batches(&ev, "c"), [(2, 9)]);
        let a = "a".to_string();
        let b = "b".to_string();
        let known = BTreeSet::from([&a, &b]);
        // In the order they were counted, whatever the record.
        assert_eq!(
            ev.counted_of(&known),
            [("a", "s1"), ("b", "s2"), ("a", "s2")]
        );
        assert!(ev.has_counted("a", "s2") && !ev.has_counted("b", "s1"));
        // Taken out, the batch's decision and what it counted go, and the
        // records it named are given.
        let named: Vec<String> = ev.remove(2).into_iter().collect();
        assert_eq!(named, ["a", "b", "c"]);
        assert_eq!(batches(&ev, "a"), [(0, 3)]);
        assert!(batches(&ev, "c").is_empty());
        assert_eq!(ev.counted_of(&known), [("a", "s1")]);
        assert!(!ev.has_counted("a", "s2"));
        assert!(ev.remove(1).is_empty() && ev.remove(2).is_empty());
        assert_eq!(ev.batches.keys().collect::<Vec<_>>(), [&0]);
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
