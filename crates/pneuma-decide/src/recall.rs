//! The recall set's batch, facts and decision (contract, section 6): each
//! record's eligibility and the query's abstain reason.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_evidence::json::Value;
use pneuma_grade::{recall_state, Grade, RecallState, Windows};
use pneuma_place::Category;
use pneuma_profile::{Period, Seq};
use pneuma_rules::{Atom, Compiled, Fate, Run};

use crate::decision::{all, decided, not_read, one, run_over, Decision};
use crate::error::{BuildError, DecideError, Refused};
use crate::evidence::{COPY_PATHS, KINDS, MODEL_KINDS, PATHS};
use crate::read::{entry, is_mode, is_open, member, Reader, SAFE_INT};

const BATCH: [&str; 5] = ["read_seq", "now", "open", "query", "records"];
const RECORD: [&str; 13] = [
    "id",
    "seq",
    "kind",
    "path",
    "matched",
    "written",
    "grade",
    "ticks",
    "erased",
    "withdrawn",
    "in_scope",
    "matches",
    "verifies",
];
const GRADES: [&str; 5] = ["collapsed", "thin", "disputed", "established", "durable"];

/// Every state recall skips a record for (section 6.2), in the order of
/// the set's enum: the one its final grade, age and fade ticks give under
/// the decay windows, if any; `unmatched-paste` for a copy the log has not
/// matched to a captured turn (`matched` false; none for any other
/// record); `erased`; and `withdrawn`, the person's withdrawal in force
/// (design 6, "Withdrawal and erasure").
pub fn skip_states(
    grade: Grade,
    age: i64,
    ticks: u64,
    matched: Option<bool>,
    erased: bool,
    withdrawn: bool,
    w: &Windows,
) -> Vec<&'static str> {
    let mut out = Vec::new();
    match recall_state(grade, age, ticks, w) {
        Ok(RecallState::Never) => out.push("collapsed"),
        Ok(RecallState::RolledOff) => out.push("rolled-off"),
        Ok(RecallState::Expired) => out.push("expired"),
        Ok(RecallState::Faded) => out.push("faded"),
        _ => {}
    }
    if matched == Some(false) {
        out.push("unmatched-paste");
    }
    if erased {
        out.push("erased");
    }
    if withdrawn {
        out.push("withdrawn");
    }
    out
}

struct Query {
    place: Option<String>,
    includes: Option<String>,
    out_of_scope: bool,
    unknown_terms: bool,
}

impl Query {
    /// Whether the query's place or mode is unknown (section 6.2): a place
    /// that is no category, the core, or a category not open as of the
    /// run's seq; or an `includes` that is no mode.
    fn unknown_place(&self, open: &BTreeSet<Category>) -> bool {
        let place = self.place.as_deref().map(Category::parse);
        let includes = self.includes.as_deref().map(Category::parse);
        place.is_some_and(|c| !c.is_some_and(|c| !c.is_core() && is_open(c, open)))
            || includes.is_some_and(|c| !c.is_some_and(is_mode))
    }
}

#[derive(Default)]
struct Rec {
    matched: Option<bool>,
    written: Option<u64>,
    grade: Option<Grade>,
    ticks: Option<u64>,
    flags: [bool; 5],
}

/// A recall batch, checked, and the facts the recall set reads for one
/// query (sections 6.1 and 6.2). Built only by [`RecallFacts::read`].
pub struct RecallFacts {
    read: Seq,
    now: Period,
    records: BTreeMap<String, Rec>,
    atoms: Vec<Atom>,
}

