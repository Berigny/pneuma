//! The evidence set's batch, facts, taint events and decision (contract,
//! section 4).

use std::collections::{BTreeMap, BTreeSet};

use pneuma_evidence::json::Value;
use pneuma_profile::{Period, Seq, DAY_SECS};
use pneuma_rules::{Atom, Compiled, Fate, Param, RuleSet, Run};

use crate::decision::{decided, not_read, one, run_over, Decision};
use crate::error::{BuildError, DecideError, Refused};
use crate::read::{entry, member, tainted, Reader, TaintFrom};

/// The most turns one copy group lists (section 4.1; reading 74).
pub const COPY_GROUP: usize = 128;

/// The kinds of record a batch names: a captured turn, and the three a
/// model writes through its write tools (design 6, "Write tools").
pub const KINDS: [&str; 4] = ["turn", "note", "decision", "supersession"];

/// The kinds a model writes.
pub const MODEL_KINDS: [&str; 3] = ["note", "decision", "supersession"];

/// A turn's capture paths (profile contract, section 2.1).
pub const PATHS: [&str; 6] = [
    "card",
    "display-hook",
    "hook-stop",
    "import",
    "paste",
    "transcript",
];

/// The paths of the person's copies, which are not the app's own capture
/// (design 5, "a copy").
pub const COPY_PATHS: [&str; 2] = ["import", "paste"];

const BATCH: [&str; 8] = [
    "read_seq", "records", "earlier", "uses", "copies", "counted", "taints", "cleared",
];
const RECORD: [&str; 6] = ["id", "seq", "kind", "verifies", "path", "session"];
/// A record's optional members by its kind (section 4.1): a turn's family,
/// a model's record's session and family, any other's path, session and
/// family. The family is the session's oldest known ancestor, given when it
/// is not the session itself (reading 90).
const TURN_OPTIONAL: [&str; 1] = ["family"];
const MODEL_OPTIONAL: [&str; 2] = ["session", "family"];
const OTHER_OPTIONAL: [&str; 3] = ["path", "session", "family"];

/// How a reply uses a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum How {
    /// It quotes the record.
    Quote,
    /// It names the record's id.
    Id,
}

impl How {
    /// Both, in the order the contract lists them.
    pub const ALL: [How; 2] = [How::Quote, How::Id];

    /// The name the set's rules and facts write.
    pub fn name(self) -> &'static str {
        match self {
            How::Quote => "quote",
            How::Id => "id",
        }
    }
}

/// The evidence set's tool kinds, its enum `tool`: the kinds a hook
/// reports a tool use by.
pub fn tool_kinds(rs: &RuleSet) -> Result<BTreeSet<String>, DecideError> {
    rs.enums()
        .get("tool")
        .cloned()
        .ok_or_else(|| DecideError::BadParam {
            set: rs.id().to_string(),
            param: "tool",
        })
}

/// The evidence set's taint sources: the tool kinds that bring outside
/// content, read by the plain code that writes taint (reason contract,
/// reading 46).
pub fn taint_sources(rs: &RuleSet) -> Result<BTreeSet<String>, DecideError> {
    match rs.params().get("taint_sources") {
        Some(Param::EnumList { enum_name, values }) if enum_name == "tool" => Ok(values.clone()),
        _ => Err(DecideError::BadParam {
            set: rs.id().to_string(),
            param: "taint_sources",
        }),
    }
}

/// The evidence set's day, `day_secs`: the day of "once per record per
/// day", which the state fold counts by the profile's `day_of`, so a set
/// whose day is not the profile's 86,400 seconds, or that names none, is
/// refused rather than read two ways (contract, reading 69).
pub fn day_secs(rs: &RuleSet) -> Result<i64, DecideError> {
    match rs.params().get("day_secs") {
        Some(Param::Integer(n)) if *n == DAY_SECS => Ok(*n),
        _ => Err(DecideError::BadParam {
            set: rs.id().to_string(),
            param: "day_secs",
        }),
    }
}

