//! Foundation step F2.5 against `spikes/vectors/grades/`
//! (`docs/contracts/grades.md`, T1 to T22 and the claims):
//!
//! - `levels.json`: counts to levels, and levels to the lowest level, the
//!   counted grade and the product (T1-T4, T6).
//! - `scores.json`: display values and the score; design 5's example as
//!   items; the score beside the tier (T1, T7, T8).
//! - `final.json`: the counted, capped and final grades and the tier, or
//!   the error; and the standing each case gives is what the shipped
//!   standing set concludes over its facts, whose `thin` fact reads the
//!   grade counted and capped (T5, T15-T19, T22; readings 1, 6 and 9).
//! - `windows.json`: the recall state, and T9's times to periods through
//!   the profile (T5, T9, T10, T20, T22).
//! - `ladder.json`: fade ticks and states over a grade history (T5,
//!   T10-T14, T20, T22).
//! - `claims.json`: every claim, recomputed from the crate, the shipped
//!   decay and standing sets, the profile's periods and the crate's source
//!   (T15's order, T21).

// Reads the vector files, the rule sets and the crate's source from disk,
// which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeSet;

use common::{
    cases, compiled, count, grade, int, levels, levels_json, name, root, thin_fact, tier_json,
    uint, windows, Reading,
};
use pneuma_evidence::time::{self, Timestamp};
use pneuma_grade::{
    constraint_and_adaptation, counted_grade, display, final_grade, intact_count,
    levels as levels_of, product, recall_state, ticks, tier, Counts, Factor, Grade, GradeError,
    History, IntactChecks, Item, Level, Levels, RecallState, Standing, Windows,
};
use pneuma_profile::{period_of, PERIOD_SECS};
use pneuma_rules::{run, Atom, Param};
use serde_json::{json, Map, Value};

/// Counts from the vectors' `{intact, linked, constraint, adaptation}`.
fn counts(v: &Value) -> Counts {
    Counts {
        intact: count(&v["intact"]),
        linked: count(&v["linked"]),
        constraint: count(&v["constraint"]),
        adaptation: count(&v["adaptation"]),
    }
}

fn counts_json(c: &Counts) -> Value {
    json!({
        "intact": c.intact.to_string(),
        "linked": c.linked.to_string(),
        "constraint": c.constraint.to_string(),
        "adaptation": c.adaptation.to_string(),
    })
}

/// Every triple of levels, intact first, in the generator's order.
fn triples() -> Vec<Levels> {
    let mut out = Vec::new();
    for intact in Level::ALL {
        for linked in Level::ALL {
            for constraint_and_adaptation in Level::ALL {
                out.push(Levels {
                    intact,
                    linked,
                    constraint_and_adaptation,
                });
            }
        }
    }
    out
}

