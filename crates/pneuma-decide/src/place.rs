//! The place set's batch, facts and decision (contract, section 3).

use std::collections::{BTreeMap, BTreeSet};

use pneuma_evidence::json::Value;
use pneuma_place::Category;
use pneuma_profile::{Period, Seq};
use pneuma_rules::{Atom, Compiled, Fate, Run};

use crate::decision::{decided, not_read, one, run_over, Decision};
use crate::error::{BuildError, DecideError, Refused};
use crate::read::{entry, is_open, member, place_of, Reader};

/// The most model claims one record takes, of any session and whatever
/// their state (section 3.1; reading 73).
pub const MODEL_CLAIMS: usize = 256;

const BATCH: [&str; 5] = ["read_seq", "open", "records", "claims", "retractions"];
const CLAIM: [&str; 6] = ["id", "seq", "source", "record", "address", "also"];

/// Who made a claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    /// The person, through the viewer.
    Person,
    /// A model, through the place tool.
    Model,
}

impl Source {
    /// Both, in the order the set names them.
    pub const ALL: [Source; 2] = [Source::Person, Source::Model];

    /// The name the set's facts write.
    pub fn name(self) -> &'static str {
        match self {
            Source::Person => "person",
            Source::Model => "model",
        }
    }
}

struct Rec {
    session: Option<String>,
    place: Option<String>,
    also: Vec<String>,
}

struct Claim {
    seq: Option<u64>,
    source: Option<Source>,
    record: Option<String>,
    address: Option<String>,
    also: Vec<String>,
    session: Option<String>,
}

/// A place batch, checked, and the facts the place set reads for it
/// (sections 3.1 and 3.2). Built only by [`PlaceFacts::read`], so every
/// value in it is in its form.
pub struct PlaceFacts {
    read: Seq,
    records: BTreeMap<String, Rec>,
    claims: BTreeMap<String, Claim>,
    atoms: Vec<Atom>,
}

