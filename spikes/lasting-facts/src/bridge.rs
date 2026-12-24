//! The paraphrase bridge (E52-T06, RULE-52-06): when exact recall finds
//! nothing, similarity proposes derived facts, and each is returned only
//! after plain code and the rules confirm it.
//!
//! [`bridge_recall`] runs the shipped recall first and keeps its answer as
//! it is. Only when that answer has no hit does the bridge run:
//!
//! 1. [`propose`] reads, by the list's wordings, every statement of the
//!    records the query searches, and asks the similarity model which of
//!    those facts lie nearest the query's words. The index it builds is in
//!    memory, from the fold and the stored text, each time. Nothing is
//!    written.
//! 2. [`confirm`] puts the proposals to the check, the nearest first, until
//!    [`LIMIT`] have passed or [`PUT`] have been put. Each is checked as a
//!    model's proposal by [`crate::derived::check`], which confirms its
//!    spans and how its sources stand; then against what recall would
//!    serve; then, by the caller's [`Current`], that its value is the one
//!    that holds now.
//!
//! A score does two things and no more: it leaves out what is under the
//! floor, and it sets the order in which proposals are put to the check.
//! It is never read by a check, changes no grade, and does not order the
//! facts returned. A confirmed fact is confirmed as a fact; that it bears
//! on the query is similarity's word alone, so the facts come in a list
//! apart from hits, each at most Thin, and the answer still abstains as
//! the shipped recall does (design 7, step 8). README.md lists the
//! readings taken here.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use pneuma_decide::skip_states;
use pneuma_grade::ticks;
use pneuma_profile::{period_of, RecordId, Seq, Timestamp};
use pneuma_recall::{
    recall, Answer, Caller, ExactIndex, Filter, Query, RecallError, Refusal, Reply, Scope,
    TextSource, Verifier,
};
use pneuma_similar::{Hundredths, ModelVersion, Notice, SimilarIndex, SimilarityModel};
use pneuma_state::{Counted, RecordView, State};

use crate::derived::{
    check, derive, Accepted, Fact, Predicates, Proposer, Refused, Sources, Standing, Standings,
};

/// The most facts the bridge returns for one query: the limit design 7
/// gives `inferred[]`. A caller may ask for fewer, never for more.
pub const LIMIT: u8 = pneuma_similar::LIMIT;

/// The most proposals put to the check for one query, however many are
/// refused: recall's own limit on hits.
pub const PUT: u8 = 20;

/// What each returned fact is labelled with.
pub const LABEL: &str =
    "proposed by similarity and confirmed against its sources; that it answers the query is not evidence";

/// What the answer says when the bridge returns a fact, after design 7's
/// notice for `inferred[]`.
pub const NOTICE: &str =
    "No record matched. The facts listed were proposed by similarity and confirmed against their sources; they are not hits.";

/// Whether a fact's value is the one that holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// It is the current value.
    Current,
    /// It is not, with the code of the reason, as `superseded`.
    Not(&'static str),
}

/// Who says whether an accepted fact's value is the current one for its
/// subject and predicate, at the caller's clock `now` and as known at the
/// log position the fact was checked at (`fact.read`). E52-T03 decides
/// this; the bridge takes it as given and has no answer of its own.
pub trait Current {
    /// Whether the fact's value holds now.
    fn value(&self, fact: &Accepted, now: Timestamp) -> Result<Held, RecallError>;
}

impl<F> Current for F
where
    F: Fn(&Accepted, Timestamp) -> Result<Held, RecallError>,
{
    fn value(&self, fact: &Accepted, now: Timestamp) -> Result<Held, RecallError> {
        self(fact, now)
    }
}

/// How the bridge is set for a call.
#[derive(Clone, Copy)]
pub struct Settings<'a> {
    /// The similarity model. The spike has the integer test model only.
    pub model: &'a dyn SimilarityModel,
    /// The least score a proposal needs. A score of 0 is never a proposal,
    /// whatever the floor.
    pub floor: Hundredths,
    /// The most facts to return, at most [`LIMIT`].
    pub limit: u8,
    /// The predicate list in force.
    pub list: &'a Predicates,
    /// Who says whether a value is current.
    pub current: &'a dyn Current,
}