/// A tool use a hook reports: its session, its seq and its kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolUse {
    /// The session key.
    pub session: String,
    /// The seq of the use.
    pub seq: Seq,
    /// One of the evidence set's tool kinds.
    pub kind: String,
}

/// A taint event: the session is tainted from the seq on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taint {
    /// The session key.
    pub session: String,
    /// The seq it is tainted from.
    pub seq: Seq,
    /// The tool kind that brought outside content.
    pub source: String,
}

/// The taint events capture writes for tool uses (section 4.2): one for
/// each use whose kind is a taint source, for its session from its seq,
/// and none for any other kind. A kind that is not one of the set's tool
/// kinds is [`DecideError::UnknownTool`].
pub fn taint_events(rs: &RuleSet, tools: &[ToolUse]) -> Result<Vec<Taint>, DecideError> {
    let (kinds, sources) = (tool_kinds(rs)?, taint_sources(rs)?);
    let mut out = Vec::new();
    for t in tools {
        if !kinds.contains(&t.kind) {
            return Err(DecideError::UnknownTool {
                kind: t.kind.clone(),
            });
        }
        if sources.contains(&t.kind) {
            out.push(Taint {
                session: t.session.clone(),
                seq: t.seq,
                source: t.kind.clone(),
            });
        }
    }
    Ok(out)
}

struct Rec {
    seq: Option<u64>,
    kind: Option<String>,
    verifies: Option<bool>,
    path: Option<String>,
    session: Option<String>,
    family: Option<String>,
}

impl Rec {
    /// The key a use counts once per: its family when the batch gives one,
    /// else its session (reading 90).
    fn citing(&self) -> Option<&String> {
        self.family.as_ref().or(self.session.as_ref())
    }

    fn is_turn(&self) -> bool {
        self.kind.as_deref() == Some("turn")
    }

    /// A copy: the person's paste or import of a turn.
    fn is_copy(&self) -> bool {
        self.is_turn()
            && self
                .path
                .as_deref()
                .is_some_and(|p| COPY_PATHS.contains(&p))
    }

    /// A turn the app captured itself: by a hook, a transcript or a card.
    fn is_captured(&self) -> bool {
        self.is_turn() && !self.is_copy()
    }
}

type Use = (String, String, How);

/// An evidence batch, checked, and the facts the evidence set reads for it
/// (sections 4.1 and 4.2). Built only by [`EvidenceFacts::read`].
pub struct EvidenceFacts {
    read: Seq,
    records: BTreeMap<String, Rec>,
    own: BTreeSet<String>,
    uses: Vec<Use>,
    groups: Vec<Vec<String>>,
    atoms: Vec<Atom>,
}

