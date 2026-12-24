//! E60-T05. Index visits in the native *record* walk of checked hits.
//! The names of nodes describe their roles in a foundational frame.
//! Visiting one neither proves a subject assertion nor changes a grade.
//! No read here writes a use event.

use crate::derived::Sources;
use crate::valid_time::{self, Judged, Known, Question, DATED};
use pneuma_grade::{Counts, Grade, Levels};
use pneuma_lattice::{Category, Place, Position};
use pneuma_profile::{Kind, RecordId, Seq, Timestamp};
use pneuma_recall::TextSource;
use pneuma_recall::{recall, Caller, ExactIndex, Query, RecallError, Reply, Scope, Verifier};
use pneuma_rules::{Compiled, Fate, RuleKind};
use pneuma_state::{Counted, State};
use pneuma_walks::{check_walk, derive_walk, Open, Verdict};
use std::collections::{BTreeMap, BTreeSet};

/// Write-path nodes 0, 1, 2 and 3. The centre halves are transitions,
/// never additional nodes or numeric values of a grade.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Mark {
    Origin,
    Distinction,
    Relation,
    Manifestation,
    Constraint,
    Adaptation,
}

/// The rest node starting this centre pass. Number each return to node 2
/// from one within this category. The first pass in each category starts
/// at 0. Its destination (if any) belongs to that same pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Pass {
    FromOrigin,
    FromRelation(u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Visit {
    pub category: Category,
    pub pass: Pass,
    pub mark: Mark,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Trace {
    pub verdict: Verdict,
    pub visits: Vec<Visit>,
}

/// A diagnostic for movement vectors. Stopped walks expose only their
/// earned prefix, refused walks nothing. There is no way to insert these
/// test inputs or a caller-supplied trace in a WalkAxis.
pub fn trace(place: Place, citations: u32, counts: Counts, open: &Open) -> Trace {
    let constraint = counts.constraint > 0;
    let adaptation = counts.adaptation > 0;
    let steps = derive_walk(place, citations, constraint, adaptation);
    let names: Vec<_> = steps.iter().map(ToString::to_string).collect();
    let verdict = check_walk(&names, open, constraint, adaptation);
    let mut visits = Vec::new();
    if !verdict.is_refused() {
        let mut pass = Pass::FromOrigin;
        for step in steps {
            let mark = match step.position {
                Position::CONSTRAINT => Mark::Constraint,
                Position::ADAPTATION => Mark::Adaptation,
                p => match p.node_number() {
                    Some(0) => {
                        pass = Pass::FromOrigin;
                        Mark::Origin
                    }
                    Some(1) => Mark::Distinction,
                    Some(2) => {
                        pass = Pass::FromRelation(match pass {
                            Pass::FromOrigin => 1,
                            Pass::FromRelation(n) => n + 1,
                        });
                        Mark::Relation
                    }
                    Some(3) => Mark::Manifestation,
                    _ => unreachable!("derive_walk uses only the write path"),
                },
            };
            visits.push(Visit {
                category: step.category,
                pass,
                mark,
            });
        }
    }
    Trace { verdict, visits }
}

/// Source identity and grade at the checked log head. These bands are
/// intact, linked and constraint-and-adaptation, in the grade crate's
/// own types. Preserve the final grade even when lower than the bands.
#[derive(Debug, PartialEq, Eq)]
pub struct Candidate {
    pub record: RecordId,
    pub kind: Kind,
    pub levels: Levels,
    pub grade: Grade,
    visits: Vec<Visit>,
}

impl Candidate {
    pub fn visits(&self) -> &[Visit] {
        &self.visits
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Selection<'a> {
    pub candidates: Vec<&'a Candidate>,
    /// Direct scan: visits compared. Indexed lookup: directory keys compared.
    pub comparisons: usize,
    /// Offsets read from the matching list. Zero for a direct scan.
    pub postings: usize,
}

/// One scope and log head per index. Keys are category, pass and mark.
/// The source record id distinguishes equal visits of different records.
/// Retain each ordinary answer in its original order, including refusals.
pub struct WalkAxis<'a> {
    index: &'a ExactIndex,
    verify: &'a dyn Verifier,
    state: &'a State,
    scope: Scope,
    ordinary: Vec<Reply>,
    candidates: Vec<Candidate>,
    directory: Vec<(Visit, Vec<usize>)>,
}

impl<'a> WalkAxis<'a> {
    /// Use a batch of queries as the bounded candidate pool. Only their
    /// checked hits can contribute. Neither a node, a raw record id nor a
    /// grade supplied by the caller can get a record into that pool.
    pub fn read(
        index: &'a ExactIndex,
        state: &'a State,
        verify: &'a dyn Verifier,
        caller: &Caller,
        now: Timestamp,
        queries: &[Query],
    ) -> Result<Self, RecallError> {
        let scope = caller.read_scope();
        let mut ordinary = Vec::new();
        let mut by_id = BTreeMap::new();
        for q in queries {
            let reply = recall(index, state, verify, q, caller, now)?;
            if let Reply::Answered(a) = &reply {
                for hit in &a.answer.hits {
                    let id = &hit.record;
                    if by_id.contains_key(id) || !a.answer.checked.contains(id) {
                        continue;
                    }
                    let (Some(view), Some(doc)) = (state.record(id), index.doc(id)) else {
                        continue;
                    };
                    if doc.scope != scope
                        || view.tainted
                        || view.withdrawn
                        || view.erased
                        || view.graded.grade == Grade::Collapsed
                    {
                        continue;
                    }
                    let Some(place) = view.place.as_ref().and_then(|p| Place::parse(&p.place))
                    else {
                        continue;
                    };
                    // The same admitted items recall counts. A quoted
                    // citation is not counted a second time.
                    let citations = view
                        .items
                        .iter()
                        .filter(|(kind, _)| *kind == Counted::Citation)
                        .count();
                    let walk = trace(
                        place,
                        u32::try_from(citations).unwrap_or(u32::MAX),
                        view.counts,
                        &Open::none(),
                    );
                    if walk.verdict == Verdict::Lawful {
                        by_id.insert(
                            id.clone(),
                            Candidate {
                                record: id.clone(),
                                kind: view.kind,
                                levels: view.levels,
                                grade: view.graded.grade,
                                visits: walk.visits,
                            },
                        );
                    }
                }
            }
            ordinary.push(reply);
        }
        let candidates: Vec<_> = by_id.into_values().collect();
        let mut lists = BTreeMap::<Visit, Vec<usize>>::new();
        for (offset, row) in candidates.iter().enumerate() {
            for &visit in &row.visits {
                let list = lists.entry(visit).or_default();
                if list.last() != Some(&offset) {
                    list.push(offset);
                }
            }
        }
        Ok(Self {
            index,
            verify,
            state,
            scope,
            ordinary,
            candidates,
            directory: lists.into_iter().collect(),
        })
    }

    pub fn ordinary(&self) -> &[Reply] {
        &self.ordinary
    }

    pub fn head(&self) -> Seq {
        self.state.head()
    }

    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    /// Directory keys and stored offsets, excluding the shared walks.
    pub fn size(&self) -> (usize, usize) {
        (
            self.directory.len(),
            self.directory.iter().map(|(_, ids)| ids.len()).sum(),
        )
    }

    /// The reference reads the visits in order, stopping at the first
    /// match on each record.
    pub fn scan(&self, scope: &Scope, visit: Visit) -> Selection<'_> {
        let mut out = Selection::default();
        if *scope == self.scope {
            for row in &self.candidates {
                for &step in &row.visits {
                    out.comparisons += 1;
                    if step == visit {
                        out.candidates.push(row);
                        break;
                    }
                }
            }
        }
        out
    }

    /// One binary search and a read of the matching list. This is a
    /// side view of the pool, never a replacement for ordinary recall.
    pub fn find(&self, scope: &Scope, visit: Visit) -> Selection<'_> {
        let mut out = Selection::default();
        if *scope == self.scope {
            let found = self.directory.binary_search_by(|(key, _)| {
                out.comparisons += 1;
                key.cmp(&visit)
            });
            if let Ok(i) = found {
                let ids = &self.directory[i].1;
                out.postings = ids.len();
                out.candidates
                    .extend(ids.iter().map(|&id| &self.candidates[id]));
            }
        }
        out
    }
}

