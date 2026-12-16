//! The checker and its fifteen lints (`docs/contracts/reason.md`, section
//! 2). Each function below names the step of the Python reference
//! (`tools/ref/reason.py`, `check`) it matches.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::parts::PartId;
use crate::set::{Atom, Conflict, ConflictForm, Origin, RuleKind, RuleSet};
use crate::syntax::is_var;

/// A lint of the checker (section 2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lint {
    /// A predicate used but not declared, or a body atom nothing produces.
    UnknownPredicate,
    /// A predicate both concluded by rules and given as a fact.
    DerivedAndGiven,
    /// Rules that depend on each other in a loop (design section 9).
    Loop,
    /// Two rules, overturn conditions or conflicts with one id, or one
    /// outranking pair declared twice.
    DuplicateId,
    /// An unknown id in `targets`, `higher` or `lower`.
    UnknownRule,
    /// An outranking cycle.
    OutrankingCycle,
    /// An overturn condition targeting a fixed rule.
    OverturnOnFixed,
    /// A head variable absent from the body.
    HeadVarUnbound,
    /// A counted conclusion that rests on no checked fact (design section
    /// 9): its facts are all inferred or reported.
    InferredOnlyCounted,
    /// An overturn condition reading what a model can write (design
    /// section 9).
    OverturnReadsModelWritable,
    /// A conflict between predicates the stages cannot place together.
    ConflictAcrossStages,
    /// Conflicting default rules with no outranking, unless the conflict
    /// says `may_be_undecided`.
    UnrankedConflict,
    /// A claim's status read by a rule whose head is not a request, or a
    /// conflict joining a request to a predicate that is not one (reading
    /// 69).
    StatusOutsideRequest,
    /// A status built-in reading a stage not earlier than its rule's
    /// (reading 70).
    StatusNotEarlier,
    /// An overturn condition reading a claim's status (reading 69).
    OverturnReadsStatus,
}

impl Lint {
    /// Every lint, in the contract's order: [`check`] sorts by it, and
    /// [`check_without`] leaves one out.
    pub const ALL: [Lint; 15] = [
        Lint::UnknownPredicate,
        Lint::DerivedAndGiven,
        Lint::Loop,
        Lint::DuplicateId,
        Lint::UnknownRule,
        Lint::OutrankingCycle,
        Lint::OverturnOnFixed,
        Lint::HeadVarUnbound,
        Lint::InferredOnlyCounted,
        Lint::OverturnReadsModelWritable,
        Lint::ConflictAcrossStages,
        Lint::UnrankedConflict,
        Lint::StatusOutsideRequest,
        Lint::StatusNotEarlier,
        Lint::OverturnReadsStatus,
    ];

    /// The lint's kebab-case spelling.
    pub fn code(self) -> &'static str {
        match self {
            Lint::UnknownPredicate => "unknown-predicate",
            Lint::DerivedAndGiven => "derived-and-given",
            Lint::Loop => "loop",
            Lint::DuplicateId => "duplicate-id",
            Lint::UnknownRule => "unknown-rule",
            Lint::OutrankingCycle => "outranking-cycle",
            Lint::OverturnOnFixed => "overturn-on-fixed",
            Lint::HeadVarUnbound => "head-var-unbound",
            Lint::InferredOnlyCounted => "inferred-only-counted",
            Lint::OverturnReadsModelWritable => "overturn-reads-model-writable",
            Lint::ConflictAcrossStages => "conflict-across-stages",
            Lint::UnrankedConflict => "unranked-conflict",
            Lint::StatusOutsideRequest => "status-outside-request",
            Lint::StatusNotEarlier => "status-not-earlier",
            Lint::OverturnReadsStatus => "overturn-reads-status",
        }
    }
}

impl fmt::Display for Lint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// What a finding names: a part of the set, or a predicate.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Subject {
    /// A rule, overturn condition, conflict or outranking pair.
    Part(PartId),
    /// A predicate, by name.
    Predicate(String),
}

