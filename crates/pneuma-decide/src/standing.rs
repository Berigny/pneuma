//! The standing set's batch, facts and decision (contract, section 5),
//! with question 5's sixth reading in its one place, [`thin_fact`].

use std::collections::{BTreeMap, BTreeSet};

use pneuma_evidence::json::Value;
use pneuma_grade::{counted_grade, final_grade, levels, Counts, Grade, Graded, Standing};
use pneuma_profile::{Period, Seq};
use pneuma_rules::{Atom, Compiled, Fate, Run};

use crate::decision::{decided, not_read, one, run_over, Decision};
use crate::error::{BuildError, DecideError, Refused};
use crate::evidence::{KINDS, MODEL_KINDS};
use crate::read::{entry, member, pointer, tainted, Reader, TaintFrom, MAX_COUNT};

/// A record's counts as of the run's seq (section 5.1): the three factors
/// besides adaptation, then adaptation by the act or fact that gives it.
pub const COUNTS: [&str; 9] = [
    "intact",
    "linked",
    "constraint",
    "setting",
    "next-prompt",
    "copy",
    "open",
    "attach",
    "quoted-later-citation",
];

/// The adaptation a maker's standing counts: the person's own copies and
/// attaches (design 5; reading 29).
pub const OWN_CARE: [&str; 2] = ["copy", "attach"];

const BATCH: [&str; 5] = [
    "read_seq",
    "records",
    "contradictions",
    "retractions",
    "taints",
];

/// Whether plain code writes `thin(t)` for a record: the one switch of
/// question 5's sixth reading (grades contract, section 4.4). Under
/// reading 6, chosen by the owner on 2026-12-07, the grade counted and
/// then capped is Thin, so a capped record can be marked Disputed.
pub fn thin_fact(g: &Graded) -> bool {
    g.capped == Grade::Thin
}

/// The counted grade of counts whose adaptation is the sum of the members
/// named.
fn grade_of(counts: &[u32; 9], adaptation: &[&str]) -> Grade {
    let named = |name: &str| COUNTS.iter().position(|c| *c == name).map(|i| counts[i]);
    let adaptation: u64 = adaptation
        .iter()
        .filter_map(|c| named(c))
        .map(u64::from)
        .sum();
    counted_grade(&levels(&Counts {
        intact: counts[0],
        linked: counts[1],
        constraint: counts[2],
        adaptation: u32::try_from(adaptation).unwrap_or(u32::MAX),
    }))
}

struct Rec {
    seq: Option<u64>,
    kind: Option<String>,
    target: Option<String>,
    session: Option<String>,
    cap: bool,
    counts: Option<[u32; 9]>,
}

struct Contradiction {
    seq: Option<u64>,
    note: Option<String>,
    target: Option<String>,
}

/// A standing batch, checked, and the facts the standing set reads for one
/// recount (sections 5.1 and 5.2). Built only by [`StandingFacts::read`].
pub struct StandingFacts {
    read: Seq,
    records: BTreeMap<String, Rec>,
    contradictions: BTreeMap<String, Contradiction>,
    atoms: Vec<Atom>,
}

impl StandingFacts {
    /// Reads a batch `{read_seq, records, contradictions, retractions,
    /// taints}`, a taint's source one of `tools` or `received`; or refuses
    /// it with every problem, in reading order (section 2.3).
    pub fn read(batch: &Value, tools: &BTreeSet<String>) -> Result<StandingFacts, Refused> {
        let mut r = Reader::batch(batch, &BATCH)?;
        let read = r.read_seq(batch);
        let records = read_records(&mut r, batch);
        let contradictions = read_contradictions(&mut r, batch, &records);
        let retractions = read_retractions(&mut r, batch, &records, &contradictions);
        let taints = r.taints(batch, tools);
        r.finish()?;
        let mut f = StandingFacts {
            read: Seq(read.unwrap_or_default()),
            records,
            contradictions,
            atoms: Vec::new(),
        };
        f.atoms = f.facts(&retractions, &taints);
        Ok(f)
    }

    /// The run's seq.
    pub fn read_seq(&self) -> Seq {
        self.read
    }

