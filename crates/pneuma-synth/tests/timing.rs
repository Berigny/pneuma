//! The timing binaries and the `scale` job's driver (contract section 10):
//! the summaries, the arguments, the limits and verdicts, the fate cases'
//! facts, the seeded similarity entries, and every measure run end to end
//! over a small generated vault, in processes of their own.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use pneuma_similar::SimilarityModel;
use pneuma_synth::generate::Plan;
use pneuma_synth::timing::scale::{self, judged, limit, verdict, Ended};
use pneuma_synth::timing::{
    decimal, fate, line, measures, parse, similar, usage, Measure, Summary,
};
use serde_json::{json, Value};

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| s.to_string()).collect()
}

fn bin(name: &str) -> PathBuf {
    let scale = PathBuf::from(env!("CARGO_BIN_EXE_pneuma-time-scale"));
    scale
        .parent()
        .expect("a folder")
        .join(format!("pneuma-time-{name}"))
        .with_extension(std::env::consts::EXE_EXTENSION)
}

fn run(name: &str, args: &[&str]) -> (Option<i32>, Value, String) {
    let out = Command::new(bin(name)).args(args).output().expect("ran");
    let text = String::from_utf8(out.stdout).expect("utf-8");
    let v = serde_json::from_str(text.trim()).unwrap_or(Value::Null);
    (
        out.status.code(),
        v,
        String::from_utf8_lossy(&out.stderr).into(),
    )
}

#[test]
fn capture_wait_only_passes_with_a_complete_series_of_full_200_event_batches() {
    let judge = |batch: &str, samples: &str, complete: bool, p95: &str| {
        judged(
            Measure::CaptureWait,
            json!({
                "idle_batch": batch,
                "samples": samples,
                "requested_samples": "200",
                "complete": complete,
                "p95_us": p95,
                "partial": { "total": { "samples": "200", "p95_us": "1" } },
            }),
        )["verdict"]
            .clone()
    };
    assert_eq!(judge("200", "200", true, "250000"), "within");
    assert_eq!(judge("200", "200", true, "250001"), "within-3-times");
    assert_eq!(judge("200", "20", false, "250001"), "within-3-times");
    assert_eq!(judge("200", "20", false, "250000"), "not-measured");
    assert_eq!(judge("200", "0", false, "0"), "not-measured");
    assert_eq!(judge("64", "200", true, "1"), "report-only");
    assert_eq!(judge("", "200", true, "1"), "not-measured");
    assert_eq!(
        parse(
            Measure::CaptureWait,
            &strings(&["--root", "r", "--idle-batch", "64"])
        )
        .unwrap()
        .idle_batch,
        64
    );
    let args = strings(&["--root", "r", "--idle-batch", "128"]);
    assert!(parse(Measure::CaptureWait, &args).is_none());
    assert!(parse(Measure::Recount, &args).is_none());
}

#[test]
fn a_summary_takes_nearest_ranks() {
    let s = Summary::of((1..=20).rev().collect());
    assert_eq!(s.count(), 20);
    assert_eq!(s.median(), 10);
    assert_eq!(s.p95(), 19);
    assert_eq!(s.rank(100), 20);
    assert_eq!(s.rank(1), 1);
    assert_eq!(s.rank(0), 1);
    assert_eq!(s.max(), 20);
    assert_eq!(s.total(), 210);
    let one = Summary::of(vec![7]);
    assert_eq!(
        (one.median(), one.p95(), one.max(), one.total()),
        (7, 7, 7, 7)
    );
    let three = Summary::of(vec![30, 10, 20]);
    assert_eq!((three.median(), three.p95()), (20, 30));
    let none = Summary::default();
    assert_eq!(
        (none.median(), none.p95(), none.max(), none.total()),
        (0, 0, 0, 0)
    );
    assert_eq!(Summary::of(vec![u64::MAX, 1]).total(), u64::MAX);
    assert_eq!(
        three.to_value(),
        json!({"samples": "3", "median_us": "20", "p95_us": "30", "max_us": "30", "total_us": "60"})
    );
}

#[test]
fn a_line_names_its_measure_and_records() {
    let l = line(
        Measure::Recall,
        2000,
        &Summary::of(vec![5]),
        json!({"head": "9"}),
    );
    assert_eq!(l["measure"], "recall");
    assert_eq!(l["records"], "2000");
    assert_eq!(l["p95_us"], "5");
    assert_eq!(l["head"], "9");
}