impl RecallFacts {
    /// Reads a batch `{read_seq, now, open, query, records}` and gives each
    /// record its skip states under the decay windows `w`; or refuses it
    /// with every problem, in reading order (section 2.3).
    pub fn read(batch: &Value, w: &Windows) -> Result<RecallFacts, Refused> {
        let mut r = Reader::batch(batch, &BATCH)?;
        let read = r.read_seq(batch);
        let now = member(batch, "now", "").and_then(|(v, at)| r.decimal(v, &at, SAFE_INT));
        let open = r.open(batch.get("open"), "/open");
        let query = read_query(&mut r, batch);
        let records = read_records(&mut r, batch, now);
        r.finish()?;
        let now = now.unwrap_or_default();
        let mut atoms = BTreeSet::new();
        for (rid, rec) in &records {
            let [erased, withdrawn, in_scope, matches, verifies] = rec.flags;
            if in_scope {
                atoms.insert(Atom::new(["in_scope", rid]));
            }
            if let (Some(grade), Some(written), Some(ticks)) = (rec.grade, rec.written, rec.ticks) {
                let age = i64::try_from(now).unwrap_or(i64::MAX)
                    - i64::try_from(written).unwrap_or(i64::MAX);
                for state in skip_states(grade, age, ticks, rec.matched, erased, withdrawn, w) {
                    atoms.insert(Atom::new(["state", rid, state]));
                }
            }
            if matches {
                atoms.insert(Atom::new(["matches", rid]));
            }
            if verifies {
                atoms.insert(Atom::new(["verified", rid]));
            }
        }
        if query.out_of_scope {
            atoms.insert(Atom::new(["out_of_scope"]));
        }
        if query.unknown_place(&open) {
            atoms.insert(Atom::new(["unknown_place"]));
        }
        if query.unknown_terms {
            atoms.insert(Atom::new(["unknown_terms"]));
        }
        Ok(RecallFacts {
            read: Seq(read.unwrap_or_default()),
            now: Period(i64::try_from(now).unwrap_or_default()),
            records,
            atoms: atoms.into_iter().collect(),
        })
    }

    /// The run's seq.
    pub fn read_seq(&self) -> Seq {
        self.read
    }

    /// The query's period, from which each record's age is counted.
    pub fn now(&self) -> Period {
        self.now
    }

    /// The facts, sorted.
    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }
}

fn read_query(r: &mut Reader, batch: &Value) -> Query {
    let mut query = Query {
        place: None,
        includes: None,
        out_of_scope: false,
        unknown_terms: false,
    };
    let Some((q, at)) = member(batch, "query", "") else {
        return query;
    };
    if !r.members(
        q,
        &["out_of_scope", "unknown_terms"],
        &["place", "includes"],
        &at,
    ) {
        return query;
    }
    query.place = member(q, "place", &at).and_then(|(v, w)| r.text(v, |_| true, &w));
    query.includes = member(q, "includes", &at).and_then(|(v, w)| r.text(v, |_| true, &w));
    query.out_of_scope =
        member(q, "out_of_scope", &at).and_then(|(v, w)| r.flag(v, &w)) == Some(true);
    query.unknown_terms =
        member(q, "unknown_terms", &at).and_then(|(v, w)| r.flag(v, &w)) == Some(true);
    query
}

fn read_records(r: &mut Reader, batch: &Value, now: Option<u64>) -> BTreeMap<String, Rec> {
    let mut out = BTreeMap::new();
    for (i, rec) in r.list(batch.get("records"), "/records").iter().enumerate() {
        let at = entry("/records", i);
        let kind = rec.get("kind").and_then(Value::as_str);
        let path = rec.get("path").and_then(Value::as_str);
        let (left_out, optional): (&[&str], &[&str]) = match (kind, path) {
            (Some("turn"), Some(p)) if COPY_PATHS.contains(&p) => (&[], &[]),
            (Some("turn"), Some(p)) if PATHS.contains(&p) => (&["matched"], &[]),
            (Some("turn"), _) => (&["matched"], &["matched"]),
            (Some(k), _) if MODEL_KINDS.contains(&k) => (&["path", "matched"], &[]),
            _ => (&["path", "matched"], &["path", "matched"]),
        };
        let required: Vec<&str> = RECORD
            .iter()
            .copied()
            .filter(|m| !left_out.contains(m))
            .collect();
        if !r.members(rec, &required, optional, &at) {
            continue;
        }
        let id = member(rec, "id", &at).and_then(|(v, w)| r.new_id(v, &w));
        if let Some((v, w)) = member(rec, "seq", &at) {
            r.new_seq(v, &w);
        }
        let mut got = Rec::default();
        if let Some((v, w)) = member(rec, "kind", &at) {
            r.one_of(v, &KINDS, &w);
        }
        if let Some((v, w)) = member(rec, "path", &at) {
            r.one_of(v, &PATHS, &w);
        }
        got.matched = member(rec, "matched", &at).and_then(|(v, w)| r.flag(v, &w));
        got.written = member(rec, "written", &at).and_then(|(v, w)| r.decimal(v, &w, SAFE_INT));
        if let (Some(written), Some(now)) = (got.written, now) {
            if written > now {
                // A negative age, which pneuma-grade refuses (reading 40).
                r.bad(BuildError::AfterRead, &format!("{at}/written"));
            }
        }
        got.grade = member(rec, "grade", &at)
            .and_then(|(v, w)| r.one_of(v, &GRADES, &w))
            .and_then(|g| Grade::from_name(&g));
        got.ticks = member(rec, "ticks", &at).and_then(|(v, w)| r.decimal(v, &w, SAFE_INT));
        for (flag, name) in got.flags.iter_mut().zip(&RECORD[8..]) {
            *flag = member(rec, name, &at).and_then(|(v, w)| r.flag(v, &w)) == Some(true);
        }
        if let Some(id) = id {
            out.insert(id, got);
        }
    }
    out
}

