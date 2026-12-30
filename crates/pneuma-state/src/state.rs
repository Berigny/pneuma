//! The fold (contract, section 2): the items folded one at a time, what a
//! fold one item at a time keeps of earlier seqs (each record's final
//! grade at each change, and each move), and each record's view as of the
//! head (section 5).

use std::collections::BTreeMap;
use std::fmt;

use pneuma_decide::Shipped;
use pneuma_grade::{
    recall_state, ticks, Counts, Grade, Graded, History, Levels, RecallState, Standing,
};
use pneuma_profile::{period_of, FactLog, Kind, LogItem, Period, RecordId, Seq};

use crate::counted::Counted;
use crate::error::{Refusal, StateError};
use crate::fold::{moves, Derived, Fold, MadeState, Runs};
use crate::layers::Layers;
use crate::log::Log;
use crate::order::Order;

/// A record's place in force (section 5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceView {
    /// The place in force.
    pub place: String,
    /// The "also" entries in force.
    pub also: Vec<String>,
    /// Whose it is: `default`, `person` or `model`.
    pub source: String,
}

/// A graded record's view as of the head (section 5.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordView {
    /// The record's id.
    pub record: String,
    /// Its kind: a turn, a note, a decision or a supersession.
    pub kind: Kind,
    /// Its seq.
    pub seq: Seq,
    /// Its session's key: a turn's, or a model's from its agent id; none
    /// for a record of no session.
    pub session: Option<String>,
    /// The period of its `received_at`.
    pub written: Period,
    /// Its four counts.
    pub counts: Counts,
    /// Its items, each with the seq of the fact that gives it, in
    /// [`Counted`]'s order, then by seq.
    pub items: Vec<(Counted, Seq)>,
    /// The levels of its counts.
    pub levels: Levels,
    /// The score of its levels.
    pub score: u16,
    /// Its counted, capped and final grades.
    pub graded: Graded,
    /// Its cap and the standing set's `demoted` and `disputed` of it.
    pub standing: Standing,
    /// Its final grade as each period starts, from its write.
    pub history: History,
    /// Its fade ticks as of the head's period.
    pub ticks: u64,
    /// Its recall state as of the head's period.
    pub state: RecallState,
    /// Its place in force, or none before its stored default is logged.
    pub place: Option<PlaceView>,
    /// Each place claim's and "also" act's state.
    pub claims: Vec<(String, pneuma_decide::State)>,
    /// The other record of each confirmed pair in force, sorted.
    pub links: Vec<String>,
    /// Its session's taint reaches it, from a taint event before it or a
    /// model's flag of it or of an earlier turn, and the person has not
    /// cleared it.
    pub tainted: bool,
    /// For a paste or import, whether its copy group holds a turn the app
    /// captured; none for any other record.
    pub matched: Option<bool>,
    /// An erasure names it.
    pub erased: bool,
    /// The person's latest withdrawal or restore of it is a withdrawal:
    /// recall and `get` skip it, and nothing it counts changes (design 6,
    /// "Withdrawal and erasure"; reading 58).
    pub withdrawn: bool,
}

/// The log folded as of a seq.
#[derive(Clone)]
pub struct State {
    pub(crate) shipped: &'static Shipped,
    pub(crate) without: Option<Counted>,
    pub(crate) order: Option<Order>,
    /// Whether every seq is derived from the log alone, with no run kept
    /// between seqs: the scratch side of T17. Otherwise the fold is
    /// layered: each item derives only what it can change (reading 61).
    pub(crate) scratch: bool,
    /// Opt-in replay. Ordinary decisions stay at their original cut.
    pub(crate) recount_uses: bool,
    pub(crate) log: Log,
    /// Each record's final grade at each seq where it changed, with that
    /// seq's period.
    pub(crate) timeline: BTreeMap<String, Vec<(Period, Grade)>>,
    /// Each move: the record and the seq whose place in force differs from
    /// the seq before's.
    pub(crate) moves: Vec<(String, u64)>,
    pub(crate) derived: Option<Derived>,
    pub(crate) views: Vec<RecordView>,
    pub(crate) index: BTreeMap<String, usize>,
    pub(crate) runs: Runs,
    /// What the layered fold keeps beside the views: none in a scratch
    /// fold.
    pub(crate) layers: Layers,
}

impl fmt::Debug for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("State")
            .field("head", &self.head())
            .field("without", &self.without)
            .field("records", &self.views)
            .field("made", &self.made())
            .finish_non_exhaustive()
    }
}

