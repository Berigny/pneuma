//! A working set filled to a budget (E52-T05, RULE-52-05): what stays in
//! front of the model, chosen by plain code from four lists the caller
//! gives, in a fixed order, and never more than the budget.
//!
//! The four classes, in order: open conflicts, lasting facts, current
//! project facts and query hits ([`Class`]). The first two come from the
//! rules over time (E52-T03) and the lasting policy (E52-T04), the third is
//! [`project_facts`] or the caller's own list, and the fourth is the hits
//! of the shipped recall. [`assemble`] trusts none of them: each fact is
//! checked again by [`check`] against the log as folded, and each hit
//! against the fold and the vault's own check, so a tainted, withdrawn or
//! erased record supports nothing here, whatever list names it.
//!
//! An item costs [`estimate`] of its whole entry, what it rests on
//! included: its bytes over four, rounded up. That is an estimate with no
//! float in it, and no tokenizer's count. Each class has a whole share of
//! the budget ([`Shares`]). It fills its own share first, and what is
//! unspent then goes round the classes again in the same order. An item is
//! placed whole or left out and named in [`WorkingSet::left_out`] with the
//! reason; none is cut.
//!
//! [`WorkingSet::text`] is the set as text, the same bytes for the same
//! log, lists and budget, whatever order the lists came in. The module
//! reads, and writes nothing: no record, no file, no event and no use
//! fact. The shipped crates have no brief yet (it arrives with the rest of
//! recall), so this is a candidate beside none. README.md lists the
//! readings taken here.

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use pneuma_decide::skip_states;
use pneuma_grade::{ticks, tier, Grade};
use pneuma_lattice::Place;
use pneuma_match::Form;
use pneuma_profile::{Period, RecordId, Seq};
use pneuma_recall::{ExactIndex, Hit, RecallError, Scope, TextSource, Verifier};
use pneuma_state::State;
use pneuma_vault::{content_hash, Key};

use crate::axes::{At, Path, Predicate, Query as AxisQuery, Subject};
use crate::derived::{
    check, derive, Accepted, Citation, Predicates, Proposer, Sources, Why, PREDICATES,
};

/// The id of a working set's text form, its first line.
pub const SHAPE: &str = "working-set/0";

/// The id of the estimate: an entry's bytes over [`BYTES_PER_TOKEN`],
/// rounded up.
pub const ESTIMATE: &str = "bytes-over-four/0";

/// How many bytes the estimate takes for one token.
pub const BYTES_PER_TOKEN: u64 = 4;

/// The first line of an open conflict's id text.
const CONFLICT_SHAPE: &str = "open-conflict/0";

/// The item alone costs more than the whole budget.
const OVER_BUDGET: &str = "over-budget";
/// The item fits the budget but not what was left of it.
const NO_ROOM: &str = "no-room";
/// The same fact, conflict or record is listed already, here or in an
/// earlier class.
const REPEATED: &str = "repeated";
/// A fact placed before it says the same subject, predicate and value.
const SAID_ALREADY: &str = "said-already";
/// An open conflict the caller gave is about the fact's subject and
/// predicate.
const IN_CONFLICT: &str = "in-conflict";
/// The sides are not two values or more for one subject and predicate.
const NOT_A_CONFLICT: &str = "not-a-conflict";
/// A record it rests on is not held under the caller's read scope.
const OUT_OF_SCOPE: &str = "out-of-scope";
/// The fact's grade is Collapsed, so it gives nothing recall would not.
const COLLAPSED: &str = "collapsed";
/// A record it rests on was written in a period after the one asked.
const WRITTEN_LATER: &str = "written-later";

/// An estimate of the tokens a text takes: its bytes over four, rounded
/// up. It is fixed, whole and no tokenizer's count. Rounded up, the
/// estimate of several entries together is never above the sum of theirs.
pub fn estimate(text: &str) -> u64 {
    // A length always fits in 64 bits on the machines this builds for.
    u64::try_from(text.len())
        .unwrap_or(u64::MAX)
        .div_ceil(BYTES_PER_TOKEN)
}

/// The four classes of a working set, in the order they are filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    /// Two values or more for one subject and predicate that the rules
    /// over time left undecided.
    Conflicts,
    /// Facts the lasting policy keeps from fading.
    Lasting,
    /// Facts resting on records of the caller's scope that recall would
    /// still serve.
    Project,
    /// The hits of the shipped recall for the query.
    Hits,
}

impl Class {
    /// The four, in the order they are filled.
    pub const ALL: [Class; 4] = [
        Class::Conflicts,
        Class::Lasting,
        Class::Project,
        Class::Hits,
    ];

