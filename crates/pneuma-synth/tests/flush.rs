//! The flush cost (contract section 9, E20-T01 and E09-T05): the meter
//! counts every full flush and write-out and makes them only when asked, the ranks are nearest-rank, a small
//! generated vault's batches each sync the write-ahead log once, and the
//! binary takes only its own arguments.

#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::Command;

use pneuma_store::{MemLog, SqliteLog};
use pneuma_synth::flush::{holds, measure, micros, rank, spread, FlushMeter, Tally, FLUSH_COST};
use pneuma_synth::generate::Plan;
use pneuma_vault::Durable;
use serde_json::{json, Value};

#[test]
fn ranks_are_nearest_rank() {
    assert_eq!(rank(&[], 50), 0);
    assert_eq!(rank(&[7], 50), 7);
    assert_eq!(rank(&[7], 95), 7);
    assert_eq!(rank(&[1, 2, 3], 50), 2);
    assert_eq!(rank(&[1, 2, 3, 4], 50), 2);
    let hundred: Vec<u64> = (1..=100).collect();
    assert_eq!(rank(&hundred, 50), 50);
    assert_eq!(rank(&hundred, 95), 95);
    assert_eq!(rank(&hundred, 100), 100);
    assert_eq!(rank(&hundred, 0), 1);
    let twenty: Vec<u64> = (1..=20).collect();
    assert_eq!(rank(&twenty, 95), 19);
    let more: Vec<u64> = (1..=21).collect();
    assert_eq!(rank(&more, 95), 20);
}

#[test]
fn a_spread_sorts_its_values() {
    assert_eq!(
        spread(vec![9, 1, 5, 3, 7]),
        json!({"median": "5", "p95": "9", "max": "9"})
    );
    assert_eq!(
        spread(Vec::new()),
        json!({"median": "0", "p95": "0", "max": "0"})
    );
}

#[test]
fn microseconds_round_down() {
    assert_eq!(micros(0), 0);
    assert_eq!(micros(999), 0);
    assert_eq!(micros(1_999), 1);
    assert_eq!(micros(2_000_000), 2_000);
    assert_eq!(micros(u128::MAX), u64::MAX);
}

#[test]
fn a_tally_since_another_is_the_difference() {
    let before = Tally {
        wal: 1,
        files: 2,
        outs: 3,
        wal_ns: 30,
        files_ns: 40,
        outs_ns: 50,
    };
    let after = Tally {
        wal: 2,
        files: 10,
        outs: 7,
        wal_ns: 35,
        files_ns: 100,
        outs_ns: 51,
    };
    assert_eq!(
        after.since(&before),
        Tally {
            wal: 1,
            files: 8,
            outs: 4,
            wal_ns: 5,
            files_ns: 60,
            outs_ns: 1,
        }
    );
}

/// Use the read end so that Windows also refuses the flush. Its pipe
/// writer can otherwise wait for a reader to consume the buffer.
fn pipe() -> std::fs::File {
    let (read, _write) = std::io::pipe().unwrap();
    #[cfg(unix)]
    let handle = std::os::fd::OwnedFd::from(read);
    #[cfg(windows)]
    let handle = std::os::windows::io::OwnedHandle::from(read);
    std::fs::File::from(handle)
}

#[test]
fn the_meter_flushes_and_times_only_when_asked() {
    let dir = tempfile::tempdir().unwrap();
    let file = std::fs::File::create(dir.path().join("f")).unwrap();
    let wal = Path::new("store/log.db-wal");
    let other = Path::new("store/log.db");

    // Flushing: each sync is `sync_durable`'s, timed, and a refusal is
    // passed on.
    let on = FlushMeter::new(true);
    let shared = on.clone();
    on.sync(&file, wal).unwrap();
    shared.sync(&file, other).unwrap();
    shared.sync(&file, dir.path()).unwrap();
    assert!(on.sync(&pipe(), other).is_err());
    // A write-out is `write_out`'s, timed, and counted apart, whatever the
    // path; a refusal is passed on.
    shared.write_out(&file, other).unwrap();
    shared.write_out(&file, dir.path()).unwrap();
    assert!(on.write_out(&pipe(), wal).is_err());
    let t = on.tally();
    assert_eq!((t.wal, t.files, t.outs), (1, 3, 3));
    assert!(t.wal_ns > 0 && t.files_ns > 0 && t.outs_ns > 0, "{t:?}");

    // Stubbed out: counted, never flushed, so a pipe is no error, and no
    // time is spent.
    let off = FlushMeter::new(false);
    off.sync(&pipe(), wal).unwrap();
    off.sync(&pipe(), other).unwrap();
    off.write_out(&pipe(), other).unwrap();
    assert_eq!(
        off.tally(),
        Tally {
            wal: 1,
            files: 1,
            outs: 1,
            wal_ns: 0,
            files_ns: 0,
            outs_ns: 0,
        }
    );
    assert_eq!(FlushMeter::default().tally(), Tally::default());
}

