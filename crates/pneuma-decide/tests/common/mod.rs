//! Shared helpers of the crate's tests: the vectors read twice, as
//! `serde_json` values to compare and as CER values whose members keep
//! their order to build from, each decision written as the vectors write
//! it, and each set run through the crate's own builders.

// Reads the vector files and the rule sets from disk, which the library
// never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]
#![allow(dead_code)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use evidence_core::json::Value as Cer;
use pneuma_decide::{
    abstain, admit, eligibility, evidence_decision, evidence_run, links, links_decision, links_run,
    place_decision, place_in_force, place_run, recall_decision, recall_run, standing,
    standing_decision, standing_run, Admissions, EvidenceFacts, LinkChange, LinkFacts, PlaceFacts,
    Places, Recall, RecallFacts, Refused, Shipped, StandingFacts, Standings,
};
use pneuma_grade::Windows;
use pneuma_profile::{Period, RunStamp, Seq};
use pneuma_rules::{Atom, Compiled, Fate, Run};
use serde_json::{json, Value};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn shipped() -> &'static Shipped {
    pneuma_decide::shipped().unwrap()
}

/// A rule set's text under `rules/`.
pub fn rules_text(name: &str) -> String {
    std::fs::read_to_string(root().join("rules").join(format!("{name}.toml"))).unwrap()
}

/// One case of a vector file, as both kinds of value.
pub struct Case {
    pub json: Value,
    pub cer: Cer,
}

impl Case {
    pub fn name(&self) -> &str {
        self.json["name"].as_str().unwrap()
    }

    /// The batch, its members in the file's order.
    pub fn batch(&self) -> &Cer {
        self.cer.get("input").unwrap().get("batch").unwrap()
    }
}

/// The cases of `spikes/vectors/decide/<file>.json`.
pub fn cases(file: &str) -> Vec<Case> {
    let bytes = std::fs::read(
        root()
            .join("spikes/vectors/decide")
            .join(format!("{file}.json")),
    )
    .unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    let cer = evidence_core::json::parse(&bytes).unwrap();
    let cers = cer.get("cases").unwrap().as_array().unwrap().to_vec();
    let jsons = json["cases"].as_array().unwrap().clone();
    assert_eq!(cers.len(), jsons.len());
    jsons
        .into_iter()
        .zip(cers)
        .map(|(json, cer)| Case { json, cer })
        .collect()
}

pub fn case_named(file: &str, name: &str) -> Case {
    cases(file)
        .into_iter()
        .find(|c| c.name() == name)
        .unwrap_or_else(|| panic!("no case {name}"))
}

pub fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}

pub fn atom(v: &Value) -> Atom {
    Atom::new(v.as_array().unwrap().iter().map(|a| text(a).to_string()))
}

/// A CER value as a `serde_json` value, for a batch built from the vectors.
pub fn to_json(v: &Cer) -> Value {
    serde_json::from_str(&evidence_core::canon::canonicalize(v)).unwrap()
}

/// A `serde_json` value as a CER value, its members sorted.
pub fn to_cer(v: &Value) -> Cer {
    evidence_core::json::parse(v.to_string().as_bytes()).unwrap()
}

fn set_of(c: &Compiled) -> Value {
    json!({"id": c.id(), "hash": c.hash()})
}

pub fn places_json(c: &Compiled, d: &Places) -> Value {
    json!({
        "set": set_of(c),
        "records": d.records.iter().map(|r| json!({
            "record": r.record, "place": r.place, "source": r.source, "claim": r.claim,
            "also": r.also, "also_source": r.also_source, "also_act": r.also_act,
        })).collect::<Vec<_>>(),
        "claims": d.claims.iter().map(|k| json!({
            "claim": k.claim, "state": k.state.name(), "by": k.by,
        })).collect::<Vec<_>>(),
    })
}

fn judged(j: &pneuma_decide::Judged) -> Value {
    json!({"state": j.state.name(), "by": j.by})
}

pub fn admissions_json(c: &Compiled, d: &Admissions) -> Value {
    let uses: Vec<Value> = d
        .uses
        .iter()
        .map(|u| {
            let mut v = json!({
                "reply": u.reply, "record": u.record, "how": u.how.name(),
                "citation": judged(&u.citation), "later_citation": judged(&u.later_citation),
            });
            if let Some(q) = &u.quote_truth {
                v["quote_truth"] = judged(q);
            }
            v
        })
        .collect();
    let items: Vec<Value> = d
        .items
        .iter()
        .map(|g| {
            let mut gains = Vec::new();
            for (name, n) in [("link", g.link), ("truth", g.truth), ("care", g.care)] {
                gains.extend(std::iter::repeat_n(name, usize::try_from(n).unwrap()));
            }
            json!({"record": g.record, "gains": gains})
        })
        .collect();
    json!({
        "set": set_of(c),
        "uses": uses,
        "copies": d.copies.iter().map(|w| json!({
            "reply": w.reply, "copy": w.copy, "witness": judged(&w.witness),
        })).collect::<Vec<_>>(),
        "items": items,
    })
}