    /// The class's name.
    pub fn name(self) -> &'static str {
        match self {
            Class::Conflicts => "open-conflicts",
            Class::Lasting => "lasting-facts",
            Class::Project => "project-facts",
            Class::Hits => "query-hits",
        }
    }

    /// The first word of an entry of the class.
    pub fn word(self) -> &'static str {
        match self {
            Class::Conflicts => "conflict",
            Class::Lasting => "lasting",
            Class::Project => "project",
            Class::Hits => "hit",
        }
    }

    /// The class's place in the order, from 0.
    fn at(self) -> usize {
        match self {
            Class::Conflicts => 0,
            Class::Lasting => 1,
            Class::Project => 2,
            Class::Hits => 3,
        }
    }
}

/// Each class's part of the budget, as whole parts of their sum, under a
/// version id. A change to the parts is a new version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shares {
    /// The version id.
    pub version: &'static str,
    /// The parts, in [`Class::ALL`]'s order.
    pub parts: [u64; 4],
}

/// The spike's shares, in tenths: 2 for open conflicts, 3 for lasting
/// facts, 2 for project facts and 3 for query hits.
pub const SHARES: Shares = Shares {
    version: "working-set-shares/0",
    parts: [2, 3, 2, 3],
};

impl Shares {
    /// Each class's share of a budget: the budget times its part over the
    /// sum of the parts, rounded down, so the shares never sum above the
    /// budget. Parts that sum to 0 give no class a share.
    pub fn of(&self, budget: u64) -> [u64; 4] {
        let sum: u128 = self.parts.iter().map(|p| u128::from(*p)).sum();
        self.parts.map(|part| {
            if sum == 0 {
                return 0;
            }
            // The part is at most the sum, so the share is at most the
            // budget and fits.
            u64::try_from(u128::from(budget) * u128::from(part) / sum).unwrap_or(budget)
        })
    }
}

/// An open conflict, as the caller gives it: the facts that say two values
/// or more for one subject and predicate, which the rules over time left
/// undecided. The assembler decides none: it shows every side or leaves
/// the conflict out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    /// The facts, in any order.
    pub sides: Vec<Accepted>,
}

impl Conflict {
    /// The conflict's id: the SHA-256 of its shape's id and its sides'
    /// fact ids, each once, in order, a line each. The same sides in
    /// another order are the same conflict.
    pub fn id(&self) -> String {
        let ids: BTreeSet<String> = self.sides.iter().map(|s| s.fact.id()).collect();
        let mut text = format!("{CONFLICT_SHAPE}\n");
        for id in ids {
            text.push_str(&id);
            text.push('\n');
        }
        content_hash(text.as_bytes())
    }

    /// The subject and the predicate the conflict is about: none unless
    /// every side names the same list, subject and predicate and the sides
    /// hold two values or more.
    pub fn about(&self) -> Option<(&str, &str)> {
        let first = &self.sides.first()?.fact;
        let together = self.sides.iter().all(|s| {
            (&s.fact.predicates, &s.fact.subject, &s.fact.predicate)
                == (&first.predicates, &first.subject, &first.predicate)
        });
        let values: BTreeSet<&str> = self.sides.iter().map(|s| s.fact.value.as_str()).collect();
        (together && values.len() >= 2).then_some((&first.subject, &first.predicate))
    }
}

/// What the set is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The caller's read scope. Every item rests on records of it only.
    pub scope: Scope,
    /// The period of the caller's clock.
    pub now: Period,
    /// The most the set may cost, by [`estimate`].
    pub budget: u64,
}

/// The four lists the caller gives, each in any order but the hits, which
/// keep recall's.
#[derive(Clone, Copy)]
pub struct Given<'a> {
    /// The open conflicts.
    pub conflicts: &'a [Conflict],
    /// The lasting facts.
    pub lasting: &'a [Accepted],
    /// The project's facts.
    pub project: &'a [Accepted],
    /// The shipped recall's hits for the query, in its order.
    pub hits: &'a [Hit],
}

/// What the assembler reads. Nothing here can be written through.
#[derive(Clone, Copy)]
pub struct Reads<'a> {
    /// The log folded to one position.
    pub state: &'a State,
    /// The exact index at the same position, for each record's read scope.
    pub index: &'a ExactIndex,
    /// Each record's stored text.
    pub texts: &'a dyn TextSource,
    /// The vault's check of a record.
    pub verify: &'a dyn Verifier,
    /// The predicate list in force.
    pub list: &'a Predicates,
}

impl<'a> Reads<'a> {
    fn sources(&self) -> Sources<'a> {
        Sources {
            standing: self.state,
            texts: self.texts,
            verify: self.verify,
        }
    }

    /// Whether the index holds the record under this read scope.
    fn holds(&self, record: &RecordId, scope: &Scope) -> bool {
        self.index.doc(record).is_some_and(|d| d.scope == *scope)
    }
}

