//! The links set's batch, facts and decision (contract, section 7).

use std::collections::{BTreeMap, BTreeSet};

use pneuma_evidence::json::Value;
use pneuma_place::Category;
use pneuma_profile::{Period, Seq};
use pneuma_rules::{Atom, Compiled, Fate, Run};

use crate::decision::{all, decided, not_read, run_over, Decision};
use crate::error::{BuildError, DecideError, Refused};
use crate::evidence::{KINDS, MODEL_KINDS};
use crate::read::{entry, member, tainted, Reader};

/// The shared-category depth from which two places share a kind: their
/// block and their first kind slot (design 5, "Confirming links"; design
/// 7).
pub const KIND_DEPTH: usize = 2;

const BATCH: [&str; 8] = [
    "read_seq",
    "records",
    "links",
    "moves",
    "proposed",
    "uses",
    "joint_uses",
    "taints",
];
const LINK_EVENTS: [&str; 3] = ["confirmed", "proposed", "retired"];

/// The shared-category depth of two places (design 7): for two different
/// paths, the number of leading slots they share; for one path, all the
/// slots it has.
pub fn shared_depth(a: Category, b: Category) -> usize {
    if a == b {
        return a.depth();
    }
    a.slots()
        .iter()
        .zip(b.slots())
        .take_while(|(p, q)| p == q)
        .count()
}

type Pair = (String, String);

struct Rec {
    kind: Option<String>,
    seq: Option<u64>,
    place: Option<Category>,
    session: Option<String>,
}

/// A links batch, checked, and the facts the links set reads for one
/// idle-pass batch (sections 7.1 and 7.2). Built only by
/// [`LinkFacts::read`].
pub struct LinkFacts {
    read: Seq,
    decided: Vec<Pair>,
    atoms: Vec<Atom>,
}

impl LinkFacts {
    /// Reads a batch `{read_seq, records, links, moves, proposed, uses,
    /// joint_uses, taints}`, a taint's source one of `tools` or
    /// `received`; or refuses it with every problem, in reading order
    /// (section 2.3). Each pair is written lower id first.
    pub fn read(batch: &Value, tools: &BTreeSet<String>) -> Result<LinkFacts, Refused> {
        let mut r = Reader::batch(batch, &BATCH)?;
        let read = r.read_seq(batch);
        let records = read_records(&mut r, batch);
        let links = read_links(&mut r, batch, &records);
        let moves = read_moves(&mut r, batch, &records);
        let proposed = read_proposed(&mut r, batch, &records, &links);
        let uses = read_uses(&mut r, batch, &records);
        let joint = read_joint(&mut r, batch, &records);
        let taints = r.taints(batch, tools);
        r.finish()?;
        // The pairs one of whose records moved after the pair's latest link
        // event, whatever its state; and those a run decides: the pairs
        // plain code proposed, and each link in force that moved since it
        // was confirmed, proposed again with its current facts (reason
        // contract, reading 51).
        let moved: BTreeSet<&Pair> = links
            .iter()
            .filter(|((a, b), (seq, _))| moves.iter().any(|(m, s)| (m == a || m == b) && s > seq))
            .map(|(pair, _)| pair)
            .collect();
        let mut decided: BTreeSet<Pair> = proposed.into_iter().collect();
        decided.extend(
            moved
                .iter()
                .filter(|pair| links.get(**pair).is_some_and(|(_, s)| s == "confirmed"))
                .map(|pair| (*pair).clone()),
        );
        let mut atoms = BTreeSet::new();
        for (rid, rec) in &records {
            if rec
                .kind
                .as_deref()
                .is_some_and(|k| MODEL_KINDS.contains(&k))
            {
                atoms.insert(Atom::new(["model_written", rid]));
            }
            if tainted(rec.session.as_deref(), rec.seq, &taints) {
                atoms.insert(Atom::new(["tainted", rid]));
            }
        }
        for (a, b) in &decided {
            atoms.insert(Atom::new(["proposed", a, b]));
            let place = |id: &String| records.get(id).and_then(|k| k.place);
            if let (Some(x), Some(y)) = (place(a), place(b)) {
                if shared_depth(x, y) >= KIND_DEPTH {
                    atoms.insert(Atom::new(["shared_kind", a, b]));
                }
            }
        }
        for ((a, b), (_, state)) in &links {
            if state == "confirmed" {
                atoms.insert(Atom::new(["in_force", a, b]));
            }
        }
        for (a, b) in moved {
            atoms.insert(Atom::new(["moved", a, b]));
        }
        for (x, y) in &uses {
            let (a, b) = if x < y { (x, y) } else { (y, x) };
            atoms.insert(Atom::new(["verified_between", a, b, x]));
        }
        for group in &joint {
            for (a, b) in &decided {
                if group.contains(a) && group.contains(b) {
                    atoms.insert(Atom::new(["joint_use", a, b]));
                }
            }
        }
        Ok(LinkFacts {
            read: Seq(read.unwrap_or_default()),
            decided: decided.into_iter().collect(),
            atoms: atoms.into_iter().collect(),
        })
    }