#[test]
fn each_measure_has_a_name_its_binary_takes() {
    assert_eq!(Measure::ALL.len(), 11);
    for m in Measure::ALL {
        assert_eq!(Measure::of(m.name()), Some(m));
        assert!(bin(m.name()).exists(), "{}", m.name());
        assert!(usage(m).starts_with(&format!("usage: pneuma-time-{} ", m.name())));
    }
    assert_eq!(Measure::of("quote"), None);
    let at: Vec<&str> = Measure::ALL
        .iter()
        .filter(|m| !m.at_size())
        .map(|m| m.name())
        .collect();
    assert_eq!(at, ["fate", "similarity"]);
    // The writers come after the readers, the capture wait before the
    // recount, and erasure last.
    let order: Vec<&str> = Measure::ALL.iter().map(|m| m.name()).collect();
    assert_eq!(
        order,
        [
            "fate",
            "similarity",
            "write",
            "index",
            "recall",
            "verify",
            "memory",
            "checkpoint",
            "capture-wait",
            "recount",
            "erase"
        ]
    );
    let runs: Vec<u64> = Measure::ALL.iter().map(|m| m.default_runs()).collect();
    assert_eq!(runs, [1, 200, 1, 5, 200, 1, 1, 5, 200, 1, 5]);
}

#[test]
fn the_arguments_are_decimals_and_a_root() {
    assert_eq!(decimal("0"), Some(0));
    assert_eq!(decimal("193"), Some(193));
    for bad in ["", "01", "-1", "1.5", "x", "18446744073709551616"] {
        assert_eq!(decimal(bad), None, "{bad}");
    }
    let a = parse(Measure::Recall, &strings(&["--root", "r"])).unwrap();
    assert_eq!(a.root, PathBuf::from("r"));
    assert_eq!((a.records, a.seed, a.runs), (50_000, 193, 200));
    assert_eq!((a.budget, a.entries, a.most), (None, 50_000, 8_000));
    let a = parse(
        Measure::Write,
        &strings(&[
            "--root",
            "r",
            "--records",
            "60",
            "--seed",
            "7",
            "--runs",
            "3",
            "--budget-secs",
            "9",
            "--entries",
            "11",
            "--most",
            "12",
        ]),
    )
    .unwrap();
    assert_eq!((a.records, a.seed, a.runs), (60, 7, 3));
    assert_eq!(a.budget, Some(Duration::from_secs(9)));
    assert_eq!((a.entries, a.most), (11, 12));
    // A measure over a vault needs its root; the others do not.
    assert_eq!(parse(Measure::Write, &[]), None);
    assert!(parse(Measure::Fate, &[]).is_some());
    assert!(parse(Measure::Similarity, &[]).is_some());
    for bad in [
        &["--root"][..],
        &["--root", "r", "--runs", "0"],
        &["--root", "r", "--records", "x"],
        &["--root", "r", "--seed", "01"],
        &["--root", "r", "--runs", "x"],
        &["--root", "r", "--budget-secs", "x"],
        &["--root", "r", "--entries", "x"],
        &["--root", "r", "--most", "x"],
        &["--root", "r", "--log", "mem"],
    ] {
        assert_eq!(parse(Measure::Index, &strings(bad)), None, "{bad:?}");
    }
}

#[test]
fn a_binary_refuses_arguments_it_does_not_take() {
    let (code, v, err) = run("index", &["--log", "mem"]);
    assert_eq!(code, Some(2));
    assert_eq!(v, Value::Null);
    assert!(err.contains("usage: pneuma-time-index"), "{err}");
    let (code, _, err) = run("index", &["--root", "/nonexistent/pneuma-time"]);
    assert_eq!(code, Some(2));
    assert!(err.starts_with("pneuma-time-index: "), "{err}");
}

#[test]
fn each_limit_is_foundation_5_11_s() {
    assert_eq!(limit(Measure::Recall), Some(("p95_us", 50_000)));
    assert_eq!(limit(Measure::Similarity), Some(("p95_us", 50_000)));
    assert_eq!(limit(Measure::CaptureWait), Some(("p95_us", 250_000)));
    assert_eq!(limit(Measure::Erase), Some(("p95_us", 5_000_000)));
    assert_eq!(limit(Measure::Index), Some(("p95_us", 60_000_000)));
    assert_eq!(limit(Measure::Verify), Some(("p95_us", 60_000_000)));
    assert_eq!(limit(Measure::Recount), Some(("total_us", 60_000_000)));
    assert_eq!(limit(Measure::Memory), Some(("indexes_bytes", 300_000_000)));
    for m in [Measure::Write, Measure::Checkpoint, Measure::Fate] {
        assert_eq!(limit(m), None);
    }
}