// A second, optional comparison. Resolve the complete scoped history
// first. A group is a terminal category and one kind of fact, within
// the union of the requested walks. These are existing predicate names,
// never new lattice places.

/// No caller can supply this proof to a lookup. This pure check is
/// public so a separate rule-engine vector can exercise fixed rules as
/// well as the dated candidate's default rules. Each item must come
/// from a completed run. A missing rule instance is an open alternative.
pub fn fully_overturned<'r>(
    rules: &Compiled,
    instances: impl IntoIterator<Item = Option<(&'r str, Fate, &'r [String])>>,
) -> bool {
    let mut seen = false;
    for instance in instances {
        let Some((id, Fate::Overturned, by)) = instance else {
            return false;
        };
        if !rules
            .rules()
            .get(id)
            .is_some_and(|r| r.kind == RuleKind::Default)
            || by.is_empty()
            || !by
                .iter()
                .all(|why| rules.overturns_for(id).iter().any(|o| o.id == *why))
        {
            return false;
        }
        seen = true;
    }
    seen
}

#[derive(Debug)]
pub enum GroupError {
    DifferentScope,
    DifferentHead,
    DifferentDay,
    Source(RecallError),
    ChangedSource,
    Rules(Vec<String>),
    Resolve(valid_time::Failed),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Groups reached, including skipped groups.
    pub visited: usize,
    pub skipped: usize,
    /// Individual checks of a source and its statement after resolution.
    pub checked: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Inspection {
    pub work: Work,
    /// Claim ids and original fates. Undecided remains undecided. Only
    /// the overturned alternatives are omitted in either comparison.
    pub claims: BTreeMap<String, Fate>,
    /// Records with no applicable value instance. These support nothing.
    pub unknown: BTreeSet<RecordId>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Preparation {
    pub scoped_records: usize,
    pub rule_facts: usize,
    pub rule_candidates: usize,
    pub alternatives: usize,
}

struct Group {
    members: Vec<(RecordId, Option<Judged>)>,
    covered: bool,
}

pub struct Groups<'a> {
    axis: &'a WalkAxis<'a>,
    texts: &'a dyn TextSource,
    day: u64,
    groups: Vec<Group>,
    pub cost: Preparation,
}

impl WalkAxis<'_> {
    /// Bind a repeated lookup to this exact scope, clock, log head,
    /// question day and set of visits. A different visit selection
    /// requires preparation again. Texts must come from the same vault.
    pub fn groups<'a>(
        &'a self,
        texts: &'a dyn TextSource,
        day: u64,
        visits: &[Visit],
    ) -> Result<Groups<'a>, GroupError> {
        // Include non-hits in the rule input. A retraction, conflict or
        // replacement can live outside the query's words and top twenty.
        let mut records = Vec::new();
        for view in self.state.records() {
            let id = RecordId::parse(&view.record).ok_or(GroupError::ChangedSource)?;
            if self.is_hook(&id) {
                records.push(id);
            }
        }
        let sources = Sources {
            standing: self.state,
            texts,
            verify: self.verify,
        };
        let known = Known::read(&records, &DATED, &sources).map_err(GroupError::Source)?;
        let rules = valid_time::candidate().map_err(GroupError::Rules)?;
        let at = Question {
            day,
            known: self.head(),
        };
        let answer = valid_time::resolve(&known, at, &rules).map_err(GroupError::Resolve)?;
        let mut values = BTreeMap::<RecordId, Vec<Judged>>::new();
        for topic in answer.topics {
            for judged in topic.claims {
                // Known::read derives a claim from a single record. A
                // change to that contract needs a new grouping policy.
                let [citation] = judged.claim.fact.rests_on.as_slice() else {
                    return Err(GroupError::ChangedSource);
                };
                values
                    .entry(citation.record.clone())
                    .or_default()
                    .push(judged);
            }
        }
        let selected = visits
            .iter()
            .flat_map(|&v| self.find(&self.scope, v).candidates)
            .map(|c| (&c.record, c))
            .collect::<BTreeMap<_, _>>();
        let mut groups = BTreeMap::<(Category, Option<String>), Vec<_>>::new();
        for (record, candidate) in selected {
            let category = candidate
                .visits
                .last()
                .ok_or(GroupError::ChangedSource)?
                .category;
            if let Some(claims) = values.remove(record) {
                for judged in claims {
                    groups
                        .entry((category, Some(judged.claim.fact.predicate.clone())))
                        .or_default()
                        .push((record.clone(), Some(judged)));
                }
            } else {
                groups
                    .entry((category, None))
                    .or_default()
                    .push((record.clone(), None));
            }
        }
        let cost = Preparation {
            scoped_records: records.len(),
            rule_facts: answer.facts,
            rule_candidates: answer.candidates,
            alternatives: groups.values().map(Vec::len).sum(),
        };
        let groups = groups
            .into_values()
            .map(|members| {
                // Only E52-T03's two value rules are used by resolve. No
                // group decision is made from a claim's mere absence.
                let covered = fully_overturned(
                    &rules,
                    members.iter().map(|(_, value)| {
                        let j = value.as_ref()?;
                        let rule = if j.claim.from.is_some() {
                            "by-dated"
                        } else {
                            "by-undated"
                        };
                        Some((rule, j.fate, j.by.as_slice()))
                    }),
                );
                Group { members, covered }
            })
            .collect();
        Ok(Groups {
            axis: self,
            texts,
            day,
            groups,
            cost,
        })
    }

    fn is_hook(&self, id: &RecordId) -> bool {
        self.index.doc(id).is_some_and(|doc| {
            doc.scope == self.scope
                && doc.kind == Kind::Turn
                && doc.path.as_deref() == Some("hook-stop")
        })
    }
}