/// Two folds are equal when they hold the same items under the same sets
/// and seams, and keep the same grades and moves of earlier seqs and the
/// same views and states as of the head. The runs each keeps by its batch
/// are not compared, nor whether it keeps any: they change no answer
/// (readings 35 and 39).
impl PartialEq for State {
    fn eq(&self, other: &State) -> bool {
        std::ptr::eq(self.shipped, other.shipped)
            && self.recount_uses == other.recount_uses
            && (
                self.without,
                self.order,
                &self.log,
                &self.timeline,
                &self.moves,
                &self.views,
                self.made(),
            ) == (
                other.without,
                other.order,
                &other.log,
                &other.timeline,
                &other.moves,
                &other.views,
                other.made(),
            )
    }
}

impl State {
    /// An empty fold under the shipped sets.
    pub fn new(shipped: &'static Shipped) -> State {
        State {
            shipped,
            without: None,
            order: None,
            scratch: false,
            recount_uses: false,
            log: Log::default(),
            timeline: BTreeMap::new(),
            moves: Vec::new(),
            derived: None,
            views: Vec::new(),
            index: BTreeMap::new(),
            runs: Runs::default(),
            layers: Layers::default(),
        }
    }

    /// An empty fold that never counts `item`: the removal seam
    /// (section 10).
    pub fn without(shipped: &'static Shipped, item: Counted) -> State {
        State {
            without: Some(item),
            ..State::new(shipped)
        }
    }

    /// An empty fold that hands the shipped sets every batch it builds in
    /// `order`, each item at its fixed seq: the order seam
    /// (section 12.3). It gives what [`State::new`] gives; under
    /// [`Order::Every`], a refusal included, detail and all.
    pub fn arranged(shipped: &'static Shipped, order: Order) -> State {
        State {
            order: Some(order),
            ..State::new(shipped)
        }
    }

    /// An empty fold that derives each seq from the log alone and keeps no
    /// run between seqs or within one, so it shares no memo with any fold:
    /// what T17 compares the fold that keeps them with. It gives what
    /// [`State::new`] gives, more slowly.
    pub fn scratch(shipped: &'static Shipped) -> State {
        State {
            scratch: true,
            ..State::new(shipped)
        }
    }

    /// Experimental use replay. Once a taint exists every subsequent
    /// prefix is independently derived in batch order. This allows an
    /// older decision to change which later citation in a family counts.
    /// The normal fold and stored history are never mutated by replay.
    pub fn recounting(shipped: &'static Shipped) -> State {
        State {
            recount_uses: true,
            ..State::new(shipped)
        }
    }

    /// Whether the application opted into historical use replay.
    pub fn recounts_uses(&self) -> bool {
        self.recount_uses
    }

    /// The fold of a log's items up to seq `at`, one at a time, or the
    /// refusal of the first item refused.
    pub fn as_of(log: &dyn FactLog, at: Seq, shipped: &'static Shipped) -> Result<State, Refusal> {
        let mut state = State::new(shipped);
        for item in log.upto(at) {
            state.apply(item)?;
        }
        Ok(state)
    }

    /// Folds the next item in seq order. A refused item leaves the fold as
    /// it was (section 3).
    pub fn apply(&mut self, item: &LogItem) -> Result<(), Refusal> {
        self.fold_item(item, false)
    }

    /// Folds the next item, which opens a write batch whatever its
    /// `received_at` when `own`: only a relink's recount asks for it, to
    /// fold the events due at the head in the write batch they are written
    /// in (section 7.4).
    pub(crate) fn fold_item(&mut self, item: &LogItem, own: bool) -> Result<(), Refusal> {
        let (entry, joins) = self.log.read(item, own)?;
        self.log.push(entry, joins);
        if self.scratch || (self.recount_uses && self.log.of(Kind::Taint).next().is_some()) {
            if let Err(refusal) = self.commit() {
                self.log.pop(joins);
                return Err(refusal);
            }
            // After switching to full replay, due work must consult the
            // log too. The incremental layers describe the earlier head.
            self.scratch = true;
        } else if let Err(refusal) = self.commit_layered() {
            // The layered fold kept what the item changed as it went, so
            // it folds the log without the item again: a refused item
            // leaves the fold as it was (reading 3).
            self.log.pop(joins);
            self.refold();
            return Err(refusal);
        }
        Ok(())
    }

    /// Folds the log's items again from an empty fold under the same sets
    /// and seams, each opening a write batch where it did, keeping the runs
    /// asked for so far. Each was taken before, so each is taken again.
    fn refold(&mut self) {
        let log = std::mem::take(&mut self.log);
        let mut fresh = State {
            without: self.without,
            order: self.order,
            runs: std::mem::take(&mut self.runs),
            recount_uses: self.recount_uses,
            ..State::new(self.shipped)
        };
        let mut before: Option<&crate::log::Entry> = None;
        for e in &log.entries {
            // An item of a batch the one before is not in opens its own,
            // whatever its instant; one of the same batch joins it, being
            // of the same instant.
            let own = before.is_some_and(|b| b.batch != e.batch);
            let Some(id) = RecordId::parse(&e.id) else {
                break;
            };
            let item = LogItem {
                seq: Seq(e.seq),
                received_at: e.time,
                id,
                record: e.record.clone(),
            };
            if fresh.fold_item(&item, own).is_err() {
                break;
            }
            before = Some(e);
        }
        *self = fresh;
    }

