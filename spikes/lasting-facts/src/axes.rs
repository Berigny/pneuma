//! Build from what holds at a day (E59-T04) or from undated checked facts
//! (E59-T07), at one log head. No layout decides what holds.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use hmac::{Hmac, KeyInit, Mac};
pub use pneuma_depth::Path;
use pneuma_lattice::Place;
use pneuma_profile::{FactLog, Kind, Seq};
use pneuma_recall::{RecallError, TextSource, Verifier};
use pneuma_rules::Compiled;
use pneuma_state::State;
use pneuma_vault::Key;
use sha2::Sha256;

use crate::derived::{check, Accepted, Fact, Predicates, Proposer, Sources, PREDICATES};
use crate::valid_time::{candidate, resolve, Claim, Failed, Known, Question, DATED};

/// One whole number in big-endian order, in a domain separate from term ids.
/// Each exact spelling stands alone. There are no parent subjects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Subject([u8; 32]);

impl Subject {
    pub fn of(key: &Key, subject: &str) -> Self {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key.as_bytes())
            .unwrap_or_else(|_| unreachable!("HMAC takes any key length"));
        mac.update(b"lasting-facts-subject/0\0");
        mac.update(subject.as_bytes());
        Self(mac.finalize().into_bytes().into())
    }
}

/// Revision of the base list, then its zero-based entry. The dated
/// grammar adds leads to those same entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Predicate(u16, u16);

impl Predicate {
    pub fn of(name: &str) -> Option<Self> {
        Self::in_list(&PREDICATES, name)
    }

    /// Look up a name in a numbered predicate list. Both the revision
    /// and the entry position must fit in a u16.
    pub fn in_list(list: &Predicates, name: &str) -> Option<Self> {
        let revision = list.version.strip_prefix("lasting-facts-predicates/")?;
        if (revision.len() > 1 && revision.starts_with('0'))
            || !revision.bytes().all(|digit| digit.is_ascii_digit())
        {
            return None;
        }
        let revision = revision.parse().ok()?;
        let entry = list.entries.iter().position(|p| p.name == name)?;
        Some(Self(revision, entry.try_into().ok()?))
    }
}

#[derive(Debug)]
pub enum Error {
    DifferentHead,
    DifferentList,
    InvalidCitation,
    Read(RecallError),
    Rules(Vec<String>),
    Resolve(Failed),
    UnknownPredicate,
    UnknownPlace,
}

/// Keep the checked claims so several days can be asked about the same
/// head. Borrow the fold for as long as the index can be used.
pub struct Snapshot<'a> {
    state: &'a State,
    key: &'a Key,
    known: Known,
    rules: Compiled,
}

impl<'a> Snapshot<'a> {
    /// Read the complete hook replies, as in the E52 rerun. A match in a
    /// paste, prompt or card cannot become evidence through this reader.
    /// Additional proposals (e.g. several citations) pass the same source
    /// restriction and a fresh E52-T02 check before joining the claims.
    pub fn read(
        log: &'a dyn FactLog,
        state: &'a State,
        texts: &dyn TextSource,
        verify: &'a dyn Verifier,
        key: &'a Key,
        proposals: &[(Fact, Proposer)],
    ) -> Result<Self, Error> {
        let items = log.upto(Seq(u64::MAX));
        if items.last().map_or(Seq(0), |item| item.seq) != state.head() {
            return Err(Error::DifferentHead);
        }
        let records = items
            .iter()
            .filter(|item| {
                item.record.kind == Kind::Turn
                    && item.record.data.get("path").and_then(|p| p.as_text()) == Some("hook-stop")
            })
            .map(|item| item.id.clone())
            .collect::<BTreeSet<_>>();
        let sources = Sources {
            standing: state,
            texts,
            verify,
        };
        let ids = records.iter().cloned().collect::<Vec<_>>();
        let mut known = Known::read(&ids, &DATED, &sources).map_err(Error::Read)?;
        // Duplicate proposals must also agree on the cap. Prefer the
        // model cap for proposals with the same citation set. The claims
        // independently read above remain as E52 read them.
        let mut ordered = proposals.iter().collect::<Vec<_>>();
        ordered.sort_unstable_by_key(|(fact, by)| (*by == Proposer::Code, fact));
        for (fact, by) in ordered {
            if fact.rests_on.iter().all(|c| records.contains(&c.record)) {
                if let Ok(accepted) =
                    check(fact, *by, &PREDICATES, &sources).map_err(Error::Read)?
                {
                    known.add(&accepted);
                }
            }
        }
        Ok(Self {
            state,
            key,
            known,
            rules: candidate().map_err(Error::Rules)?,
        })
    }

