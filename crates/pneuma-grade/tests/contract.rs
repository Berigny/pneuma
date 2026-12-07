//! Foundation step F2.5: the crate against the contract's tables
//! (`docs/contracts/grades.md`):
//!
//! - section 1.1: `Item::ALL` and each item's factor;
//! - section 3: `Grade::ALL` and `Level::ALL` ascending in their derived
//!   order, the grades as the contract lists them;
//! - "Conformance": `GradeError::ALL` in its order, each with a case that
//!   gives it;
//! - "Ablation": `FinalStep::ALL` and `WindowRule::ALL` in its order, each
//!   part changing the case it names when removed, and some case of every
//!   file it reaches (foundation 2.5);
//! - section 4.4: the cases whose final grade a stricter reading of
//!   question 5's sixth would change, recomputed here by writing the
//!   standing set's one fact `thin(t)` from the counted grade instead of
//!   the capped one, through the shipped set.

// Reads the vector files, the contract and the rule sets from disk, which
// the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;

use common::{cases, code, compiled, contract, grade, int, levels, name, table, uint, windows};
use pneuma_grade::{
    counted_grade, final_grade, final_grade_without, recall_state_without, ticks_without,
    FinalStep, Grade, GradeError, History, Item, Level, Standing, WindowRule,
};
use pneuma_profile::period_of;
use pneuma_rules::{run, Atom};
use serde_json::Value;

/// A case's standing.
fn standing(v: &Value) -> Standing {
    Standing {
        cap: v["cap"].as_bool().unwrap(),
        demoted: v["demoted"].as_bool().unwrap(),
        disputed: v["disputed"].as_bool().unwrap(),
    }
}

/// A final case's counted grade.
fn counted(input: &Value) -> Grade {
    match input.get("counted") {
        Some(g) => grade(g),
        None => counted_grade(&levels(&input["levels"])),
    }
}

/// A final grade's name, or the error's code.
fn named(r: Result<pneuma_grade::Graded, GradeError>) -> String {
    match r {
        Ok(g) => g.grade.name().to_string(),
        Err(e) => e.code().to_string(),
    }
}

/// A final case's grade with one step left out, or without none.
fn final_result(case: &Value, without: Option<FinalStep>) -> String {
    let input = &case["input"];
    let s = standing(&input["standing"]);
    named(match without {
        None => final_grade(counted(input), &s),
        Some(step) => final_grade_without(counted(input), &s, step),
    })
}

/// A windows or ladder case's ticks and states, with one rule left out, or
/// without none, as the generator's `window_result` reads them.
fn window_result(case: &Value, without: Option<WindowRule>) -> Vec<(u64, String)> {
    let input = &case["input"];
    let w = windows(&input["windows"]);
    let state = |g: Grade, age: i64, n: u64| {
        let r = match without {
            None => pneuma_grade::recall_state(g, age, n, &w),
            Some(rule) => recall_state_without(g, age, n, &w, rule),
        };
        r.map_or_else(|e| e.code().to_string(), |s| s.name().to_string())
    };
    let ticks = |h: &History, now: i64| match without {
        None => pneuma_grade::ticks(h, now, &w),
        Some(rule) => ticks_without(h, now, &w, rule),
    };
    if input.get("spans").is_some() {
        let spans = input["spans"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| (uint(&s["age"]), grade(&s["grade"])))
            .collect();
        let h = match History::new(int(&input["write_period"]), spans) {
            Ok(h) => h,
            Err(e) => return vec![(0, e.code().to_string())],
        };
        let mut out = Vec::new();
        for r in input["runs"].as_array().unwrap() {
            let period = int(&r["period"]);
            match ticks(&h, period) {
                Ok(n) => out.push((n, state(grade(&r["grade"]), period - h.write(), n))),
                Err(e) => return vec![(0, e.code().to_string())],
            }
        }
        for a in 0..=uint(&input["series_to_age"]) {
            let age = i64::try_from(a).unwrap();
            let n = ticks(&h, h.write() + age).unwrap();
            out.push((n, state(h.at_start(a), age, n)));
        }
        return out;
    }
    let g = grade(&input["grade"]);
    let n = uint(&input["ticks"]);
    let age = match input.get("written") {
        Some(written) => {
            let at = |v: &Value| evidence_core::time::parse(v.as_str().unwrap()).unwrap();
            period_of(at(&input["now"])).0 - period_of(at(written)).0
        }
        None => int(&input["age"]),
    };
    vec![(n, state(g, age, n))]
}