#[test]
fn a_verdict_reads_the_limit_and_three_times_it() {
    assert_eq!(verdict(10, 10), "within");
    assert_eq!(verdict(11, 10), "within-3-times");
    assert_eq!(verdict(30, 10), "within-3-times");
    assert_eq!(verdict(31, 10), "beyond-3-times");
    assert_eq!(verdict(u64::MAX, u64::MAX), "within");
    let l = judged(Measure::Recall, json!({"p95_us": "50001"}));
    assert_eq!(l["verdict"], "within-3-times");
    assert_eq!(l["limit"], json!({"member": "p95_us", "most": "50000"}));
    assert_eq!(judged(Measure::Write, json!({}))["verdict"], "report-only");
    assert_eq!(
        judged(Measure::Recall, json!({}))["verdict"],
        "not-measured"
    );
    // An incomplete line holds a lower bound.
    let low = |us: &str| judged(Measure::Recount, json!({"total_us": us, "complete": false}));
    assert_eq!(low("180000001")["verdict"], "beyond-3-times");
    assert_eq!(low("180000000")["verdict"], "not-measured");
    assert_eq!(low("10")["verdict"], "not-measured");
    let whole = judged(
        Measure::Recount,
        json!({"total_us": "10", "complete": true}),
    );
    assert_eq!(whole["verdict"], "within");
    let differ = judged(
        Measure::Similarity,
        json!({"p95_us": "1", "identical": false}),
    );
    assert_eq!(differ["verdict"], "lists-differ");
    let same = judged(
        Measure::Similarity,
        json!({"p95_us": "1", "identical": true}),
    );
    assert_eq!(same["verdict"], "within");
}