pub fn standings_json(c: &Compiled, d: &Standings) -> Value {
    json!({
        "set": set_of(c),
        "supersessions": d.supersessions.iter().map(|m| json!({
            "supersession": m.id, "target": m.target, "state": m.state.name(), "by": m.by,
        })).collect::<Vec<_>>(),
        "contradictions": d.contradictions.iter().map(|m| json!({
            "contradiction": m.id, "note": m.maker, "target": m.target,
            "state": m.state.name(), "by": m.by,
        })).collect::<Vec<_>>(),
        "records": d.records.iter().map(|r| json!({
            "record": r.record, "cap": r.standing.cap, "demoted": r.standing.demoted,
            "disputed": r.standing.disputed,
        })).collect::<Vec<_>>(),
    })
}

pub fn recall_json(c: &Compiled, d: &Recall) -> Value {
    json!({
        "set": set_of(c),
        "records": d.records.iter().map(|e| json!({
            "record": e.record, "result": e.result.name(), "by": e.by,
        })).collect::<Vec<_>>(),
        "abstain": d.abstain.reason.map(|a| a.name()),
        "reasons": d.abstain.reasons.iter().map(|a| a.name()).collect::<Vec<_>>(),
    })
}

pub fn links_json(c: &Compiled, d: &[LinkChange]) -> Value {
    json!({
        "set": set_of(c),
        "links": d.iter().map(|l| json!({
            "pair": l.pair, "state": l.state.name(), "by": l.by,
        })).collect::<Vec<_>>(),
    })
}

/// What the crate gives for one batch: the facts, the run with its trace,
/// the why-not answers, the decision as the vectors write it, and the
/// stamp, rules and overturns of the decision its entry point gives.
pub struct Decided {
    pub facts: Vec<Atom>,
    pub run: Value,
    pub why_not: Vec<Value>,
    pub decision: Value,
    pub held: BTreeSet<Atom>,
    pub overturned: BTreeSet<String>,
    pub read: Seq,
    pub stamp: RunStamp,
    pub rules: Vec<String>,
    pub overturns: Vec<String>,
}

/// The period every entry point but recall's is stamped with here.
pub const PERIOD: Period = Period(5197);

fn answers(r: &Run, queries: &[(String, Atom)]) -> Vec<Value> {
    queries
        .iter()
        .map(|(rule, head)| json!(r.why_not(rule, head)))
        .collect()
}

fn base(r: &Run, facts: &[Atom], queries: &[(String, Atom)], decision: Value) -> Decided {
    let overturned = r
        .trace()
        .stages
        .iter()
        .flat_map(|s| &s.candidates)
        .filter(|k| k.fate == Fate::Overturned)
        .flat_map(|k| k.by.clone())
        .collect();
    Decided {
        facts: facts.to_vec(),
        run: json!(r),
        why_not: answers(r, queries),
        decision,
        held: r.held(),
        overturned,
        read: Seq(0),
        stamp: RunStamp {
            read: Seq(0),
            period: Period(0),
            rules: Vec::new(),
            engine: false,
            conclusions: Vec::new(),
            model: None,
        },
        rules: Vec::new(),
        overturns: Vec::new(),
    }
}

fn stamped<T>(mut d: Decided, read: Seq, got: pneuma_decide::Decision<T>) -> Decided {
    d.read = read;
    d.stamp = got.stamp;
    d.rules = got.rules;
    d.overturns = got.overturns;
    d
}

