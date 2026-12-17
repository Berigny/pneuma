//! The flush cost (contract section 9, E20-T01 and E09-T05): a generated
//! vault's capture batches written through a durability seam that counts
//! every full flush and every write-out, and either makes and times each
//! with `sync_durable` or `write_out` or stubs it out, so the cost of the
//! flush alone is the difference.

use std::cell::Cell;
use std::fs::File;
use std::io;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use pneuma_vault::{sync_durable, write_out, Durable, Ledger};
use serde_json::{json, Value};

use crate::generate::{queries, Plan};
use crate::RunError;

/// The output's format name.
pub const FLUSH_COST: &str = "pneuma-flush-cost/1";

/// The name of the file the vault syncs after each `commit`.
const WAL: &str = "log.db-wal";

/// What a meter has seen: the full flushes of the log's write-ahead log
/// and of every other file and folder, the write-outs, and the time
/// `sync_durable` or `write_out` took on each, in nanoseconds; none when
/// the flush is stubbed out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Full flushes of `store/log.db-wal`.
    pub wal: u64,
    /// Full flushes of any other file or folder.
    pub files: u64,
    /// Write-outs of any file or folder, handed to the drive for a later
    /// full flush.
    pub outs: u64,
    /// Nanoseconds in `sync_durable` on the write-ahead log.
    pub wal_ns: u128,
    /// Nanoseconds in `sync_durable` on the other files and folders.
    pub files_ns: u128,
    /// Nanoseconds in `write_out`.
    pub outs_ns: u128,
}

impl Tally {
    /// What was seen since `before`.
    pub fn since(&self, before: &Tally) -> Tally {
        Tally {
            wal: self.wal - before.wal,
            files: self.files - before.files,
            outs: self.outs - before.outs,
            wal_ns: self.wal_ns - before.wal_ns,
            files_ns: self.files_ns - before.files_ns,
            outs_ns: self.outs_ns - before.outs_ns,
        }
    }
}

/// A durability seam that counts each full flush and write-out, and when
/// `flush` is set calls `sync_durable` or `write_out` and times it. Clones
/// share one tally.
#[derive(Clone, Debug, Default)]
pub struct FlushMeter {
    flush: bool,
    tally: Rc<Cell<Tally>>,
}

impl FlushMeter {
    /// A meter that flushes each sync it counts, or stubs it out.
    pub fn new(flush: bool) -> FlushMeter {
        FlushMeter {
            flush,
            tally: Rc::default(),
        }
    }

    /// What the meter has seen so far.
    pub fn tally(&self) -> Tally {
        self.tally.get()
    }
}

impl Durable for FlushMeter {
    fn sync(&self, f: &File, path: &Path) -> io::Result<()> {
        let wal = path.file_name().is_some_and(|n| n == WAL);
        let (result, took) = if self.flush {
            let start = Instant::now();
            let result = sync_durable(f);
            (result, start.elapsed().as_nanos())
        } else {
            (Ok(()), 0)
        };
        let mut t = self.tally.get();
        if wal {
            t.wal += 1;
            t.wal_ns += took;
        } else {
            t.files += 1;
            t.files_ns += took;
        }
        self.tally.set(t);
        result
    }

    fn write_out(&self, f: &File, _path: &Path) -> io::Result<()> {
        let (result, took) = if self.flush {
            let start = Instant::now();
            let result = write_out(f);
            (result, start.elapsed().as_nanos())
        } else {
            (Ok(()), 0)
        };
        let mut t = self.tally.get();
        t.outs += 1;
        t.outs_ns += took;
        self.tally.set(t);
        result
    }
}

/// The value at rank `pct` percent of `sorted`, by nearest rank: the
/// least value with at least `pct` percent of the values at or below it.
/// The median is rank 50. An empty list gives 0.
pub fn rank(sorted: &[u64], pct: u64) -> u64 {
    let n = u64::try_from(sorted.len()).unwrap_or(u64::MAX);
    let at = (pct * n).div_ceil(100).max(1) - 1;
    usize::try_from(at)
        .ok()
        .and_then(|i| sorted.get(i))
        .copied()
        .unwrap_or(0)
}

/// The median, the 95th percentile by nearest rank and the largest of
/// `values`, as decimal strings.
pub fn spread(mut values: Vec<u64>) -> Value {
    values.sort_unstable();
    json!({
        "median": rank(&values, 50).to_string(),
        "p95": rank(&values, 95).to_string(),
        "max": values.last().copied().unwrap_or(0).to_string(),
    })
}

/// Whole microseconds, rounded down.
pub fn micros(ns: u128) -> u64 {
    u64::try_from(ns / 1000).unwrap_or(u64::MAX)
}

/// Build the vault of `plan` under `root` on log `L` through the runner's
/// capturer, with a [`FlushMeter`] that flushes or not as its seam, and
/// give each capture batch's cost: the time the capturer took to write it,
/// the time in `sync_durable` on the write-ahead log and on the other
/// files and in `write_out`, its full flushes and its write-outs, each as
/// median, 95th percentile and largest in whole microseconds or a count.
/// Init's syncs are not a batch's. The output holds when every batch on
/// `SqliteLog` synced the write-ahead log exactly once.
pub fn measure<L: Ledger>(plan: &Plan, root: &Path, flush: bool) -> Result<Value, RunError> {
    let meter = FlushMeter::new(flush);
    let mut runner = crate::Runner::<L>::with_meter(&plan.scenario(queries(plan)?)?, root, &meter)?;
    let events = (0..plan.sessions.len()).flat_map(|k| match plan.session_events(k) {
        Ok(v) => v.into_iter().map(Ok).collect::<Vec<_>>(),
        Err(e) => vec![Err(e)],
    });
    let mut last = meter.tally();
    let mut seen: Vec<(Duration, Tally)> = Vec::new();
    let (batches, records) = runner.deliver_with(events, |took| {
        let now = meter.tally();
        seen.push((took, now.since(&last)));
        last = now;
    })?;
    let wal: u64 = seen.iter().map(|(_, t)| t.wal).sum();
    let files: u64 = seen.iter().map(|(_, t)| t.files).sum();
    let outs: u64 = seen.iter().map(|(_, t)| t.outs).sum();
    let of = |f: &dyn Fn(&(Duration, Tally)) -> u64| spread(seen.iter().map(f).collect());
    Ok(json!({
        "format": FLUSH_COST,
        "seed": plan.seed.to_string(),
        "records": plan.target.to_string(),
        "flush": if flush { "on" } else { "off" },
        "written": {"batches": batches.to_string(), "records": records.to_string()},
        "syncs": {"wal": wal.to_string(), "files": files.to_string(), "outs": outs.to_string()},
        "each_wal_once": seen.iter().all(|(_, t)| t.wal == 1),
        "per_batch": {
            "write_us": of(&|(d, _)| micros(d.as_nanos())),
            "flush_us": of(&|(_, t)| micros(t.wal_ns + t.files_ns + t.outs_ns)),
            "wal_us": of(&|(_, t)| micros(t.wal_ns)),
            "files_us": of(&|(_, t)| micros(t.files_ns)),
            "outs_us": of(&|(_, t)| micros(t.outs_ns)),
            "syncs": of(&|(_, t)| t.wal + t.files),
            "outs": of(&|(_, t)| t.outs),
        },
    }))
}

/// Whether a measure's output holds: every batch synced the write-ahead
/// log once.
pub fn holds(out: &Value) -> bool {
    out["each_wal_once"] == Value::Bool(true)
}