impl fmt::Display for Subject {
    /// `rule:<id>`, `overturn:<id>`, `conflict:<id>`,
    /// `outranks:<higher>><lower>` or `predicate:<name>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Subject::Part(part) => part.fmt(f),
            Subject::Predicate(name) => write!(f, "predicate:{name}"),
        }
    }
}

/// One finding: a lint and the part it names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Finding {
    /// The lint.
    pub lint: Lint,
    /// The part, or predicate, it names.
    pub part: Subject,
}

impl Ord for Finding {
    /// By the lint's place in [`Lint::ALL`], then by the part as written.
    fn cmp(&self, other: &Finding) -> std::cmp::Ordering {
        (self.lint, self.part.to_string()).cmp(&(other.lint, other.part.to_string()))
    }
}

impl PartialOrd for Finding {
    fn partial_cmp(&self, other: &Finding) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.lint, self.part)
    }
}

/// Every finding, each once, sorted by the lint's place in [`Lint::ALL`] and
/// then by part. An empty list accepts the set.
pub fn check(rs: &RuleSet) -> Vec<Finding> {
    run(rs, None)
}

/// [`check`] with one lint left out, as if every part passed it: the
/// removal seam, so a test can show each lint decides some case. Never use
/// it to accept a set.
pub fn check_without(rs: &RuleSet, lint: Lint) -> Vec<Finding> {
    run(rs, Some(lint))
}

/// Directed edges between predicates: source to targets.
pub(crate) type Graph = BTreeMap<String, BTreeSet<String>>;

/// The predicates an atom reads: none for a comparison, every predicate of
/// every conflict with the named id for a built-in, and its claim's
/// predicate for a status built-in (`_sources`).
fn sources<'a>(atom: &'a Atom, conflicts: &'a [Conflict]) -> Vec<&'a str> {
    if atom.is_comparison() {
        return Vec::new();
    }
    if let Some((_, claim)) = atom.status() {
        return vec![claim];
    }
    match atom.undecided_conflict() {
        Some(id) => conflicts
            .iter()
            .filter(|c| c.id == id)
            .flat_map(Conflict::predicates)
            .collect(),
        None => vec![atom.predicate()],
    }
}

/// The dependency graph as edges from each source predicate to the
/// predicates whose rules, or the overturn conditions on them, read it,
/// status built-ins' edges included (`_graph`): the graph the stages are
/// computed over.
pub(crate) fn dependency_graph(rs: &RuleSet) -> Graph {
    graph(rs, true)
}

/// The dependency graph, with or without the edges of status built-ins,
/// which `status-not-earlier` judges in place of `loop` and
/// `conflict-across-stages` (reading 70).
fn graph(rs: &RuleSet, status: bool) -> Graph {
    let mut edges = Graph::new();
    let mut read = |body: &BTreeSet<Atom>, target: &str| {
        for atom in body {
            if !status && atom.status().is_some() {
                continue;
            }
            for source in sources(atom, &rs.conflicts) {
                edges
                    .entry(source.to_string())
                    .or_default()
                    .insert(target.to_string());
            }
        }
    };
    for r in &rs.rules {
        read(&r.body, r.head.predicate());
    }
    for o in &rs.overturns {
        for r in rs.rules.iter().filter(|r| o.targets.contains(&r.id)) {
            read(&o.body, r.head.predicate());
        }
    }
    edges
}

/// The nodes reachable from a start along no edge or more, the start
/// included (`_reach`).
fn reach(edges: &Graph, start: String) -> BTreeSet<String> {
    let mut stack = vec![start.clone()];
    let mut seen = BTreeSet::from([start]);
    while let Some(node) = stack.pop() {
        for next in edges.get(&node).into_iter().flatten() {
            if seen.insert(next.clone()) {
                stack.push(next.clone());
            }
        }
    }
    seen
}