fn num(v: &Value) -> u64 {
    v.as_str().unwrap().parse().unwrap()
}

/// A small vault's cost on `SqliteLog`, with the flush on or off.
fn small(flush: bool) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let plan = Plan::new(193, 120).unwrap();
    measure::<SqliteLog>(&plan, &dir.path().join("v"), flush).unwrap()
}

#[test]
fn each_batch_of_a_small_vault_syncs_the_write_ahead_log_once() {
    for flush in [false, true] {
        let out = small(flush);
        assert!(holds(&out), "{out}");
        assert_eq!(out["format"], FLUSH_COST);
        assert_eq!(out["flush"], if flush { "on" } else { "off" });
        assert_eq!((num(&out["seed"]), num(&out["records"])), (193, 120));
        let batches = num(&out["written"]["batches"]);
        assert!(batches > 0);
        assert_eq!(num(&out["syncs"]["wal"]), batches, "{out}");
        // A batch flushes the key file twice and the log once, whatever
        // its blobs, and hands each blob file and folder and blobs/ to the
        // drive: five write-outs for two blobs (contract section 8.4).
        let p = &out["per_batch"];
        assert_eq!(
            p["syncs"],
            json!({"median": "3", "p95": "3", "max": "3"}),
            "{out}"
        );
        assert_eq!(num(&p["outs"]["median"]), 5, "{out}");
        assert_eq!(num(&out["syncs"]["files"]), 2 * batches, "{out}");
        assert!(num(&out["syncs"]["outs"]) >= 3 * batches, "{out}");
        if flush {
            // Each flush is inside its batch's write.
            assert!(
                num(&p["flush_us"]["max"]) <= num(&p["write_us"]["max"]),
                "{out}"
            );
            assert!(
                num(&p["wal_us"]["max"]) <= num(&p["flush_us"]["max"]),
                "{out}"
            );
            assert!(
                num(&p["files_us"]["max"]) <= num(&p["flush_us"]["max"]),
                "{out}"
            );
            assert!(
                num(&p["outs_us"]["max"]) <= num(&p["flush_us"]["max"]),
                "{out}"
            );
        } else {
            for part in ["flush_us", "wal_us", "files_us", "outs_us"] {
                assert_eq!(p[part], json!({"median": "0", "p95": "0", "max": "0"}));
            }
        }
    }
}

#[test]
fn a_log_in_memory_has_no_write_ahead_log_to_sync() {
    let dir = tempfile::tempdir().unwrap();
    let plan = Plan::new(193, 40).unwrap();
    let out = measure::<MemLog>(&plan, &dir.path().join("v"), false).unwrap();
    assert!(!holds(&out));
    assert_eq!(out["syncs"]["wal"], "0");
    assert!(!holds(&json!({})));
}

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_pneuma-flush-cost")
}

#[test]
fn the_binary_refuses_arguments_it_does_not_take() {
    let dir = tempfile::tempdir().unwrap();
    let x = dir.path().join("x");
    let x = x.to_str().unwrap();
    for args in [
        vec![],
        vec!["--root"],
        vec!["--flush", "off"],
        vec!["--root", x, "--records", "3", "--seed", "01"],
        vec!["--root", x, "--records", "3", "--seed", ""],
        vec!["--root", x, "--records", "-1"],
        vec!["--root", x, "--records", "3", "--flush", "maybe"],
        vec!["--root", x, "--records", "3", "--log", "sqlite"],
    ] {
        let out = Command::new(binary()).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("usage:"));
    }
    let root = dir.path().join("v");
    let out = Command::new(binary())
        .args(["--root", root.to_str().unwrap(), "--records", "0"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("pneuma-flush-cost: "));
}

#[test]
fn the_binary_writes_one_line_and_exits_0() {
    let dir = tempfile::tempdir().unwrap();
    for (flush, root) in [("off", "a"), ("on", "b")] {
        let root = dir.path().join(root);
        let out = Command::new(binary())
            .args([
                "--root",
                root.to_str().unwrap(),
                "--seed",
                "7",
                "--records",
                "40",
                "--flush",
                flush,
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.ends_with('\n') && text.lines().count() == 1);
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["format"], FLUSH_COST);
        assert_eq!(
            (v["seed"].as_str(), v["flush"].as_str()),
            (Some("7"), Some(flush))
        );
        assert_eq!(v["records"], "40");
    }
    // The default plan is seed 193 at 2,000 records; a folder that is a
    // file fails before any batch.
    let file = dir.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    let out = Command::new(binary())
        .args(["--root", file.to_str().unwrap(), "--flush", "off"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}