    /// A historical day uses the same current source checks. Replaced,
    /// retracted, future and disputed values get no row.
    pub fn on(&self, day: u64) -> Result<Rows<'_>, Error> {
        let at = Question {
            day,
            known: self.state.head(),
        };
        let answer = resolve(&self.known, at, &self.rules).map_err(Error::Resolve)?;
        let mut rows = BTreeMap::new();
        for topic in answer.topics {
            for j in topic.claims.into_iter().filter(|j| j.current()) {
                let fact = &j.claim.fact;
                let mut places = BTreeSet::new();
                for source in &fact.rests_on {
                    if let Some(view) = self
                        .state
                        .record(&source.record)
                        .and_then(|r| r.place.as_ref())
                    {
                        let place = Place::parse(&view.place).ok_or(Error::UnknownPlace)?;
                        places.insert(Path::of_place(place));
                    }
                }
                let id = j.claim.id();
                rows.insert(
                    id.clone(),
                    Row {
                        id,
                        places: places.into_iter().collect(),
                        subject: Subject::of(self.key, &fact.subject),
                        predicate: Predicate::of(&fact.predicate).ok_or(Error::UnknownPredicate)?,
                        claim: j.claim,
                    },
                );
            }
        }
        Ok(Rows {
            rows: rows.into_values().collect(),
            _state: self.state,
        })
    }
}

/// The common fact table. The usize ids returned by every layout are
/// offsets into this table, valid only with this read.
pub struct Rows<'a> {
    rows: Vec<Row>,
    _state: &'a State,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub claim: Claim,
    pub places: Vec<Path>,
    pub subject: Subject,
    pub predicate: Predicate,
}

#[derive(Clone, Copy, Debug)]
pub enum At {
    Exactly(Path),
    Under(Path),
}

impl At {
    fn bounds(self) -> RangeInclusive<u16> {
        match self {
            Self::Exactly(p) => p.number()..=p.number(),
            Self::Under(p) => p.range(),
        }
    }

    // Oracle: compare the slots directly, without path numbers.
    fn includes(self, path: Path) -> bool {
        match self {
            Self::Exactly(p) => path == p,
            Self::Under(p) => path
                .slots()
                .starts_with(&p.slots()[..usize::from(p.length())]),
        }
    }
}

/// Each specified axis restricts the results. Equal endpoints select one
/// position. Absent bounds keep undated and as yet unplaced facts.
#[derive(Clone, Debug, Default)]
pub struct Query {
    pub place: Option<At>,
    pub subject: Option<RangeInclusive<Subject>>,
    pub predicate: Option<RangeInclusive<Predicate>>,
    pub day: Option<RangeInclusive<u64>>,
}

impl<'a> Rows<'a> {
    /// Project facts already returned by `derived::check` or
    /// `derived::derive` against this fold, its vault and this list.
    /// Keep one undated row per input, in input order. The stored head,
    /// list version and citation metadata must agree with this read.
    /// The caller supplies the checked facts; this reads no source bytes
    /// and the resulting offsets carry no permission to use a fact.
    pub fn from_checked(
        state: &'a State,
        key: &Key,
        list: &Predicates,
        facts: &[Accepted],
    ) -> Result<Self, Error> {
        let mut rows = Vec::with_capacity(facts.len());
        for accepted in facts {
            if accepted.read != state.head() {
                return Err(Error::DifferentHead);
            }
            let fact = &accepted.fact;
            if fact.predicates != list.version {
                return Err(Error::DifferentList);
            }
            let predicate =
                Predicate::in_list(list, &fact.predicate).ok_or(Error::UnknownPredicate)?;
            if accepted.cited.is_empty() || accepted.cited.len() != fact.rests_on.len() {
                return Err(Error::InvalidCitation);
            }
            let mut seen = BTreeSet::new();
            let mut places = BTreeSet::new();
            for (source, cited) in fact.rests_on.iter().zip(&accepted.cited) {
                if source.record != cited.record || !seen.insert(&cited.record) {
                    return Err(Error::InvalidCitation);
                }
                let view = state.record(&cited.record).ok_or(Error::InvalidCitation)?;
                if view.seq != cited.seq
                    || view.written != cited.written
                    || view.graded.grade != cited.grade
                    || view.erased
                    || view.withdrawn
                    || view.tainted
                {
                    return Err(Error::InvalidCitation);
                }
                if let Some(view) = &view.place {
                    let place = Place::parse(&view.place).ok_or(Error::UnknownPlace)?;
                    places.insert(Path::of_place(place));
                }
            }
            let claim = Claim::of(accepted);
            rows.push(Row {
                id: claim.id(),
                claim,
                places: places.into_iter().collect(),
                subject: Subject::of(key, &fact.subject),
                predicate,
            });
        }
        Ok(Self {
            rows,
            _state: state,
        })
    }