#[test]
fn section_1_1_lists_every_item_with_its_factor() {
    let rows = table(&contract(), "Factor");
    let listed: Vec<(&str, &str)> = rows.iter().map(|r| (r[0].as_str(), code(&r[1]))).collect();
    let ours: Vec<(&str, &str)> = Item::ALL
        .iter()
        .map(|i| (i.factor().name(), i.name()))
        .collect();
    assert_eq!(listed, ours);
    for i in Item::ALL {
        assert_eq!(Item::from_name(i.name()), Some(i));
    }
    assert_eq!(Item::from_name("Object"), None);
}

#[test]
fn section_3_orders_the_grades_and_the_levels_lowest_first() {
    // `<` compares grades and levels by their declared order, so the
    // derived order must be the contract's, Thin below Disputed included.
    let text = contract();
    let line = text
        .lines()
        .find_map(|l| l.strip_prefix("- Grades in DSS's order, lowest first: "))
        .unwrap();
    let listed: Vec<String> = line
        .split_once('.')
        .unwrap()
        .0
        .split(", ")
        .map(str::to_lowercase)
        .collect();
    let ours: Vec<&str> = Grade::ALL.iter().map(|g| g.name()).collect();
    assert_eq!(listed, ours);
    assert!(Grade::ALL.windows(2).all(|w| w[0] < w[1]));
    assert!(Grade::Thin < Grade::Disputed && Grade::Disputed < Grade::Established);
    assert!(Level::ALL.windows(2).all(|w| w[0] < w[1]));
    for (n, l) in Level::ALL.into_iter().enumerate() {
        assert_eq!(l.value(), n as u8);
    }
}

#[test]
fn conformance_lists_every_error_code_in_order_with_a_case_that_gives_it() {
    let rows = table(&contract(), "Code");
    let codes: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let ours: Vec<&str> = GradeError::ALL.iter().map(|e| e.code()).collect();
    assert_eq!(codes, ours);
    for e in GradeError::ALL {
        assert_eq!(e.to_string(), e.code());
    }
    let every: BTreeMap<String, Value> = [
        "levels.json",
        "scores.json",
        "final.json",
        "windows.json",
        "ladder.json",
        "claims.json",
    ]
    .iter()
    .flat_map(|f| cases(f))
    .map(|c| (name(&c).to_string(), c))
    .collect();
    for r in &rows {
        let case = &every[code(&r[2])];
        assert_eq!(case["error"], code(&r[0]), "{}", r[2]);
        // The crate gives it too: the vector tests compare every error.
    }
}

#[test]
fn ablation_lists_every_part_and_removing_each_changes_its_case() {
    let rows = table(&contract(), "Part");
    let parts: Vec<&str> = rows.iter().map(|r| code(&r[0])).collect();
    let ours: Vec<&str> = FinalStep::ALL
        .iter()
        .map(|s| s.name())
        .chain(WindowRule::ALL.iter().map(|r| r.name()))
        .collect();
    assert_eq!(parts, ours);
    let all: BTreeMap<String, Value> = ["final.json", "windows.json", "ladder.json"]
        .iter()
        .flat_map(|f| cases(f))
        .map(|c| (name(&c).to_string(), c))
        .collect();
    for r in &rows {
        let part = code(&r[0]);
        let case = &all[code(&r[3])];
        if let Some(step) = FinalStep::ALL.into_iter().find(|s| s.name() == part) {
            assert_eq!(code(&r[1]), "FinalStep::ALL");
            assert_eq!(code(&r[2]), "final_grade_without");
            assert_ne!(
                final_result(case, Some(step)),
                final_result(case, None),
                "{part}"
            );
        } else {
            let rule = WindowRule::ALL
                .into_iter()
                .find(|w| w.name() == part)
                .unwrap();
            assert_eq!(code(&r[1]), "WindowRule::ALL");
            let seam = code(&r[2]);
            assert!(seam == "ticks_without" || seam == "recall_state_without");
            assert_ne!(
                window_result(case, Some(rule)),
                window_result(case, None),
                "{part}"
            );
        }
    }
}