    /// The seq of the last item folded, or 0 before the first.
    pub fn head(&self) -> Seq {
        Seq(self.log.head())
    }

    /// The period of the head's `received_at`, or none before the first
    /// item.
    pub fn head_period(&self) -> Option<Period> {
        self.log.entries.last().map(|e| period_of(e.time))
    }

    /// A graded record's view as of the head, its ticks and recall state as
    /// of the head's period, or none.
    pub fn record(&self, id: &RecordId) -> Option<&RecordView> {
        self.index.get(id.as_str()).map(|&i| &self.views[i])
    }

    /// Every graded record's view, in log order.
    pub fn records(&self) -> &[RecordView] {
        &self.views
    }

    /// Each supersession's and contradiction's state as of the head, in log
    /// order (section 6).
    pub fn made(&self) -> &[MadeState] {
        self.derived.as_ref().map_or(&[], |d| d.made.as_slice())
    }

    /// The batches whose runs the fold keeps, by set (place, evidence,
    /// standing): none in a scratch fold. No answer reads it; T17 checks
    /// that the scratch fold keeps none (reading 39).
    #[doc(hidden)]
    pub fn runs_kept(&self) -> [usize; 3] {
        self.runs.kept()
    }

    /// The evidence and place batches the last item's fold built: at most
    /// one of each in a fold one item at a time, which keeps each write
    /// batch's evidence and each record's place whole (reading 52). No
    /// answer reads it; T17 checks it.
    #[doc(hidden)]
    pub fn runs_built(&self) -> [usize; 2] {
        self.runs.built()
    }

    /// The last item's work, counted, never timed: the records whose own
    /// items it derived, the views it built, the evidence and place
    /// batches it built, the standing runs it asked for, of the views those
    /// of records whose period came with the item, and the records whose
    /// due events it asked again. The layered fold's is bounded by what the
    /// item touches and by the records whose view changes by itself in the
    /// head's period; the scratch fold's grows with the log (reading 61).
    /// No answer reads it.
    #[doc(hidden)]
    pub fn work(&self) -> [usize; 7] {
        let w = self.runs.work;
        [
            w.derived, w.views, w.evidence, w.places, w.standing, w.timed, w.asked,
        ]
    }

    /// The records `due_events` asks for their grade events: in the
    /// layered fold those it keeps as having an event due, in the scratch
    /// fold every record (reading 61). No answer reads it.
    #[doc(hidden)]
    pub fn due_asked(&self) -> usize {
        if self.scratch {
            self.views.len()
        } else {
            self.layers.pending.len()
        }
    }

    /// The standing batch as of the head, built again from the records'
    /// derived counts and caps, or none when the log has no supersession
    /// or contradiction or the batch is refused: T27 checks that the
    /// layered fold runs the standing set again exactly when this changes
    /// (reading 61). No answer reads it.
    #[doc(hidden)]
    pub fn standing_input(&self) -> Option<String> {
        let d = self.derived.as_ref()?;
        let fold = Fold {
            log: &self.log,
            shipped: self.shipped,
            without: self.without,
            order: self.order,
            scratch: false,
            recount_uses: false,
        };
        let sups: Vec<String> = d
            .order
            .iter()
            .filter(|rid| d.recs[*rid].kind == Kind::Supersession)
            .cloned()
            .collect();
        let mut runs = Runs::default();
        fold.standing(&sups, &d.recs, &d.tallies, &d.caps, &mut runs)
            .ok()?;
        runs.standing.into_keys().next()
    }