/// A candidate supplied at this log cut. Use the caller's existing policy
/// to decide what holds, including dated claims, before building ranges.
#[derive(Clone, Copy)]
pub struct RangeFact<'a> {
    pub accepted: &'a Accepted,
    /// The claim's explicit first valid day, when it has one.
    pub from: Option<u64>,
    /// Whether the ordinary project list includes this row.
    pub project: bool,
}

/// A proposal from an already placed question. A date limits start days
/// in the caller's resolved claims. It does not resolve the question.
#[derive(Clone, Copy)]
pub enum QuestionRange<'a> {
    /// E59-T05's axes over the original predicate list. A dated leg
    /// can also include the undated claims that hold on its resolved day.
    Axes {
        range: &'a AxisQuery,
        include_undated: bool,
    },
    /// An exact predicate from the active revision's closed question list.
    Predicate(&'a str),
}

/// Work done by a lookup, apart from the assembler's evidence checks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangeReads {
    /// Closed intervals looked up.
    pub searches: usize,
    /// Position comparisons made by the two binary searches.
    pub comparisons: usize,
    /// Posting entries read from the resulting slices.
    pub postings: usize,
    /// Distinct candidate rows handed to the assembler.
    pub rows: usize,
}

type Axis<T> = Vec<(T, usize)>;

fn read_axis<T: Ord>(
    axis: &[(T, usize)],
    range: RangeInclusive<T>,
    reads: &mut RangeReads,
) -> BTreeSet<usize> {
    reads.searches += 1;
    if range.is_empty() {
        return BTreeSet::new();
    }
    let start = axis.partition_point(|(at, _)| {
        reads.comparisons += 1;
        at < range.start()
    });
    let end = axis.partition_point(|(at, _)| {
        reads.comparisons += 1;
        at <= range.end()
    });
    let found = &axis[start..end];
    reads.postings += found.len();
    found.iter().map(|&(_, row)| row).collect()
}

fn place_bounds(at: At) -> RangeInclusive<u16> {
    match at {
        At::Exactly(path) => path.number()..=path.number(),
        At::Under(path) => path.range(),
    }
}

/// The range postings for one caller-prepared slice, keyed to one fold.
/// Offsets identify rows, so duplicate ranges never introduce a second
/// occurrence and repetitions in the original list reach the assembler.
pub struct ProjectRanges<'a> {
    rows: &'a [RangeFact<'a>],
    state: &'a State,
    list: &'static str,
    scope: Scope,
    project: Axis<u16>,
    unplaced: Vec<usize>,
    places: Axis<u16>,
    subjects: Axis<Subject>,
    predicates: Axis<Predicate>,
    names: Axis<&'a str>,
    days: Axis<u64>,
    undated: Vec<usize>,
}