#[test]
fn the_driver_s_arguments() {
    let a = scale::parse(&strings(&["--root", "r", "--out", "o"])).unwrap();
    assert_eq!(a.sizes, scale::SIZES);
    assert_eq!(a.sizes, [2_000, 4_000, 8_000, 16_000, 50_000]);
    assert_eq!(a.deadline, Duration::from_secs(5 * 60 * 60));
    assert_eq!(
        (a.seed, a.entries, a.most, a.runs),
        (193, 50_000, 8_000, None)
    );
    assert_eq!(a.summary, None);
    let a = scale::parse(&strings(&[
        "--root",
        "r",
        "--out",
        "o",
        "--summary",
        "s",
        "--sizes",
        "60,120",
        "--deadline-secs",
        "5",
        "--seed",
        "3",
        "--entries",
        "8",
        "--most",
        "4",
        "--runs",
        "2",
    ]))
    .unwrap();
    assert_eq!(a.sizes, [60, 120]);
    assert_eq!(a.deadline, Duration::from_secs(5));
    assert_eq!((a.seed, a.entries, a.most, a.runs), (3, 8, 4, Some(2)));
    assert_eq!(a.summary, Some(PathBuf::from("s")));
    for bad in [
        &["--out", "o"][..],
        &["--root", "r"],
        &["--root", "r", "--out", "o", "--sizes", ""],
        &["--root", "r", "--out", "o", "--sizes", "0"],
        &["--root", "r", "--out", "o", "--sizes", "60,x"],
        &["--root", "r", "--out", "o", "--deadline-secs", "x"],
        &["--root", "r", "--out", "o", "--seed", "x"],
        &["--root", "r", "--out", "o", "--entries", "x"],
        &["--root", "r", "--out", "o", "--most", "x"],
        &["--root", "r", "--out", "o", "--runs", "x"],
        &["--root", "r", "--out", "o", "--log", "mem"],
        &["--root", "r", "--out"],
    ] {
        assert_eq!(scale::parse(&strings(bad)), None, "{bad:?}");
    }
    let out = Command::new(env!("CARGO_BIN_EXE_pneuma-time-scale"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains(scale::USAGE));
}

#[test]
fn the_fate_cases_put_their_candidates_under_one_key() {
    assert_eq!(fate::address(0), "b1");
    assert_eq!(fate::address(25), "b26");
    assert_eq!(fate::address(26), "b1-s1");
    assert_eq!(fate::address(27), "b2-s1");
    assert_eq!(fate::address(26 + 26 * 26 - 1), "b26-s26");
    assert_eq!(fate::address(26 + 26 * 26), "b1-s1-s1");
    assert_eq!(fate::address(26 + 26 * 26 + 26 * 26), "b1-s1-s2");
    let n = 26 + 26 * 26 + 26 * 26 * 26;
    assert_eq!(fate::address(n - 1), "b26-s26-s26");
    let mut seen = std::collections::BTreeSet::new();
    for k in 0..n {
        assert!(seen.insert(fate::address(k)), "{k}");
    }
    let r = fate::record(0x0a, 1);
    assert_eq!(r.len(), 71);
    assert!(r.starts_with("sha256:0a") && r.ends_with('1'));
    assert_ne!(fate::record(0x0a, 1), fate::record(0xc1, 1));
    assert_eq!(fate::two_candidates(3).len(), 6);
    assert_eq!(fate::heads(5).len(), 5);
    assert_eq!(fate::standing(4, 0).len(), 8);
    assert_eq!(fate::standing(4, 3).len(), 15);
    assert_eq!(fate::MOST, 8_000);
}

#[test]
fn the_fate_binary_times_each_case() {
    let (code, v, err) = run("fate", &["--most", "16"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(v["measure"], "fate");
    assert_eq!(v["records"], "16");
    assert_eq!(v["samples"], "9");
    let cases = v["cases"].as_array().unwrap();
    let got: Vec<(String, String, String, String, String)> = cases
        .iter()
        .map(|c| {
            let s = |k: &str| c[k].as_str().unwrap().to_string();
            (s("case"), s("n"), s("facts"), s("held"), s("undecided"))
        })
        .collect();
    let want = [
        ("two-candidates", "16", "32", "32", "0"),
        ("heads", "2", "2", "0", "1"),
        ("heads", "4", "4", "0", "1"),
        ("heads", "8", "8", "0", "1"),
        ("heads", "16", "16", "0", "1"),
        ("supersessions", "16", "32", "17", "0"),
        ("supersessions", "32", "64", "33", "0"),
        ("supersessions", "64", "128", "65", "0"),
        ("supersessions-and-contradictions", "16", "65", "33", "0"),
    ];
    let want: Vec<(String, String, String, String, String)> = want
        .iter()
        .map(|w| (w.0.into(), w.1.into(), w.2.into(), w.3.into(), w.4.into()))
        .collect();
    assert_eq!(got, want);
    let times: u64 = cases
        .iter()
        .map(|c| decimal(c["run_us"].as_str().unwrap()).unwrap())
        .sum();
    assert_eq!(decimal(v["total_us"].as_str().unwrap()), Some(times));
}

#[test]
fn similarity_entries_are_seeded() {
    let a = similar::entry(1).unwrap();
    assert_eq!(a.counts().len(), similar::DIMS);
    assert_eq!(similar::DIMS, 384);
    assert!(a.counts().iter().all(|&c| u64::from(c) < similar::BELOW));
    assert!(a.counts().iter().any(|&c| c > 0));
    assert_eq!(similar::entry(1), similar::entry(1));
    assert_ne!(similar::entry(1), similar::entry(2));
    assert_eq!(similar::entry(0), None);
    assert_eq!(
        similar::entry_id(255),
        format!("sha256:{}ff", "0".repeat(62))
    );
    let ix = similar::index(5).unwrap();
    assert_eq!(ix.len(), 5);
    assert_eq!(ix.get(&similar::entry_id(3)), similar::entry(3).as_ref());
    assert_eq!(similar::ENTRIES, 50_000);
    assert_eq!(similar::Seeded.version().as_str(), "pneuma-time-seeded/384");
    assert_eq!(similar::QUERY_SEED, 1 << 40);
}

#[test]
fn the_similarity_binary_gives_the_same_lists_twice() {
    let (code, x, err) = run("similarity", &["--entries", "40", "--runs", "6"]);
    assert_eq!(code, Some(0), "{err}");
    let (_, y, _) = run("similarity", &["--entries", "40", "--runs", "6"]);
    assert_eq!(x["entries"], "40");
    assert_eq!(x["records"], "40");
    assert_eq!(x["samples"], "6");
    assert_eq!(x["dims"], "384");
    assert_eq!(x["lists_sha256"], y["lists_sha256"]);
    assert_eq!(
        x["lists_sha256"],
        "sha256:ec415239c45d70cded009246090102bc394bfb977671b0644dac98acb544b427"
    );
    let (_, z, _) = run("similarity", &["--entries", "4", "--runs", "6"]);
    assert_ne!(x["lists_sha256"], z["lists_sha256"]);
}

#[test]
fn a_process_past_its_time_is_killed() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("line.json");
    let ended = scale::run_for(
        &bin("fate"),
        &strings(&["--most", "4000"]),
        &out,
        Duration::from_millis(100),
    )
    .unwrap();
    let Ended::Killed(us) = ended else {
        panic!("{ended:?}")
    };
    assert!((100_000..60_000_000).contains(&us), "{us}");
    let ended = scale::run_for(
        &bin("fate"),
        &strings(&["--most", "x"]),
        &out,
        Duration::from_secs(60),
    )
    .unwrap();
    assert_eq!(ended, Ended::Failed(Some(2)));
    let ended = scale::run_for(
        &bin("fate"),
        &strings(&["--most", "2"]),
        &out,
        Duration::from_secs(60),
    )
    .unwrap();
    let Ended::Line(l) = ended else {
        panic!("{ended:?}")
    };
    assert_eq!(l["measure"], "fate");
}

#[test]
fn a_write_past_its_budget_stops_before_its_first_event() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("w");
    let root = root.to_str().unwrap();
    let (code, v, err) = run(
        "write",
        &["--root", root, "--records", "30", "--budget-secs", "0"],
    );
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(v["complete"], false);
    assert_eq!(v["batches"], "0");
    assert_eq!(v["written"], "0");
    assert_eq!(v["samples"], "0");
}

#[test]
fn a_deadline_already_past_runs_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("timings.json");
    let status = Command::new(env!("CARGO_BIN_EXE_pneuma-time-scale"))
        .args(["--root", dir.path().join("r").to_str().unwrap()])
        .args([
            "--out",
            out.to_str().unwrap(),
            "--sizes",
            "30,60",
            "--deadline-secs",
            "0",
        ])
        .status()
        .unwrap();
    // Nothing ran, so no limit is shown to hold.
    assert_eq!(status.code(), Some(3));
    let t: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert!(!scale::holds(&t));
    let lines = t["measures"].as_array().unwrap();
    assert_eq!(lines.len(), 3 + 2 * 9);
    for l in lines {
        assert_eq!(l["outcome"], "not-run", "{l}");
        assert_eq!(l["why"], "deadline", "{l}");
    }
    assert_eq!(t["sizes"], json!(["30", "60"]));
}