/// Runs `set` over a batch through the crate: `c` the set to run, `w` the
/// decay windows the recall builder reads.
pub fn decide(
    set: &str,
    c: &Compiled,
    w: &Windows,
    batch: &Cer,
    queries: &[(String, Atom)],
) -> Result<Decided, Refused> {
    let tools = shipped().tool_kinds();
    Ok(match set {
        "place" => {
            let f = PlaceFacts::read(batch)?;
            let r = place_run(c, &f).unwrap();
            let d = base(
                &r,
                f.atoms(),
                queries,
                places_json(c, &place_decision(&f, &r).unwrap()),
            );
            stamped(d, f.read_seq(), place_in_force(c, &f, PERIOD).unwrap())
        }
        "evidence" => {
            let f = EvidenceFacts::read(batch, tools)?;
            let r = evidence_run(c, &f).unwrap();
            let v = admissions_json(c, &evidence_decision(&f, &r).unwrap());
            let d = base(&r, f.atoms(), queries, v);
            stamped(d, f.read_seq(), admit(c, &f, PERIOD).unwrap())
        }
        "standing" => {
            let f = StandingFacts::read(batch, tools)?;
            let r = standing_run(c, &f).unwrap();
            let v = standings_json(c, &standing_decision(&f, &r).unwrap());
            let d = base(&r, f.atoms(), queries, v);
            stamped(d, f.read_seq(), standing(c, &f, PERIOD).unwrap())
        }
        "recall" => {
            let f = RecallFacts::read(batch, w)?;
            let r = recall_run(c, &f).unwrap();
            let whole = recall_decision(&f, &r).unwrap();
            let d = base(&r, f.atoms(), queries, recall_json(c, &whole));
            let e = eligibility(c, &f).unwrap();
            assert_eq!(e.value, whole.records);
            assert_eq!(e.stamp.period, f.now());
            let a = abstain(c, &f).unwrap();
            assert_eq!(a.value, whole.abstain);
            assert_eq!((&a.stamp, &a.rules), (&e.stamp, &e.rules));
            stamped(d, f.read_seq(), a)
        }
        "links" => {
            let f = LinkFacts::read(batch, tools)?;
            let r = links_run(c, &f).unwrap();
            let v = links_json(c, &links_decision(&f, &r).unwrap());
            let d = base(&r, f.atoms(), queries, v);
            stamped(d, f.read_seq(), links(c, &f, PERIOD).unwrap())
        }
        other => panic!("{other} is no set with a builder"),
    })
}

/// The compiled shipped set of this name.
pub fn compiled(set: &str) -> &'static Compiled {
    let s = shipped();
    match set {
        "place" => &s.place,
        "evidence" => &s.evidence,
        "standing" => &s.standing,
        "recall" => &s.recall,
        "links" => &s.links,
        _ => s.decay.set(),
    }
}

/// The why-not queries of a case.
pub fn queries(case: &Value) -> Vec<(String, Atom)> {
    case["input"]
        .get("why_not")
        .map(|q| q.as_array().unwrap().clone())
        .unwrap_or_default()
        .iter()
        .map(|q| (text(&q["rule"]).to_string(), atom(&q["head"])))
        .collect()
}

/// A refusal as the vectors write it.
pub fn refused_json(r: &Refused) -> Value {
    json!(r
        .problems
        .iter()
        .map(|p| json!({"code": p.code.code(), "where": p.at}))
        .collect::<Vec<_>>())
}

/// The codes of a contract table whose header's first cell is `header`.
pub fn contract_codes(header: &str) -> Vec<String> {
    let text = std::fs::read_to_string(root().join("docs/contracts/decide.md")).unwrap();
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with(&format!("| {header} |")) {
            inside = true;
            continue;
        }
        if inside {
            match line.strip_prefix("| `") {
                Some(rest) => out.push(rest.split('`').next().unwrap().to_string()),
                None if line.starts_with("|---") => {}
                None => break,
            }
        }
    }
    out
}

/// The evidence set with its `taint_sources` list replaced.
pub fn evidence_with_sources(sources: &[String]) -> String {
    let text = rules_text("evidence");
    let line = text
        .lines()
        .find(|l| l.starts_with("taint_sources = "))
        .unwrap()
        .to_string();
    let listed: Vec<String> = sources.iter().map(|s| format!("\"{s}\"")).collect();
    text.replace(
        &line,
        &format!(
            "taint_sources = {{ enum = \"tool\", values = [{}] }}",
            listed.join(", ")
        ),
    )
}

/// The recall set with its abstain order written as these outranking
/// pairs.
pub fn recall_with_order(order: &[String]) -> String {
    let text = rules_text("recall");
    let start = text
        .find("[[outranks]]\nhigher = \"abstain-out-of-scope\"")
        .unwrap();
    let last = "lower = \"abstain-no-match\"\n";
    let end = text.find(last).unwrap() + last.len();
    let pairs: Vec<String> = order
        .windows(2)
        .map(|w| {
            format!(
                "[[outranks]]\nhigher = \"abstain-{}\"\nlower = \"abstain-{}\"\n",
                w[0], w[1]
            )
        })
        .collect();
    format!("{}{}{}", &text[..start], pairs.join("\n"), &text[end..])
}

/// The decay set with one parameter set to `value`.
pub fn decay_with(param: &str, value: &str) -> String {
    let text = rules_text("decay");
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("{param} = ")))
        .unwrap()
        .to_string();
    text.replace(&line, &format!("{param} = {value}"))
}

/// A case of `spikes/vectors/profile/<file>.json`.
pub fn profile_case(file: &str, name: &str) -> Value {
    let bytes = std::fs::read(
        root()
            .join("spikes/vectors/profile")
            .join(format!("{file}.json")),
    )
    .unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    json["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("no case {name}"))
        .clone()
}