impl EvidenceFacts {
    /// Reads a batch `{read_seq, records, earlier, uses, copies, counted,
    /// taints, cleared}`, a taint's source one of `tools`, the evidence
    /// set's tool kinds, `received` or `flag`; or refuses it with every
    /// problem, in reading order (section 2.3).
    pub fn read(batch: &Value, tools: &BTreeSet<String>) -> Result<EvidenceFacts, Refused> {
        let mut r = Reader::batch(batch, &BATCH)?;
        let read = r.read_seq(batch);
        let (records, own) = read_records(&mut r, batch);
        let uses = read_uses(&mut r, batch, &records, &own);
        let groups = read_copies(&mut r, batch, &records);
        let counted = read_counted(&mut r, batch, &records);
        let taints = r.taints(batch, tools);
        let cleared = read_cleared(&mut r, batch, &records);
        r.finish()?;
        let mut f = EvidenceFacts {
            read: Seq(read.unwrap_or_default()),
            records,
            own,
            uses,
            groups,
            atoms: Vec::new(),
        };
        f.atoms = f.facts(&counted, &taints, &cleared);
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

    fn seq_of(&self, id: &str) -> Option<u64> {
        self.records.get(id).and_then(|r| r.seq)
    }

    /// The copies a run decides: each ordered pair of two turns of a
    /// group, one of them the batch's own (section 4.2), in log order.
    fn pairs(&self, group: &[String]) -> Vec<(String, String)> {
        let mut out = BTreeSet::new();
        for o in group.iter().filter(|o| self.own.contains(*o)) {
            for v in group.iter().filter(|v| *v != o) {
                out.insert((o.clone(), v.clone()));
                out.insert((v.clone(), o.clone()));
            }
        }
        let mut out: Vec<(String, String)> = out.into_iter().collect();
        out.sort_by_key(|(a, b)| (self.seq_of(a), self.seq_of(b)));
        out
    }

    fn facts(
        &self,
        counted: &[(String, String)],
        taints: &[TaintFrom],
        cleared: &BTreeSet<String>,
    ) -> Vec<Atom> {
        let mut out = BTreeSet::new();
        for rid in cleared {
            out.insert(Atom::new(["taint_cleared", rid]));
        }
        let mut group_of: BTreeMap<&str, &[String]> = BTreeMap::new();
        for g in &self.groups {
            for rid in g {
                group_of.insert(rid, g);
            }
        }
        for (rid, rec) in &self.records {
            if rec
                .kind
                .as_deref()
                .is_some_and(|k| MODEL_KINDS.contains(&k))
            {
                out.insert(Atom::new(["model_written", rid]));
            }
            if rec.is_copy() {
                out.insert(Atom::new(["not_captured", rid]));
                let group = group_of.get(rid.as_str()).copied().unwrap_or_default();
                if !group
                    .iter()
                    .any(|v| self.records.get(v).is_some_and(Rec::is_captured))
                {
                    out.insert(Atom::new(["unmatched_paste", rid]));
                }
            }
            if tainted(rec.session.as_deref(), rec.seq, taints) {
                out.insert(Atom::new(["session_tainted", rid]));
            }
        }
        for (x, y, how) in &self.uses {
            let matched = if *how == How::Quote {
                "quote_match"
            } else {
                "id_match"
            };
            out.insert(Atom::new([matched, x, y]));
            if self.records.get(y).and_then(|r| r.verifies) == Some(true) {
                out.insert(Atom::new(["verified", y]));
            }
            let Some(reply) = self.records.get(x) else {
                continue;
            };
            // Once per citing session's family (reading 90).
            let Some(s) = reply.citing() else {
                continue;
            };
            let earlier = self.uses.iter().any(|(e, f, _)| {
                f == y
                    && e != x
                    && self.records.get(e).is_some_and(|k| {
                        k.is_captured() && k.citing() == Some(s) && k.seq < reply.seq
                    })
            });
            if earlier || counted.contains(&(y.clone(), s.clone())) {
                out.insert(Atom::new(["already_counted", y, x]));
            }
        }
        for g in &self.groups {
            // A third turn of w's path before w is one of the two earliest
            // of that path whenever the group holds one: the earliest, or
            // the next when the earliest is r.
            let mut firsts: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
            let mut by_seq: Vec<&String> = g.iter().collect();
            by_seq.sort_by_key(|v| self.seq_of(v));
            for v in by_seq {
                let path = self.records.get(v).and_then(|k| k.path.as_deref());
                let earliest = firsts.entry(path.unwrap_or_default()).or_default();
                if earliest.len() < 2 {
                    earliest.push(v);
                }
            }
            for (r, w) in self.pairs(g) {
                out.insert(Atom::new(["copy_match", &r, &w]));
                let path = |v: &str| self.records.get(v).and_then(|k| k.path.as_deref());
                if path(&r) == path(&w) {
                    out.insert(Atom::new(["same_path", &r, &w]));
                }
                let before = firsts.get(path(&w).unwrap_or_default()).is_some_and(|vs| {
                    vs.iter()
                        .any(|v| **v != r && **v != w && self.seq_of(v) < self.seq_of(&w))
                });
                if before {
                    out.insert(Atom::new(["repeat_path", &r, &w]));
                }
            }
        }
        out.into_iter().collect()
    }
}

fn read_records(r: &mut Reader, batch: &Value) -> (BTreeMap<String, Rec>, BTreeSet<String>) {
    let (mut records, mut own) = (BTreeMap::new(), BTreeSet::new());
    for list in ["records", "earlier"] {
        let at_list = format!("/{list}");
        for (i, rec) in r.list(batch.get(list), &at_list).iter().enumerate() {
            let at = entry(&at_list, i);
            let (required, optional): (&[&str], &[&str]) =
                match rec.get("kind").and_then(Value::as_str) {
                    Some("turn") => (&RECORD, &TURN_OPTIONAL),
                    Some(k) if MODEL_KINDS.contains(&k) => (&RECORD[..4], &MODEL_OPTIONAL),
                    _ => (&RECORD[..4], &OTHER_OPTIONAL),
                };
            if !r.members(rec, required, optional, &at) {
                continue;
            }
            let id = member(rec, "id", &at).and_then(|(v, w)| r.new_id(v, &w));
            let seq = member(rec, "seq", &at).and_then(|(v, w)| r.new_seq(v, &w));
            let kind = member(rec, "kind", &at).and_then(|(v, w)| r.one_of(v, &KINDS, &w));
            let verifies = member(rec, "verifies", &at).and_then(|(v, w)| r.flag(v, &w));
            let path = member(rec, "path", &at).and_then(|(v, w)| r.one_of(v, &PATHS, &w));
            let session = member(rec, "session", &at).and_then(|(v, w)| r.session_key(v, &w));
            let family = member(rec, "family", &at).and_then(|(v, w)| r.session_key(v, &w));
            if let Some(id) = id {
                if list == "records" {
                    own.insert(id.clone());
                }
                records.insert(
                    id,
                    Rec {
                        seq,
                        kind,
                        verifies,
                        path,
                        session,
                        family,
                    },
                );
            }
        }
    }
    (records, own)
}

/// A record of the batch, or of its own records when `of` is them.
fn known(r: &mut Reader, v: &Value, at: &str, of: &dyn Fn(&str) -> bool) -> Option<String> {
    let id = r.record_id(v, at)?;
    if !of(&id) {
        r.bad(BuildError::UnknownRecord, at);
        return None;
    }
    Some(id)
}

fn read_uses(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
    own: &BTreeSet<String>,
) -> Vec<Use> {
    let mut out: Vec<Use> = Vec::new();
    for (i, u) in r.list(batch.get("uses"), "/uses").iter().enumerate() {
        let at = entry("/uses", i);
        if !r.members(u, &["reply", "record", "how"], &[], &at) {
            continue;
        }
        let x = member(u, "reply", &at).and_then(|(v, w)| known(r, v, &w, &|k| own.contains(k)));
        let y = member(u, "record", &at)
            .and_then(|(v, w)| known(r, v, &w, &|k| records.contains_key(k)));
        let how = member(u, "how", &at)
            .and_then(|(v, w)| r.one_of(v, &["quote", "id"], &w))
            .map(|h| if h == "quote" { How::Quote } else { How::Id });
        if x.is_some() && x == y {
            r.bad(BuildError::BadInput, &format!("{at}/record"));
            continue;
        }
        let (Some(x), Some(y), Some(how)) = (x, y, how) else {
            continue;
        };
        let u = (x, y, how);
        if out.contains(&u) {
            r.bad(BuildError::BadInput, &at);
            continue;
        }
        out.push(u);
    }
    out
}

fn read_copies(r: &mut Reader, batch: &Value, records: &BTreeMap<String, Rec>) -> Vec<Vec<String>> {
    let (mut groups, mut grouped) = (Vec::new(), BTreeSet::new());
    for (i, g) in r.list(batch.get("copies"), "/copies").iter().enumerate() {
        let at = entry("/copies", i);
        let mut group = Vec::new();
        let listed = r.list(Some(g), &at);
        for (j, rid) in listed.iter().enumerate() {
            let w = entry(&at, j);
            let Some(got) = known(r, rid, &w, &|k| records.contains_key(k)) else {
                continue;
            };
            if !records.get(&got).is_some_and(Rec::is_turn) || !grouped.insert(got.clone()) {
                r.bad(BuildError::BadInput, &w);
                continue;
            }
            group.push(got);
        }
        if matches!(g, Value::Array(items) if !(2..=COPY_GROUP).contains(&items.len())) {
            r.bad(BuildError::BadInput, &at);
        }
        groups.push(group);
    }
    groups
}

fn read_counted(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (i, c) in r.list(batch.get("counted"), "/counted").iter().enumerate() {
        let at = entry("/counted", i);
        if !r.members(c, &["record", "session"], &[], &at) {
            continue;
        }
        let y = member(c, "record", &at)
            .and_then(|(v, w)| known(r, v, &w, &|k| records.contains_key(k)));
        let s = member(c, "session", &at).and_then(|(v, w)| r.session_key(v, &w));
        let (Some(y), Some(s)) = (y, s) else {
            continue;
        };
        if out.contains(&(y.clone(), s.clone())) {
            r.bad(BuildError::BadInput, &at);
            continue;
        }
        out.push((y, s));
    }
    out
}

/// The person's clearings of a record's taint, `{record, seq}` each, the
/// record one of the batch's (section 4.1).
fn read_cleared(
    r: &mut Reader,
    batch: &Value,
    records: &BTreeMap<String, Rec>,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (i, c) in r.list(batch.get("cleared"), "/cleared").iter().enumerate() {
        let at = entry("/cleared", i);
        if !r.members(c, &["record", "seq"], &[], &at) {
            continue;
        }
        let x = member(c, "record", &at)
            .and_then(|(v, w)| known(r, v, &w, &|k| records.contains_key(k)));
        if let Some((v, w)) = member(c, "seq", &at) {
            r.new_seq(v, &w);
        }
        if let Some(x) = x {
            out.insert(x);
        }
    }
    out
}

/// A use's or a copy's outcome (section 4.4), in the order of the
/// contract's Outcome table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Outcome {
    /// The conclusion held.
    Admitted,
    /// A rival outranked it.
    Outranked,
    /// An overturn condition refused it.
    Refused,
    /// The run formed no candidate: the used record does not verify.
    NotVerified,
}