/// The nodes that reach themselves along one edge or more (`_on_cycles`).
fn on_cycles(edges: &Graph) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for start in edges.keys() {
        let mut seen = BTreeSet::new();
        let mut stack: Vec<&String> = edges[start].iter().collect();
        while let Some(node) = stack.pop() {
            if node == start {
                out.insert(start.clone());
                break;
            }
            if seen.insert(node) {
                stack.extend(edges.get(node).into_iter().flatten());
            }
        }
    }
    out
}

/// The declared outranking pairs and their transitive completion, computed
/// once (`completion`).
pub(crate) fn completion<'a>(
    pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> BTreeSet<(String, String)> {
    let mut gt: BTreeSet<(String, String)> = pairs
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    loop {
        let mut added = Vec::new();
        for (a, b) in &gt {
            for (c, d) in gt.range((b.clone(), String::new())..) {
                if c != b {
                    break;
                }
                let pair = (a.clone(), d.clone());
                if !gt.contains(&pair) {
                    added.push(pair);
                }
            }
        }
        if added.is_empty() {
            return gt;
        }
        gt.extend(added);
    }
}

/// One argument of a head up to renaming its variables (`_alpha`).
#[derive(PartialEq, Eq)]
enum Alpha<'a> {
    /// A variable, by the position of its first use.
    Var(usize),
    /// A constant.
    Const(&'a str),
}

/// A head up to renaming its variables.
fn alpha(head: &Atom) -> (&str, Vec<Alpha<'_>>) {
    let mut first: BTreeMap<&str, usize> = BTreeMap::new();
    let args = head
        .args()
        .iter()
        .enumerate()
        .map(|(i, a)| {
            if is_var(a) {
                Alpha::Var(*first.entry(a.as_str()).or_insert(i))
            } else {
                Alpha::Const(a.as_str())
            }
        })
        .collect();
    (head.predicate(), args)
}

/// A head's argument at a key position.
fn arg(h: &Atom, k: u64) -> Option<&String> {
    usize::try_from(k).ok().and_then(|k| h.args().get(k))
}

/// Whether two head patterns can give atoms that conflict under a conflict
/// (`_may_conflict`).
fn may_conflict(c: &Conflict, h1: &Atom, h2: &Atom) -> bool {
    let differ = |x: Option<&String>, y: Option<&String>| match (x, y) {
        (Some(x), Some(y)) => !is_var(x) && !is_var(y) && x != y,
        _ => false,
    };
    match &c.form {
        ConflictForm::Functional { predicate, key } => {
            if h1.predicate() != predicate || h2.predicate() != predicate {
                return false;
            }
            if key.iter().any(|&k| differ(arg(h1, k), arg(h2, k))) {
                return false;
            }
            (0..h1.args().len()).any(|j| {
                let free = !key
                    .iter()
                    .any(|&k| usize::try_from(k).is_ok_and(|k| k == j));
                let same_constant = matches!(
                    (h1.args().get(j), h2.args().get(j)),
                    (Some(x), Some(y)) if !is_var(x) && !is_var(y) && x == y
                );
                free && !same_constant
            })
        }
        ConflictForm::Pair { a, b, key_a, key_b } => {
            let (x, y) = if h1.predicate() == a && h2.predicate() == b {
                (h1, h2)
            } else if h1.predicate() == b && h2.predicate() == a {
                (h2, h1)
            } else {
                return false;
            };
            !key_a
                .iter()
                .zip(key_b)
                .any(|(&i, &j)| differ(arg(x, i), arg(y, j)))
        }
    }
}

