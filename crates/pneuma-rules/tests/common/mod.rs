//! Shared by the crate's tests that read a set back in other orders: a
//! loaded set as plain lists, written back as TOML 1.0 text with its lists
//! in any order, and the seeded orders a test tries (foundation 2.5;
//! `docs/contracts/reason.md`, reading 32). `tests/runs.rs` takes the
//! vector sets through them, and `tests/shipped.rs` the sets under
//! `rules/`. A removal's repair (reading 62) is shared by `tests/shipped.rs`
//! and `tests/decide.rs`.

// Each test file uses the part it needs.
#![allow(dead_code)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::fmt::Write as _;

use pneuma_rules::{
    compile, parse_toml, Atom, Compiled, ConflictForm, Lint, Origin, Outranks, Param, PartId,
    RuleSet, Subject,
};

/// A loaded set as plain lists, in the order a text writes them.
#[derive(Clone)]
pub struct Spec {
    pub id: String,
    pub engine: String,
    pub enums: Vec<(String, Vec<String>)>,
    pub params: Vec<(String, Param, Vec<String>)>,
    pub predicates: Vec<pneuma_rules::Predicate>,
    pub rules: Vec<(pneuma_rules::Rule, Vec<Atom>)>,
    pub overturns: Vec<(pneuma_rules::Overturn, Vec<String>, Vec<Atom>)>,
    pub conflicts: Vec<pneuma_rules::Conflict>,
    pub outranks: Vec<pneuma_rules::Outranks>,
    pub limits: pneuma_rules::Limits,
}

impl Spec {
    pub fn of(rs: &RuleSet, limits: pneuma_rules::Limits) -> Spec {
        Spec {
            id: rs.id().to_string(),
            engine: rs.engine().to_string(),
            enums: rs
                .enums()
                .iter()
                .map(|(n, vs)| (n.clone(), vs.iter().cloned().collect()))
                .collect(),
            params: rs
                .params()
                .iter()
                .map(|(n, p)| {
                    let values = match p {
                        Param::EnumList { values, .. } => values.iter().cloned().collect(),
                        _ => Vec::new(),
                    };
                    (n.clone(), p.clone(), values)
                })
                .collect(),
            predicates: rs.predicates().values().cloned().collect(),
            rules: rs
                .rules()
                .iter()
                .map(|r| (r.clone(), r.body.iter().cloned().collect()))
                .collect(),
            overturns: rs
                .overturns()
                .iter()
                .map(|o| {
                    (
                        o.clone(),
                        o.targets.iter().cloned().collect(),
                        o.body.iter().cloned().collect(),
                    )
                })
                .collect(),
            conflicts: rs.conflicts().to_vec(),
            outranks: rs.outranks().to_vec(),
            limits,
        }
    }
}

pub fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn qs<'a>(items: impl IntoIterator<Item = &'a String>) -> String {
    let items: Vec<String> = items.into_iter().map(|s| q(s)).collect();
    format!("[{}]", items.join(", "))
}

pub fn atom_text(a: &Atom) -> String {
    qs(a.parts())
}

pub fn body_text(body: &[Atom]) -> String {
    let items: Vec<String> = body.iter().map(atom_text).collect();
    format!("[{}]", items.join(", "))
}

pub fn keys(k: &[u64]) -> String {
    let items: Vec<String> = k.iter().map(u64::to_string).collect();
    format!("[{}]", items.join(", "))
}

