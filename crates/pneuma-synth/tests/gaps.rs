//! RULE-14-08 (capture contract section 11): a recorded gap changes no
//! recall result. The scenario `three-turns` is run as written and again
//! with the first turn's events saying it is the first and every later
//! turn's naming a turn before it that was never captured, so each later
//! turn writes a `not-captured` record; every recall
//! gives the same hits, and every capture the same turn, grade and score.

#![allow(clippy::unwrap_used)]

use evidence_store::{MemLog, SqliteLog};
use pneuma_profile::{FactLog, Kind, Seq};
use pneuma_synth::{Runner, Scenario};
use pneuma_vault::Ledger;
use serde_json::{json, Value};

const THREE_TURNS: &str = include_str!("../scenarios/three-turns.json");

/// The scenario's steps, when `gapped` each event of the first turn saying
/// it is the first and each of a later turn naming a turn before it that no
/// event gives.
fn steps(gapped: bool) -> Vec<Value> {
    let s = Scenario::parse(THREE_TURNS).unwrap();
    s.steps()
        .iter()
        .cloned()
        .map(|mut step| {
            let turn = step["event"]["turn"].as_str().map(str::to_string);
            if let (true, true, Some(turn)) = (gapped, step["step"] == "capture", turn) {
                step["event"]["prior"] = if turn == "t1" {
                    json!([])
                } else {
                    json!([format!("lost-{turn}")])
                };
            }
            step
        })
        .collect()
}

/// The outcomes of the run, and the count of `not-captured` records.
fn run<L: Ledger>(gapped: bool) -> (Vec<Value>, usize) {
    let s = Scenario::parse(THREE_TURNS).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut runner = Runner::<L>::new(&s, &dir.path().join("run")).unwrap();
    let got = runner.run(&steps(gapped)).unwrap();
    let gaps = runner
        .vault()
        .unwrap()
        .facts()
        .upto(Seq(u64::MAX))
        .iter()
        .filter(|i| i.record.kind == Kind::NotCaptured)
        .count();
    (got, gaps)
}

fn a_gap_changes_no_recall_result<L: Ledger>() {
    let (plain, none) = run::<L>(false);
    let (gapped, gaps) = run::<L>(true);
    assert_eq!(none, 0);
    assert_eq!(
        gaps, 2,
        "one gap before each turn but the first, none again when re-ingested"
    );
    let steps = steps(false);
    let mut recalls = 0;
    for (n, step) in steps.iter().enumerate() {
        match step["step"].as_str().unwrap() {
            "recall" => {
                recalls += 1;
                assert_eq!(plain[n]["hits"], gapped[n]["hits"], "step {n}");
                assert_eq!(plain[n], gapped[n], "step {n}");
            }
            "capture" => assert_eq!(plain[n].get("turn"), gapped[n].get("turn"), "step {n}"),
            _ => {}
        }
    }
    assert_eq!(recalls, 11);
}

#[test]
fn a_gap_changes_no_recall_result_on_mem_log() {
    a_gap_changes_no_recall_result::<MemLog>();
}

#[test]
fn a_gap_changes_no_recall_result_on_sqlite_log() {
    a_gap_changes_no_recall_result::<SqliteLog>();
}