impl<'a> ProjectRanges<'a> {
    /// Use the exact index and term key from the same vault as the fold.
    /// The caller supplies one row per occurrence in its ordinary project
    /// list, plus any additional, independently resolved question candidates.
    pub fn new(
        rows: &'a [RangeFact<'a>],
        key: &Key,
        scope: &Scope,
        from: &Reads<'a>,
    ) -> Result<Self, RecallError> {
        if from.index.seq() != from.state.head() {
            return Err(RecallError::NotInStep);
        }
        let mut out = Self {
            rows,
            state: from.state,
            list: from.list.version,
            scope: scope.clone(),
            project: Vec::new(),
            unplaced: Vec::new(),
            places: Vec::new(),
            subjects: Vec::new(),
            predicates: Vec::new(),
            names: Vec::new(),
            days: Vec::new(),
            undated: Vec::new(),
        };
        for (offset, row) in rows.iter().enumerate() {
            let fact = &row.accepted.fact;
            let places: BTreeSet<_> = fact
                .rests_on
                .iter()
                .filter_map(|cite| from.state.record(&cite.record)?.place.as_ref())
                .filter_map(|placed| Place::parse(&placed.place))
                .map(|place| Path::of_place(place).number())
                .collect();
            if row.project {
                if places.is_empty() {
                    out.unplaced.push(offset);
                }
                out.project.extend(places.iter().map(|&p| (p, offset)));
            }
            // Keep the ordinary list's diagnostics. New question
            // candidates always belong to the caller's scope.
            if fact.predicates != out.list
                || from.list.entry(&fact.predicate).is_none()
                || fact.rests_on.is_empty()
                || !fact
                    .rests_on
                    .iter()
                    .all(|cite| from.holds(&cite.record, scope))
            {
                continue;
            }
            out.places.extend(places.into_iter().map(|p| (p, offset)));
            out.subjects.push((Subject::of(key, &fact.subject), offset));
            out.names.push((fact.predicate.as_str(), offset));
            if out.list == PREDICATES.version {
                if let Some(predicate) = Predicate::of(&fact.predicate) {
                    out.predicates.push((predicate, offset));
                }
            }
            if let Some(day) = row.from {
                out.days.push((day, offset));
            } else {
                out.undated.push(offset);
            }
        }
        out.project.sort_unstable();
        out.places.sort_unstable();
        out.subjects.sort_unstable();
        out.predicates.sort_unstable();
        out.names.sort_unstable();
        out.days.sort_unstable();
        Ok(out)
    }

    /// Project rows from one range per top-level block, plus ordinary
    /// rows that have no place. Then add the union of question regions.
    /// The results are in input order, ready for E52-T05's own ordering.
    pub fn select(&self, questions: &[QuestionRange<'_>]) -> (Vec<&'a Accepted>, RangeReads) {
        let mut reads = RangeReads::default();
        let mut found: BTreeSet<_> = self.unplaced.iter().copied().collect();
        reads.postings += self.unplaced.len();
        for path in (1..=26).filter_map(|block| Path::new(block, 0, 0)) {
            found.extend(read_axis(&self.project, path.range(), &mut reads));
        }
        for range in questions {
            match range {
                QuestionRange::Predicate(name) => {
                    found.extend(read_axis(&self.names, *name..=*name, &mut reads));
                }
                QuestionRange::Axes {
                    range,
                    include_undated,
                } if self.list == PREDICATES.version => {
                    let mut hits: Option<BTreeSet<usize>> = None;
                    let mut intersect = |ids: BTreeSet<usize>| match &mut hits {
                        Some(hits) => hits.retain(|i| ids.contains(i)),
                        None => hits = Some(ids),
                    };
                    if let Some(at) = range.place {
                        intersect(read_axis(&self.places, place_bounds(at), &mut reads));
                    }
                    if let Some(subject) = &range.subject {
                        intersect(read_axis(&self.subjects, subject.clone(), &mut reads));
                    }
                    if let Some(predicate) = &range.predicate {
                        intersect(read_axis(&self.predicates, predicate.clone(), &mut reads));
                    }
                    if let Some(day) = &range.day {
                        let mut days = read_axis(&self.days, day.clone(), &mut reads);
                        if *include_undated {
                            reads.postings += self.undated.len();
                            days.extend(self.undated.iter().copied());
                        }
                        intersect(days);
                    }
                    if let Some(hits) = hits {
                        found.extend(hits);
                    } else {
                        reads.postings += self.names.len();
                        found.extend(self.names.iter().map(|&(_, row)| row));
                    }
                }
                QuestionRange::Axes { .. } => {}
            }
        }
        reads.rows = found.len();
        (
            found.into_iter().map(|i| self.rows[i].accepted).collect(),
            reads,
        )
    }
}

/// The caller's original conflicts, lasting facts and hits, with project
/// candidates supplied by ranges. The same checks and budget fill apply.
pub struct RangedGiven<'a> {
    pub conflicts: &'a [Conflict],
    pub lasting: &'a [Accepted],
    pub hits: &'a [Hit],
    pub project: &'a ProjectRanges<'a>,
    pub questions: &'a [QuestionRange<'a>],
}

pub fn assemble_ranges(
    asked: &Asked,
    shares: &Shares,
    given: &RangedGiven<'_>,
    from: &Reads<'_>,
) -> Result<(WorkingSet, RangeReads), RecallError> {
    if from.index.seq() != from.state.head()
        || !std::ptr::eq(given.project.state, from.state)
        || given.project.list != from.list.version
        || given.project.scope != asked.scope
    {
        return Err(RecallError::NotInStep);
    }
    let (project, reads) = given.project.select(given.questions);
    let lists = Given {
        conflicts: given.conflicts,
        lasting: given.lasting,
        project: &[],
        hits: given.hits,
    };
    let set = assemble_with_project(asked, shares, &lists, from, project)?;
    Ok((set, reads))
}

/// What a placed item rests on, as the assembler checked it at the
/// position read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rests {
    /// An open conflict: every side, by value and then by fact id.
    Conflict(Vec<Accepted>),
    /// A fact, with its citations.
    Fact(Accepted),
    /// A hit: the record, its grade and its stored parts.
    Hit {
        /// The record.
        record: RecordId,
        /// Its final grade.
        grade: Grade,
        /// Its stored text, part by part.
        parts: Vec<(Form, String)>,
    },
}

/// One item of a working set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Its class.
    pub class: Class,
    /// What names it: a fact's id, a conflict's id or a hit's record id.
    pub key: String,
    /// What it rests on.
    pub rests: Rests,
    /// Its entry: the bytes the set shows for it, whole.
    pub entry: String,
    /// Its cost: [`estimate`] of its entry.
    pub cost: u64,
}