/// The members of `expect` that `got` also has, so a case's optional
/// members are compared only where it gives them.
fn only(got: Value, expect: &Value) -> Value {
    let keys: BTreeSet<&String> = expect.as_object().unwrap().keys().collect();
    let got = got.as_object().unwrap();
    for key in &keys {
        assert!(got.contains_key(*key), "no value for expected {key}");
    }
    Value::Object(
        got.iter()
            .filter(|(k, _)| keys.contains(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<Map<_, _>>(),
    )
}

/// A case's result as the vectors write it: its `expect`, or its `error`.
fn outcome(case: &Value) -> Result<&Value, &str> {
    match (case.get("expect"), case.get("error")) {
        (Some(e), None) => Ok(e),
        (None, Some(e)) => Err(e.as_str().unwrap()),
        _ => panic!("{}: expect or error, not both", name(case)),
    }
}

// ---------------------------------------------------------------------------
// levels.json and scores.json

#[test]
fn t1_t2_t3_t4_t6_every_levels_case_holds() {
    let all = cases("levels.json");
    assert_eq!(all.len(), 115);
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let expect = outcome(case).unwrap();
        let got = if let Some(v) = input.get("count") {
            json!({"level": Level::from_count(uint(v)).value()})
        } else if let Some(v) = input.get("counts") {
            let c = counts(v);
            let l = levels_of(&c);
            json!({
                "constraint_and_adaptation_count": constraint_and_adaptation(&c).to_string(),
                "levels": levels_json(&l),
                "grade": counted_grade(&l).name(),
                "product": product(&l).to_string(),
            })
        } else {
            let l = levels(&input["levels"]);
            json!({
                "lowest": l.lowest().value(),
                "grade": counted_grade(&l).name(),
                "product": product(&l).to_string(),
            })
        };
        assert_eq!(&only(got, expect), expect, "{n}");
    }
}

#[test]
fn t1_t7_t8_every_scores_case_holds() {
    let all = cases("scores.json");
    assert_eq!(all.len(), 70);
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let expect = outcome(case).unwrap();
        let got = if let Some(items) = input.get("items") {
            // Each item is one of section 1.1's kinds, listed under the count
            // it adds to; the counts are the lists' lengths.
            let mut c = Counts::default();
            for factor in Factor::ALL {
                for item in items[factor.name()].as_array().unwrap() {
                    let item = Item::from_name(item.as_str().unwrap()).unwrap();
                    assert_eq!(item.factor(), factor, "{n}: {}", item.name());
                    match factor {
                        Factor::Intact => c.intact += 1,
                        Factor::Linked => c.linked += 1,
                        Factor::Constraint => c.constraint += 1,
                        Factor::Adaptation => c.adaptation += 1,
                    }
                }
            }
            assert_eq!(items.as_object().unwrap().len(), 4, "{n}");
            let l = levels_of(&c);
            json!({
                "counts": counts_json(&c),
                "levels": levels_json(&l),
                "display": display::values(&l),
                "grade": counted_grade(&l).name(),
                "score": display::score(&l),
                "product": product(&l).to_string(),
            })
        } else if let Some(records) = input.get("records") {
            // Recall orders by tier first (design 7), never by the score.
            let mut out = Vec::new();
            let mut first: Option<(usize, u8)> = None;
            for (i, r) in records.as_array().unwrap().iter().enumerate() {
                let l = levels(&r["levels"]);
                let g = counted_grade(&l);
                let t = tier(g).unwrap_or(0);
                if first.is_none_or(|(_, best)| t > best) {
                    first = Some((i, t));
                }
                out.push(json!({"grade": g.name(), "score": display::score(&l), "tier": tier_json(tier(g))}));
            }
            json!({"records": out, "first": first.unwrap().0})
        } else {
            let l = levels(&input["levels"]);
            json!({
                "display": display::values(&l),
                "score": display::score(&l),
                "full": display::score(&l) == display::FULL_SCORE,
            })
        };
        assert_eq!(&only(got, expect), expect, "{n}");
    }
}

// ---------------------------------------------------------------------------
// final.json

/// A case's standing, as the vectors give it.
fn standing(v: &Value) -> Standing {
    let flag = |name: &str| v[name].as_bool().unwrap();
    Standing {
        cap: flag("cap"),
        demoted: flag("demoted"),
        disputed: flag("disputed"),
    }
}

/// A case's counted grade: its levels', or the `counted` it gives instead.
fn counted_of(input: &Value) -> Grade {
    match input.get("counted") {
        Some(g) => grade(g),
        None => counted_grade(&levels(&input["levels"])),
    }
}

#[test]
fn t5_t15_t19_t22_every_final_case_holds() {
    let all = cases("final.json");
    assert_eq!(all.len(), 43);
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let got = final_grade(counted_of(input), &standing(&input["standing"]));
        match (outcome(case), got) {
            (Ok(expect), Ok(g)) => {
                let got = json!({
                    "counted": g.counted.name(),
                    "capped": g.capped.name(),
                    "grade": g.grade.name(),
                    "tier": tier_json(tier(g.grade)),
                });
                assert_eq!(&got, expect, "{n}");
            }
            (Err(code), Err(e)) => assert_eq!(e.code(), code, "{n}"),
            (want, got) => panic!("{n}: want {want:?}, got {got:?}"),
        }
    }
}

#[test]
fn each_final_standing_is_the_standing_sets_over_its_facts() {
    // A case's demoted and disputed are what the shipped set concludes over
    // the facts it carries (reading 9), and its fact thin(t), where a
    // contradiction names t, is plain code's: written from the grade
    // counted and capped (reading 6, the one switch of section 4.4), by
    // the shared thin_fact under the default reading.
    let set = compiled("standing");
    let mut ran = 0;
    for case in cases("final.json") {
        let n = name(&case);
        let input = &case["input"];
        let Some(facts) = input.get("facts") else {
            assert!(n.contains("-refused-"), "{n}: a case without facts");
            continue;
        };
        let target = input["target"].as_str().unwrap();
        let s = standing(&input["standing"]);
        let mut f = set.facts();
        let mut contradicted = false;
        let mut thin = false;
        for atom in facts.as_array().unwrap() {
            let parts: Vec<&str> = atom
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_str().unwrap())
                .collect();
            contradicted |= parts[0] == "contradicts" && parts[2] == target;
            if parts[0] == "thin" {
                assert_eq!(parts[1], target, "{n}: thin names only the target");
                thin = true;
            }
            f.insert(Atom::new(parts)).unwrap();
        }
        let written = thin_fact(counted_of(input), s.cap, Reading::Default);
        assert_eq!(thin, contradicted && written, "{n}: thin(t)");
        let done = run(&f).unwrap();
        assert!(done.undecided().is_empty(), "{n}");
        let held = done.held();
        let holds = |pred: &str| held.contains(&Atom::new([pred, target]));
        assert_eq!(holds("demoted"), s.demoted, "{n}: demoted");
        assert_eq!(holds("disputed"), s.disputed, "{n}: disputed");
        ran += 1;
    }
    assert_eq!(ran, 39);
}

