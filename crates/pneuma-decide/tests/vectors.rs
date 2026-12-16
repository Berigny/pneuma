//! Foundation step F3.4 against `spikes/vectors/decide/`
//! (`docs/contracts/decide.md`, D26 to D31): every named case of the five
//! sets through the crate's own builders and decisions, each refusal with
//! its problems in reading order, a reversed batch, the taint events and
//! the hash of each `taint_sources` list, each abstain order, U1's sets,
//! and U2's windows recomputed from the recall batches.

// Reads the vector files and the rule sets from disk, which the library
// never does.
#![allow(clippy::disallowed_methods)]
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{
    case_named, cases, compiled, contract_codes, decay_with, decide, evidence_with_sources,
    queries, recall_with_order, refused_json, rules_text, shipped, text, to_cer, to_json, Decided,
    PERIOD,
};
use pneuma_decide::{
    recall_decision, recall_run, taint_events, taint_sources, tool_kinds, BuildError, DecayParams,
    DecideError, RecallFacts, ToolUse,
};
use pneuma_evidence::json::Value as Cer;
use pneuma_profile::{RuleSetRef, RunStamp, Seq};
use pneuma_rules::{compile, parse_toml, Atom};
use serde_json::{json, Value};

/// The stamp of a decision: the batch's seq, the period, the set with its
/// hash, the engine, each held atom with the rules that gave it, and no
/// model; it reads back from its data.
fn stamp_is_the_runs(set: &str, at: &str, d: &Decided, period: i64) {
    let c = compiled(set);
    let s = &d.stamp;
    assert_eq!((s.read, s.period.0), (d.read, period), "{at}");
    assert_eq!(
        s.rules,
        [RuleSetRef {
            set: c.id().to_string(),
            hash: c.hash().to_string()
        }],
        "{at}"
    );
    assert!(s.engine && s.model.is_none(), "{at}");
    let atoms: Vec<Vec<String>> = s.conclusions.iter().map(|k| k.atom.clone()).collect();
    let held: Vec<Vec<String>> = d.held.iter().map(|a| a.parts().to_vec()).collect();
    assert_eq!(atoms, held, "{at}: one conclusion per held atom");
    // Each conclusion's rules and overturn conditions, read again from the
    // run's trace as the vectors write it: the rules of the held
    // candidates of its atom, and the conditions that overturned a
    // candidate of it.
    let mut of_head: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> = BTreeMap::new();
    for stage in d.run["trace"].as_array().unwrap() {
        for k in stage["candidates"].as_array().unwrap() {
            let entry = of_head.entry(k["head"].to_string()).or_default();
            match text(&k["fate"]) {
                "held" => {
                    entry.0.insert(text(&k["rule"]).to_string());
                }
                "overturned" => {
                    for by in k["overturned_by"].as_array().unwrap() {
                        entry.1.insert(text(by).to_string());
                    }
                }
                _ => {}
            }
        }
    }
    let mut rules = BTreeSet::new();
    for k in &s.conclusions {
        assert_eq!(k.set, c.id(), "{at}");
        assert!(!k.rules.is_empty(), "{at}: {:?} names no rule", k.atom);
        let (gave, refused) = of_head
            .remove(&json!(k.atom).to_string())
            .unwrap_or_default();
        assert_eq!(k.rules, gave.into_iter().collect::<Vec<_>>(), "{at}");
        assert_eq!(k.overturns, refused.into_iter().collect::<Vec<_>>(), "{at}");
        rules.extend(k.rules.iter().cloned());
        assert!(k.overturns.iter().all(|o| d.overturns.contains(o)), "{at}");
    }
    assert_eq!(d.rules, rules.into_iter().collect::<Vec<_>>(), "{at}");
    assert_eq!(
        d.overturns,
        d.overturned.iter().cloned().collect::<Vec<_>>(),
        "{at}"
    );
    assert_eq!(RunStamp::from_data(&s.to_data()).as_ref(), Some(s), "{at}");
}