fn run(rs: &RuleSet, without: Option<Lint>) -> Vec<Finding> {
    let mut found: BTreeSet<Finding> = BTreeSet::new();
    let mut add = |lint: Lint, part: Subject| {
        if Some(lint) != without {
            found.insert(Finding { lint, part });
        }
    };
    let rule = |id: &str| Subject::Part(PartId::Rule(id.to_string()));
    let overturn = |id: &str| Subject::Part(PartId::Overturn(id.to_string()));
    let conflict = |id: &str| Subject::Part(PartId::Conflict(id.to_string()));
    let pair = |h: &str, l: &str| {
        Subject::Part(PartId::Outranks {
            higher: h.to_string(),
            lower: l.to_string(),
        })
    };

    let preds = &rs.predicates;
    let rule_ids: BTreeSet<&str> = rs.rules.iter().map(|r| r.id.as_str()).collect();
    let conflict_ids: BTreeSet<&str> = rs.conflicts.iter().map(|c| c.id.as_str()).collect();
    let mut concluded: BTreeMap<&str, Vec<&crate::set::Rule>> = BTreeMap::new();
    for r in &rs.rules {
        concluded.entry(r.head.predicate()).or_default().push(r);
    }
    let given = |name: &str| preds.get(name).is_some_and(|p| p.origin.is_given());
    let named: BTreeSet<&str> = rs.conflicts.iter().flat_map(Conflict::predicates).collect();
    let readable = |atom: &Atom| match (atom.undecided_conflict(), atom.status()) {
        (Some(id), _) => conflict_ids.contains(id),
        // A registered claim: concluded by rules and named by a conflict.
        (_, Some((_, claim))) => {
            preds.contains_key(claim)
                && !given(claim)
                && concluded.contains_key(claim)
                && named.contains(claim)
        }
        (None, None) => {
            preds.contains_key(atom.predicate())
                && (given(atom.predicate()) || concluded.contains_key(atom.predicate()))
        }
    };
    let unreadable =
        |body: &BTreeSet<Atom>| body.iter().any(|a| !a.is_comparison() && !readable(a));

    // unknown-predicate
    for r in &rs.rules {
        if !preds.contains_key(r.head.predicate()) || unreadable(&r.body) {
            add(Lint::UnknownPredicate, rule(&r.id));
        }
    }
    for o in &rs.overturns {
        if unreadable(&o.body) {
            add(Lint::UnknownPredicate, overturn(&o.id));
        }
    }
    for c in &rs.conflicts {
        if c.predicates().iter().any(|p| !preds.contains_key(*p)) {
            add(Lint::UnknownPredicate, conflict(&c.id));
        }
    }

    // derived-and-given
    for r in &rs.rules {
        if given(r.head.predicate()) {
            add(
                Lint::DerivedAndGiven,
                Subject::Predicate(r.head.predicate().to_string()),
            );
        }
    }

    // loop
    let edges = graph(rs, false);
    for name in on_cycles(&edges) {
        add(Lint::Loop, Subject::Predicate(name));
    }

    // duplicate-id: one space of ids for rules, overturn conditions and
    // conflicts; and one outranking pair declared twice.
    let mut holders: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
    let ids = rs
        .rules
        .iter()
        .map(|r| ("rule", r.id.as_str()))
        .chain(rs.overturns.iter().map(|o| ("overturn", o.id.as_str())))
        .chain(rs.conflicts.iter().map(|c| ("conflict", c.id.as_str())));
    for (kind, id) in ids {
        let entry = holders.entry(id).or_default();
        entry.0 += 1;
        entry.1.insert(kind);
    }
    for (id, (count, kinds)) in &holders {
        if *count > 1 {
            for kind in kinds {
                add(
                    Lint::DuplicateId,
                    match *kind {
                        "rule" => rule(id),
                        "overturn" => overturn(id),
                        _ => conflict(id),
                    },
                );
            }
        }
    }
    let mut pair_counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for p in &rs.outranks {
        *pair_counts.entry((&p.higher, &p.lower)).or_default() += 1;
    }
    for ((h, l), count) in &pair_counts {
        if *count > 1 {
            add(Lint::DuplicateId, pair(h, l));
        }
    }

    // unknown-rule
    for o in &rs.overturns {
        if o.targets.iter().any(|t| !rule_ids.contains(t.as_str())) {
            add(Lint::UnknownRule, overturn(&o.id));
        }
    }
    for p in &rs.outranks {
        if !rule_ids.contains(p.higher.as_str()) || !rule_ids.contains(p.lower.as_str()) {
            add(Lint::UnknownRule, pair(&p.higher, &p.lower));
        }
    }

    // outranking-cycle
    let gt = completion(
        rs.outranks
            .iter()
            .filter(|p| rule_ids.contains(p.higher.as_str()) && rule_ids.contains(p.lower.as_str()))
            .map(|p| (p.higher.as_str(), p.lower.as_str())),
    );
    for (a, b) in &gt {
        if a == b {
            add(Lint::OutrankingCycle, rule(a));
        }
    }

    // overturn-on-fixed
    let fixed: BTreeSet<&str> = rs
        .rules
        .iter()
        .filter(|r| r.kind == RuleKind::Fixed)
        .map(|r| r.id.as_str())
        .collect();
    for o in &rs.overturns {
        if o.targets.iter().any(|t| fixed.contains(t.as_str())) {
            add(Lint::OverturnOnFixed, overturn(&o.id));
        }
    }

    // head-var-unbound
    for r in &rs.rules {
        let bound: BTreeSet<&str> = r
            .body
            .iter()
            .filter(|a| !a.is_comparison())
            .flat_map(Atom::variables)
            .collect();
        if r.head.variables().any(|v| !bound.contains(v)) {
            add(Lint::HeadVarUnbound, rule(&r.id));
        }
    }

    // inferred-only-counted: what rests on checked facts, a least fixpoint.
    // A reported fact is inferred here (reading 73): it keys and links, and
    // never admits a counted conclusion alone.
    let mut checked: BTreeSet<&str> = preds
        .values()
        .filter(|p| p.origin == crate::set::Origin::Checked)
        .map(|p| p.name.as_str())
        .collect();
    let rests = |atom: &Atom, checked: &BTreeSet<&str>| {
        if atom.is_test() {
            return false;
        }
        match atom.undecided_conflict() {
            Some(id) => {
                let named: Vec<&Conflict> = rs.conflicts.iter().filter(|c| c.id == id).collect();
                !named.is_empty()
                    && named
                        .iter()
                        .flat_map(|c| c.predicates())
                        .all(|p| checked.contains(p))
            }
            None => checked.contains(atom.predicate()),
        }
    };
    // Each pass that grows the set adds a name, so a pass per concluded
    // predicate reaches the fixpoint; the bound keeps every pass finite.
    for _ in 0..concluded.len() {
        let mut grown = false;
        for (name, rules) in &concluded {
            if checked.contains(name) || given(name) {
                continue;
            }
            if rules
                .iter()
                .all(|r| r.body.iter().any(|a| rests(a, &checked)))
            {
                checked.insert(name);
                grown = true;
            }
        }
        if !grown {
            break;
        }
    }
    for r in &rs.rules {
        let counted = preds.get(r.head.predicate()).is_some_and(|p| p.counted);
        if counted && !r.body.iter().any(|a| rests(a, &checked)) {
            add(Lint::InferredOnlyCounted, rule(&r.id));
        }
    }

    // overturn-reads-model-writable: what a model can write, a least
    // fixpoint.
    let mut writable: BTreeSet<&str> = preds
        .values()
        .filter(|p| p.origin.is_given() && p.model_writable)
        .map(|p| p.name.as_str())
        .collect();
    let written = |atom: &Atom, writable: &BTreeSet<&str>| {
        sources(atom, &rs.conflicts)
            .iter()
            .any(|p| writable.contains(p))
    };
    // A derived predicate joins the set through a rule's body or through a
    // conflict with a predicate in the set: a model's fact can then block
    // one of its atoms and so let another be held. Each pass that grows the
    // set adds a name, concluded or named by a conflict, so a pass per such
    // name reaches the fixpoint; the bound keeps every pass finite.
    let names = concluded.len()
        + rs.conflicts
            .iter()
            .map(|c| c.predicates().len())
            .sum::<usize>();
    for _ in 0..names {
        let mut grown = false;
        for (name, rules) in &concluded {
            if writable.contains(name) || given(name) {
                continue;
            }
            if rules
                .iter()
                .any(|r| r.body.iter().any(|a| written(a, &writable)))
            {
                writable.insert(name);
                grown = true;
            }
        }
        for c in &rs.conflicts {
            let ps = c.predicates();
            if ps.iter().any(|p| writable.contains(p)) {
                for p in ps {
                    if !writable.contains(p) && !given(p) {
                        writable.insert(p);
                        grown = true;
                    }
                }
            }
        }
        if !grown {
            break;
        }
    }
    for o in &rs.overturns {
        if o.body.iter().any(|a| written(a, &writable)) {
            add(Lint::OverturnReadsModelWritable, overturn(&o.id));
        }
    }

    // conflict-across-stages: predicates a chain of conflicts joins form one
    // node; a conflict whose node lies on a cycle cannot be placed.
    let mut classes = Classes::default();
    for c in &rs.conflicts {
        let ps = c.predicates();
        if let (Some(first), Some(last)) = (ps.first(), ps.last()) {
            classes.join(first, last);
        }
    }
    let mut quotient = Graph::new();
    for (source, targets) in &edges {
        for target in targets {
            let from = classes.find(source);
            let to = classes.find(target);
            quotient.entry(from).or_default().insert(to);
        }
    }
    let looping = on_cycles(&quotient);
    for c in &rs.conflicts {
        let ps = c.predicates();
        let on_given = ps.iter().any(|p| given(p));
        let looped = ps
            .first()
            .is_some_and(|p| looping.contains(&classes.find(p)));
        if on_given || looped {
            add(Lint::ConflictAcrossStages, conflict(&c.id));
        }
    }

    // unranked-conflict
    for c in &rs.conflicts {
        let ps = c.predicates();
        if c.may_be_undecided || ps.iter().any(|p| !preds.contains_key(*p)) {
            continue;
        }
        let members: Vec<&crate::set::Rule> = rs
            .rules
            .iter()
            .filter(|r| r.kind == RuleKind::Default && ps.contains(&r.head.predicate()))
            .collect();
        let team = |r: &crate::set::Rule| -> Vec<&crate::set::Rule> {
            let shape = alpha(&r.head);
            members
                .iter()
                .copied()
                .filter(|s| alpha(&s.head) == shape)
                .collect()
        };
        let outranks = |x: &str, y: &str| gt.contains(&(x.to_string(), y.to_string()));
        let beats = |t: &[&crate::set::Rule], u: &[&crate::set::Rule]| {
            u.iter().all(|y| t.iter().any(|x| outranks(&x.id, &y.id)))
        };
        for (i, r2) in members.iter().enumerate() {
            for r1 in &members[..i] {
                if r1.id == r2.id || !may_conflict(c, &r1.head, &r2.head) {
                    continue;
                }
                if outranks(&r1.id, &r2.id) || outranks(&r2.id, &r1.id) {
                    continue;
                }
                let (t1, t2) = (team(r1), team(r2));
                if beats(&t1, &t2) || beats(&t2, &t1) {
                    continue;
                }
                add(Lint::UnrankedConflict, conflict(&c.id));
            }
        }
    }

    // status-outside-request: a claim's status, read directly, through a
    // request or through the undecided built-in of a conflict over
    // requests, concludes only requests; and a conflict joins requests only
    // to requests, so a request can neither block nor outrank a claim.
    let request = |name: &str| preds.get(name).is_some_and(|p| p.origin == Origin::Request);
    let reads_status = |atom: &Atom| {
        atom.status().is_some() || sources(atom, &rs.conflicts).into_iter().any(&request)
    };
    for r in &rs.rules {
        if !request(r.head.predicate()) && r.body.iter().any(&reads_status) {
            add(Lint::StatusOutsideRequest, rule(&r.id));
        }
    }
    for c in &rs.conflicts {
        let ps = c.predicates();
        if ps.iter().any(|p| request(p)) && ps.iter().any(|p| !request(p)) {
            add(Lint::StatusOutsideRequest, conflict(&c.id));
        }
    }

    // status-not-earlier: a status built-in reads a stage before its rule's,
    // so the claim's class must not be the head's, nor one the head's class
    // reaches through every edge, a status built-in's included.
    let mut quotient_all = Graph::new();
    for (source, targets) in &dependency_graph(rs) {
        for target in targets {
            quotient_all
                .entry(classes.find(source))
                .or_default()
                .insert(classes.find(target));
        }
    }
    for r in &rs.rules {
        let after = reach(&quotient_all, classes.find(r.head.predicate()));
        let late = r
            .body
            .iter()
            .filter_map(Atom::status)
            .any(|(_, claim)| after.contains(&classes.find(claim)));
        if late {
            add(Lint::StatusNotEarlier, rule(&r.id));
        }
    }

    // overturn-reads-status: an overturn condition reads no claim's status,
    // directly or through a request.
    for o in &rs.overturns {
        if o.body.iter().any(&reads_status) {
            add(Lint::OverturnReadsStatus, overturn(&o.id));
        }
    }

    found.into_iter().collect()
}

