//! The answer to a query from the records its terms reached (contract,
//! sections 4 and 5): the filters, the tier order with the id tie-break,
//! each hit verified in that order up to the limit, the recall set's run
//! over the batch, and the hits, abstain reason and `why_not` read from
//! the run. Plain code orders and checks; the set decides which records
//! are hits and why a query abstains (design 9).

use std::cmp::Reverse;
use std::collections::BTreeMap;

use pneuma_decide::{
    recall_decision, recall_run, skip_states, AbstainReason, RecallFacts, RecallResult, Shipped,
};
use pneuma_evidence::json::Value;
use pneuma_grade::{tier, Grade};
use pneuma_profile::{Kind, Period, RecordId, Seq};

use crate::error::RecallError;
use crate::query::Filter;

/// The skip reasons in the order of the recall set's enum `state`, the
/// order `why_not` lists them in after the abstain reasons.
pub const SKIPS: [&str; 7] = [
    "collapsed",
    "rolled-off",
    "expired",
    "faded",
    "unmatched-paste",
    "erased",
    "withdrawn",
];

/// A record the query's terms reached in the caller's scope, with what
/// plain code read of it as of the run's seq (section 4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// The record.
    pub record: RecordId,
    /// Its seq.
    pub seq: Seq,
    /// Its kind.
    pub kind: Kind,
    /// Its capture path, for a turn.
    pub path: Option<String>,
    /// For a paste or an import, whether the log matched it to a capture.
    pub matched: Option<bool>,
    /// Its write period.
    pub written: Period,
    /// Its final grade as of the run's seq.
    pub grade: Grade,
    /// Its score.
    pub score: u16,
    /// Its fade ticks as of the query's period.
    pub ticks: u64,
    /// An erasure names it.
    pub erased: bool,
    /// The person's withdrawal of it is in force: its latest withdrawal
    /// or restore is a withdrawal (design 6, "Withdrawal and erasure").
    pub withdrawn: bool,
    /// Its place in force, an address.
    pub place: Option<String>,
    /// Its "also" entries in force.
    pub also: Vec<String>,
    /// Its verified citations: the citation items it holds.
    pub citations: u64,
    /// How many of the query's distinct known terms it holds.
    pub terms: usize,
}

/// What one search knows besides its candidates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Search {
    /// The run's seq.
    pub read: Seq,
    /// The query's period, from the caller's clock.
    pub now: Period,
    /// The query's place and includes, as the caller gave them, which the
    /// recall set's builder reads to decide whether the place is unknown.
    pub place: Option<String>,
    /// See `place`.
    pub includes: Option<String>,
    /// The query's filters, read from the same place and includes.
    pub filter: Filter,
    /// The most hits.
    pub limit: u32,
    /// The query's distinct terms.
    pub of: usize,
    /// How many of them the scope does not know.
    pub unknown: usize,
}

/// One token of a hit's `why`, through one fixed template (section 4.4):
/// no free text and no query text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The record's place in force.
    Under(String),
    /// How many of the query's distinct terms it holds, of how many.
    Terms(usize, usize),
    /// Its final grade.
    Grade(Grade),
    /// Its score.
    Score(u16),
}

impl Why {
    /// The token as the template writes it.
    pub fn text(&self) -> String {
        match self {
            Why::Under(p) => format!("under {p}"),
            Why::Terms(n, of) => format!("terms {n} of {of}"),
            Why::Grade(g) => format!("grade {}", g.name()),
            Why::Score(s) => format!("score {s}"),
        }
    }
}

/// A hit and why it is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The record.
    pub record: RecordId,
    /// Its `why`, in the template's order.
    pub why: Vec<Why>,
}