fn number(v: &Value) -> u64 {
    decimal(v.as_str().unwrap_or_else(|| panic!("{v}"))).expect("a decimal")
}

#[test]
fn both_idle_caps_make_progress_and_leave_a_verifiable_log() {
    let dir = tempfile::tempdir().unwrap();
    for cap in ["200", "64"] {
        let root = dir.path().join(cap);
        let args = ["--root", root.to_str().unwrap(), "--records", "80"];
        let (code, initial, err) = run("write", &args);
        assert_eq!(code, Some(0), "{err}");
        let (code, wait, err) = run(
            "capture-wait",
            &[args.as_slice(), &["--idle-batch", cap, "--runs", "8"]].concat(),
        );
        assert_eq!(code, Some(0), "{err}");
        assert_eq!(wait["idle_batch"], cap);
        let progress = &wait["all_batches"];
        assert_eq!(progress["total"]["samples"], "8");
        let idle = number(&progress["idle_events"]);
        let captured = number(&progress["capture_events"]);
        assert!(idle > 0 && captured >= 8, "{wait}");

        // Opening the vault again sees every ordered receipt counted by the
        // harness, and verification independently replays the resulting log.
        let (code, verified, err) = run("verify", &args);
        assert_eq!(code, Some(0), "{err}");
        assert_eq!(
            number(&verified["head"]),
            number(&initial["head"]) + idle + captured
        );
        assert_eq!(verified["findings"], "0", "{verified}");
    }
}

#[test]
fn capture_wait_replays_fresh_windows_and_writes_only_the_first_to_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("capture");
    let args = ["--root", root.to_str().unwrap(), "--records", "1000"];
    let (code, initial, err) = run("write", &args);
    assert_eq!(code, Some(0), "{err}");
    let (code, wait, err) = run(
        "capture-wait",
        &[args.as_slice(), &["--runs", "3", "--repeat-windows"]].concat(),
    );
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(wait["complete"], true, "{wait}");
    assert_eq!(wait["full_batches"], "3");
    assert_eq!(wait["observed_full_batches"], "3");
    assert_eq!(wait["full"]["idle_events"], "600");
    assert_eq!(wait["partial"]["total"]["samples"], "6");
    assert_eq!(wait["all_batches"]["total"]["samples"], "9");

    let windows = wait["windows"].as_array().unwrap();
    assert_eq!(windows.len(), 3);
    assert_eq!(windows[0]["start_seq"], initial["head"]);
    assert!(windows[0]["start_entry_hash"]
        .as_str()
        .is_some_and(|hash| hash.starts_with("sha256:")));
    let first = windows[0]["attempts"].as_array().unwrap();
    assert_eq!(first.len(), 3);
    for window in &windows[1..] {
        assert_eq!(windows[0]["start_seq"], window["start_seq"]);
        assert_eq!(windows[0]["start_entry_hash"], window["start_entry_hash"]);
        let attempts = window["attempts"].as_array().unwrap();
        assert_eq!(attempts.len(), first.len());
        for (a, b) in first.iter().zip(attempts) {
            assert_eq!(a["idle_events"], b["idle_events"]);
            assert_eq!(a["capture_events"], b["capture_events"]);
            assert_eq!(a["pending"], b["pending"]);
        }
    }

    let first_events: u64 = first
        .iter()
        .map(|a| number(&a["idle_events"]) + number(&a["capture_events"]))
        .sum();
    let (code, verified, err) = run("verify", &args);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(verified["findings"], "0", "{verified}");
    assert_eq!(
        number(&verified["head"]),
        number(&initial["head"]) + first_events
    );
}