impl Item {
    /// The records the item rests on, each once, in id order.
    pub fn records(&self) -> Vec<RecordId> {
        let ids: BTreeSet<RecordId> = match &self.rests {
            Rests::Conflict(sides) => sides.iter().flat_map(cited).collect(),
            Rests::Fact(fact) => cited(fact).collect(),
            Rests::Hit { record, .. } => BTreeSet::from([record.clone()]),
        };
        ids.into_iter().collect()
    }
}

fn cited(fact: &Accepted) -> impl Iterator<Item = RecordId> + '_ {
    fact.cited.iter().map(|c| c.record.clone())
}

/// A candidate the set does not hold, and why.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeftOut {
    /// The class whose list held it.
    pub class: Class,
    /// What names it, as [`Item::key`].
    pub key: String,
    /// Every reason, each once: the codes of [`check`]'s refusal, a state
    /// recall skips a record for, or one of this module's own.
    pub why: Vec<&'static str>,
    /// What it would have cost, when room is the reason.
    pub cost: Option<u64>,
}

/// A working set: the items placed, in order, and every candidate left
/// out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkingSet {
    /// The log position read.
    pub read: Seq,
    /// The period asked.
    pub now: Period,
    /// The read scope asked.
    pub scope: Scope,
    /// The version id of the predicate list in force.
    pub predicates: String,
    /// The shares in force.
    pub shares: Shares,
    /// The budget.
    pub budget: u64,
    /// Each class's share of it, in [`Class::ALL`]'s order.
    pub share: [u64; 4],
    /// The items placed: by class, and inside a class in its own order.
    pub placed: Vec<Item>,
    /// The candidates left out: by class, then key, then reason.
    pub left_out: Vec<LeftOut>,
}

impl WorkingSet {
    /// What the placed items cost together. Never above the budget.
    pub fn spent(&self) -> u64 {
        self.placed.iter().map(|i| i.cost).sum()
    }

    /// What one class's placed items cost. It may be above the class's
    /// share, by what other classes left unspent.
    pub fn spent_in(&self, class: Class) -> u64 {
        self.of(class).map(|i| i.cost).sum()
    }

    fn of(&self, class: Class) -> impl Iterator<Item = &Item> {
        self.placed.iter().filter(move |i| i.class == class)
    }

    /// What goes in front of the model: every placed entry, whole, in
    /// order, and nothing else. Its estimate is never above the budget.
    pub fn shown(&self) -> String {
        self.placed.iter().map(|i| i.entry.as_str()).collect()
    }

    /// The set as text, the same bytes for the same set: the shape's id,
    /// what was read and asked, the estimate, the shares, the budget and
    /// what was spent, a line each; then each class with its share, what
    /// it spent and its entries; then each candidate left out with its
    /// reasons. Every number is a decimal.
    pub fn text(&self) -> String {
        let [a, b, c, d] = self.shares.parts;
        let mut out = format!(
            "{SHAPE}\nread {}\nperiod {}\nscope {} {}\npredicates {}\nestimate {ESTIMATE}\n\
             shares {} {a} {b} {c} {d}\nbudget {}\nspent {}\n",
            self.read.0,
            self.now.0,
            self.scope.client,
            self.scope.scope,
            self.predicates,
            self.shares.version,
            self.budget,
            self.spent(),
        );
        for class in Class::ALL {
            out.push_str(&format!(
                "class {} share {} spent {} placed {}\n",
                class.name(),
                self.share[class.at()],
                self.spent_in(class),
                self.of(class).count(),
            ));
            for item in self.of(class) {
                out.push_str(&item.entry);
            }
        }
        out.push_str(&format!("left-out {}\n", self.left_out.len()));
        for l in &self.left_out {
            out.push_str(&format!("out {} {}", l.class.name(), l.key));
            for why in &l.why {
                out.push(' ');
                out.push_str(why);
            }
            if let Some(cost) = l.cost {
                out.push_str(&format!(" cost {cost}"));
            }
            out.push('\n');
        }
        out
    }
}

/// A fact's grade, who proposed it and its citations, in order of record,
/// part and place: the lines every fact in an entry is followed by.
fn standing_lines(fact: &Accepted) -> String {
    let by = match fact.by {
        Proposer::Model => "model",
        Proposer::Code => "code",
    };
    let mut out = format!("grade {} by {by}\n", fact.grade.name());
    let mut sources: Vec<&Citation> = fact.fact.rests_on.iter().collect();
    sources.sort();
    for c in sources {
        out.push_str(&format!("source {} {}", c.record, c.part));
        for s in [&c.statement, &c.subject, &c.value] {
            out.push_str(&format!(" {} {} {}", s.start, s.end, s.hash));
        }
        out.push('\n');
    }
    out
}