impl Hit {
    /// The `why` as one line: the tokens joined by `; `.
    pub fn why_text(&self) -> String {
        self.why
            .iter()
            .map(Why::text)
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// What a query that ran gets back (design 7, "The query"): the hits in
/// order, the abstain reason when none survives, `why_not`, how many of
/// its terms the scope does not know, and the records checked through the
/// vault, in the order they were checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The hits, in order; at most the limit.
    pub hits: Vec<Hit>,
    /// The reason the query abstains, when no hit survives.
    pub abstain: Option<AbstainReason>,
    /// Every abstain reason that applied, in the set's order, then the
    /// skip reasons of the records it matched that were skipped, in the
    /// set's enum order, each once.
    pub why_not: Vec<&'static str>,
    /// How many of the query's distinct terms the scope does not know.
    pub unknown: usize,
    /// The records checked through the vault, in order.
    pub checked: Vec<RecordId>,
}

/// The order of eligible matches (section 4.2): recall tier, highest
/// first, then record id ascending as bytes.
fn order_key(c: &Candidate) -> (Reverse<Option<u8>>, &str) {
    (Reverse(tier(c.grade)), c.record.as_str())
}

/// Answer a search over its candidates (section 4.3): each candidate's
/// skip states and filters; the eligible matches in order, each checked
/// through `verify` until `limit` pass, the rest unchecked; the batch of
/// every candidate run through the recall set; and the hits, abstain
/// reason and `why_not` read from the decision.
pub fn answer(
    shipped: &Shipped,
    s: &Search,
    cands: &[Candidate],
    verify: &mut dyn FnMut(&RecordId) -> Result<bool, RecallError>,
) -> Result<Answer, RecallError> {
    let w = &shipped.decay.windows;
    // A record written in a period after the caller's is skipped before
    // the batch: it is not checked, and is in no hit, `why` or `why_not`
    // (contract section 4.1).
    let later = |c: &Candidate| c.written.0 > s.now.0;
    let kept: Vec<Candidate>;
    let cands = if cands.iter().any(later) {
        kept = cands.iter().filter(|c| !later(c)).cloned().collect();
        kept.as_slice()
    } else {
        cands
    };
    let mut matches: BTreeMap<&RecordId, bool> = BTreeMap::new();
    let mut eligible: Vec<&Candidate> = Vec::new();
    for c in cands {
        let age = s.now.0 - c.written.0;
        let states = skip_states(c.grade, age, c.ticks, c.matched, c.erased, c.withdrawn, w);
        let m = s.filter.matches(c.place.as_deref(), &c.also, c.citations);
        if m && states.is_empty() {
            eligible.push(c);
        }
        matches.insert(&c.record, m);
    }
    eligible.sort_by(|a, b| order_key(a).cmp(&order_key(b)));
    let mut checked = Vec::new();
    let mut verified: BTreeMap<&RecordId, bool> = BTreeMap::new();
    let mut passed = 0u32;
    for c in &eligible {
        if passed == s.limit {
            break;
        }
        let ok = verify(&c.record)?;
        checked.push(c.record.clone());
        verified.insert(&c.record, ok);
        passed += u32::from(ok);
    }
    let batch = batch(s, cands, &matches, &verified);
    let facts = RecallFacts::read(&batch, w).map_err(|r| RecallError::Batch(r.to_string()))?;
    let run = recall_run(&shipped.recall, &facts)?;
    let decision = recall_decision(&facts, &run)?;
    let results: BTreeMap<&str, &pneuma_decide::Eligibility> = decision
        .records
        .iter()
        .map(|e| (e.record.as_str(), e))
        .collect();
    let is = |c: &Candidate, r: RecallResult| {
        results
            .get(c.record.as_str())
            .filter(|e| e.result == r)
            .copied()
    };
    let hits: Vec<Hit> = eligible
        .iter()
        .filter(|c| is(c, RecallResult::Hit).is_some())
        .map(|c| Hit {
            record: c.record.clone(),
            why: why(c, s.of),
        })
        .collect();
    let mut why_not: Vec<&'static str> =
        decision.abstain.reasons.iter().map(|r| r.name()).collect();
    let skipped: Vec<&String> = cands
        .iter()
        .filter(|c| matches[&c.record])
        .filter_map(|c| is(c, RecallResult::Skipped))
        .flat_map(|e| &e.by)
        .collect();
    why_not.extend(SKIPS.into_iter().filter(|k| skipped.iter().any(|b| b == k)));
    Ok(Answer {
        hits,
        abstain: decision.abstain.reason,
        why_not,
        unknown: s.unknown,
        checked,
    })
}

/// A hit's `why`: its place in force when it has one, the terms it holds
/// of the query's, its grade and its score.
fn why(c: &Candidate, of: usize) -> Vec<Why> {
    let mut out = Vec::new();
    if let Some(p) = &c.place {
        out.push(Why::Under(p.clone()));
    }
    out.push(Why::Terms(c.terms, of));
    out.push(Why::Grade(c.grade));
    out.push(Why::Score(c.score));
    out
}

/// The recall set's batch (decide contract, section 6.1): the run's seq and
/// period, no open category, the query's place and includes as unknown or
/// not, and each candidate in the caller's scope with what plain code
/// found: whether it matches, and whether it verified when checked.
fn batch(
    s: &Search,
    cands: &[Candidate],
    matches: &BTreeMap<&RecordId, bool>,
    verified: &BTreeMap<&RecordId, bool>,
) -> Value {
    let text = |t: &str| Value::String(t.to_string());
    let dec = |n: u64| Value::String(n.to_string());
    let mut query = vec![
        ("out_of_scope".to_string(), Value::Bool(false)),
        ("unknown_terms".to_string(), Value::Bool(s.unknown > 0)),
    ];
    // The builder decides `unknown_place` from the text, as the filter
    // does (decide contract, readings 40 and 42).
    if let Some(p) = &s.place {
        query.push(("place".to_string(), text(p)));
    }
    if let Some(m) = &s.includes {
        query.push(("includes".to_string(), text(m)));
    }
    let records = cands
        .iter()
        .map(|c| {
            let mut m = vec![
                ("id".to_string(), text(c.record.as_str())),
                ("seq".to_string(), dec(c.seq.0)),
                ("kind".to_string(), text(c.kind.name())),
            ];
            if let Some(p) = &c.path {
                m.push(("path".to_string(), text(p)));
            }
            if let Some(x) = c.matched {
                m.push(("matched".to_string(), Value::Bool(x)));
            }
            m.extend([
                (
                    "written".to_string(),
                    dec(u64::try_from(c.written.0).unwrap_or(u64::MAX)),
                ),
                ("grade".to_string(), text(c.grade.name())),
                ("ticks".to_string(), dec(c.ticks)),
                ("erased".to_string(), Value::Bool(c.erased)),
                ("withdrawn".to_string(), Value::Bool(c.withdrawn)),
                ("in_scope".to_string(), Value::Bool(true)),
                ("matches".to_string(), Value::Bool(matches[&c.record])),
                (
                    "verifies".to_string(),
                    Value::Bool(verified.get(&c.record) == Some(&true)),
                ),
            ]);
            Value::Object(m)
        })
        .collect();
    Value::Object(vec![
        ("read_seq".to_string(), dec(s.read.0)),
        (
            "now".to_string(),
            dec(u64::try_from(s.now.0).unwrap_or(u64::MAX)),
        ),
        ("open".to_string(), Value::Array(Vec::new())),
        ("query".to_string(), Value::Object(query)),
        ("records".to_string(), Value::Array(records)),
    ])
}