/// D26 for one file: each case's batch gives, through the crate, the
/// facts, the run with its trace, the why-not answers and the decision its
/// vector holds, with the stamp of its run; or the refusal it holds, every
/// problem in reading order. Returns (decided, refused).
fn agrees(set: &str) -> (usize, usize) {
    let (mut decided, mut refused) = (0, 0);
    for case in cases(set) {
        let expect = &case.json["expect"];
        if case.json["input"].get("batch").is_none() {
            continue;
        }
        let at = case.name().to_string();
        let got = decide(
            set,
            compiled(set),
            &shipped().decay.windows,
            case.batch(),
            &queries(&case.json),
        );
        match (got, expect.get("refused")) {
            (Err(r), Some(want)) => {
                assert_eq!(refused_json(&r), *want, "{at}: refused");
                refused += 1;
            }
            (Ok(d), None) => {
                assert_eq!(json!(d.facts), expect["facts"], "{at}: facts");
                assert_eq!(d.run, expect["run"], "{at}: run");
                let want = expect.get("why_not").cloned().unwrap_or(json!([]));
                assert_eq!(json!(d.why_not), want, "{at}: why not");
                assert_eq!(d.decision, expect["decision"], "{at}: decision");
                let batch = &case.json["input"]["batch"];
                assert_eq!(d.read, Seq(text(&batch["read_seq"]).parse().unwrap()));
                let period = match batch.get("now") {
                    Some(now) => text(now).parse().unwrap(),
                    None => PERIOD.0,
                };
                stamp_is_the_runs(set, &at, &d, period);
                decided += 1;
            }
            (got, want) => panic!("{at}: {:?} where the vector has {want:?}", got.err()),
        }
    }
    (decided, refused)
}

#[test]
fn d26_each_place_case_agrees() {
    let (decided, refused) = agrees("place");
    assert_eq!((decided, refused), (45, 22));
}

#[test]
fn d26_each_evidence_case_agrees() {
    let (decided, refused) = agrees("evidence");
    assert_eq!((decided, refused), (53, 34));
}

#[test]
fn d26_each_standing_case_agrees() {
    let (decided, refused) = agrees("standing");
    assert_eq!((decided, refused), (27, 35));
}

#[test]
fn d26_each_recall_case_agrees() {
    let (decided, refused) = agrees("recall");
    assert_eq!((decided, refused), (51, 31));
}

#[test]
fn d26_each_links_case_agrees() {
    let (decided, refused) = agrees("links");
    assert_eq!((decided, refused), (42, 36));
}