impl PlaceFacts {
    /// Reads a batch `{read_seq, open, records, claims, retractions}`, or
    /// refuses it with every problem, in reading order (section 2.3).
    pub fn read(batch: &Value) -> Result<PlaceFacts, Refused> {
        let mut r = Reader::batch(batch, &BATCH)?;
        let read = r.read_seq(batch);
        let open = r.open(batch.get("open"), "/open");
        let records = read_records(&mut r, batch);
        let claims = read_claims(&mut r, batch, &records);
        let retractions = read_retractions(&mut r, batch, &claims);
        r.finish()?;
        let atoms = facts(&open, &records, &claims, &retractions);
        Ok(PlaceFacts {
            read: Seq(read.unwrap_or_default()),
            records,
            claims,
            atoms,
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
        if !r.members(rec, &["id", "default"], &["session"], &at) {
            continue;
        }
        let id = member(rec, "id", &at).and_then(|(v, w)| r.new_id(v, &w));
        let session = member(rec, "session", &at).and_then(|(v, w)| r.session_key(v, &w));
        let (mut place, mut also) = (None, Vec::new());
        if let Some((d, w)) = member(rec, "default", &at) {
            if r.members(d, &["place", "also"], &[], &w) {
                place = member(d, "place", &w).and_then(|(v, x)| r.place(v, &x));
                if let Some((v, x)) = member(d, "also", &w) {
                    also = r.entries(v, place.as_deref(), &x);
                }
            }
        }
        if let Some(id) = id {
            out.insert(
                id,
                Rec {
                    session,
                    place,
                    also,
                },
            );
        }
    }
    out
}

fn read_claims(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
) -> BTreeMap<String, Claim> {
    let mut out = BTreeMap::new();
    let mut by_model: BTreeMap<String, usize> = BTreeMap::new();
    for (i, c) in r.list(batch.get("claims"), "/claims").iter().enumerate() {
        let at = entry("/claims", i);
        let source = match c.get("source").and_then(Value::as_str) {
            Some("person") => Some(Source::Person),
            Some("model") => Some(Source::Model),
            _ => None,
        };
        let model = source == Some(Source::Model);
        let ok = match source {
            Some(Source::Model) => r.members(c, &[&CLAIM[..], &["session"]].concat(), &[], &at),
            Some(Source::Person) => r.members(c, &CLAIM, &[], &at),
            None => r.members(c, &CLAIM, &["session"], &at),
        };
        if !ok {
            continue;
        }
        let id = member(c, "id", &at).and_then(|(v, w)| r.new_id(v, &w));
        let seq = member(c, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
        if let (Some((_, w)), None) = (member(c, "source", &at), source) {
            r.bad(BuildError::BadInput, &w);
        }
        let record = member(c, "record", &at).and_then(|(v, w)| r.record_id(v, &w));
        if let Some(rid) = &record {
            if !records.contains_key(rid) {
                r.bad(BuildError::UnknownRecord, &format!("{at}/record"));
            } else if model {
                let n = by_model.entry(rid.clone()).or_default();
                *n += 1;
                if *n > MODEL_CLAIMS {
                    r.bad(BuildError::BadInput, &format!("{at}/record"));
                }
            }
        }
        let mut address = None;
        if let Some((v, w)) = member(c, "address", &at) {
            let listed = r.list(Some(v), &w);
            let got: Vec<Option<String>> = listed
                .iter()
                .enumerate()
                .map(|(j, a)| r.place(a, &entry(&w, j)))
                .collect();
            if listed.len() > 1 || (model && listed.is_empty()) {
                r.bad(BuildError::BadInput, &w);
            } else if let Some(first) = got.into_iter().next() {
                address = first;
            }
        }
        let also = member(c, "also", &at)
            .map(|(v, w)| r.entries(v, address.as_deref(), &w))
            .unwrap_or_default();
        let session = if model {
            member(c, "session", &at).and_then(|(v, w)| r.session_key(v, &w))
        } else {
            None
        };
        if let Some(id) = id {
            out.insert(
                id,
                Claim {
                    seq,
                    source,
                    record,
                    address,
                    also,
                    session,
                },
            );
        }
    }
    out
}

fn read_retractions(
    r: &mut Reader,
    batch: &Value,
    claims: &BTreeMap<String, Claim>,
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
        match claims.get(&of) {
            None => r.bad(BuildError::UnknownClaim, &format!("{at}/of")),
            Some(c) => {
                if let (Some(s), Some(made)) = (s, c.seq) {
                    if s < made {
                        r.bad(BuildError::RetractionBeforeClaim, &format!("{at}/seq"));
                    }
                }
            }
        }
        out.push(of);
    }
    out
}

fn atom<const N: usize>(parts: [&str; N]) -> Atom {
    Atom::new(parts)
}

/// The facts of section 3.2, sorted: the stored default places, every
/// claim and act, closed categories and another session's model claims,
/// log order between one source's claims and after an act, and
/// retractions.
fn facts(
    open: &BTreeSet<Category>,
    records: &BTreeMap<String, Rec>,
    claims: &BTreeMap<String, Claim>,
    retractions: &[String],
) -> Vec<Atom> {
    let mut out = BTreeSet::new();
    for (rid, rec) in records {
        if let Some(p) = &rec.place {
            out.insert(atom(["default_place", rid, p]));
        }
    }
    for (cid, c) in claims {
        let (Some(rid), Some(source)) = (&c.record, c.source) else {
            continue;
        };
        match (source, &c.address) {
            (Source::Model, Some(a)) => {
                out.insert(atom(["model_claim", rid, cid, a]));
                if records.get(rid).and_then(|r| r.session.as_ref()) != c.session.as_ref() {
                    out.insert(atom(["other_session", cid]));
                }
            }
            (Source::Person, Some(a)) => {
                out.insert(atom(["person_claim", rid, cid, a]));
            }
            _ => {
                out.insert(atom(["person_also", rid, cid]));
            }
        }
        let named = c.address.iter().chain(&c.also);
        if !named.filter_map(|a| place_of(a)).all(|a| is_open(a, open)) {
            out.insert(atom(["closed", cid]));
        }
    }
    for rid in records.keys() {
        let of = |source: Source, addressed: bool| -> Vec<(u64, String)> {
            claims
                .iter()
                .filter(|(_, c)| c.record.as_ref() == Some(rid) && c.source == Some(source))
                .filter(|(_, c)| !addressed || c.address.is_some())
                .filter_map(|(cid, c)| c.seq.map(|s| (s, cid.clone())))
                .collect()
        };
        for source in Source::ALL {
            for (e, c) in crate::read::later(&of(source, true)) {
                out.insert(atom(["later_claim", &e, &c]));
            }
        }
        for (e, c) in crate::read::later(&of(Source::Person, false)) {
            if claims.get(&e).is_some_and(|k| k.address.is_none()) {
                out.insert(atom(["later_also", &e, &c]));
            }
        }
    }
    for of in retractions {
        out.insert(atom(["retracted", of]));
    }
    out.into_iter().collect()
}

/// A claim's or an act's state as of the run's seq (section 3.4), in the
/// order of the contract's State table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum State {
    /// Its place or "also" entries are in force.
    InForce,
    /// A model's claim of the stored default address.
    SameAsDefault,
    /// Another claim outranks it.
    Outranked,
    /// Closed, or a model's claim from another session.
    Refused,
    /// A later claim or act of its source replaced it.
    Replaced,
    /// The person retracted it.
    Retracted,
}

impl State {
    /// The six, in the order of the contract's table.
    pub const ALL: [State; 6] = [
        State::InForce,
        State::SameAsDefault,
        State::Outranked,
        State::Refused,
        State::Replaced,
        State::Retracted,
    ];