/// Union-find over predicate names, as the reference's `parent` map: a
/// name with no parent is its own class's root.
#[derive(Default)]
pub(crate) struct Classes {
    parent: BTreeMap<String, String>,
}

impl Classes {
    /// The root of a name's class. A join never links a root to itself, so
    /// every walk ends, in at most one step per name joined.
    pub(crate) fn find(&self, x: &str) -> String {
        let mut root = x;
        for _ in 0..=self.parent.len() {
            match self.parent.get(root) {
                Some(parent) => root = parent,
                None => break,
            }
        }
        root.to_string()
    }

    pub(crate) fn join(&mut self, a: &str, b: &str) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.parent.insert(ra, rb);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_is_transitive() {
        let gt = completion([("a", "b"), ("b", "c"), ("c", "d")]);
        let want: BTreeSet<(String, String)> = [
            ("a", "b"),
            ("b", "c"),
            ("c", "d"),
            ("a", "c"),
            ("b", "d"),
            ("a", "d"),
        ]
        .into_iter()
        .map(|(x, y)| (x.to_string(), y.to_string()))
        .collect();
        assert_eq!(gt, want);
        let cycle = completion([("a", "b"), ("b", "a")]);
        assert!(
            cycle.contains(&("a".into(), "a".into())) && cycle.contains(&("b".into(), "b".into()))
        );
    }