/// The set as TOML 1.0 text: inline tables, one entry of an array per line,
/// every list in the spec's order.
pub fn render(s: &Spec) -> String {
    let mut t = String::new();
    writeln!(t, "id = {}", q(&s.id)).unwrap();
    writeln!(t, "engine = {}", q(&s.engine)).unwrap();
    if !s.enums.is_empty() {
        let items: Vec<String> = s
            .enums
            .iter()
            .map(|(n, vs)| format!("{n} = {}", qs(vs)))
            .collect();
        writeln!(t, "enums = {{ {} }}", items.join(", ")).unwrap();
    }
    if !s.params.is_empty() {
        let items: Vec<String> = s
            .params
            .iter()
            .map(|(n, p, values)| match p {
                Param::Integer(i) => format!("{n} = {i}"),
                Param::Decimal(d) => format!("{n} = {}", q(d)),
                Param::EnumList { enum_name, .. } => {
                    format!(
                        "{n} = {{ enum = {}, values = {} }}",
                        q(enum_name),
                        qs(values)
                    )
                }
            })
            .collect();
        writeln!(t, "params = {{ {} }}", items.join(", ")).unwrap();
    }
    let l = s.limits;
    writeln!(
        t,
        "limits = {{ max_facts = {}, max_candidates = {}, max_held = {} }}",
        l.max_facts, l.max_candidates, l.max_held
    )
    .unwrap();
    let section = |t: &mut String, key: &str, lines: Vec<String>| {
        if !lines.is_empty() {
            writeln!(t, "{key} = [").unwrap();
            for line in lines {
                writeln!(t, "  {line},").unwrap();
            }
            writeln!(t, "]").unwrap();
        }
    };
    section(
        &mut t,
        "predicate",
        s.predicates
            .iter()
            .map(|p| {
                let args: Vec<String> = p.args.iter().map(ToString::to_string).collect();
                format!(
                    "{{ name = {}, args = {}, origin = {}, model_writable = {}, counted = {} }}",
                    q(&p.name),
                    qs(&args),
                    q(p.origin.code()),
                    p.model_writable,
                    p.counted
                )
            })
            .collect(),
    );
    section(
        &mut t,
        "rule",
        s.rules
            .iter()
            .map(|(r, body)| {
                format!(
                    "{{ id = {}, kind = {}, head = {}, body = {} }}",
                    q(&r.id),
                    q(r.kind.code()),
                    atom_text(&r.head),
                    body_text(body)
                )
            })
            .collect(),
    );
    section(
        &mut t,
        "overturn",
        s.overturns
            .iter()
            .map(|(o, targets, body)| {
                format!(
                    "{{ id = {}, targets = {}, body = {} }}",
                    q(&o.id),
                    qs(targets),
                    body_text(body)
                )
            })
            .collect(),
    );
    section(
        &mut t,
        "conflict",
        s.conflicts
            .iter()
            .map(|c| match &c.form {
                ConflictForm::Functional { predicate, key } => format!(
                    "{{ id = {}, predicate = {}, key = {}, may_be_undecided = {} }}",
                    q(&c.id),
                    q(predicate),
                    keys(key),
                    c.may_be_undecided
                ),
                ConflictForm::Pair { a, b, key_a, key_b } => format!(
                    "{{ id = {}, a = {}, b = {}, key_a = {}, key_b = {}, may_be_undecided = {} }}",
                    q(&c.id),
                    q(a),
                    q(b),
                    keys(key_a),
                    keys(key_b),
                    c.may_be_undecided
                ),
            })
            .collect(),
    );
    section(
        &mut t,
        "outranks",
        s.outranks
            .iter()
            .map(|p| format!("{{ higher = {}, lower = {} }}", q(&p.higher), q(&p.lower)))
            .collect(),
    );
    t
}

/// A seeded stream (splitmix64), so every order a test tries is the same
/// on every run.
pub struct Stream(u64);

impl Stream {
    pub fn new(label: &str) -> Stream {
        // FNV-1a of the label: a fixed seed per case and list.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in label.bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        Stream(h)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = usize::try_from(self.next() % (i as u64 + 1)).unwrap();
            items.swap(i, j);
        }
    }
}

/// Every permutation of a list up to this many items, else `SEEDED` seeded
/// ones (foundation 2.5), and `AT_ONCE` seeded orders of every list at once
/// per case. The release build, which CI runs, tries the plan's counts. An
/// unoptimised build, which cargo-mutants runs, would take minutes over
/// X12-x18's removals alone, so it tries every permutation up to 5 items
/// and 64 seeded orders beyond, as the generator does.
pub const EVERY_UP_TO: usize = if cfg!(debug_assertions) { 5 } else { 8 };
pub const SEEDED: usize = if cfg!(debug_assertions) { 64 } else { 2000 };
pub const AT_ONCE: usize = if cfg!(debug_assertions) { 16 } else { 64 };

/// Every permutation of `n` items, in lexicographic order.
pub fn every_permutation(n: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut p: Vec<usize> = (0..n).collect();
    loop {
        out.push(p.clone());
        let Some(i) = (1..p.len()).rev().find(|&i| p[i - 1] < p[i]) else {
            return out;
        };
        let j = (i..p.len()).rev().find(|&j| p[j] > p[i - 1]).unwrap();
        p.swap(i - 1, j);
        p[i..].reverse();
    }
}

/// `count` seeded orders of `n` items.
pub fn seeded(n: usize, count: usize, label: &str) -> Vec<Vec<usize>> {
    let mut stream = Stream::new(label);
    (0..count)
        .map(|_| {
            let mut p: Vec<usize> = (0..n).collect();
            stream.shuffle(&mut p);
            p
        })
        .collect()
}

/// The orders a list of `n` items is tried in.
pub fn orders(n: usize, label: &str) -> Vec<Vec<usize>> {
    if n <= EVERY_UP_TO {
        every_permutation(n)
    } else {
        seeded(n, SEEDED, label)
    }
}