// ---------------------------------------------------------------------------
// windows.json and ladder.json

/// A time the vectors write as CER writes it.
fn at(v: &Value) -> Timestamp {
    time::parse(v.as_str().unwrap()).unwrap()
}

#[test]
fn t5_t9_t10_t20_t22_every_windows_case_holds() {
    let all = cases("windows.json");
    assert_eq!(all.len(), 46);
    let mut timed = 0;
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let w = windows(&input["windows"]);
        let g = grade(&input["grade"]);
        let got = if input.get("written").is_some() {
            // T9: periods from the store's times, through the profile.
            timed += 1;
            let write = period_of(at(&input["written"])).0;
            let now = period_of(at(&input["now"])).0;
            recall_state(g, now - write, uint(&input["ticks"]), &w).map(|s| {
                json!({
                    "write_period": write.to_string(),
                    "now_period": now.to_string(),
                    "age": (now - write).to_string(),
                    "state": s.name(),
                })
            })
        } else {
            recall_state(g, int(&input["age"]), uint(&input["ticks"]), &w)
                .map(|s| json!({"state": s.name(), "tier": tier_json(tier(g))}))
        };
        match (outcome(case), got) {
            (Ok(expect), Ok(got)) => assert_eq!(&got, expect, "{n}"),
            (Err(code), Err(e)) => assert_eq!(e.code(), code, "{n}"),
            (want, got) => panic!("{n}: want {want:?}, got {got:?}"),
        }
    }
    assert_eq!(timed, 8);
}