    pub fn all(&self) -> &[Row] {
        &self.rows
    }

    /// The independent, unsorted reference for the three layouts.
    pub fn filter(&self, q: &Query) -> Vec<usize> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                q.place
                    .is_none_or(|p| r.places.iter().any(|&path| p.includes(path)))
                    && q.subject
                        .as_ref()
                        .is_none_or(|subjects| subjects.contains(&r.subject))
                    && q.predicate
                        .as_ref()
                        .is_none_or(|predicates| predicates.contains(&r.predicate))
                    && q.day
                        .as_ref()
                        .is_none_or(|days| r.claim.from.is_some_and(|day| days.contains(&day)))
            })
            .map(|(id, _)| id)
            .collect()
    }
}

/// A posting list answers an inclusive range with two binary searches.
fn between<'a, T: Ord>(axis: &'a [(T, usize)], bounds: &RangeInclusive<T>) -> &'a [(T, usize)] {
    if bounds.is_empty() {
        return &[];
    }
    let first = axis.partition_point(|(position, _)| position < bounds.start());
    let end = axis.partition_point(|(position, _)| position <= bounds.end());
    &axis[first..end]
}

// Logical field widths, independent of padding, allocation and word size.
const PLACE_BYTES: usize = 2;
const SUBJECT_BYTES: usize = 32;
const PREDICATE_BYTES: usize = 4;
const DAY_BYTES: usize = 8;
const OFFSET_BYTES: usize = 8;
const TUPLE_BYTES: usize =
    PLACE_BYTES + SUBJECT_BYTES + PREDICATE_BYTES + 1 + DAY_BYTES + OFFSET_BYTES;

pub struct Axes<'a> {
    rows: &'a Rows<'a>,
    places: Vec<(u16, usize)>,
    subjects: Vec<(Subject, usize)>,
    predicates: Vec<(Predicate, usize)>,
    days: Vec<(u64, usize)>,
}

impl<'a> Axes<'a> {
    pub fn new(rows: &'a Rows<'a>) -> Self {
        let mut out = Self {
            rows,
            places: Vec::new(),
            subjects: Vec::new(),
            predicates: Vec::new(),
            days: Vec::new(),
        };
        for (id, r) in rows.all().iter().enumerate() {
            out.places.extend(r.places.iter().map(|p| (p.number(), id)));
            out.subjects.push((r.subject, id));
            out.predicates.push((r.predicate, id));
            if let Some(day) = r.claim.from {
                out.days.push((day, id));
            }
        }
        out.places.sort_unstable();
        out.subjects.sort_unstable();
        out.predicates.sort_unstable();
        out.days.sort_unstable();
        out
    }