/// Every measure over a 40-record vault and an 80-record one, in processes
/// of their own, then `timings.json` and its table.
#[test]
fn the_driver_runs_every_measure_at_each_size() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("timings.json");
    let table = dir.path().join("timings.md");
    let root = dir.path().join("scale");
    let status = Command::new(env!("CARGO_BIN_EXE_pneuma-time-scale"))
        .args([
            "--root",
            root.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .args(["--summary", table.to_str().unwrap(), "--sizes", "40,80"])
        .args([
            "--most",
            "8",
            "--entries",
            "30",
            "--runs",
            "3",
            "--deadline-secs",
            "3000",
        ])
        .status()
        .unwrap();
    let t: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    // Every measure ran; whether each limit held depends on the machine.
    let held = scale::holds(&t);
    assert_eq!(status.code(), Some(if held { 0 } else { 3 }));
    assert_eq!(t["format"], scale::FORMAT);
    assert_eq!(t["format"], "pneuma-timings/0");
    assert_eq!(t["seed"], "193");
    assert_eq!(t["sizes"], json!(["40", "80"]));
    assert_eq!(t["deadline_secs"], "3000");
    let lines = t["measures"].as_array().unwrap();
    let names: Vec<(&str, &str)> = lines
        .iter()
        .map(|l| {
            (
                l["measure"].as_str().unwrap(),
                l["records"].as_str().unwrap(),
            )
        })
        .collect();
    let mut want = vec![("fate", "8"), ("similarity", "30"), ("similarity", "30")];
    for n in ["40", "80"] {
        for m in Measure::ALL.iter().filter(|m| m.at_size()) {
            want.push((m.name(), n));
        }
    }
    assert_eq!(names, want);
    for l in lines {
        assert_eq!(l["outcome"], "ran", "{l}");
        let m = Measure::of(l["measure"].as_str().unwrap()).unwrap();
        assert!(l["verdict"].is_string(), "{l}");
        if limit(m).is_none() {
            assert_eq!(l["verdict"], "report-only");
        }
    }
    let at = |m: &str, n: &str| {
        lines
            .iter()
            .find(|l| l["measure"] == m && l["records"] == n)
            .unwrap()
    };
    assert_eq!(lines[1]["identical"], true);
    assert_eq!(lines[2]["identical"], true);
    assert_eq!(lines[1]["verdict"], "within");
    assert_eq!(lines[2]["verdict"], "within");
    for n in ["40", "80"] {
        let w = at("write", n);
        assert_eq!(w["complete"], true);
        assert_eq!(w["samples"], w["batches"]);
        assert_eq!(w["written"], w["planned"]);
        assert!(number(&w["elapsed_us"]) >= number(&w["total_us"]));
        let head = w["head"].clone();
        for m in ["index", "recall", "verify", "memory"] {
            assert_eq!(at(m, n)["head"], head, "{m}");
        }
        assert_eq!(at("index", n)["samples"], "3");
        assert!(number(&at("index", n)["index_bytes"]) > 0);
        let load = &at("index", n)["load"];
        assert_eq!(load["requested_samples"], "3", "{load}");
        assert_eq!(load["samples"], "3", "{load}");
        assert_eq!(load["complete"], true, "{load}");
        assert_eq!(load["rebuilt"]["samples"], "0", "{load}");
        assert_eq!(load["refused"], json!([]), "{load}");
        let r = at("recall", n);
        assert_eq!(r["samples"], "3");
        assert_eq!(r["answered"], "3");
        assert!(number(&r["hits"]) > 0);
        assert_eq!(at("verify", n)["findings"], "0");
        let mem = at("memory", n);
        assert!(number(&mem["similarity_entries"]) > 0);
        assert!(number(&mem["exact_file_bytes"]) > 0);
        assert!(number(&mem["resident_before_bytes"]) >= 1 << 20, "{mem}");
        assert_eq!(
            number(&mem["indexes_bytes"]),
            number(&mem["resident_after_bytes"])
                .saturating_sub(number(&mem["resident_before_bytes"]))
        );
        let c = at("checkpoint", n);
        assert_eq!(c["samples"], "3");
        assert!(number(&c["size"]) > number(&head));
        let cw = at("capture-wait", n);
        assert_eq!(cw["idle_batch"], "200");
        assert_eq!(cw["requested_samples"], "3");
        assert_eq!(cw["all_batches"]["total"]["samples"], "3");
        let windows = cw["windows"].as_array().expect("capture windows");
        assert_eq!(windows.len(), 1, "{cw}");
        assert_eq!(
            windows[0]["attempts"].as_array().expect("attempts").len(),
            3
        );
        assert!(number(&cw["all_batches"]["capture_events"]) >= 3);
        assert!(number(&cw["idle_events"]) > 0, "{cw}");
        let full = number(&cw["full_batches"]);
        assert_eq!(cw["samples"], cw["full_batches"]);
        assert_eq!(cw["complete"], full == 3);
        assert_eq!(number(&cw["full"]["idle_events"]), full * 200, "{cw}");
        assert_eq!(number(&cw["partial"]["total"]["samples"]) + full, 3);
        assert_eq!(cw["verdict"], "not-measured", "{cw}");
        let rc = at("recount", n);
        assert_eq!(rc["complete"], true);
        assert_eq!(rc["folded"], rc["items"]);
        assert_eq!(rc["samples"], "1");
        assert!(number(&rc["total_us"]) >= number(&rc["fold_us"]));
        assert!(number(&rc["due"]) > 0, "{rc}");
        assert_eq!(
            number(&rc["batches"]),
            number(&rc["due"]).div_ceil(200),
            "{rc}"
        );
        let e = at("erase", n);
        assert_eq!(e["samples"], "3");
        let plan = Plan::new(193, decimal(n).expect("a size")).expect("a plan");
        // Each reply's record, and at most one more for its display copy.
        let replies = plan.turns().filter(|t| t.reply).count() as u64;
        let copies = plan.turns().filter(|t| t.reply && t.display).count() as u64;
        assert!(
            (replies..=replies + copies).contains(&number(&e["turns"])),
            "{e}"
        );
        assert!(number(&e["similarity_entries"]) > 0);
    }
    let md = std::fs::read_to_string(&table).unwrap();
    assert!(md.starts_with("| measure | records | median µs |"));
    // Each size's index line adds a load row and a load peak row.
    assert_eq!(md.lines().count(), 2 + lines.len() + 4);
    assert!(md.contains("| index-load | 40 |"));
    assert!(md.contains("| index-load-peak | 40 |"));
    assert!(md.contains("peak_added_bytes ≤ 512000000"));
    assert!(md.contains("p95_us ≤ 2000000"));
    assert!(md.contains("| recall | 40 |"));
    assert!(md.contains("p95_us ≤ 50000"));
    assert!(md.contains(" bytes |"));
    // Each measure's line is kept under the root.
    assert_eq!(
        std::fs::read_dir(root.join("lines")).unwrap().count(),
        lines.len()
    );
}

#[test]
fn a_size_whose_vault_was_not_written_whole_ends_the_sizes() {
    let t = json!({"measures": [
        {"measure": "write", "records": "40", "outcome": "ran", "median_us": "1", "p95_us": "2", "total_us": "3", "verdict": "report-only"},
        {"measure": "index", "records": "40", "outcome": "not-run", "why": "the vault was not written whole"},
        {"measure": "memory", "records": "40", "outcome": "ran", "indexes_bytes": "9", "limit": {"member": "indexes_bytes", "most": "300000000"}, "verdict": "within"},
    ]});
    let md = scale::table(&t);
    let rows: Vec<&str> = md.lines().skip(2).collect();
    assert_eq!(rows[0], "| write | 40 | 1 | 2 | 3 |  | report-only |");
    assert_eq!(
        rows[1],
        "| index | 40 |  |  |  |  | not-run the vault was not written whole |"
    );
    assert_eq!(
        rows[2],
        "| memory | 40 |  |  | 9 bytes | indexes_bytes ≤ 300000000 | within |"
    );
    assert_eq!(scale::table(&json!({})).lines().count(), 2);
}

fn ci() -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml");
    std::fs::read_to_string(dir).expect("ci.yml")
}