    /// Derives the state as of the new head from the log alone and keeps
    /// it with what the next seq needs, or changes nothing: the scratch
    /// fold.
    fn commit(&mut self) -> Result<(), Refusal> {
        let fold = Fold {
            log: &self.log,
            shipped: self.shipped,
            without: self.without,
            order: self.order,
            scratch: true,
            recount_uses: self.recount_uses,
        };
        let d = fold.derive(&mut self.runs, self.derived.as_ref().map(|d| &d.evidence))?;
        let head = self.log.head();
        let period = self.head_period().unwrap_or(Period(0));
        // The new grades and moves go onto what is kept, and come off again
        // if a view cannot be built, so a refusal changes nothing.
        let mut grew = Vec::new();
        for rid in &d.order {
            let grade = d.finals[rid].graded.grade;
            let line = self.timeline.entry(rid.clone()).or_default();
            if line.last().is_none_or(|(_, g)| *g != grade) {
                line.push((period, grade));
                grew.push(rid);
            }
        }
        let moved = self.moves.len();
        if let Some(before) = &self.derived {
            for rid in &d.order {
                let old = before.places.get(rid).and_then(Option::as_ref);
                let new = d.places.get(rid).and_then(Option::as_ref);
                if let (Some(old), Some(new)) = (old, new) {
                    if moves(old, new) {
                        self.moves.push((rid.clone(), head));
                    }
                }
            }
        }
        let mut views = Vec::with_capacity(d.order.len());
        for rid in &d.order {
            let links = partners(&self.log, rid);
            self.runs.work.views += 1;
            match view(self.shipped, &d, &self.timeline, rid, period, links) {
                Ok(v) => views.push(v),
                Err(code) => {
                    for rid in grew {
                        if let Some(line) = self.timeline.get_mut(rid) {
                            line.pop();
                            if line.is_empty() {
                                self.timeline.remove(rid);
                            }
                        }
                    }
                    self.moves.truncate(moved);
                    return Err(Refusal::at(
                        StateError::RunFailed,
                        head,
                        format!("{rid}'s history: {code}"),
                    ));
                }
            }
        }
        self.index = d
            .order
            .iter()
            .enumerate()
            .map(|(i, rid)| (rid.clone(), i))
            .collect();
        self.views = views;
        self.derived = Some(d);
        Ok(())
    }
}

/// The other record of each confirmed pair a record is in.
pub(crate) fn partners(log: &Log, rid: &str) -> Vec<String> {
    let mut out = Vec::new();
    for ((a, b), l) in log.pairs_of(rid) {
        if l.state != "confirmed" {
            continue;
        }
        if a == rid {
            out.push(b.clone());
        }
        if b == rid && a != b {
            out.push(a.clone());
        }
    }
    out
}

/// A record's history (grades contract, reading 2): its grade at its own
/// seq at age 0, then for each period p from its write on, the last grade
/// folded in p from age p + 1 − written, when it differs from the span
/// before.
fn history(written: Period, line: &[(Period, Grade)]) -> Result<History, &'static str> {
    let Some(&(_, first)) = line.first() else {
        return Err("no grade folded");
    };
    let mut last: BTreeMap<i64, Grade> = BTreeMap::new();
    for (p, g) in line {
        last.insert(p.0, *g);
    }
    let mut spans = vec![(0u64, first)];
    for (p, g) in last {
        if spans.last().is_some_and(|(_, was)| *was != g) {
            let age = p
                .checked_add(1)
                .and_then(|x| x.checked_sub(written.0))
                .and_then(|x| u64::try_from(x).ok())
                .ok_or("a grade folded before the write")?;
            spans.push((age, g));
        }
    }
    History::new(written.0, spans).map_err(|e| e.code())
}

/// A record's view as of the head, in period `now`, with the other record
/// of each confirmed pair it is in.
pub(crate) fn view(
    shipped: &Shipped,
    d: &Derived,
    timeline: &BTreeMap<String, Vec<(Period, Grade)>>,
    rid: &str,
    now: Period,
    mut links: Vec<String>,
) -> Result<RecordView, &'static str> {
    let r = &d.recs[rid];
    let f = &d.finals[rid];
    let h = history(
        r.written,
        timeline.get(rid).map(Vec::as_slice).unwrap_or_default(),
    )?;
    let w = &shipped.decay.windows;
    let t = ticks(&h, now.0, w).map_err(|e| e.code())?;
    let state = recall_state(f.graded.grade, now.0 - r.written.0, t, w).map_err(|e| e.code())?;
    let placed = d.places.get(rid).and_then(Option::as_ref);
    links.sort();
    Ok(RecordView {
        record: rid.to_string(),
        kind: r.kind,
        seq: Seq(r.seq),
        session: r.session.clone(),
        written: r.written,
        counts: d.tallies[rid].counts,
        items: d
            .items
            .get(rid)
            .map(|l| l.iter().map(|(c, s)| (*c, Seq(*s))).collect())
            .unwrap_or_default(),
        levels: f.levels,
        score: pneuma_grade::display::score(&f.levels),
        graded: f.graded,
        standing: Standing {
            cap: d.caps[rid],
            demoted: f.demoted,
            disputed: f.disputed,
        },
        history: h,
        ticks: t,
        state,
        place: placed.map(|p| PlaceView {
            place: p.place.clone(),
            also: p.also.clone(),
            source: p.source.clone(),
        }),
        claims: placed.map(|p| p.claims.clone()).unwrap_or_default(),
        links,
        tainted: d.tainted.contains(rid),
        matched: d.matched.get(rid).copied(),
        erased: d.erased.contains(rid),
        withdrawn: d.withdrawn.contains(rid),
    })
}