impl Settings<'_> {
    /// The floor in use: the one given, and at least one hundredth.
    fn floor(&self) -> Hundredths {
        self.floor
            .max(Hundredths::new(1).unwrap_or(Hundredths::FULL))
    }

    /// The limit in use: the one given, and at most [`LIMIT`].
    fn limit(&self) -> u8 {
        self.limit.min(LIMIT)
    }
}

/// What the bridge reads. Nothing here can be written through.
#[derive(Clone, Copy)]
pub struct Reads<'a> {
    /// The exact index, for the shipped recall and each record's scope.
    pub ix: &'a ExactIndex,
    /// The log folded to one position.
    pub state: &'a State,
    /// Each record's stored text.
    pub texts: &'a dyn TextSource,
    /// The vault's check of a record.
    pub verify: &'a dyn Verifier,
}

/// What a query searches: the caller's read scope, the query's filters and
/// the caller's clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The caller's read scope.
    pub scope: Scope,
    /// The query's place, includes and cites filters.
    pub filter: Filter,
    /// The caller's clock.
    pub now: Timestamp,
}

impl Asked {
    /// What this query of this caller searches at `now`.
    pub fn of(q: &Query, caller: &Caller, now: Timestamp) -> Asked {
        Asked {
            scope: caller.read_scope(),
            filter: q.filter(),
            now,
        }
    }
}

/// A fact similarity proposes, with its score. The score says how near the
/// query's words lie to the fact's statement and nothing about the fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    /// The fact.
    pub fact: Fact,
    /// Its score, in whole hundredths.
    pub score: Hundredths,
}

/// What similarity proposes for a query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposed {
    /// How many facts were read from the records the query searches.
    pub pool: usize,
    /// How many of them the model gave no entry.
    pub unread: usize,
    /// Why the list is empty, when the model could not run.
    pub notice: Option<Notice>,
    /// The proposals at or above the floor, nearest first, then by the
    /// fact's id; at most [`PUT`].
    pub proposals: Vec<Proposal>,
}

/// Why a proposal is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reason {
    /// A cited record is outside the caller's read scope. Nothing of that
    /// record is read, so no other reason comes with this one.
    OutOfScope(usize),
    /// The check of E52-T02 refuses it: a span, a wording, or a source that
    /// is erased, withdrawn, tainted or unverified.
    Check(Refused),
    /// A cited record was written in a period after the caller's.
    WrittenLater(usize),
    /// The query's filters do not match a cited record.
    Filtered(usize),
    /// Recall would skip a cited record for its grade or age, or as a
    /// paste nothing has matched: the state's name, as recall names it.
    Skipped(usize, &'static str),
    /// Its value is not the current one: the code [`Current`] gave.
    NotCurrent(&'static str),
}

impl Reason {
    /// The reason's code.
    pub fn code(&self) -> &'static str {
        match self {
            Reason::OutOfScope(_) => "out-of-scope",
            Reason::Check(r) => r.why.name(),
            Reason::WrittenLater(_) => "written-later",
            Reason::Filtered(_) => "filtered",
            Reason::Skipped(_, state) => state,
            Reason::NotCurrent(_) => "not-current",
        }
    }
}

/// A proposal that was put to the check and refused. It holds no word of
/// the fact, only the records the proposal cited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedProposal {
    /// The records it cited, in its order.
    pub rests_on: Vec<RecordId>,
    /// Its score, which changed nothing.
    pub score: Hundredths,
    /// Every reason, in the order the checks ran.
    pub why: Vec<Reason>,
}

/// A fact that passed every check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confirmed {
    /// The fact as E52-T02's check accepted it for a model: at most Thin.
    pub accepted: Accepted,
    /// The score it was proposed with. It is no part of the fact's
    /// standing.
    pub score: Hundredths,
}

impl Confirmed {
    /// What the fact is labelled with: [`LABEL`].
    pub fn label(&self) -> &'static str {
        LABEL
    }
}

/// What the check made of a list of proposals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    /// How many proposals were put to the check.
    pub put: usize,
    /// How many were not: under the floor, a repeat of a fact, or past a
    /// limit.
    pub left: usize,
    /// The facts confirmed, in order of the fact's id.
    pub facts: Vec<Confirmed>,
    /// The proposals refused, in the order they were put.
    pub refused: Vec<RefusedProposal>,
}