    #[test]
    fn cycles_are_found_through_any_path() {
        let edges: Graph = [("a", "b"), ("b", "c"), ("c", "a"), ("c", "d"), ("e", "e")]
            .into_iter()
            .fold(Graph::new(), |mut e, (s, t)| {
                e.entry(s.into()).or_default().insert(t.into());
                e
            });
        let want: BTreeSet<String> = ["a", "b", "c", "e"].into_iter().map(String::from).collect();
        assert_eq!(on_cycles(&edges), want);
    }

    #[test]
    fn a_conflict_reads_only_its_own_predicates() {
        let functional = Conflict {
            id: "c".into(),
            form: ConflictForm::Functional {
                predicate: "q".into(),
                key: vec![0],
            },
            may_be_undecided: false,
        };
        let q1 = Atom::new(["q", "?t", "one"]);
        let q2 = Atom::new(["q", "?t", "two"]);
        let r = Atom::new(["r", "?t", "two"]);
        assert!(may_conflict(&functional, &q1, &q2));
        for (h1, h2) in [(&q1, &r), (&r, &q1), (&r, &r)] {
            assert!(!may_conflict(&functional, h1, h2), "{h1} {h2}");
        }
    }

    #[test]
    fn classes_join_chains() {
        let mut c = Classes::default();
        c.join("a", "b");
        c.join("c", "b");
        c.join("d", "e");
        assert_eq!(c.find("a"), c.find("c"));
        assert_ne!(c.find("a"), c.find("d"));
        assert_eq!(c.find("z"), "z");
    }
}