/// A ladder case's history.
pub fn history(input: &Value) -> Result<History, GradeError> {
    let spans = input["spans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (uint(&s["age"]), grade(&s["grade"])))
        .collect();
    History::new(int(&input["write_period"]), spans)
}

/// A ladder case's runs and series, as the vectors write them.
fn ladder(input: &Value, w: &Windows) -> Result<Value, GradeError> {
    let h = history(input)?;
    let mut runs = Vec::new();
    let mut before = 0;
    for r in input["runs"].as_array().unwrap() {
        let period = int(&r["period"]);
        let age = period - h.write();
        let g = grade(&r["grade"]);
        let n = ticks(&h, period, w)?;
        // A run's grade is the history's as its period starts, or, after a
        // change received in it, the history's as the next starts.
        let a = u64::try_from(age).unwrap();
        assert!(g == h.at_start(a) || g == h.at_start(a + 1));
        runs.push(json!({
            "age": age.to_string(),
            "ticks": n.to_string(),
            "new_ticks": (n - before).to_string(),
            "state": recall_state(g, age, n, w)?.name(),
        }));
        before = n;
    }
    let mut series = Vec::new();
    for a in 0..=uint(&input["series_to_age"]) {
        let g = h.at_start(a);
        let age = i64::try_from(a).unwrap();
        let n = ticks(&h, h.write() + age, w)?;
        series.push(json!({
            "age": a.to_string(),
            "grade": g.name(),
            "ticks": n.to_string(),
            "state": recall_state(g, age, n, w)?.name(),
        }));
    }
    Ok(json!({"runs": runs, "series": series}))
}

#[test]
fn t5_t10_t14_t20_t22_every_ladder_case_holds() {
    let all = cases("ladder.json");
    assert_eq!(all.len(), 23);
    for case in &all {
        let n = name(case);
        let input = &case["input"];
        let got = ladder(input, &windows(&input["windows"]));
        match (outcome(case), got) {
            (Ok(expect), Ok(got)) => assert_eq!(&got, expect, "{n}"),
            (Err(code), Err(e)) => assert_eq!(e.code(), code, "{n}"),
            (want, got) => panic!("{n}: want {want:?}, got {got:?}"),
        }
    }
}

// ---------------------------------------------------------------------------
// claims.json

/// A time `ms` milliseconds from 1970-01-01T00:00:00Z.
fn millis(ms: i64) -> Timestamp {
    Timestamp {
        secs: ms.div_euclid(1000),
        nanos: u32::try_from(ms.rem_euclid(1000) * 1_000_000).unwrap(),
    }
}

/// The first and last milliseconds after a write at which a record has
/// this age: written in the last or the first millisecond of its period.
/// Each is checked through the profile's periods, one millisecond either
/// side.
fn duration(age: i64) -> (i64, i64) {
    let period = PERIOD_SECS * 1000;
    let age_at =
        |written: i64, ms: i64| period_of(millis(written + ms)).0 - period_of(millis(written)).0;
    let (late, early) = (period - 1, 0);
    let earliest = age * period - (period - 1);
    let latest = age * period;
    for (written, ms) in [(late, earliest), (early, latest)] {
        assert_eq!(age_at(written, ms), age);
        assert_eq!(age_at(written, ms - 1), age - 1);
    }
    (earliest, latest)
}

/// Every claim, by name.
fn claim(n: &str, input: &Value) -> Value {
    let all = triples();
    let decay_windows = |rs: &pneuma_rules::RuleSet| {
        let get = |name: &str| match rs.params().get(name) {
            Some(Param::Integer(v)) => *v,
            other => panic!("{name}: {other:?}"),
        };
        json!({
            "thin_rolloff": get("thin_rolloff"),
            "disputed_expiry": get("disputed_expiry"),
            "fade_every": get("fade_every"),
            "fade_out": get("fade_out"),
        })
    };
    match n {
        "claim-grades-over-64-triples" => {
            let tally = |g: Grade| {
                all.iter()
                    .filter(|l| counted_grade(l) == g)
                    .count()
                    .to_string()
            };
            assert!(all.iter().all(|l| counted_grade(l) != Grade::Disputed));
            json!({"grade_counts": {
                "collapsed": tally(Grade::Collapsed),
                "thin": tally(Grade::Thin),
                "established": tally(Grade::Established),
                "durable": tally(Grade::Durable),
            }})
        }
        "claim-11-products" => {
            let mut ps: Vec<_> = all.iter().map(product).collect();
            // By value: n/d is (27n/d)/27, since d divides 27.
            ps.sort_by_key(|p| u32::from(p.numerator()) * 27 / u32::from(p.denominator()));
            ps.dedup();
            json!({"products": ps.iter().map(ToString::to_string).collect::<Vec<_>>()})
        }
        "claim-24-scores" => {
            let scores: BTreeSet<u16> = all.iter().map(display::score).collect();
            json!({"scores": scores})
        }
        "claim-full-score" => {
            let full: Vec<Value> = all
                .iter()
                .filter(|l| display::score(l) == display::FULL_SCORE)
                .map(levels_json)
                .collect();
            let top = Levels {
                intact: Level::L3,
                linked: Level::L3,
                constraint_and_adaptation: Level::L3,
            };
            json!({"score": display::FULL_SCORE, "display": display::values(&top), "only_at": full})
        }
        "claim-design-5-example" => {
            assert_eq!(input["cases"], "scores.json T7");
            let scores: Vec<Value> = cases("scores.json")
                .iter()
                .filter(|c| name(c).starts_with("T7-"))
                .map(|c| {
                    let counts = counts(&c["expect"]["counts"]);
                    Value::from(display::score(&levels_of(&counts)))
                })
                .collect();
            json!({"scores": scores})
        }
        "claim-recall-tiers" => {
            let tiers: Map<String, Value> = Grade::ALL
                .iter()
                .map(|g| (g.name().to_string(), tier_json(tier(*g))))
                .collect();
            let names: Vec<&str> = Grade::ALL.iter().map(|g| g.name()).collect();
            assert_eq!(input["grades"], json!(names));
            json!({"tiers": tiers})
        }
        "T15-order" => {
            let steps: Map<String, Value> = Grade::ALL
                .iter()
                .rev()
                .map(|g| (g.name().to_string(), json!(g.step_down().name())))
                .collect();
            json!({"one_step_down": steps})
        }
        "claim-windows" => {
            let set = compiled("decay");
            assert_eq!(input["set"], set.id());
            let period = match set.rule_set().params().get("period_secs") {
                Some(Param::Integer(v)) => *v,
                other => panic!("period_secs: {other:?}"),
            };
            assert_eq!(
                period, PERIOD_SECS,
                "the decay set's period is the profile's"
            );
            json!({
                "hash": set.hash(),
                "windows": decay_windows(set.rule_set()),
                "period_millis": (period * 1000).to_string(),
            })
        }
        "claim-standing-set" => {
            let set = compiled("standing");
            assert_eq!(input["set"], set.id());
            json!({"hash": set.hash()})
        }
        "claim-thin-rolls-off-within-4-days"
        | "claim-disputed-expires-4-to-8-days-after"
        | "claim-faded-80-to-84-days-after" => {
            // The age at which each leaves recall, under the first windows,
            // as milliseconds from its write.
            let w = windows(&decay_windows(compiled("decay").rule_set()));
            let age = int(&input["age"]);
            let est = History::new(0, vec![(0, Grade::Established)]).unwrap();
            let state = |a: i64| {
                let g = match n {
                    "claim-thin-rolls-off-within-4-days" => Grade::Thin,
                    "claim-disputed-expires-4-to-8-days-after" => Grade::Disputed,
                    _ => Grade::Established,
                };
                recall_state(g, a, ticks(&est, a, &w).unwrap(), &w).unwrap()
            };
            assert_eq!(state(age - 1), RecallState::In, "{n}");
            assert_ne!(state(age), RecallState::In, "{n}");
            let (earliest, latest) = duration(age);
            json!({"earliest_millis": earliest.to_string(), "latest_millis": latest.to_string()})
        }
        "claim-reading-8-intact-values" => {
            let mut values = BTreeSet::new();
            for bits in 0..64u8 {
                let bit = |i: u8| bits & (1 << i) != 0;
                let value = intact_count(&IntactChecks {
                    object: bit(0),
                    hash: bit(1),
                    decrypts: bit(2),
                    schema: bit(3),
                    provenance: bit(4),
                    capture_path: bit(5),
                });
                // Reading 8: any one of the four checks failing sets intact
                // to 0, whatever the labels.
                let checks_pass = (0..4).all(bit);
                assert_eq!(value == 0, !checks_pass, "{n}: checks {bits:06b}");
                values.insert(value);
            }
            let levels: BTreeSet<u8> = values
                .iter()
                .map(|v| Level::from_count(u64::from(*v)).value())
                .collect();
            json!({
                "intact_counts": values.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "levels": levels,
            })
        }
        _ if n.starts_with("claim-reading-7-linked-") => {
            let c = counts(&input["counts"]);
            json!({"linked_count": c.linked.to_string(), "levels": levels_json(&levels_of(&c))})
        }
        "T21-no-floats" => {
            let src = sources(&root().join(input["source"].as_str().unwrap()));
            assert!(src.iter().any(|(f, _)| f == "lib.rs") && src.len() >= 8);
            let types: Vec<&str> = input["types"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t.as_str().unwrap())
                .collect();
            json!({"found": float_types(&src, &types)})
        }
        _ => panic!("{n}: a claim this test does not know"),
    }
}

/// Each `file:line: type` where a source file names one of `types` as a
/// word of its own.
fn float_types(files: &[(String, String)], types: &[&str]) -> Vec<String> {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut found = Vec::new();
    for (file, text) in files {
        for (i, line) in text.lines().enumerate() {
            for t in types {
                for (at, _) in line.match_indices(t) {
                    let before = line[..at].chars().next_back();
                    let after = line[at + t.len()..].chars().next();
                    if !before.is_some_and(word) && !after.is_some_and(word) {
                        found.push(format!("{file}:{}: {t}", i + 1));
                    }
                }
            }
        }
    }
    found
}

/// The source files of a folder, by name: every one a Rust file.
fn sources(dir: &std::path::Path) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let path = e.unwrap().path();
            assert_eq!(path.extension().unwrap(), "rs", "{}", path.display());
            let file = path.file_name().unwrap().to_str().unwrap().to_string();
            (file, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
    files.sort();
    files
}

#[test]
fn every_claim_holds() {
    let all = cases("claims.json");
    assert_eq!(all.len(), 17);
    for case in &all {
        let n = name(case);
        let expect = outcome(case).unwrap();
        assert_eq!(&claim(n, &case["input"]), expect, "{n}");
    }
}

#[test]
fn the_float_scan_finds_a_planted_float() {
    // T21's scan is not vacuous: a planted line naming each type is found,
    // and a name that only contains one is not.
    let planted = [(
        "p.rs".to_string(),
        "let a: f32 = 0;\nlet f64_like = 1;\n(x as f64)\n".to_string(),
    )];
    assert_eq!(
        float_types(&planted, &["f32", "f64"]),
        ["p.rs:1: f32", "p.rs:3: f64"]
    );
}