    /// The facts, sorted.
    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }

    /// Each record's grade counted and capped, every adaptation member counted,
    /// with no demotion or mark: what [`thin_fact`] reads.
    pub fn graded(&self) -> BTreeMap<String, Graded> {
        let mut out = BTreeMap::new();
        for (rid, rec) in &self.records {
            let Some(counts) = &rec.counts else {
                continue;
            };
            let standing = Standing {
                cap: rec.cap,
                demoted: false,
                disputed: false,
            };
            if let Ok(g) = final_grade(grade_of(counts, &COUNTS[3..]), &standing) {
                out.insert(rid.clone(), g);
            }
        }
        out
    }

    /// Every supersession and contradiction, (id, maker, target), in log
    /// order.
    fn made(&self) -> Vec<(&String, &String, &String)> {
        let mut out: Vec<(Option<u64>, &String, &String, &String)> = Vec::new();
        for (rid, rec) in &self.records {
            if let (Some("supersession"), Some(t)) = (rec.kind.as_deref(), &rec.target) {
                out.push((rec.seq, rid, rid, t));
            }
        }
        for (cid, c) in &self.contradictions {
            if let (Some(n), Some(t)) = (&c.note, &c.target) {
                out.push((c.seq, cid, n, t));
            }
        }
        out.sort_by_key(|m| m.0);
        out.into_iter().map(|(_, i, m, t)| (i, m, t)).collect()
    }

    fn facts(&self, retractions: &[String], taints: &[TaintFrom]) -> Vec<Atom> {
        let mut out = BTreeSet::new();
        let graded = self.graded();
        for (rid, rec) in &self.records {
            if let (Some("supersession"), Some(t)) = (rec.kind.as_deref(), &rec.target) {
                out.insert(Atom::new(["supersedes", rid, t]));
            }
            if tainted(rec.session.as_deref(), rec.seq, taints) {
                out.insert(Atom::new(["tainted", rid]));
            }
            if graded.get(rid).is_some_and(thin_fact) {
                out.insert(Atom::new(["thin", rid]));
            }
        }
        for c in self.contradictions.values() {
            if let (Some(n), Some(t)) = (&c.note, &c.target) {
                out.insert(Atom::new(["contradicts", n, t]));
            }
        }
        for (_, maker, _) in self.made() {
            let counts = self.records.get(maker).and_then(|r| r.counts.as_ref());
            if counts.is_some_and(|c| grade_of(c, &OWN_CARE) >= Grade::Established) {
                out.insert(Atom::new(["maker_established", maker]));
            }
        }
        for of in retractions {
            let pair = match self.contradictions.get(of) {
                Some(c) => (c.note.as_ref(), c.target.as_ref()),
                None => (
                    Some(of),
                    self.records.get(of).and_then(|r| r.target.as_ref()),
                ),
            };
            if let (Some(a), Some(b)) = pair {
                out.insert(Atom::new(["retracted", a, b]));
            }
        }
        out.into_iter().collect()
    }
}

fn read_counts(r: &mut Reader, v: &Value, at: &str) -> Option<[u32; 9]> {
    if !r.members(v, &COUNTS, &[], at) {
        return None;
    }
    let mut out = [0u32; 9];
    let mut whole = true;
    for (i, name) in COUNTS.iter().enumerate() {
        let got = v
            .get(name)
            .and_then(|n| r.decimal(n, &pointer(at, name), MAX_COUNT));
        match got.and_then(|n| u32::try_from(n).ok()) {
            Some(n) => out[i] = n,
            None => whole = false,
        }
    }
    if !whole {
        return None;
    }
    // The adaptation count is one count (grades contract, section 1.2).
    if out[3..].iter().map(|n| u64::from(*n)).sum::<u64>() > MAX_COUNT {
        r.bad(BuildError::BadInput, at);
        return None;
    }
    Some(out)
}