/// What the bridge did for one query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The log position read.
    pub read: Seq,
    /// The version of the model that proposed.
    pub model: ModelVersion,
    /// The floor in use.
    pub floor: Hundredths,
    /// The limit in use.
    pub limit: u8,
    /// What similarity read: see [`Proposed`].
    pub pool: usize,
    /// See [`Proposed`].
    pub unread: usize,
    /// See [`Proposed`].
    pub notice: Option<Notice>,
    /// See [`Checked`].
    pub put: usize,
    /// See [`Checked`].
    pub left: usize,
    /// The facts confirmed, in order of the fact's id. Not hits.
    pub facts: Vec<Confirmed>,
    /// The proposals refused, in the order they were put.
    pub refused: Vec<RefusedProposal>,
}

/// A query's answer: the shipped recall's, and beside it what the bridge
/// did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bridged {
    /// The shipped recall's answer, unchanged: its hits, its abstain reason
    /// and its `why_not`. The bridge never adds a hit or clears a reason.
    pub recalled: Answer,
    /// What the bridge did, or none when it did not run because the shipped
    /// recall has a hit.
    pub bridge: Option<Outcome>,
}

impl Bridged {
    /// The facts the bridge confirmed: none when it did not run.
    pub fn facts(&self) -> &[Confirmed] {
        self.bridge.as_ref().map_or(&[], |b| b.facts.as_slice())
    }

    /// The codes of the reasons proposals were refused for, each once, in
    /// order of the code. A tool's answer would show these and no more of
    /// a refusal.
    pub fn why_not(&self) -> Vec<&'static str> {
        let refused = self.bridge.iter().flat_map(|b| &b.refused);
        let codes: BTreeSet<&'static str> = refused
            .flat_map(|r| r.why.iter().map(Reason::code))
            .collect();
        codes.into_iter().collect()
    }

    /// [`NOTICE`], when the bridge returns a fact.
    pub fn notice(&self) -> Option<&'static str> {
        (!self.facts().is_empty()).then_some(NOTICE)
    }
}

/// The fold with every withdrawal and taint left out: how [`propose`]
/// reads the statements similarity may choose among. What is read this way
/// is a proposal only; [`confirm`] reads the fold as it is.
struct Unjudged<'a>(&'a State);

impl Standings for Unjudged<'_> {
    fn head(&self) -> Seq {
        State::head(self.0)
    }

    fn standing(&self, record: &RecordId) -> Option<Standing> {
        let stands = Standings::standing(self.0, record)?;
        Some(Standing {
            withdrawn: false,
            tainted: false,
            ..stands
        })
    }
}

/// Why a record is not one the query searches.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outside {
    /// It is not in the caller's read scope, or the index holds no scope
    /// for it.
    Scope,
    /// It was written in a period after the caller's.
    Later,
    /// The query's filters do not match it.
    Filter,
}

/// Why the query does not search a record the fold holds, if it does not:
/// the scope first, then the period, then the filters, each read as the
/// shipped recall reads it.
fn outside(from: &Reads<'_>, asked: &Asked, id: &RecordId, v: &RecordView) -> Option<Outside> {
    if !from.ix.doc(id).is_some_and(|d| d.scope == asked.scope) {
        return Some(Outside::Scope);
    }
    if v.written.0 > period_of(asked.now).0 {
        return Some(Outside::Later);
    }
    let place = v.place.as_ref();
    let also = place.map_or(&[][..], |p| p.also.as_slice());
    let citations = v
        .items
        .iter()
        .filter(|(c, _)| *c == Counted::Citation)
        .count() as u64;
    let matches = asked
        .filter
        .matches(place.map(|p| p.place.as_str()), also, citations);
    (!matches).then_some(Outside::Filter)
}