impl Groups<'_> {
    /// The reference visits every member. With skipping, only a group
    /// with a checked overturn for each of its alternatives is passed
    /// over. Both paths retain every non-overturned fate verbatim.
    pub fn inspect(
        &self,
        scope: &Scope,
        head: Seq,
        day: u64,
        skip: bool,
    ) -> Result<Inspection, GroupError> {
        if *scope != self.axis.scope {
            return Err(GroupError::DifferentScope);
        }
        if head != self.axis.head() {
            return Err(GroupError::DifferentHead);
        }
        if day != self.day {
            return Err(GroupError::DifferentDay);
        }
        let from = Sources {
            standing: self.axis.state,
            texts: self.texts,
            verify: self.axis.verify,
        };
        let mut out = Inspection::default();
        for group in &self.groups {
            out.work.visited += 1;
            if skip && group.covered {
                out.work.skipped += 1;
                continue;
            }
            for (id, value) in &group.members {
                out.work.checked += 1;
                if let Some(j) = value {
                    let claims = valid_time::read(id, &DATED, &from).map_err(GroupError::Source)?;
                    if !claims.contains(&j.claim) {
                        return Err(GroupError::ChangedSource);
                    }
                    if j.fate != Fate::Overturned {
                        out.claims.insert(j.claim.id(), j.fate);
                    }
                } else {
                    if !from.verify.verified(id).map_err(GroupError::Source)? {
                        return Err(GroupError::ChangedSource);
                    }
                    out.unknown.insert(id.clone());
                }
            }
        }
        Ok(out)
    }
}