fn read_records(r: &mut Reader, batch: &Value) -> BTreeMap<String, Rec> {
    let mut out = BTreeMap::new();
    let mut targets = Vec::new();
    for (i, rec) in r.list(batch.get("records"), "/records").iter().enumerate() {
        let at = entry("/records", i);
        let (required, optional): (&[&str], &[&str]) = match rec.get("kind").and_then(Value::as_str)
        {
            Some("turn") => (&["id", "seq", "kind", "session", "counts"], &[]),
            Some("supersession") => (
                &["id", "seq", "kind", "target", "cap", "counts"],
                &["session"],
            ),
            Some(k) if MODEL_KINDS.contains(&k) => {
                (&["id", "seq", "kind", "cap", "counts"], &["session"])
            }
            _ => (
                &["id", "seq", "kind", "counts"],
                &["target", "session", "cap"],
            ),
        };
        if !r.members(rec, required, optional, &at) {
            continue;
        }
        let id = member(rec, "id", &at).and_then(|(v, w)| r.new_id(v, &w));
        let seq = member(rec, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
        let kind = member(rec, "kind", &at).and_then(|(v, w)| r.one_of(v, &KINDS, &w));
        let target = member(rec, "target", &at).and_then(|(v, w)| r.record_id(v, &w));
        if let Some(t) = &target {
            targets.push((id.clone(), t.clone(), format!("{at}/target")));
        }
        let session = member(rec, "session", &at).and_then(|(v, w)| r.session_key(v, &w));
        let cap = member(rec, "cap", &at).and_then(|(v, w)| r.flag(v, &w));
        let counts = member(rec, "counts", &at).and_then(|(v, w)| read_counts(r, v, &w));
        if let Some(id) = id {
            out.insert(
                id,
                Rec {
                    seq,
                    kind,
                    target,
                    session,
                    cap: cap == Some(true),
                    counts,
                },
            );
        }
    }
    for (rid, target, at) in targets {
        if rid.as_ref() == Some(&target) {
            r.bad(BuildError::BadInput, &at);
        } else if !out.contains_key(&target) {
            r.bad(BuildError::UnknownRecord, &at);
        }
    }
    out
}

fn read_contradictions(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
) -> BTreeMap<String, Contradiction> {
    let mut out = BTreeMap::new();
    let mut pairs = BTreeSet::new();
    for (i, c) in r
        .list(batch.get("contradictions"), "/contradictions")
        .iter()
        .enumerate()
    {
        let at = entry("/contradictions", i);
        if !r.members(c, &["id", "seq", "note", "target"], &[], &at) {
            continue;
        }
        let id = member(c, "id", &at).and_then(|(v, w)| r.new_id(v, &w));
        let seq = member(c, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
        let mut note = member(c, "note", &at).and_then(|(v, w)| r.record_id(v, &w));
        if let Some(n) = &note {
            match records.get(n) {
                None => r.bad(BuildError::UnknownRecord, &format!("{at}/note")),
                Some(rec) if rec.kind.as_deref() != Some("note") => {
                    r.bad(BuildError::BadInput, &format!("{at}/note"));
                }
                Some(_) => {}
            }
            if records.get(n).and_then(|k| k.kind.as_deref()) != Some("note") {
                note = None;
            }
        }
        let mut target = member(c, "target", &at).and_then(|(v, w)| r.record_id(v, &w));
        if let Some(t) = &target {
            if !records.contains_key(t) {
                r.bad(BuildError::UnknownRecord, &format!("{at}/target"));
                target = None;
            } else if note.as_ref() == Some(t) {
                r.bad(BuildError::BadInput, &format!("{at}/target"));
                target = None;
            }
        }
        if let (Some(n), Some(t)) = (&note, &target) {
            if !pairs.insert((n.clone(), t.clone())) {
                r.bad(BuildError::BadInput, &at);
            }
        }
        if let Some(id) = id {
            out.insert(id, Contradiction { seq, note, target });
        }
    }
    out
}

fn read_retractions(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
    contradictions: &BTreeMap<String, Contradiction>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (i, x) in r
        .list(batch.get("retractions"), "/retractions")
        .iter()
        .enumerate()
    {
        let at = entry("/retractions", i);
        if !r.members(x, &["seq", "of"], &[], &at) {
            continue;
        }
        let s = member(x, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
        let Some(of) = member(x, "of", &at).and_then(|(v, w)| r.record_id(v, &w)) else {
            continue;
        };
        let made = match (contradictions.get(&of), records.get(&of)) {
            (Some(c), _) => c.seq,
            (None, Some(rec)) if rec.kind.as_deref() == Some("supersession") => rec.seq,
            _ => {
                r.bad(BuildError::UnknownClaim, &format!("{at}/of"));
                continue;
            }
        };
        if let (Some(s), Some(made)) = (s, made) {
            if s < made {
                r.bad(BuildError::RetractionBeforeClaim, &format!("{at}/seq"));
            }
        }
        out.push(of);
    }
    out
}

/// A supersession's or contradiction's state (section 5.4), in the order
/// of the contract's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stands {
    /// It stands.
    Stands,
    /// An overturn condition refused it.
    Refused,
    /// Its maker's own count is below Established, so no candidate formed.
    NotEstablished,
}

impl Stands {
    /// The three, in the order of the contract's table.
    pub const ALL: [Stands; 3] = [Stands::Stands, Stands::Refused, Stands::NotEstablished];

    /// The name the vectors write.
    pub fn name(self) -> &'static str {
        match self {
            Stands::Stands => "stands",
            Stands::Refused => "refused",
            Stands::NotEstablished => "not-established",
        }
    }
}

/// A supersession or contradiction and its state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// The supersession or contradiction.
    pub id: String,
    /// The note a contradiction is made in; the supersession itself for a
    /// supersession.
    pub maker: String,
    /// The record it names.
    pub target: String,
    /// Its state.
    pub state: Stands,
    /// The overturn conditions that refused it, sorted.
    pub by: Vec<String>,
}