    /// The run's seq.
    pub fn read_seq(&self) -> Seq {
        self.read
    }

    /// The facts, sorted.
    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }
}

fn read_records(r: &mut Reader, batch: &Value) -> BTreeMap<String, Rec> {
    let mut out = BTreeMap::new();
    for (i, rec) in r.list(batch.get("records"), "/records").iter().enumerate() {
        let at = entry("/records", i);
        let turn = rec.get("kind").and_then(Value::as_str) == Some("turn");
        let (required, optional): (&[&str], &[&str]) = if turn {
            (&["id", "seq", "kind", "place", "session"], &[])
        } else {
            (&["id", "seq", "kind", "place"], &["session"])
        };
        if !r.members(rec, required, optional, &at) {
            continue;
        }
        let id = member(rec, "id", &at).and_then(|(v, w)| r.new_id(v, &w));
        let seq = member(rec, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
        let kind = member(rec, "kind", &at).and_then(|(v, w)| r.one_of(v, &KINDS, &w));
        let place = member(rec, "place", &at)
            .and_then(|(v, w)| r.place(v, &w))
            .and_then(|p| Category::parse(&p));
        let session = member(rec, "session", &at).and_then(|(v, w)| r.session_key(v, &w));
        if let Some(id) = id {
            out.insert(
                id,
                Rec {
                    kind,
                    seq,
                    place,
                    session,
                },
            );
        }
    }
    out
}

fn known(r: &mut Reader, v: &Value, at: &str, records: &BTreeMap<String, Rec>) -> Option<String> {
    let id = r.record_id(v, at)?;
    if !records.contains_key(&id) {
        r.bad(BuildError::UnknownRecord, at);
        return None;
    }
    Some(id)
}

/// Two records of the batch in either order, as (lower, higher).
fn pair(r: &mut Reader, v: &Value, at: &str, records: &BTreeMap<String, Rec>) -> Option<Pair> {
    let two = match v {
        Value::Array(items) if items.len() == 2 => items,
        _ => {
            r.bad(BuildError::BadInput, at);
            return None;
        }
    };
    let x = known(r, &two[0], &entry(at, 0), records);
    let y = known(r, &two[1], &entry(at, 1), records);
    let (x, y) = (x?, y?);
    if x == y {
        r.bad(BuildError::BadInput, &entry(at, 1));
        return None;
    }
    Some(if x < y { (x, y) } else { (y, x) })
}

fn read_links(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
) -> BTreeMap<Pair, (u64, String)> {
    let mut out = BTreeMap::new();
    for (i, e) in r.list(batch.get("links"), "/links").iter().enumerate() {
        let at = entry("/links", i);
        if !r.members(e, &["records", "seq", "state"], &[], &at) {
            continue;
        }
        let p = member(e, "records", &at).and_then(|(v, w)| pair(r, v, &w, records));
        let seq = member(e, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
        let state = member(e, "state", &at).and_then(|(v, w)| r.one_of(v, &LINK_EVENTS, &w));
        if p.as_ref().is_some_and(|p| out.contains_key(p)) {
            r.bad(BuildError::BadInput, &format!("{at}/records"));
            continue;
        }
        if let (Some(p), Some(seq), Some(state)) = (p, seq, state) {
            out.insert(p, (seq, state));
        }
    }
    out
}

fn read_moves(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    for (i, m) in r.list(batch.get("moves"), "/moves").iter().enumerate() {
        let at = entry("/moves", i);
        if !r.members(m, &["record", "seq"], &[], &at) {
            continue;
        }
        let rid = member(m, "record", &at).and_then(|(v, w)| known(r, v, &w, records));
        let seq = member(m, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
        if let (Some(rid), Some(seq)) = (rid, seq) {
            out.push((rid, seq));
        }
    }
    out
}

fn read_proposed(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
    links: &BTreeMap<Pair, (u64, String)>,
) -> Vec<Pair> {
    let mut out: Vec<Pair> = Vec::new();
    for (i, p) in r
        .list(batch.get("proposed"), "/proposed")
        .iter()
        .enumerate()
    {
        let at = entry("/proposed", i);
        let Some(p) = pair(r, p, &at, records) else {
            continue;
        };
        // Proposed twice, or a link in force: the builder proposes a moved
        // link in force again itself (section 7.2).
        if out.contains(&p) || links.get(&p).is_some_and(|(_, s)| s == "confirmed") {
            r.bad(BuildError::BadInput, &at);
            continue;
        }
        out.push(p);
    }
    out
}

fn read_uses(r: &mut Reader, batch: &Value, records: &BTreeMap<String, Rec>) -> Vec<Pair> {
    let mut out: Vec<Pair> = Vec::new();
    for (i, u) in r.list(batch.get("uses"), "/uses").iter().enumerate() {
        let at = entry("/uses", i);
        if !r.members(u, &["reply", "record"], &[], &at) {
            continue;
        }
        let x = member(u, "reply", &at).and_then(|(v, w)| known(r, v, &w, records));
        let y = member(u, "record", &at).and_then(|(v, w)| known(r, v, &w, records));
        if x.is_some() && x == y {
            r.bad(BuildError::BadInput, &format!("{at}/record"));
            continue;
        }
        let (Some(x), Some(y)) = (x, y) else {
            continue;
        };
        if out.contains(&(x.clone(), y.clone())) {
            r.bad(BuildError::BadInput, &at);
            continue;
        }
        out.push((x, y));
    }
    out
}

fn read_joint(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
) -> Vec<BTreeSet<String>> {
    let mut out = Vec::new();
    for (i, j) in r
        .list(batch.get("joint_uses"), "/joint_uses")
        .iter()
        .enumerate()
    {
        let at = entry("/joint_uses", i);
        if !r.members(j, &["seq", "records"], &[], &at) {
            continue;
        }
        if let Some((v, w)) = member(j, "seq", &at) {
            r.new_seq(v, &w);
        }
        let Some((listed, w)) = member(j, "records", &at) else {
            continue;
        };
        let mut group = BTreeSet::new();
        for (k, x) in r.list(Some(listed), &w).iter().enumerate() {
            let Some(got) = known(r, x, &entry(&w, k), records) else {
                continue;
            };
            if !group.insert(got) {
                r.bad(BuildError::BadInput, &entry(&w, k));
            }
        }
        if matches!(listed, Value::Array(items) if items.len() < 2) {
            r.bad(BuildError::BadInput, &w);
        }
        out.push(group);
    }
    out
}

/// A pair's state after a links run (section 7.4), in the order of the
/// contract's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LinkState {
    /// A confirming rule held.
    Confirmed,
    /// Every confirming candidate was overturned.
    Refused,
    /// No rule formed a candidate: the proposal stays.
    Proposed,
    /// The link was retired.
    Retired,
}

impl LinkState {
    /// The four, in the order of the contract's table.
    pub const ALL: [LinkState; 4] = [
        LinkState::Confirmed,
        LinkState::Refused,
        LinkState::Proposed,
        LinkState::Retired,
    ];

    /// The name the vectors write.
    pub fn name(self) -> &'static str {
        match self {
            LinkState::Confirmed => "confirmed",
            LinkState::Refused => "refused",
            LinkState::Proposed => "proposed",
            LinkState::Retired => "retired",
        }
    }
}

/// A pair the run decides, its state and the ids that decided it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkChange {
    /// The pair, lower id first.
    pub pair: [String; 2],
    /// Its state.
    pub state: LinkState,
    /// The rules that held, or the overturn conditions that refused every
    /// confirming candidate, sorted.
    pub by: Vec<String>,
}