/// The lines of job `name` in ci.yml: from `  name:` to the next line
/// indented two spaces or less.
fn job(text: &str, name: &str) -> Vec<String> {
    let mut lines = text.lines().skip_while(|l| *l != format!("  {name}:"));
    let Some(first) = lines.next() else {
        return Vec::new();
    };
    let rest = lines.take_while(|l| {
        l.trim().is_empty() || l.starts_with("   ") || l.trim_start().starts_with('#')
    });
    std::iter::once(first)
        .chain(rest)
        .map(str::to_string)
        .collect()
}

/// RULE-09-05 and question 23: the `scale` job runs nightly and when
/// started by hand with `scale` set, never on a push or a pull request; it
/// alone runs the timing binaries, in a release build, and keeps
/// `timings.json`.
#[test]
fn the_scale_job_runs_only_nightly_and_by_hand() {
    let text = ci();
    let scale = job(&text, "scale");
    assert!(!scale.is_empty(), "no scale job");
    let ifs: Vec<&String> = scale.iter().filter(|l| l.starts_with("    if:")).collect();
    assert_eq!(
        ifs,
        ["    if: github.event_name == 'schedule' || (github.event_name == 'workflow_dispatch' && inputs.scale)"]
    );
    let on: Vec<&str> = text
        .lines()
        .skip_while(|l| !l.starts_with("on:"))
        .skip(1)
        .take_while(|l| l.starts_with(' ') || l.is_empty())
        .collect();
    assert!(on.contains(&"  schedule:"));
    assert!(on.iter().any(|l| l.trim() == "scale:"));
    let body = scale.join("\n");
    assert!(body.contains("cargo build --locked --release -p pneuma-synth"));
    assert!(body.contains("target/release/pneuma-time-scale"));
    assert!(body.contains("name: timings"));
    assert!(body.contains("            target/timings.json"));
    // No other job runs a timing binary.
    let outside = text.replace(&body, "");
    assert!(!outside.contains("pneuma-time-"));
}