/// What similarity proposes for a query's words: the facts plain code
/// reads, by the list's wordings, in the records the query searches, each
/// scored by the model against the statement it cites, and those at or
/// above the floor listed nearest first.
///
/// A record outside the caller's scope, written after the caller's period
/// or not matching the query's filters is not read. Nor is an erased one:
/// the index holds no scope for it, and it has no text. A withdrawn or
/// tainted record is read, since how a source stands is for [`confirm`] to
/// say. The same fold, text and model give the same list. It writes
/// nothing.
pub fn propose(
    from: &Reads<'_>,
    words: &str,
    asked: &Asked,
    with: &Settings<'_>,
) -> Result<Proposed, RecallError> {
    let reading = Unjudged(from.state);
    let sources = Sources {
        standing: &reading,
        texts: from.texts,
        verify: from.verify,
    };
    let mut facts: BTreeMap<String, Fact> = BTreeMap::new();
    let mut said: Vec<(String, String)> = Vec::new();
    for v in from.state.records() {
        let Some(id) = RecordId::parse(&v.record) else {
            continue;
        };
        if outside(from, asked, &id, v).is_some() {
            continue;
        }
        let read = derive(&id, with.list, &sources)?;
        if read.is_empty() {
            continue;
        }
        let parts = from.texts.parts(&id)?.unwrap_or_default();
        for accepted in read {
            let fact = accepted.fact;
            let statement = fact.rests_on.first().and_then(|c| {
                let (_, text) = parts.get(c.part)?;
                text.get(c.statement.start..c.statement.end)
            });
            let (Some(statement), Entry::Vacant(slot)) = (statement, facts.entry(fact.id())) else {
                continue;
            };
            said.push((slot.key().clone(), statement.to_string()));
            slot.insert(fact);
        }
    }
    let pool = facts.len();
    // An id here is a SHA-256 in hex and each is held once, so the build
    // has nothing to refuse.
    let (index, skipped) = SimilarIndex::build(with.model, &mut said.into_iter())
        .map_err(|e| RecallError::Batch(format!("similar: {}", e.code())))?;
    let found = index.query(with.model, words, with.floor(), PUT);
    let proposals = found
        .hits
        .into_iter()
        .filter_map(|(id, score)| {
            Some(Proposal {
                fact: facts.remove(&id)?,
                score,
            })
        })
        .collect();
    Ok(Proposed {
        pool,
        unread: skipped.len(),
        notice: found.notice,
        proposals,
    })
}

/// Check one proposed fact for a query: the fact as [`Accepted`] for a
/// model, or every reason it is refused.
fn judge(
    from: &Reads<'_>,
    asked: &Asked,
    fact: &Fact,
    with: &Settings<'_>,
) -> Result<Result<Accepted, Vec<Reason>>, RecallError> {
    // A record the fold holds and no erasure names. The check below names
    // every other one.
    let held = |id: &RecordId| from.state.record(id).filter(|v| !v.erased);
    // The scope comes first and alone: of a record outside it, nothing is
    // read, not even whether the cited bytes are there.
    let mut why: Vec<Reason> = Vec::new();
    for (n, c) in fact.rests_on.iter().enumerate() {
        let out = held(&c.record).and_then(|v| outside(from, asked, &c.record, v));
        if out == Some(Outside::Scope) {
            why.push(Reason::OutOfScope(n));
        }
    }
    if !why.is_empty() {
        return Ok(Err(why));
    }
    let sources = Sources {
        standing: from.state,
        texts: from.texts,
        verify: from.verify,
    };
    let checked = check(fact, Proposer::Model, with.list, &sources)?;
    if let Err(refused) = &checked {
        why.extend(refused.iter().copied().map(Reason::Check));
    }
    let now = period_of(asked.now).0;
    let windows = &pneuma_decide::shipped()?.decay.windows;
    for (n, c) in fact.rests_on.iter().enumerate() {
        let Some(v) = held(&c.record) else {
            continue;
        };
        match outside(from, asked, &c.record, v) {
            // It has no age yet, so recall's states cannot be read of it.
            Some(Outside::Later) => {
                why.push(Reason::WrittenLater(n));
                continue;
            }
            Some(Outside::Filter) => why.push(Reason::Filtered(n)),
            _ => {}
        }
        let faded = ticks(&v.history, now, windows)
            .map_err(|e| RecallError::Batch(e.code().to_string()))?;
        // Erasure and withdrawal are the check's to name, so they are not
        // asked for again here.
        let states = skip_states(
            v.graded.grade,
            now - v.written.0,
            faded,
            v.matched,
            false,
            false,
            windows,
        );
        why.extend(states.into_iter().map(|s| Reason::Skipped(n, s)));
    }
    let Some(accepted) = checked.ok().filter(|_| why.is_empty()) else {
        return Ok(Err(why));
    };
    // The value is asked about last, and only of a fact that stands.
    Ok(match with.current.value(&accepted, asked.now)? {
        Held::Current => Ok(accepted),
        Held::Not(code) => Err(vec![Reason::NotCurrent(code)]),
    })
}