/// The links set's run over the batch's facts.
pub fn links_run<'c>(c: &'c Compiled, f: &LinkFacts) -> Result<Run<'c>, DecideError> {
    run_over(c, &f.atoms)
}

fn link_state(r: &Run, held: &BTreeSet<Atom>, (a, b): &Pair) -> Result<LinkChange, DecideError> {
    let mut found: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for k in all(r) {
        if k.head.args() == [a.clone(), b.clone()] {
            found.entry(k.head.predicate()).or_default().push(k);
        }
    }
    let change = |state, by: BTreeSet<&String>| LinkChange {
        pair: [a.clone(), b.clone()],
        state,
        by: by.into_iter().cloned().collect(),
    };
    for (head, state) in [
        ("confirmed", LinkState::Confirmed),
        ("retired", LinkState::Retired),
    ] {
        if held.contains(&Atom::new([head, a, b])) {
            let rules = found
                .get(head)
                .into_iter()
                .flatten()
                .filter(|k| k.fate == Fate::Held)
                .map(|k| &k.rule)
                .collect();
            return Ok(change(state, rules));
        }
    }
    if found.contains_key("retired") {
        return Err(not_read(r, format!("retired({a}, {b}) left unheld")));
    }
    let tried = found
        .get("confirmed")
        .map(Vec::as_slice)
        .unwrap_or_default();
    if tried.iter().any(|k| k.fate != Fate::Overturned) {
        return Err(not_read(r, format!("confirmed({a}, {b}) left undecided")));
    }
    if tried.is_empty() {
        return Ok(change(LinkState::Proposed, BTreeSet::new()));
    }
    Ok(change(
        LinkState::Refused,
        tried.iter().flat_map(|k| &k.by).collect(),
    ))
}

/// What the run decides (section 7.3): each pair it decides, by pair, with
/// its state, read from its held atoms and its candidates' fates alone.
pub fn links_decision(f: &LinkFacts, r: &Run) -> Result<Vec<LinkChange>, DecideError> {
    let held = r.held();
    f.decided.iter().map(|p| link_state(r, &held, p)).collect()
}

/// Runs the links set over the batch's facts and reads its decision, with
/// the stamp of a run at the batch's seq in `period`.
pub fn links(
    c: &Compiled,
    f: &LinkFacts,
    period: Period,
) -> Result<Decision<Vec<LinkChange>>, DecideError> {
    let r = links_run(c, f)?;
    let value = links_decision(f, &r)?;
    Ok(decided(&r, f.read, period, value))
}