/// The queries of a plan: k mod 3 + 1 middle words of replies drawn with
/// seed 1, the filters in turn.
#[test]
fn recall_s_queries_come_from_the_plan_s_replies() {
    let plan = Plan::new(193, 40).expect("a plan");
    type Filters = (Option<String>, Option<String>, Option<String>);
    let got: Vec<(String, Filters, u32)> = measures::queries(&plan, 5)
        .expect("queries")
        .into_iter()
        .map(|q| (q.text, (q.place, q.includes, q.cites), q.limit))
        .collect();
    let b1 = || Some("b1".to_string());
    assert_eq!(
        got,
        [
            ("mona".into(), (None, None, None), 20),
            ("logo viroliva".into(), (b1(), None, None), 20),
            ("vurogu vami zuvulira".into(), (None, b1(), None), 20),
            ("vurogu".into(), (None, None, Some("1".into())), 20),
            ("viroliva logo".into(), (None, None, None), 20),
        ]
    );
    assert!(measures::queries(&plan, 0).expect("none").is_empty());
}

#[test]
fn erasures_spread_across_the_turns() {
    assert_eq!(measures::spread(10, 3), 3);
    assert_eq!(measures::spread(9, 3), 3);
    assert_eq!(measures::spread(11, 5), 2);
    assert_eq!(measures::spread(2, 5), 1);
    assert_eq!(measures::spread(0, 5), 1);
    assert_eq!(measures::IDLE_BATCH, 200);
}

fn within(m: &str, records: &str) -> Value {
    let mut line = json!({"measure": m, "records": records, "verdict": "within"});
    if m == "index" {
        line["load"] = json!({"verdict": "within", "memory": {"verdict": "within"}});
    }
    line
}

/// The scale job fails outside gate C's limits (foundation 4.5).
#[test]
fn the_limits_hold_only_when_each_is_shown_within_at_the_largest_size() {
    let mut lines = vec![
        within("fate", "8"),
        json!({"measure": "fate", "records": "8", "verdict": "report-only"}),
        within("similarity", "30"),
        within("write", "80"),
    ];
    for m in [
        "index",
        "recall",
        "verify",
        "memory",
        "capture-wait",
        "recount",
        "erase",
    ] {
        lines.push(within(m, "40"));
        lines.push(within(m, "80"));
    }
    let t = |lines: &[Value]| json!({"sizes": ["40", "80"], "measures": lines});
    assert!(scale::holds(&t(&lines)));
    for i in [4, 5] {
        let mut copy = lines.clone();
        copy[i]["load"]["verdict"] = json!("within-3-times");
        assert!(!scale::holds(&t(&copy)));
    }
    let mut missing_load = lines.clone();
    missing_load[5]["load"] = Value::Null;
    assert!(!scale::holds(&t(&missing_load)));
    // The load's peak memory is a limit of its own, needed at the largest
    // size and failing the job past it at any size.
    for (i, v) in [
        (5, "not-measured"),
        (4, "within-3-times"),
        (5, "beyond-3-times"),
    ] {
        let mut copy = lines.clone();
        copy[i]["load"]["memory"]["verdict"] = json!(v);
        assert!(!scale::holds(&t(&copy)), "{i} {v}");
    }
    let mut smaller = lines.clone();
    smaller[4]["load"]["memory"]["verdict"] = json!("not-measured");
    assert!(scale::holds(&t(&smaller)));
    // Each limited measure is needed at the largest size, similarity anywhere.
    for k in 0..lines.len() {
        let mut fewer = lines.clone();
        let gone = fewer.remove(k);
        let needed = gone["verdict"] == "within"
            && gone["measure"] != "fate"
            && gone["measure"] != "write"
            && (gone["records"] == "80" || gone["measure"] == "similarity");
        assert_eq!(scale::holds(&t(&fewer)), !needed, "{gone}");
    }
    for v in ["within-3-times", "beyond-3-times", "lists-differ"] {
        let mut worse = lines.clone();
        worse.push(json!({"measure": "recall", "records": "40", "verdict": v}));
        assert!(!scale::holds(&t(&worse)), "{v}");
    }
    for v in ["not-measured", "report-only"] {
        let mut more = lines.clone();
        more.push(json!({"measure": "recall", "records": "40", "verdict": v}));
        assert!(scale::holds(&t(&more)), "{v}");
    }
    let mut not = lines.clone();
    not[7]["verdict"] = json!("not-measured");
    assert_eq!(not[7]["records"], "80");
    assert!(!scale::holds(&t(&not)));
    assert!(!scale::holds(&json!({})));
    assert!(!scale::holds(&json!({"sizes": [], "measures": lines})));
}