/// Every array of a value reversed and every object's members too.
fn reversed(v: &Cer) -> Cer {
    match v {
        Cer::Array(items) => Cer::Array(items.iter().rev().map(reversed).collect()),
        Cer::Object(members) => Cer::Object(
            members
                .iter()
                .rev()
                .map(|(k, m)| (k.clone(), reversed(m)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// D27: no order of a batch changes what it decides (section 1.4): every
/// list and every object of each decided batch reversed, and the batch in
/// every combination of its lists' orders up to 8! of them (past that,
/// each list alone in every order up to 8 items and 2,000 seeded beyond,
/// then 2,000 seeded combinations), every object's members in a seeded
/// order in each, give the same facts, run, why-not answers, decision and
/// stamp.
#[test]
fn d27_a_batch_in_any_order_decides_alike() {
    let mut tried = 0;
    for set in ["place", "evidence", "standing", "recall", "links"] {
        for case in cases(set) {
            if case.json["expect"].get("decision").is_none() {
                continue;
            }
            let run = |batch: &Cer| {
                decide(
                    set,
                    compiled(set),
                    &shipped().decay.windows,
                    batch,
                    &queries(&case.json),
                )
                .unwrap()
            };
            let a = run(case.batch());
            let at = case.name();
            let alike = |b: &Decided| {
                (&a.facts, &a.run, &a.why_not, &a.decision, &a.stamp)
                    == (&b.facts, &b.run, &b.why_not, &b.decision, &b.stamp)
            };
            assert!(alike(&run(&reversed(case.batch()))), "{at} reversed");
            let (differs, n) = common::first_differing(case.batch(), |v| alike(&run(v)));
            assert_eq!(
                differs, None,
                "{at}: the lists at these paths in another order"
            );
            tried += n;
        }
    }
    // Every decided batch's orders, the count section 1.4 names.
    assert_eq!(tried, D27_ORDERS);
}

/// The orders D27 tries over the decided cases of the five sets.
const D27_ORDERS: u64 = 103_477;

/// D28: `BuildError::ALL` is the Code table, in its order; each builder
/// refuses with the codes of its own section and with each of them in some
/// case; and a batch that is no object is refused at its root.
#[test]
fn d28_each_builder_gives_the_codes_of_its_section() {
    let all: Vec<&str> = BuildError::ALL.iter().map(|c| c.code()).collect();
    assert_eq!(all, contract_codes("Code"));
    for (set, header) in [
        ("place", "Code"),
        ("evidence", "Evidence code"),
        ("standing", "Standing code"),
        ("recall", "Recall code"),
        ("links", "Links code"),
    ] {
        let mut seen = BTreeSet::new();
        for case in cases(set) {
            if let Some(r) = case.json["expect"].get("refused") {
                for p in r.as_array().unwrap() {
                    seen.insert(text(&p["code"]).to_string());
                }
            }
        }
        let want: BTreeSet<String> = contract_codes(header).into_iter().collect();
        assert_eq!(seen, want, "{set}");
        for root in [json!([]), json!("batch"), json!(null)] {
            let got = decide(
                set,
                compiled(set),
                &shipped().decay.windows,
                &to_cer(&root),
                &[],
            );
            assert_eq!(
                refused_json(&got.err().unwrap()),
                json!([{"code": "bad-input", "where": ""}]),
                "{set}"
            );
        }
    }
}

fn tools(v: &Value) -> Vec<ToolUse> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|t| ToolUse {
            session: text(&t["session"]).to_string(),
            seq: Seq(text(&t["seq"]).parse().unwrap()),
            kind: text(&t["kind"]).to_string(),
        })
        .collect()
}

fn taints_json(rs: &pneuma_rules::RuleSet, uses: &[ToolUse]) -> Value {
    json!(taint_events(rs, uses)
        .unwrap()
        .iter()
        .map(|t| json!({"session": t.session, "seq": t.seq.0.to_string(), "source": t.source}))
        .collect::<Vec<_>>())
}

/// D29: V3-tool-kinds' taints are the taint events of its tool uses under
/// the shipped set; each V12 list gives its hash, and its taint events;
/// a tool kind the set does not name is refused.
#[test]
fn d29_taint_events_come_from_the_sets_taint_sources() {
    let rs = shipped().evidence.rule_set();
    let v3 = case_named("evidence", "V3-tool-kinds");
    assert_eq!(
        taints_json(rs, &tools(&v3.json["input"]["tools"])),
        v3.json["input"]["batch"]["taints"]
    );
    let mut seen = 0;
    for case in cases("evidence") {
        if !case.name().starts_with("V12-") {
            continue;
        }
        let input = &case.json["input"];
        let sources: Vec<String> = input["taint_sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| text(s).to_string())
            .collect();
        let changed = parse_toml(&evidence_with_sources(&sources)).unwrap();
        let expect = &case.json["expect"];
        if let Some(hash) = expect.get("hash") {
            assert_eq!(pneuma_rules::hash(&changed), text(hash), "{}", case.name());
        }
        if let Some(want) = expect.get("taints") {
            assert_eq!(&taints_json(&changed, &tools(&input["tools"])), want);
        }
        seen += 1;
    }
    assert!(seen >= 12, "{seen}");
    let unknown = ToolUse {
        session: "5e".repeat(16),
        seq: Seq(1),
        kind: "teleport".to_string(),
    };
    let e = taint_events(rs, &[unknown]).unwrap_err();
    assert_eq!(e.code(), "unknown-tool");
    // A list over another enum, no list, or no enum `tool` is no set's
    // taint sources.
    let line = rules_text("evidence")
        .lines()
        .find(|l| l.starts_with("taint_sources = "))
        .unwrap()
        .to_string();
    let other = rules_text("evidence").replace(
        &line,
        "taint_sources = { enum = \"norm\", values = [\"crlf-and-cr-to-lf\"] }",
    );
    let none = rules_text("evidence").replace(&line, "");
    for text in [other, none] {
        let rs = parse_toml(&text).unwrap();
        let e = taint_sources(&rs).unwrap_err();
        assert!(
            matches!(
                e,
                DecideError::BadParam {
                    param: "taint_sources",
                    ..
                }
            ),
            "{e}"
        );
        assert_eq!(taint_events(&rs, &[]).unwrap_err(), e);
    }
    let decay = shipped().decay.set().rule_set();
    for e in [
        tool_kinds(decay).unwrap_err(),
        taint_events(decay, &[]).unwrap_err(),
    ] {
        assert!(
            matches!(e, DecideError::BadParam { param: "tool", .. }),
            "{e}"
        );
    }
    assert!(taint_sources(decay).is_err());
}

/// D30: each L11 order, written as the recall set's outranking pairs, gives
/// its hash, and through the crate the abstain reason and reasons of
/// L8-all-five's batch.
#[test]
fn d30_each_abstain_order_is_the_sets_outranking_data() {
    let mut seen = 0;
    for case in cases("recall") {
        if !case.name().starts_with("L11-") {
            continue;
        }
        let input = &case.json["input"];
        let order: Vec<String> = input["order"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| text(s).to_string())
            .collect();
        let c = compile(parse_toml(&recall_with_order(&order)).unwrap()).unwrap();
        let expect = &case.json["expect"];
        assert_eq!(c.hash(), text(&expect["hash"]), "{}", case.name());
        let base = case_named("recall", text(&input["case"]));
        let f = RecallFacts::read(base.batch(), &shipped().decay.windows).unwrap();
        let r = recall_run(&c, &f).unwrap();
        let a = recall_decision(&f, &r).unwrap().abstain;
        assert_eq!(a.reason.map(|x| x.name()), expect["abstain"].as_str());
        let reasons: Vec<&str> = a.reasons.iter().map(|x| x.name()).collect();
        assert_eq!(json!(reasons), expect["reasons"], "{}", case.name());
        seen += 1;
    }
    assert_eq!(seen, 6);
}

/// D31: U1's six sets are the ones compiled in, with their ids, hashes and
/// stages.
#[test]
fn d31_u1_names_the_sets_compiled_in() {
    let u1 = case_named("sets", "U1");
    let sets = u1.json["expect"]["sets"].as_array().unwrap();
    let s = shipped();
    assert_eq!(sets.len(), 6);
    for (want, (c, (name, id, hash))) in sets
        .iter()
        .zip(s.sets().into_iter().zip(pneuma_decide::SHIPPED))
    {
        assert_eq!(text(&want["set"]), name);
        assert_eq!((c.id(), c.hash()), (id, hash));
        assert_eq!((text(&want["id"]), text(&want["hash"])), (id, hash));
        assert_eq!(text(&want["stages"]), c.stages().to_string(), "{name}");
    }
}

fn recall_facts(batch: &Cer, w: &pneuma_grade::Windows) -> BTreeSet<Atom> {
    RecallFacts::read(batch, w)
        .unwrap()
        .atoms()
        .iter()
        .cloned()
        .collect()
}

/// D31: each U2 window, moved by one, gives its hash, and the recall
/// builder under it changes exactly the `state` facts of the cases U2
/// names, recomputed from their batches (section 8.3).
#[test]
fn d31_each_moved_window_changes_the_recall_facts_u2_names() {
    let recall: Vec<_> = cases("recall")
        .into_iter()
        .filter(|c| c.json["expect"].get("decision").is_some())
        .collect();
    let shipped_w = shipped().decay.windows;
    let mut seen = 0;
    for case in cases("sets") {
        if !case.name().starts_with("U2-") {
            continue;
        }
        let input = &case.json["input"];
        let rs = parse_toml(&decay_with(text(&input["param"]), text(&input["value"]))).unwrap();
        let expect = &case.json["expect"];
        assert_eq!(pneuma_rules::hash(&rs), text(&expect["hash"]));
        let w = DecayParams::read(compile(rs).unwrap()).unwrap().windows;
        let mut changes = BTreeMap::new();
        for k in &recall {
            let (before, after) = (
                recall_facts(k.batch(), &shipped_w),
                recall_facts(k.batch(), &w),
            );
            if before != after {
                let removed: Vec<&Atom> = before.difference(&after).collect();
                let added: Vec<&Atom> = after.difference(&before).collect();
                changes.insert(
                    k.name().to_string(),
                    json!({"removed": removed, "added": added}),
                );
            }
        }
        let want: BTreeMap<String, Value> = expect["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    text(&c["case"]).to_string(),
                    json!({"removed": c["removed"], "added": c["added"]}),
                )
            })
            .collect();
        assert_eq!(changes, want, "{}", case.name());
        seen += 1;
    }
    assert_eq!(seen, 6);
}

/// The refusals' pointers read back to a member of the batch, or to the
/// batch itself: each names where the problem is.
#[test]
fn d28_each_pointer_names_a_place_in_its_batch() {
    for set in ["place", "evidence", "standing", "recall", "links"] {
        for case in cases(set) {
            let Some(r) = case.json["expect"].get("refused") else {
                continue;
            };
            let batch = to_json(case.batch());
            for p in r.as_array().unwrap() {
                let at = text(&p["where"]);
                let parent = at.rsplit_once('/').map_or("", |(head, _)| head);
                assert!(
                    batch.pointer(at).is_some() || batch.pointer(parent).is_some(),
                    "{}: {at}",
                    case.name()
                );
            }
        }
    }
}

/// A case's batch through the crate, as JSON in and out.
fn through(set: &str, batch: &Value) -> Result<Decided, Value> {
    decide(
        set,
        compiled(set),
        &shipped().decay.windows,
        &to_cer(batch),
        &[],
    )
    .map_err(|r| refused_json(&r))
}

/// A named case's batch, with `change` made to it.
fn changed(set: &str, name: &str, change: impl Fn(&mut Value)) -> Value {
    let mut batch = to_json(case_named(set, name).batch());
    change(&mut batch);
    batch
}

/// The refusal of a batch the reference refuses.
fn refused_with(set: &str, batch: &Value) -> Value {
    let Err(problems) = through(set, batch) else {
        panic!("{set}: {batch} is decided");
    };
    problems
}

/// D28: near misses decided, or refused, as the reference decides them;
/// `NearMissTest` in `tools/ref/tests/test_decide.py` gives the reference
/// these inputs and answers, which no vector file holds. In P3-three, a record id one digit short, or in capitals, is no record
/// id, and a retraction at its claim's seq repeats a seq but comes no
/// earlier than the claim, as does W3's at its supersession's; in P5-open,
/// a pair or trio under a mode may be listed open, and a mode or the core
/// may not; in W1, adaptation counts of 2^32 - 1 in all are one count, and one
/// more is not; in L1, a turn must name its path, and one on no known path
/// may still say whether it was matched; in V3-flag, a flag's `from` at
/// its own seq is read; and in P1, V1, W1, N1 and L4-durable, a seq,
/// period or tick count of 2^53 - 1 is read.
#[test]
fn d28_near_misses_are_decided_as_the_reference_decides_them() {
    let no_record = json!([
        {"code": "bad-input", "where": "/records/0/id"},
        {"code": "unknown-record", "where": "/claims/0/record"},
        {"code": "unknown-record", "where": "/claims/1/record"},
        {"code": "unknown-record", "where": "/claims/2/record"},
    ]);
    let short = format!("sha256:{}", &"0a".repeat(32)[..63]);
    let capitals = format!("sha256:{}", "0A".repeat(32));
    for id in [short, capitals] {
        let batch = changed("place", "P3-three", |b| b["records"][0]["id"] = json!(id));
        assert_eq!(refused_with("place", &batch), no_record, "{id}");
    }
    let repeated = json!([{"code": "repeated-seq", "where": "/retractions/0/seq"}]);
    for (set, name, made) in [
        ("place", "P3-three", "claims"),
        ("standing", "W3", "records"),
    ] {
        let batch = changed(set, name, |b| {
            let of = b["retractions"][0]["of"].clone();
            let seq = b[made]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["id"] == of)
                .unwrap()["seq"]
                .clone();
            b["retractions"][0]["seq"] = seq;
        });
        assert_eq!(refused_with(set, &batch), repeated, "{name}");
    }
    let want = through("place", &changed("place", "P5-open", |_| {})).unwrap();
    for under in ["b2-s3", "b6-s1-s2"] {
        let batch = changed("place", "P5-open", |b| b["open"] = json!(["b7", under]));
        let Ok(got) = through("place", &batch) else {
            panic!("{under} may be open");
        };
        assert_eq!(got.decision, want.decision, "{under}");
    }
    for mode in ["b6", "b0"] {
        let batch = changed("place", "P5-open", |b| b["open"] = json!(["b7", mode]));
        assert_eq!(
            refused_with("place", &batch),
            json!([{"code": "bad-input", "where": "/open/1"}]),
            "{mode}"
        );
    }
    let adaptation = |setting: &str, next: &str| {
        changed("standing", "W1", |b| {
            let counts = &mut b["records"][0]["counts"];
            for name in ["copy", "open", "attach", "quoted-later-citation"] {
                counts[name] = json!("0");
            }
            counts["setting"] = json!(setting);
            counts["next-prompt"] = json!(next);
        })
    };
    assert!(through("standing", &adaptation("4294967295", "0")).is_ok());
    assert_eq!(
        refused_with("standing", &adaptation("4294967294", "2")),
        json!([{"code": "bad-input", "where": "/records/0/counts"}])
    );
    let no_path = changed("recall", "L1", |b| {
        b["records"][0].as_object_mut().unwrap().remove("path");
    });
    let other_path = changed("recall", "L1", |b| {
        b["records"][0]["path"] = json!("nowhere");
        b["records"][0]["matched"] = json!(false);
    });
    for batch in [no_path, other_path] {
        assert_eq!(
            refused_with("recall", &batch),
            json!([{"code": "bad-input", "where": "/records/0/path"}]),
            "{batch}"
        );
    }
    // A flag's `from` may be its own seq, at the flag and not after it
    // (reading 88): V3-flag's flag from its own seq is read, and taints no
    // record of the batch, which are all before it.
    let at_the_flag = changed("evidence", "V3-flag", |b| {
        b["taints"][0]["from"] = b["taints"][0]["seq"].clone();
    });
    let untainted = changed("evidence", "V3-flag", |b| b["taints"] = json!([]));
    let Ok(got) = through("evidence", &at_the_flag) else {
        panic!("a flag from its own seq is refused");
    };
    assert_eq!(
        got.decision,
        through("evidence", &untainted).unwrap().decision
    );
    // A seq, period or tick count of 2^53 - 1 is read, as the cases of
    // 2^53 are refused (reading 72): each builder's batch with its read seq
    // and its last seq there, and L4-durable's `now`, write period and
    // ticks there too, decides as the case does, read at that seq.
    let most = json!("9007199254740991");
    for (set, name, at) in [
        ("place", "P1", &["/claims/0/seq"][..]),
        ("evidence", "V1", &["/records/0/seq"]),
        ("standing", "W1", &["/records/1/seq"]),
        ("links", "N1", &["/records/1/seq"]),
        (
            "recall",
            "L4-durable",
            &[
                "/records/0/seq",
                "/now",
                "/records/0/written",
                "/records/0/ticks",
            ],
        ),
    ] {
        let want = through(set, &changed(set, name, |_| {})).unwrap();
        let batch = changed(set, name, |b| {
            b["read_seq"] = most.clone();
            for p in at {
                *b.pointer_mut(p).unwrap() = most.clone();
            }
        });
        let Ok(got) = through(set, &batch) else {
            panic!("{name}: 2^53 - 1 is refused");
        };
        assert_eq!(got.decision, want.decision, "{name}");
        assert_eq!(got.read, Seq(9_007_199_254_740_991), "{name}");
    }
}

/// The first two decided cases of a file whose names start with `prefix`.
fn two_batches(file: &str, prefix: &str) -> [Cer; 2] {
    let mut found = cases(file)
        .into_iter()
        .filter(|c| c.name().starts_with(prefix) && c.json["expect"].get("decision").is_some())
        .map(|c| c.batch().clone());
    [found.next().unwrap(), found.next().unwrap()]
}

/// X19's other half (`docs/contracts/reason.md`, reading 55): one
/// decision called from two callers, the shipped sets' method on one batch
/// and the free function over a second load of the same texts on another,
/// carries one rule-set id and hash in both stamps, the hash its rule-set
/// record holds.
#[test]
fn x19_two_callers_carry_one_rule_set() {
    let s = shipped();
    let again = pneuma_decide::load(pneuma_decide::TEXTS).unwrap();
    let period = PERIOD;
    let one = |c: &pneuma_rules::Compiled| {
        vec![RuleSetRef {
            set: c.id().to_string(),
            hash: c.hash().to_string(),
        }]
    };
    let [a, b] = two_batches("place", "P");
    let first = s
        .place_in_force(&s.place_facts(&a).unwrap(), period)
        .unwrap();
    let second = pneuma_decide::place_in_force(
        &again.place,
        &pneuma_decide::PlaceFacts::read(&b).unwrap(),
        period,
    )
    .unwrap();
    assert_eq!(
        (&first.stamp.rules, &second.stamp.rules),
        (&one(&s.place), &one(&s.place))
    );
    let [a, b] = two_batches("evidence", "V");
    let first = s.admit(&s.evidence_facts(&a).unwrap(), period).unwrap();
    let second =
        pneuma_decide::admit(&again.evidence, &again.evidence_facts(&b).unwrap(), period).unwrap();
    assert_eq!(
        (&first.stamp.rules, &second.stamp.rules),
        (&one(&s.evidence), &one(&s.evidence))
    );
    let [a, b] = two_batches("standing", "W");
    let first = s.standing(&s.standing_facts(&a).unwrap(), period).unwrap();
    let second =
        pneuma_decide::standing(&again.standing, &again.standing_facts(&b).unwrap(), period)
            .unwrap();
    assert_eq!(
        (&first.stamp.rules, &second.stamp.rules),
        (&one(&s.standing), &one(&s.standing))
    );
    let [a, b] = two_batches("recall", "L");
    let first = s.eligibility(&s.recall_facts(&a).unwrap()).unwrap();
    let second = pneuma_decide::abstain(&again.recall, &again.recall_facts(&b).unwrap()).unwrap();
    assert_eq!(
        (&first.stamp.rules, &second.stamp.rules),
        (&one(&s.recall), &one(&s.recall))
    );
    let [a, b] = two_batches("links", "N");
    let first = s.links(&s.link_facts(&a).unwrap(), period).unwrap();
    let second =
        pneuma_decide::links(&again.links, &again.link_facts(&b).unwrap(), period).unwrap();
    assert_eq!(
        (&first.stamp.rules, &second.stamp.rules),
        (&one(&s.links), &one(&s.links))
    );
    for (c, d) in s.sets().into_iter().zip(again.sets()) {
        assert_eq!(one(c), one(d));
        let record = pneuma_decide::rule_set_record(
            c,
            Seq(1),
            pneuma_evidence::time::parse("2026-12-07T00:00:00Z").unwrap(),
        );
        let pneuma_profile::Content::RuleSet(value) = &record.content else {
            panic!("{}: a rule-set record holds its set", c.id());
        };
        assert_eq!(pneuma_evidence::canon::digest(value), c.hash());
    }
}