#[test]
fn removing_any_part_changes_some_case_and_each_seam_ignores_the_others_parts() {
    let finals = cases("final.json");
    for step in FinalStep::ALL {
        assert!(
            finals
                .iter()
                .any(|c| final_result(c, Some(step)) != final_result(c, None)),
            "{}",
            step.name()
        );
    }
    let timed: Vec<Value> = cases("windows.json")
        .into_iter()
        .chain(cases("ladder.json"))
        .collect();
    for rule in WindowRule::ALL {
        assert!(
            timed
                .iter()
                .any(|c| window_result(c, Some(rule)) != window_result(c, None)),
            "{}",
            rule.name()
        );
    }
    // Each seam reads only its own rules: removing one of the other
    // seam's changes nothing it gives.
    let w = windows(&timed[0]["input"]["windows"]);
    for rule in [
        WindowRule::ThinRollOff,
        WindowRule::DisputedExpiry,
        WindowRule::FadeOut,
    ] {
        for c in &timed {
            let input = &c["input"];
            let Some(spans) = input.get("spans") else {
                continue;
            };
            let spans = spans
                .as_array()
                .unwrap()
                .iter()
                .map(|s| (uint(&s["age"]), grade(&s["grade"])))
                .collect();
            let Ok(h) = History::new(int(&input["write_period"]), spans) else {
                continue;
            };
            let w = windows(&input["windows"]);
            for r in input["runs"].as_array().unwrap() {
                let p = int(&r["period"]);
                assert_eq!(
                    ticks_without(&h, p, &w, rule),
                    pneuma_grade::ticks(&h, p, &w)
                );
            }
        }
    }
    for rule in [WindowRule::FadeTick, WindowRule::EstablishedAtStart] {
        for g in Grade::ALL {
            for age in -1..30 {
                for n in 0..5 {
                    assert_eq!(
                        recall_state_without(g, age, n, &w, rule),
                        pneuma_grade::recall_state(g, age, n, &w)
                    );
                }
            }
        }
    }
}

/// Question 5's sixth reading and the two stricter ones (section 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    /// The cap before the mark: `thin(t)` from the grade counted and
    /// capped.
    Default,
    /// The lowest level before the cap: `thin(t)` from the counted grade.
    LowestLevel,
    /// The cap wins: `thin(t)` only for an uncapped record counted Thin.
    CapWins,
}

/// Whether plain code writes `thin(t)` for a record a contradiction names,
/// under each reading: the one fact that differs between them, written
/// from the two grades `final_grade` returns beside the final one.
fn thin_fact(counted: Grade, cap: bool, reading: Reading) -> bool {
    let graded = final_grade(
        counted,
        &Standing {
            cap,
            ..Standing::default()
        },
    )
    .unwrap();
    match reading {
        Reading::Default => graded.capped == Grade::Thin,
        Reading::LowestLevel => graded.counted == Grade::Thin,
        Reading::CapWins => graded.counted == Grade::Thin && !cap,
    }
}

/// A final case's grade under a reading: its facts with `thin(t)` written
/// as the reading writes it, run through the shipped standing set.
fn under(case: &Value, reading: Reading) -> String {
    let set = compiled("standing");
    let input = &case["input"];
    let target = input["target"].as_str().unwrap();
    let cap = input["standing"]["cap"].as_bool().unwrap();
    let c = counted(input);
    let mut f = set.facts();
    let mut contradicted = false;
    for atom in input["facts"].as_array().unwrap() {
        let parts: Vec<&str> = atom
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap())
            .collect();
        contradicted |= parts[0] == "contradicts" && parts[2] == target;
        if parts[0] != "thin" {
            f.insert(Atom::new(parts)).unwrap();
        }
    }
    if contradicted && thin_fact(c, cap, reading) {
        f.insert(Atom::new(["thin", target])).unwrap();
    }
    let held = run(&f).unwrap().held();
    let s = Standing {
        cap,
        demoted: held.contains(&Atom::new(["demoted", target])),
        disputed: held.contains(&Atom::new(["disputed", target])),
    };
    named(final_grade(c, &s))
}

#[test]
fn section_4_4_lists_exactly_the_cases_a_stricter_reading_changes() {
    let readings = [Reading::Default, Reading::LowestLevel, Reading::CapWins];
    let mut changed = Vec::new();
    for case in cases("final.json") {
        if case["input"].get("facts").is_none() {
            continue;
        }
        let got: Vec<String> = readings.iter().map(|r| under(&case, *r)).collect();
        // The default reading is the vectors'.
        assert_eq!(
            got[0],
            case["expect"]["grade"].as_str().unwrap(),
            "{}",
            name(&case)
        );
        if got.iter().any(|g| *g != got[0]) {
            let mut row = vec![name(&case).to_string()];
            row.extend(got);
            changed.push(row);
        }
    }
    let rows = table(&contract(), "Vector case");
    let listed: Vec<Vec<String>> = rows
        .iter()
        .map(|r| r[..4].iter().map(|c| code(c).to_string()).collect())
        .collect();
    assert_eq!(listed, changed);
    // DSS's case at test_soil_grade.py:160-162, levels (1, 1, 1) capped and
    // contradicted, is Disputed here and Thin when the cap wins.
    assert!(changed
        .iter()
        .any(|r| r == &["T22-capped-thin-marked", "disputed", "disputed", "thin"]));
}