/// A record's result in a recall run (section 6.4), in the order of the
/// contract's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RecallResult {
    /// Eligible, and the query matches it.
    Hit,
    /// Eligible, but no match.
    Eligible,
    /// Skipped, for every skip reason that matched.
    Skipped,
    /// Outside the caller's read scope.
    OutOfScope,
}

impl RecallResult {
    /// The four, in the order of the contract's table.
    pub const ALL: [RecallResult; 4] = [
        RecallResult::Hit,
        RecallResult::Eligible,
        RecallResult::Skipped,
        RecallResult::OutOfScope,
    ];

    /// The name the vectors write.
    pub fn name(self) -> &'static str {
        match self {
            RecallResult::Hit => "hit",
            RecallResult::Eligible => "eligible",
            RecallResult::Skipped => "skipped",
            RecallResult::OutOfScope => "out-of-scope",
        }
    }
}

/// A record's result, with the skip reasons that decided it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eligibility {
    /// The record.
    pub record: String,
    /// Its result.
    pub result: RecallResult,
    /// The skip reasons that matched, sorted; empty but for a skipped
    /// record.
    pub by: Vec<String>,
}

/// Why recall abstains, in the order the shipped set's outranking gives
/// them (section 6.5). The order is data: the set's outranking pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AbstainReason {
    /// The query names a scope the caller may not read.
    OutOfScope,
    /// The query's place or mode is unknown.
    UnknownPlace,
    /// None of the query's terms is known.
    UnknownTerms,
    /// Every eligible match fails to verify.
    NoneVerified,
    /// Nothing eligible matches.
    NoMatch,
}

impl AbstainReason {
    /// The five, in the shipped set's order.
    pub const ALL: [AbstainReason; 5] = [
        AbstainReason::OutOfScope,
        AbstainReason::UnknownPlace,
        AbstainReason::UnknownTerms,
        AbstainReason::NoneVerified,
        AbstainReason::NoMatch,
    ];

    /// The name the set's atoms and the vectors write.
    pub fn name(self) -> &'static str {
        match self {
            AbstainReason::OutOfScope => "out-of-scope",
            AbstainReason::UnknownPlace => "unknown-place",
            AbstainReason::UnknownTerms => "unknown-terms",
            AbstainReason::NoneVerified => "none-verified",
            AbstainReason::NoMatch => "no-match",
        }
    }

    /// The reason with this name.
    pub fn from_name(name: &str) -> Option<AbstainReason> {
        AbstainReason::ALL.into_iter().find(|r| r.name() == name)
    }
}

/// The query's abstain reason, and every reason that applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Abstain {
    /// The reason the run holds, or none when a hit survives.
    pub reason: Option<AbstainReason>,
    /// Every reason with a candidate the run did not overturn: the held
    /// one first, then the rest by how many rivals outrank each, so the
    /// list follows the set's outranking data.
    pub reasons: Vec<AbstainReason>,
}

/// What a recall run decides (section 6.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recall {
    /// Each record's result, by id.
    pub records: Vec<Eligibility>,
    /// The query's abstain reason and reasons.
    pub abstain: Abstain,
}