    /// Intersect only the requested slices. A source in two matching
    /// places still contributes just one row.
    pub fn find(&self, q: &Query) -> Vec<usize> {
        let mut hits = None;
        fn intersect<T>(hits: &mut Option<BTreeSet<usize>>, entries: &[(T, usize)]) {
            let ids = entries.iter().map(|&(_, id)| id).collect::<BTreeSet<_>>();
            if let Some(prev) = hits {
                prev.retain(|id| ids.contains(id));
            } else {
                *hits = Some(ids);
            }
        }
        if let Some(at) = q.place {
            intersect(&mut hits, between(&self.places, &at.bounds()));
        }
        if let Some(bounds) = &q.subject {
            intersect(&mut hits, between(&self.subjects, bounds));
        }
        if let Some(bounds) = &q.predicate {
            intersect(&mut hits, between(&self.predicates, bounds));
        }
        if let Some(bounds) = &q.day {
            intersect(&mut hits, between(&self.days, bounds));
        }
        hits.map_or_else(
            || (0..self.rows.all().len()).collect(),
            |set| set.into_iter().collect(),
        )
    }

    /// Use the shortest requested posting slice as candidates. Check the
    /// other bounds on each candidate row, then return ordered offsets.
    pub fn find_smallest(&self, q: &Query) -> Vec<usize> {
        enum Slice<'a> {
            Place(&'a [(u16, usize)]),
            Subject(&'a [(Subject, usize)]),
            Predicate(&'a [(Predicate, usize)]),
            Day(&'a [(u64, usize)]),
        }

        let places = q.place.map(|at| between(&self.places, &at.bounds()));
        let subjects = q.subject.as_ref().map(|b| between(&self.subjects, b));
        let predicates = q.predicate.as_ref().map(|b| between(&self.predicates, b));
        let days = q.day.as_ref().map(|b| between(&self.days, b));
        let slices = [
            places.map(|s| (s.len(), Slice::Place(s))),
            subjects.map(|s| (s.len(), Slice::Subject(s))),
            predicates.map(|s| (s.len(), Slice::Predicate(s))),
            days.map(|s| (s.len(), Slice::Day(s))),
        ];
        let Some((_, seed)) = slices.into_iter().flatten().min_by_key(|(len, _)| *len) else {
            return (0..self.rows.all().len()).collect();
        };

        let mut remaining = q.clone();
        match seed {
            Slice::Place(_) => remaining.place = None,
            Slice::Subject(_) => remaining.subject = None,
            Slice::Predicate(_) => remaining.predicate = None,
            Slice::Day(_) => remaining.day = None,
        }
        let place = remaining.place.map(At::bounds);
        let keeps = |id: usize| {
            let row = &self.rows.all()[id];
            matches(&remaining, row.subject, row.predicate, row.claim.from)
                && place
                    .as_ref()
                    .is_none_or(|b| row.places.iter().any(|p| b.contains(&p.number())))
        };
        fn kept<T>(slice: &[(T, usize)], mut keeps: impl FnMut(usize) -> bool) -> Vec<usize> {
            slice
                .iter()
                .filter_map(|&(_, id)| keeps(id).then_some(id))
                .collect()
        }
        unique(match seed {
            Slice::Place(s) => kept(s, keeps),
            Slice::Subject(s) => kept(s, keeps),
            Slice::Predicate(s) => kept(s, keeps),
            Slice::Day(s) => kept(s, keeps),
        })
    }

    /// Intersect each region separately, then take their ordered union.
    pub fn find_any_smallest(&self, regions: &[Query]) -> Vec<usize> {
        regions
            .iter()
            .flat_map(|q| self.find_smallest(q))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// Logical bytes of posting positions and offsets, excluding the common table.
    pub fn payload_bytes(&self) -> usize {
        self.places.len() * (PLACE_BYTES + OFFSET_BYTES)
            + self.subjects.len() * (SUBJECT_BYTES + OFFSET_BYTES)
            + self.predicates.len() * (PREDICATE_BYTES + OFFSET_BYTES)
            + self.days.len() * (DAY_BYTES + OFFSET_BYTES)
    }

    /// Canonical in-memory comparison bytes, never a vault format. Each
    /// list starts with a count. Positions and offsets are big-endian.
    pub fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let count = |n: usize| (n as u64).to_be_bytes();
        bytes.extend(count(self.rows.all().len()));
        for row in self.rows.all() {
            bytes.extend(count(row.id.len()));
            bytes.extend(row.id.as_bytes());
        }
        bytes.extend(count(self.places.len()));
        for &(p, id) in &self.places {
            bytes.extend(p.to_be_bytes());
            bytes.extend(count(id));
        }
        bytes.extend(count(self.subjects.len()));
        for &(s, id) in &self.subjects {
            bytes.extend(s.0);
            bytes.extend(count(id));
        }
        bytes.extend(count(self.predicates.len()));
        for &(Predicate(rev, p), id) in &self.predicates {
            bytes.extend(rev.to_be_bytes());
            bytes.extend(p.to_be_bytes());
            bytes.extend(count(id));
        }
        bytes.extend(count(self.days.len()));
        for &(d, id) in &self.days {
            bytes.extend(d.to_be_bytes());
            bytes.extend(count(id));
        }
        bytes
    }
}

// One tuple for each distinct place. Zero can never be a path number.
// The trailing id keeps facts that share all four positions distinct.
type Tuple = (u16, Subject, Predicate, Option<u64>, usize);

fn tuples<'a>(rows: &'a Rows<'_>) -> impl Iterator<Item = Tuple> + 'a {
    rows.all().iter().enumerate().flat_map(|(id, r)| {
        r.places
            .iter()
            .map(|p| p.number())
            .chain(r.places.is_empty().then_some(0))
            .map(move |p| (p, r.subject, r.predicate, r.claim.from, id))
    })
}

fn matches(q: &Query, s: Subject, p: Predicate, day: Option<u64>) -> bool {
    q.subject.as_ref().is_none_or(|b| b.contains(&s))
        && q.predicate.as_ref().is_none_or(|b| b.contains(&p))
        && q.day
            .as_ref()
            .is_none_or(|b| day.is_some_and(|d| b.contains(&d)))
}

fn unique(mut ids: Vec<usize>) -> Vec<usize> {
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Plain parallel columns under a single sort, without postings.
pub struct Columns<'a> {
    _rows: &'a Rows<'a>,
    places: Vec<u16>,
    subjects: Vec<Subject>,
    predicates: Vec<Predicate>,
    days: Vec<Option<u64>>,
    ids: Vec<usize>,
}

impl<'a> Columns<'a> {
    pub fn new(rows: &'a Rows<'a>) -> Self {
        let mut keys = tuples(rows).collect::<Vec<_>>();
        keys.sort_unstable();
        Self {
            _rows: rows,
            places: keys.iter().map(|k| k.0).collect(),
            subjects: keys.iter().map(|k| k.1).collect(),
            predicates: keys.iter().map(|k| k.2).collect(),
            days: keys.iter().map(|k| k.3).collect(),
            ids: keys.iter().map(|k| k.4).collect(),
        }
    }

    /// Logical bytes of column entries, excluding the common table.
    pub fn payload_bytes(&self) -> usize {
        self.ids.len() * TUPLE_BYTES
    }

    pub fn find(&self, q: &Query) -> Vec<usize> {
        let span = q.place.map_or(0..self.ids.len(), |at| {
            let b = at.bounds();
            self.places.partition_point(|x| x < b.start())
                ..self.places.partition_point(|x| x <= b.end())
        });
        unique(
            span.filter(|&i| matches(q, self.subjects[i], self.predicates[i], self.days[i]))
                .map(|i| self.ids[i])
                .collect(),
        )
    }
}

/// One tree, ordered by place, subject, predicate, start day and id.
pub struct Tree<'a> {
    _rows: &'a Rows<'a>,
    entries: BTreeSet<Tuple>,
}

impl<'a> Tree<'a> {
    pub fn new(rows: &'a Rows<'a>) -> Self {
        Self {
            _rows: rows,
            entries: tuples(rows).collect(),
        }
    }

    /// Logical bytes of tree entries, excluding nodes and the common table.
    pub fn payload_bytes(&self) -> usize {
        self.entries.len() * TUPLE_BYTES
    }

    pub fn find(&self, q: &Query) -> Vec<usize> {
        let range = q.place.map_or(0..=u16::MAX, At::bounds);
        let first = (*range.start(), Subject([0; 32]), Predicate(0, 0), None, 0);
        let last = (
            *range.end(),
            Subject([255; 32]),
            Predicate(u16::MAX, u16::MAX),
            Some(u64::MAX),
            usize::MAX,
        );
        unique(
            self.entries
                .range(first..=last)
                .filter_map(|&(_, s, p, d, id)| matches(q, s, p, d).then_some(id))
                .collect(),
        )
    }
}