/// A fact's entry: the class's word, the subject, the predicate and the
/// value on one line, then its standing. A checked subject holds no space
/// and a checked value no line break, so the line reads one way.
fn fact_entry(class: Class, fact: &Accepted) -> String {
    let f = &fact.fact;
    format!(
        "{} {} {} {}\n{}",
        class.word(),
        f.subject,
        f.predicate,
        f.value,
        standing_lines(fact)
    )
}

/// A conflict's entry: the subject, the predicate and how many sides, then
/// each side's value and standing.
fn conflict_entry(subject: &str, predicate: &str, sides: &[Accepted]) -> String {
    let mut out = format!(
        "{} {subject} {predicate} {}\n",
        Class::Conflicts.word(),
        sides.len()
    );
    for side in sides {
        out.push_str(&format!("value {}\n", side.fact.value));
        out.push_str(&standing_lines(side));
    }
    out
}

/// A hit's entry: the record and its grade, then each stored part with its
/// form and its length in bytes on one line and its bytes on the next, so
/// a part that holds a line break still reads one way.
fn hit_entry(record: &RecordId, grade: Grade, parts: &[(Form, String)]) -> String {
    let mut out = format!("{} {record} {}\n", Class::Hits.word(), grade.name());
    for (n, (form, text)) in parts.iter().enumerate() {
        out.push_str(&format!(
            "part {n} {} {}\n{text}\n",
            form.name(),
            text.len()
        ));
    }
    out
}

fn item(class: Class, key: String, rests: Rests, entry: String) -> Item {
    Item {
        class,
        key,
        rests,
        cost: estimate(&entry),
        entry,
    }
}