/// A record's standing, as `pneuma-grade`'s final grade takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordStanding {
    /// The record.
    pub record: String,
    /// Its standing.
    pub standing: Standing,
}

/// What a standing run decides (section 5.3): each supersession's and
/// contradiction's state, in log order, and each record's standing, by id.
/// No grade: `pneuma-grade`'s final grade orders the step and the mark
/// (reading 31).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standings {
    /// Each supersession, in log order.
    pub supersessions: Vec<Made>,
    /// Each contradiction, in log order.
    pub contradictions: Vec<Made>,
    /// Each record, by id.
    pub records: Vec<RecordStanding>,
}

/// The standing set's run over the batch's facts.
pub fn standing_run<'c>(c: &'c Compiled, f: &StandingFacts) -> Result<Run<'c>, DecideError> {
    run_over(c, &f.atoms)
}

fn stands(r: &Run, rule: &str, head: Atom) -> Result<(Stands, Vec<String>), DecideError> {
    let Some(k) = one(r, rule, &head)? else {
        return Ok((Stands::NotEstablished, Vec::new()));
    };
    match k.fate {
        Fate::Held => Ok((Stands::Stands, Vec::new())),
        Fate::Overturned => Ok((Stands::Refused, k.by.clone())),
        fate => Err(not_read(r, format!("{head} {fate}"))),
    }
}

/// What the run decides (section 5.3), read from its held atoms and its
/// candidates' fates alone.
pub fn standing_decision(f: &StandingFacts, r: &Run) -> Result<Standings, DecideError> {
    let held = r.held();
    let mut out = Standings {
        supersessions: Vec::new(),
        contradictions: Vec::new(),
        records: Vec::new(),
    };
    for (id, maker, target) in f.made() {
        let superseding = f.records.contains_key(id);
        let (rule, head) = if superseding {
            ("supersession-stands", "supersession_stands")
        } else {
            ("contradiction-stands", "contradiction_stands")
        };
        let (state, by) = stands(r, rule, Atom::new([head, maker, target]))?;
        let made = Made {
            id: id.clone(),
            maker: maker.clone(),
            target: target.clone(),
            state,
            by,
        };
        if superseding {
            out.supersessions.push(made);
        } else {
            out.contradictions.push(made);
        }
    }
    for (rid, rec) in &f.records {
        out.records.push(RecordStanding {
            record: rid.clone(),
            standing: Standing {
                cap: rec.cap,
                demoted: held.contains(&Atom::new(["demoted", rid])),
                disputed: held.contains(&Atom::new(["disputed", rid])),
            },
        });
    }
    Ok(out)
}

/// Runs the standing set over the batch's facts and reads its decision,
/// with the stamp of a run at the batch's seq in `period`.
pub fn standing(
    c: &Compiled,
    f: &StandingFacts,
    period: Period,
) -> Result<Decision<Standings>, DecideError> {
    let r = standing_run(c, f)?;
    let value = standing_decision(f, &r)?;
    Ok(decided(&r, f.read, period, value))
}