impl Outcome {
    /// The four, in the order of the contract's table.
    pub const ALL: [Outcome; 4] = [
        Outcome::Admitted,
        Outcome::Outranked,
        Outcome::Refused,
        Outcome::NotVerified,
    ];

    /// The name the vectors write.
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Admitted => "admitted",
            Outcome::Outranked => "outranked",
            Outcome::Refused => "refused",
            Outcome::NotVerified => "not-verified",
        }
    }
}

/// A conclusion's outcome and the ids that decided it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// The outcome.
    pub state: Outcome,
    /// The overturn conditions or rules that decided it, sorted.
    pub by: Vec<String>,
}

/// A use and the outcome of each conclusion it can give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admission {
    /// The reply.
    pub reply: String,
    /// The record it uses.
    pub record: String,
    /// How.
    pub how: How,
    /// Its citation: a link item to the reply.
    pub citation: Judged,
    /// Its later citation: a link item to the used record.
    pub later_citation: Judged,
    /// A quote's constraint item to the used record; none for an id.
    pub quote_constraint: Option<Judged>,
}

/// A copy the run decides, and its witness's outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witnessed {
    /// The reply the copy witnesses.
    pub reply: String,
    /// The copy.
    pub copy: String,
    /// The witness's outcome.
    pub witness: Judged,
}