/// Each reason once, in the order first given.
fn once(why: impl IntoIterator<Item = &'static str>) -> Vec<&'static str> {
    let mut out = Vec::new();
    for w in why {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

/// What stands, or every reason it is left out.
type Stood<T> = Result<T, Vec<&'static str>>;

/// A record's stored text, part by part.
type Parts = Vec<(Form, String)>;

/// A fact as it stands now, or why it is left out: [`check`]'s refusal,
/// then a Collapsed grade, then a source outside the read scope, then,
/// where `current` is asked, each state recall would skip a source for in
/// the period asked.
fn stands(
    given: &Accepted,
    current: bool,
    asked: &Asked,
    from: &Reads<'_>,
) -> Result<Stood<Accepted>, RecallError> {
    let fresh = match check(&given.fact, given.by, from.list, &from.sources())? {
        Ok(fresh) => fresh,
        Err(why) => return Ok(Err(once(why.iter().map(|r| r.why.name())))),
    };
    if fresh.grade == Grade::Collapsed {
        return Ok(Err(vec![COLLAPSED]));
    }
    if !fresh
        .cited
        .iter()
        .all(|c| from.holds(&c.record, &asked.scope))
    {
        return Ok(Err(vec![OUT_OF_SCOPE]));
    }
    if current {
        let windows = &pneuma_decide::shipped()?.decay.windows;
        let mut why = Vec::new();
        for c in &fresh.cited {
            // The check just read this record from the same fold.
            let Some(view) = from.state.record(&c.record) else {
                why.push(Why::UnknownRecord.name());
                continue;
            };
            let age = asked.now.0 - view.written.0;
            if age < 0 {
                why.push(WRITTEN_LATER);
                continue;
            }
            let fade = ticks(&view.history, asked.now.0, windows)
                .map_err(|e| RecallError::Batch(e.code().to_string()))?;
            why.extend(skip_states(
                view.graded.grade,
                age,
                fade,
                view.matched,
                view.erased,
                view.withdrawn,
                windows,
            ));
        }
        if !why.is_empty() {
            return Ok(Err(once(why)));
        }
    }
    Ok(Ok(fresh))
}

/// A hit as it stands now, its grade and its stored parts, or why it is
/// left out. Recall decided it was a hit; here it must still be known, not
/// erased, withdrawn or tainted, pass the vault's check, lie in the read
/// scope and have text.
fn hit(
    record: &RecordId,
    asked: &Asked,
    from: &Reads<'_>,
) -> Result<Stood<(Grade, Parts)>, RecallError> {
    let Some(view) = from.state.record(record) else {
        return Ok(Err(vec![Why::UnknownRecord.name()]));
    };
    if view.erased {
        return Ok(Err(vec![Why::Erased.name()]));
    }
    let mut why = Vec::new();
    if view.withdrawn {
        why.push(Why::Withdrawn.name());
    }
    if view.tainted {
        why.push(Why::Tainted.name());
    }
    if !why.is_empty() {
        return Ok(Err(why));
    }
    if !from.verify.verified(record)? {
        return Ok(Err(vec![Why::Unverified.name()]));
    }
    if !from.holds(record, &asked.scope) {
        return Ok(Err(vec![OUT_OF_SCOPE]));
    }
    let parts = from.texts.parts(record)?.unwrap_or_default();
    if parts.is_empty() {
        return Ok(Err(vec![Why::NoText.name()]));
    }
    Ok(Ok((view.graded.grade, parts)))
}

/// The order of facts inside a class: recall's tier, highest first, then
/// the newest record the fact rests on, newest first, then the fact's id.
fn fact_order(id: &str, fact: &Accepted) -> (Reverse<Option<u8>>, Reverse<Option<Seq>>, String) {
    (
        Reverse(tier(fact.grade)),
        Reverse(fact.cited.iter().map(|c| c.seq).max()),
        id.to_string(),
    )
}

/// Fill a budget from the items that stand, given in their fixed order.
/// Each class first takes, in order, each item that fits what is left of
/// its own share. What the budget has unspent then goes round the classes
/// again in the same order, to each item not yet placed that fits. An item
/// that is never placed is left out whole: `over-budget` when it alone
/// costs more than the budget, `no-room` otherwise.
fn fill(budget: u64, share: [u64; 4], ready: Vec<Item>) -> (Vec<Item>, Vec<LeftOut>) {
    let mut left = share;
    let mut placed = vec![false; ready.len()];
    for (n, item) in ready.iter().enumerate() {
        let room = &mut left[item.class.at()];
        if item.cost <= *room {
            *room -= item.cost;
            placed[n] = true;
        }
    }
    let mut unspent: u64 =
        budget.saturating_sub(share.iter().sum::<u64>()) + left.iter().sum::<u64>();
    for (n, item) in ready.iter().enumerate() {
        if !placed[n] && item.cost <= unspent {
            unspent -= item.cost;
            placed[n] = true;
        }
    }
    let mut out = Vec::new();
    let mut kept = Vec::new();
    for (item, placed) in ready.into_iter().zip(placed) {
        if placed {
            kept.push(item);
            continue;
        }
        out.push(LeftOut {
            class: item.class,
            key: item.key,
            why: vec![if item.cost > budget {
                OVER_BUDGET
            } else {
                NO_ROOM
            }],
            cost: Some(item.cost),
        });
    }
    (kept, out)
}

/// Assemble a working set from the four lists, within the budget.
///
/// Open conflicts come first: each needs two values or more for one
/// subject and predicate and every side standing, and it is shown whole or
/// not at all. Then lasting facts, then the project's facts that recall
/// would still serve, then the hits. A fact belongs to the first class
/// that lists it. A fact about a subject and predicate an open conflict
/// names is shown by no class but the conflict's. Every fact is checked
/// again here, so nothing rests on a tainted, withdrawn or erased record
/// or on one outside the read scope.
///
/// The same log, lists, shares and question give the same set, whatever
/// order the conflicts and the facts were listed in. `not-in-step` when
/// the index and the fold are at different positions. It writes nothing.
pub fn assemble(
    asked: &Asked,
    shares: &Shares,
    given: &Given<'_>,
    from: &Reads<'_>,
) -> Result<WorkingSet, RecallError> {
    assemble_with_project(asked, shares, given, from, given.project)
}

fn assemble_with_project<'a>(
    asked: &Asked,
    shares: &Shares,
    given: &Given<'a>,
    from: &Reads<'_>,
    project: impl IntoIterator<Item = &'a Accepted>,
) -> Result<WorkingSet, RecallError> {
    if from.index.seq() != from.state.head() {
        return Err(RecallError::NotInStep);
    }
    let mut ready: Vec<Item> = Vec::new();
    let mut left_out: Vec<LeftOut> = Vec::new();
    let mut leave = |class: Class, key: &str, why: Vec<&'static str>| {
        left_out.push(LeftOut {
            class,
            key: key.to_string(),
            why,
            cost: None,
        });
    };

    // Open conflicts, by subject, predicate and id.
    let mut contested: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut conflicts: Vec<(String, &Conflict)> =
        given.conflicts.iter().map(|c| (c.id(), c)).collect();
    conflicts.sort_by(|a, b| a.0.cmp(&b.0));
    let mut seen = BTreeSet::new();
    let mut open = Vec::new();
    for (id, conflict) in &conflicts {
        if !seen.insert(id) {
            leave(Class::Conflicts, id, vec![REPEATED]);
            continue;
        }
        let Some((subject, predicate)) = conflict.about() else {
            leave(Class::Conflicts, id, vec![NOT_A_CONFLICT]);
            continue;
        };
        contested.insert((subject, predicate));
        let mut sides: Vec<(String, &Accepted)> =
            conflict.sides.iter().map(|s| (s.fact.id(), s)).collect();
        sides.sort_by(|a, b| (&a.1.fact.value, &a.0).cmp(&(&b.1.fact.value, &b.0)));
        sides.dedup_by(|a, b| a.0 == b.0);
        let mut standing = Vec::new();
        let mut why = Vec::new();
        for (_, side) in sides {
            match stands(side, false, asked, from)? {
                Ok(fresh) => standing.push(fresh),
                Err(reasons) => why.extend(reasons),
            }
        }
        if !why.is_empty() {
            leave(Class::Conflicts, id, once(why));
            continue;
        }
        open.push(((subject, predicate, id.as_str()), standing));
    }
    open.sort_by(|a, b| a.0.cmp(&b.0));
    for ((subject, predicate, id), sides) in open {
        let entry = conflict_entry(subject, predicate, &sides);
        ready.push(item(
            Class::Conflicts,
            id.to_string(),
            Rests::Conflict(sides),
            entry,
        ));
    }

    // Lasting facts, then the project's.
    let mut listed: BTreeSet<String> = BTreeSet::new();
    let mut said: BTreeSet<(String, String, String)> = BTreeSet::new();
    let keyed = |a: &'a Accepted| (a.fact.id(), a);
    for (class, mut facts) in [
        (
            Class::Lasting,
            given.lasting.iter().map(keyed).collect::<Vec<_>>(),
        ),
        (Class::Project, project.into_iter().map(keyed).collect()),
    ] {
        // Read by plain code, a fact stands as its sources do, so that
        // copy is taken before a model's proposal of the same fact.
        facts.sort_by(|a, b| (&a.0, Reverse(a.1.by)).cmp(&(&b.0, Reverse(b.1.by))));
        let mut here = BTreeSet::new();
        let mut standing = Vec::new();
        for (id, fact) in facts {
            if listed.contains(&id) || !here.insert(id.clone()) {
                leave(class, &id, vec![REPEATED]);
                continue;
            }
            if contested.contains(&(fact.fact.subject.as_str(), fact.fact.predicate.as_str())) {
                leave(class, &id, vec![IN_CONFLICT]);
                continue;
            }
            match stands(fact, class == Class::Project, asked, from)? {
                Ok(fresh) => standing.push((fact_order(&id, &fresh), fresh)),
                Err(why) => leave(class, &id, why),
            }
        }
        listed.extend(here);
        standing.sort_by(|a, b| a.0.cmp(&b.0));
        for ((_, _, id), fresh) in standing {
            let f = &fresh.fact;
            if !said.insert((f.subject.clone(), f.predicate.clone(), f.value.clone())) {
                leave(class, &id, vec![SAID_ALREADY]);
                continue;
            }
            let entry = fact_entry(class, &fresh);
            ready.push(item(class, id, Rests::Fact(fresh), entry));
        }
    }

    // Query hits, in recall's order.
    let mut seen = BTreeSet::new();
    for h in given.hits {
        let key = h.record.to_string();
        if !seen.insert(&h.record) {
            leave(Class::Hits, &key, vec![REPEATED]);
            continue;
        }
        match hit(&h.record, asked, from)? {
            Ok((grade, parts)) => {
                let entry = hit_entry(&h.record, grade, &parts);
                let rests = Rests::Hit {
                    record: h.record.clone(),
                    grade,
                    parts,
                };
                ready.push(item(Class::Hits, key, rests, entry));
            }
            Err(why) => leave(Class::Hits, &key, why),
        }
    }

    let share = shares.of(asked.budget);
    let (placed, for_room) = fill(asked.budget, share, ready);
    left_out.extend(for_room);
    left_out.sort();
    Ok(WorkingSet {
        read: from.state.head(),
        now: asked.now,
        scope: asked.scope.clone(),
        predicates: from.list.version.to_string(),
        shares: *shares,
        budget: asked.budget,
        share,
        placed,
        left_out,
    })
}

/// The facts plain code reads, by the list's wordings, in every record the
/// index holds under a read scope: the list [`assemble`] takes as the
/// project's. A record that is erased, withdrawn, tainted or fails the
/// vault's check gives none. The same log gives the same facts.
pub fn project_facts(scope: &Scope, from: &Reads<'_>) -> Result<Vec<Accepted>, RecallError> {
    if from.index.seq() != from.state.head() {
        return Err(RecallError::NotInStep);
    }
    let mut out = Vec::new();
    for view in from.state.records() {
        let Some(id) = RecordId::parse(&view.record) else {
            continue;
        };
        if from.holds(&id, scope) {
            out.extend(derive(&id, from.list, &from.sources())?);
        }
    }
    Ok(out)
}