/// The recall set's run over the batch's facts.
pub fn recall_run<'c>(c: &'c Compiled, f: &RecallFacts) -> Result<Run<'c>, DecideError> {
    run_over(c, &f.atoms)
}

fn result_of(r: &Run, held: &BTreeSet<Atom>, rid: &str) -> Result<Eligibility, DecideError> {
    let (result, by) = match one(r, "eligible", &Atom::new(["eligible", rid]))? {
        None => (RecallResult::OutOfScope, Vec::new()),
        Some(k) if k.fate == Fate::Overturned => (RecallResult::Skipped, k.by.clone()),
        Some(k) if k.fate == Fate::Held => {
            if held.contains(&Atom::new(["hit", rid])) {
                (RecallResult::Hit, Vec::new())
            } else {
                (RecallResult::Eligible, Vec::new())
            }
        }
        Some(k) => return Err(not_read(r, format!("eligible({rid}) {}", k.fate))),
    };
    Ok(Eligibility {
        record: rid.to_string(),
        result,
        by,
    })
}

fn reason(r: &Run, name: &str) -> Result<AbstainReason, DecideError> {
    AbstainReason::from_name(name)
        .ok_or_else(|| not_read(r, format!("{name} is no abstain reason")))
}

fn abstain_of(r: &Run, held: &BTreeSet<Atom>) -> Result<Abstain, DecideError> {
    let holds: Vec<&String> = held
        .iter()
        .filter(|a| a.predicate() == "abstain")
        .filter_map(|a| a.args().first())
        .collect();
    let live: Vec<_> = all(r)
        .filter(|k| k.head.predicate() == "abstain")
        .filter(|k| matches!(k.fate, Fate::Held | Fate::Outranked))
        .collect();
    let first = match holds.as_slice() {
        [] if live.is_empty() => {
            return Ok(Abstain {
                reason: None,
                reasons: Vec::new(),
            })
        }
        [one] => reason(r, one)?,
        _ => return Err(not_read(r, format!("{} abstain reasons held", holds.len()))),
    };
    // A reason's candidates share their head's fate: none-verified has
    // one per eligible match.
    let mut rank: BTreeMap<AbstainReason, usize> = BTreeMap::new();
    for k in live {
        let name = k
            .head
            .args()
            .first()
            .map(String::as_str)
            .unwrap_or_default();
        let n = k.by.len();
        if *rank.entry(reason(r, name)?).or_insert(n) != n {
            return Err(not_read(r, format!("{name}'s candidates are ranked apart")));
        }
    }
    let mut ranked: Vec<(usize, AbstainReason)> = rank.into_iter().map(|(a, n)| (n, a)).collect();
    ranked.sort();
    if ranked.iter().enumerate().any(|(i, (n, _))| *n != i)
        || ranked.first().map(|(_, a)| *a) != Some(first)
    {
        return Err(not_read(
            r,
            "the reasons that applied are in no one order".to_string(),
        ));
    }
    Ok(Abstain {
        reason: Some(first),
        reasons: ranked.into_iter().map(|(_, a)| a).collect(),
    })
}

/// What the run decides (section 6.3), read from its held atoms and its
/// candidates' fates alone.
pub fn recall_decision(f: &RecallFacts, r: &Run) -> Result<Recall, DecideError> {
    let held = r.held();
    let records = f
        .records
        .keys()
        .map(|rid| result_of(r, &held, rid))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Recall {
        records,
        abstain: abstain_of(r, &held)?,
    })
}

/// Runs the recall set over the batch's facts and reads each record's
/// result, stamped at the batch's seq in the query's period.
pub fn eligibility(
    c: &Compiled,
    f: &RecallFacts,
) -> Result<Decision<Vec<Eligibility>>, DecideError> {
    let r = recall_run(c, f)?;
    let value = recall_decision(f, &r)?.records;
    Ok(decided(&r, f.read, f.now, value))
}

/// Runs the recall set over the batch's facts and reads the query's
/// abstain reason, stamped at the batch's seq in the query's period.
pub fn abstain(c: &Compiled, f: &RecallFacts) -> Result<Decision<Abstain>, DecideError> {
    let r = recall_run(c, f)?;
    let value = recall_decision(f, &r)?.abstain;
    Ok(decided(&r, f.read, f.now, value))
}