/// The items one record gains (section 4.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gains {
    /// The record.
    pub record: String,
    /// Link items.
    pub link: u64,
    /// Constraint items.
    pub constraint: u64,
    /// Adaptation items.
    pub adaptation: u64,
}

/// What an evidence run decides: each use, each copy, and the items each
/// record gains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admissions {
    /// Each use, in log order of its reply, then by record and how.
    pub uses: Vec<Admission>,
    /// Each copy the run decides, in log order.
    pub copies: Vec<Witnessed>,
    /// The items each record gains, by id.
    pub items: Vec<Gains>,
}

/// The evidence set's run over the batch's facts.
pub fn evidence_run<'c>(c: &'c Compiled, f: &EvidenceFacts) -> Result<Run<'c>, DecideError> {
    run_over(c, &f.atoms)
}

fn outcome(r: &Run, rule: &str, head: Atom) -> Result<Judged, DecideError> {
    let Some(k) = one(r, rule, &head)? else {
        return Ok(Judged {
            state: Outcome::NotVerified,
            by: Vec::new(),
        });
    };
    let state = match k.fate {
        Fate::Held => Outcome::Admitted,
        Fate::Outranked => Outcome::Outranked,
        Fate::Overturned => Outcome::Refused,
        fate => return Err(not_read(r, format!("{head} {fate}"))),
    };
    Ok(Judged {
        state,
        by: k.by.clone(),
    })
}