    /// The name the vectors write.
    pub fn name(self) -> &'static str {
        match self {
            State::InForce => "in_force",
            State::SameAsDefault => "same_as_default",
            State::Outranked => "outranked",
            State::Refused => "refused",
            State::Replaced => "replaced",
            State::Retracted => "retracted",
        }
    }
}

/// A record's place in force and its "also" entries (section 3.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InForce {
    /// The record.
    pub record: String,
    /// The place in force.
    pub place: String,
    /// Whose it is: `default`, `person` or `model`.
    pub source: String,
    /// The claim whose address it is, or the record's own id for its
    /// stored default.
    pub claim: String,
    /// The "also" entries in force, in category order.
    pub also: Vec<String>,
    /// Whose act set them.
    pub also_source: String,
    /// The act that set them, or the record's own id.
    pub also_act: String,
}

/// A claim's or an act's state, with the ids that decided it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimState {
    /// The claim or act.
    pub claim: String,
    /// Its state.
    pub state: State,
    /// The overturn conditions or rules that decided it, sorted.
    pub by: Vec<String>,
}

/// What a place run decides: each record's place in force, by id, and
/// each claim's state, in log order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    /// Each record, by id.
    pub records: Vec<InForce>,
    /// Each claim and act, in log order.
    pub claims: Vec<ClaimState>,
}

/// The place set's run over the batch's facts.
pub fn place_run<'c>(c: &'c Compiled, f: &PlaceFacts) -> Result<Run<'c>, DecideError> {
    run_over(c, &f.atoms)
}

/// What the run decides (section 3.3), read from its held atoms and its
/// candidates' fates alone.
pub fn place_decision(f: &PlaceFacts, r: &Run) -> Result<Places, DecideError> {
    let held = r.held();
    let mut records = Vec::new();
    for (rid, rec) in &f.records {
        let mine = |p: &str| -> Vec<&Atom> {
            held.iter()
                .filter(|a| a.predicate() == p && a.args().first() == Some(rid))
                .collect()
        };
        let (places, alsos) = (mine("place"), mine("also"));
        let ([place], [also]) = (places.as_slice(), alsos.as_slice()) else {
            return Err(not_read(
                r,
                format!(
                    "{rid}: {} places and {} acts in force",
                    places.len(),
                    alsos.len()
                ),
            ));
        };
        let [_, address, source, claim] = place.args() else {
            return Err(not_read(r, format!("{place} is no place")));
        };
        let [_, act, also_source] = also.args() else {
            return Err(not_read(r, format!("{also} is no act")));
        };
        let mut entries = if act == rid {
            rec.also.clone()
        } else {
            f.claims
                .get(act)
                .map(|c| c.also.clone())
                .unwrap_or_default()
        };
        entries.sort_by_key(|a| place_of(a));
        records.push(InForce {
            record: rid.clone(),
            place: address.clone(),
            source: source.clone(),
            claim: claim.clone(),
            also: entries,
            also_source: also_source.clone(),
            also_act: act.clone(),
        });
    }
    let mut order: Vec<(&u64, &String, &Claim)> = f
        .claims
        .iter()
        .filter_map(|(cid, c)| c.seq.as_ref().map(|s| (s, cid, c)))
        .collect();
    order.sort_by_key(|(s, _, _)| **s);
    let mut claims = Vec::new();
    for (_, cid, c) in order {
        let (Some(rid), Some(source)) = (&c.record, c.source) else {
            continue;
        };
        let (rule, head) = match &c.address {
            None => ("also-by-person", atom(["also", rid, cid, "person"])),
            Some(a) => (
                if source == Source::Person {
                    "by-person"
                } else {
                    "by-model"
                },
                atom(["place", rid, a, source.name(), cid]),
            ),
        };
        let Some(k) = one(r, rule, &head)? else {
            return Err(not_read(
                r,
                format!("{rule} formed no candidate for {head}"),
            ));
        };
        let named = |id: &str| k.by.iter().any(|b| b == id);
        let state = match k.fate {
            Fate::Held => State::InForce,
            Fate::Outranked => State::Outranked,
            Fate::Overturned if named("closed") || named("other-session") => State::Refused,
            Fate::Overturned if named("retracted") => State::Retracted,
            Fate::Overturned if named("replaced") => State::Replaced,
            Fate::Overturned if named("same-as-default") => State::SameAsDefault,
            fate => return Err(not_read(r, format!("{head} {fate} by {:?}", k.by))),
        };
        claims.push(ClaimState {
            claim: cid.clone(),
            state,
            by: k.by.clone(),
        });
    }
    Ok(Places { records, claims })
}

/// Runs the place set over the batch's facts and reads its decision, with
/// the stamp of a run at the batch's seq in `period`, that seq's period.
pub fn place_in_force(
    c: &Compiled,
    f: &PlaceFacts,
    period: Period,
) -> Result<Decision<Places>, DecideError> {
    let r = place_run(c, f)?;
    let value = place_decision(f, &r)?;
    Ok(decided(&r, f.read, period, value))
}