pub fn permuted<T: Clone>(items: &[T], order: &[usize]) -> Vec<T> {
    order.iter().map(|&i| items[i].clone()).collect()
}

/// One seeded order of every list of `s` and of `facts` at once: enums and
/// their values, parameters and enum-list values, predicates, rules and
/// their bodies, overturn conditions with their targets and bodies,
/// conflicts, outranking pairs and facts.
pub fn shuffle_every_list(stream: &mut Stream, s: &mut Spec, facts: &mut [Atom]) {
    stream.shuffle(&mut s.enums);
    for (_, values) in &mut s.enums {
        stream.shuffle(values);
    }
    stream.shuffle(&mut s.params);
    for (_, _, values) in &mut s.params {
        stream.shuffle(values);
    }
    stream.shuffle(&mut s.predicates);
    stream.shuffle(&mut s.rules);
    for (_, body) in &mut s.rules {
        stream.shuffle(body);
    }
    stream.shuffle(&mut s.overturns);
    for (_, targets, body) in &mut s.overturns {
        stream.shuffle(targets);
        stream.shuffle(body);
    }
    stream.shuffle(&mut s.conflicts);
    stream.shuffle(&mut s.outranks);
    stream.shuffle(facts);
}

/// The pairs a list of outranking pairs completes to: a rule outranks
/// every rule that one it outranks outranks (contract 4.2).
pub fn completion(pairs: &[Outranks]) -> BTreeSet<(String, String)> {
    let mut gt: BTreeSet<(String, String)> = pairs
        .iter()
        .map(|p| (p.higher.clone(), p.lower.clone()))
        .collect();
    loop {
        let more: Vec<(String, String)> = gt
            .iter()
            .flat_map(|(x, y)| {
                gt.iter()
                    .filter(move |(y2, _)| y2 == y)
                    .map(move |(_, z)| (x.clone(), z.clone()))
            })
            .filter(|p| !gt.contains(p))
            .collect();
        if more.is_empty() {
            return gt;
        }
        gt.extend(more);
    }
}

/// A set without one part, made well-formed with the least change when the
/// checker refuses it, so that its cases can run (contract, reading 62). A
/// rule's removal keeps the outranking the set completed to among the rules
/// left; a conflict whose rivals no outranking then decides may stay
/// undecided; a derived predicate that no rule now concludes is given by no
/// fact; and a conflict naming such a predicate goes, since nothing it
/// could block or outrank is left.
pub fn repaired(rs: &RuleSet, part: &PartId) -> Compiled {
    let less = rs.without(part);
    let mut spec = Spec::of(&less, less.limits());
    let mut made_given: BTreeSet<String> = BTreeSet::new();
    if let PartId::Rule(_) = part {
        let left: BTreeSet<&str> = spec.rules.iter().map(|(r, _)| r.id.as_str()).collect();
        let declared: BTreeSet<(String, String)> = spec
            .outranks
            .iter()
            .map(|p| (p.higher.clone(), p.lower.clone()))
            .collect();
        let kept: Vec<Outranks> = completion(rs.outranks())
            .into_iter()
            .filter(|(x, y)| left.contains(x.as_str()) && left.contains(y.as_str()))
            .filter(|p| !declared.contains(p))
            .map(|(higher, lower)| Outranks { higher, lower })
            .collect();
        spec.outranks.extend(kept);
    }
    for _ in 0..=rs.parts().len() {
        let again = parse_toml(&render(&spec)).unwrap_or_else(|e| panic!("{part}: {e}"));
        let findings = match compile(again) {
            Ok(c) => return c,
            Err(findings) => findings,
        };
        for f in findings {
            match (f.lint, &f.part) {
                (Lint::UnrankedConflict, Subject::Part(PartId::Conflict(id))) => {
                    for c in &mut spec.conflicts {
                        if &c.id == id {
                            c.may_be_undecided = true;
                        }
                    }
                }
                (Lint::UnknownPredicate, _) => {
                    let concluded: BTreeSet<&str> =
                        spec.rules.iter().map(|(r, _)| r.head.predicate()).collect();
                    for p in &mut spec.predicates {
                        if p.origin == Origin::Derived && !concluded.contains(p.name.as_str()) {
                            p.origin = Origin::Checked;
                            p.counted = false;
                            made_given.insert(p.name.clone());
                        }
                    }
                }
                (Lint::ConflictAcrossStages, Subject::Part(PartId::Conflict(id)))
                    if spec.conflicts.iter().any(|c| {
                        &c.id == id && c.predicates().iter().any(|p| made_given.contains(*p))
                    }) =>
                {
                    spec.conflicts.retain(|c| &c.id != id);
                }
                _ => panic!("{part}: refused with {f}, which no repair answers"),
            }
        }
    }
    panic!("{part}: no repair is well-formed")
}