/// The items the held conclusions give each record (section 4.3): a
/// citation a link item to its reply, with a constraint item when it quotes; a
/// later citation a link item to the used record, with a adaptation item when
/// it quotes; a quote's constraint a constraint item to the used record; a witness a
/// constraint item to the reply it copies.
fn items_of(r: &Run) -> Vec<Gains> {
    let mut items: BTreeMap<String, [u64; 3]> = BTreeMap::new();
    for a in r.held() {
        let args = a.args();
        let quote = u64::from(args.get(2).is_some_and(|h| h == "quote"));
        let gained = match a.predicate() {
            "citation" => [1, quote, 0],
            "later_citation" => [1, 0, quote],
            "quote_constraint" | "witness" => [0, 1, 0],
            _ => continue,
        };
        let Some(to) = args.first() else {
            continue;
        };
        let entry = items.entry(to.clone()).or_default();
        for (n, g) in entry.iter_mut().zip(gained) {
            *n += g;
        }
    }
    items
        .into_iter()
        .map(|(record, [link, constraint, adaptation])| Gains {
            record,
            link,
            constraint,
            adaptation,
        })
        .collect()
}

/// What the run decides (section 4.3), read from its held atoms and its
/// candidates' fates alone.
pub fn evidence_decision(f: &EvidenceFacts, r: &Run) -> Result<Admissions, DecideError> {
    let mut order: Vec<&Use> = f.uses.iter().collect();
    order.sort_by_key(|(x, y, how)| (f.seq_of(x), y.clone(), *how));
    let mut uses = Vec::new();
    for (x, y, how) in order {
        let h = how.name();
        uses.push(Admission {
            reply: x.clone(),
            record: y.clone(),
            how: *how,
            citation: outcome(r, &format!("cite-by-{h}"), Atom::new(["citation", x, y, h]))?,
            later_citation: outcome(
                r,
                &format!("used-by-{h}"),
                Atom::new(["later_citation", y, x, h]),
            )?,
            quote_constraint: match how {
                How::Quote => Some(outcome(
                    r,
                    "quote-adds-constraint",
                    Atom::new(["quote_constraint", y, x]),
                )?),
                How::Id => None,
            },
        });
    }
    let mut copies = Vec::new();
    for g in &f.groups {
        for (reply, copy) in f.pairs(g) {
            let witness = outcome(r, "copy-witnesses", Atom::new(["witness", &reply, &copy]))?;
            copies.push(Witnessed {
                reply,
                copy,
                witness,
            });
        }
    }
    // The pairs come group by group; a run decides them in log order.
    copies.sort_by_key(|w| (f.seq_of(&w.reply), f.seq_of(&w.copy)));
    Ok(Admissions {
        uses,
        copies,
        items: items_of(r),
    })
}

/// Runs the evidence set over the batch's facts and reads its decision,
/// with the stamp of a run at the batch's seq in `period`.
pub fn admit(
    c: &Compiled,
    f: &EvidenceFacts,
    period: Period,
) -> Result<Decision<Admissions>, DecideError> {
    let r = evidence_run(c, f)?;
    let value = evidence_decision(f, &r)?;
    Ok(decided(&r, f.read, period, value))
}