/// Put proposals to the check, whoever made them, and give the facts that
/// pass.
///
/// Each fact is taken once, at its highest score; one under the floor or
/// at 0 is left. The rest are put in order of score, highest first, then
/// of the fact's id, until the limit of facts have passed or [`PUT`] have
/// been put. A refused proposal does not count towards the limit of
/// facts. Each is checked in turn:
///
/// 1. no cited record lies outside the caller's read scope;
/// 2. [`crate::derived::check`] accepts it as a model's proposal;
/// 3. the query's filters match each cited record, and recall would not
///    skip it for its grade or age;
/// 4. [`Current`] says its value holds.
///
/// No check reads a score. The same proposals against the same fold, text
/// and settings give the same answer. It writes nothing.
pub fn confirm(
    from: &Reads<'_>,
    asked: &Asked,
    proposals: &[Proposal],
    with: &Settings<'_>,
) -> Result<Checked, RecallError> {
    let floor = with.floor();
    let mut best: BTreeMap<String, &Proposal> = BTreeMap::new();
    for p in proposals.iter().filter(|p| p.score >= floor) {
        match best.entry(p.fact.id()) {
            Entry::Vacant(slot) => {
                slot.insert(p);
            }
            Entry::Occupied(mut slot) => {
                if p.score > slot.get().score {
                    slot.insert(p);
                }
            }
        }
    }
    let mut order: Vec<(String, &Proposal)> = best.into_iter().collect();
    order.sort_by(|a, b| b.1.score.cmp(&a.1.score).then_with(|| a.0.cmp(&b.0)));
    let limit = usize::from(with.limit());
    let mut put = 0;
    let mut kept: Vec<(String, Confirmed)> = Vec::new();
    let mut refused = Vec::new();
    for (id, p) in order {
        if kept.len() == limit || put == usize::from(PUT) {
            break;
        }
        put += 1;
        match judge(from, asked, &p.fact, with)? {
            Ok(accepted) => kept.push((
                id,
                Confirmed {
                    accepted,
                    score: p.score,
                },
            )),
            Err(why) => refused.push(RefusedProposal {
                rests_on: p.fact.rests_on.iter().map(|c| c.record.clone()).collect(),
                score: p.score,
                why,
            }),
        }
    }
    // The facts come in order of their ids, which says nothing of them:
    // the order they were put in is the score's, and is not kept.
    kept.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Checked {
        put,
        left: proposals.len() - put,
        facts: kept.into_iter().map(|(_, c)| c).collect(),
        refused,
    })
}

/// Answer a query as the shipped recall does, and, only when that answer
/// has no hit, with the facts similarity proposes and the checks confirm.
///
/// It refuses and fails as [`pneuma_recall::recall`] does, and the shipped
/// answer is returned as it is in every case. It writes nothing and
/// returns no use fact.
pub fn bridge_recall(
    from: &Reads<'_>,
    q: &Query,
    caller: &Caller,
    now: Timestamp,
    with: &Settings<'_>,
) -> Result<Result<Bridged, Vec<Refusal>>, RecallError> {
    let recalled = match recall(from.ix, from.state, from.verify, q, caller, now)? {
        Reply::Refused(why) => return Ok(Err(why)),
        Reply::Answered(answered) => answered.answer,
    };
    if !recalled.hits.is_empty() {
        return Ok(Ok(Bridged {
            recalled,
            bridge: None,
        }));
    }
    let asked = Asked::of(q, caller, now);
    let proposed = propose(from, &q.text, &asked, with)?;
    let checked = confirm(from, &asked, &proposed.proposals, with)?;
    Ok(Ok(Bridged {
        recalled,
        bridge: Some(Outcome {
            read: from.state.head(),
            model: with.model.version(),
            floor: with.floor(),
            limit: with.limit(),
            pool: proposed.pool,
            unread: proposed.unread,
            notice: proposed.notice,
            put: checked.put,
            left: checked.left,
            facts: checked.facts,
            refused: checked.refused,
        }),
    }))
}
