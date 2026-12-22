//! Foundation 5.11's measures but the quote check (step F6.3; contract
//! section 10). Each measure is a release binary, `pneuma-time-<name>`,
//! that times one thing over the generated vault a `write` run built under
//! `--root`, or over data of its own, and writes one line of JSON to
//! standard output: the measure, the records, the samples' median, p95,
//! largest and total in microseconds, as decimal strings, and what else it
//! read. `pneuma-time-scale` runs them in order at each size, each in a
//! process of its own and inside one deadline, and writes `timings.json`
//! with each measure's limit and verdict ([`scale`]).
//!
//! Every time is wall time on the machine that runs it, read with
//! [`std::time::Instant`] around the call it times and nothing else; setup
//! that is not the measure, such as the fold recall reads, is done before
//! the clock starts. Nothing here decides anything: the binaries read the
//! crates under test and time them.

pub mod fate;
pub mod measures;
pub mod scale;
pub mod similar;
mod vault;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use serde_json::{json, Map, Value};

use crate::generate::{RECORDS, SEED};
use crate::RunError;

pub use vault::Bench;

/// A measure, by the name its binary and `timings.json` give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Measure {
    /// Write the plan's records in capture batches, sealing included.
    Write,
    /// Rebuild the exact index from the log; load it from a snapshot.
    Index,
    /// Exact recall of 1 to 3 terms, per-hit verification included.
    Recall,
    /// The vault's verification, the store's and pneuma's replay.
    Verify,
    /// Resident memory of the indexes.
    Memory,
    /// A checkpoint over every entry.
    Checkpoint,
    /// A full recount: a fold from scratch that writes its due events in
    /// batches.
    Recount,
    /// A capture's wait while a writer of 200-event batches writes.
    CaptureWait,
    /// Erase one record, both index rebuilds included.
    Erase,
    /// Brute-force similarity over seeded entries.
    Similarity,
    /// Gate A's reading 54: the fate step with many heads under one key.
    Fate,
}

impl Measure {
    /// Every measure, in the order `pneuma-time-scale` runs them at one
    /// size: those that read the vault before those that write to it, and
    /// the capture wait before the recount, which writes every event due.
    pub const ALL: [Measure; 11] = [
        Measure::Fate,
        Measure::Similarity,
        Measure::Write,
        Measure::Index,
        Measure::Recall,
        Measure::Verify,
        Measure::Memory,
        Measure::Checkpoint,
        Measure::CaptureWait,
        Measure::Recount,
        Measure::Erase,
    ];

    /// The name `timings.json` gives it, and its binary's after
    /// `pneuma-time-`.
    pub fn name(self) -> &'static str {
        match self {
            Measure::Write => "write",
            Measure::Index => "index",
            Measure::Recall => "recall",
            Measure::Verify => "verify",
            Measure::Memory => "memory",
            Measure::Checkpoint => "checkpoint",
            Measure::Recount => "recount",
            Measure::CaptureWait => "capture-wait",
            Measure::Erase => "erase",
            Measure::Similarity => "similarity",
            Measure::Fate => "fate",
        }
    }

    /// The measure of a name.
    pub fn of(name: &str) -> Option<Measure> {
        Measure::ALL.into_iter().find(|m| m.name() == name)
    }

    /// Whether it reads a vault a `write` run built, so runs at each size.
    pub fn at_size(self) -> bool {
        !matches!(self, Measure::Similarity | Measure::Fate)
    }

    /// The runs it takes unless told: one where a run is slow at every
    /// size, else enough for a median and a p95.
    pub fn default_runs(self) -> u64 {
        match self {
            Measure::Write | Measure::Recount | Measure::Verify | Measure::Memory => 1,
            Measure::Index | Measure::Checkpoint | Measure::Erase => 5,
            Measure::Fate => 1,
            Measure::Recall | Measure::Similarity | Measure::CaptureWait => 200,
        }
    }
}

/// A measure's arguments: `--root <folder>` where `write` builds its
/// vault and the others read it, `--records <n>` the plan's records,
/// `--runs <n>` its samples, `--budget-secs <n>` a time after which a
/// measure that can stop part way stops, `--entries <n>` for similarity,
/// and `--most <n>`, the largest count of heads the fate cases take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    /// The run's folder.
    pub root: PathBuf,
    /// The plan's records.
    pub records: u64,
    /// The plan's seed.
    pub seed: u64,
    /// The samples to take.
    pub runs: u64,
    /// The idle batch size for capture wait. Only 200 is judged at Gate C.
    pub idle_batch: usize,
    /// Repeat the capture window on fresh copies until the full series is collected.
    pub repeat_windows: bool,
    /// The time after which a measure that can stop part way stops.
    pub budget: Option<Duration>,
    /// Similarity's entries.
    pub entries: u64,
    /// The largest count of heads the fate cases take.
    pub most: u64,
}

/// The usage line of a measure's binary.
pub fn usage(m: Measure) -> String {
    let idle_batch = if m == Measure::CaptureWait {
        " [--idle-batch <64|200>] [--repeat-windows]"
    } else {
        ""
    };
    format!(
        "usage: pneuma-time-{} --root <folder> [--records <n>] [--seed <n>] [--runs <n>] [--budget-secs <n>] [--entries <n>] [--most <n>]{idle_batch}",
        m.name()
    )
}

/// A decimal with no sign and no leading zero.
pub fn decimal(s: &str) -> Option<u64> {
    let ok =
        s == "0" || (!s.starts_with('0') && !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    ok.then(|| s.parse().ok()).flatten()
}

/// The arguments, or `None` for any it does not take, a value that is not
/// a decimal, no `--root` for a measure that reads a vault, or no runs.
pub fn parse(m: Measure, args: &[String]) -> Option<Args> {
    let mut a = Args {
        root: PathBuf::new(),
        records: RECORDS,
        seed: SEED,
        runs: m.default_runs(),
        idle_batch: measures::IDLE_BATCH,
        repeat_windows: false,
        budget: None,
        entries: similar::ENTRIES,
        most: fate::MOST,
    };
    let mut root = None;
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        if flag == "--repeat-windows" && m == Measure::CaptureWait {
            a.repeat_windows = true;
            continue;
        }
        let value = rest.next()?;
        match flag.as_str() {
            "--root" => root = Some(PathBuf::from(value)),
            "--records" => a.records = decimal(value)?,
            "--seed" => a.seed = decimal(value)?,
            "--runs" => a.runs = decimal(value)?,
            "--idle-batch" if m == Measure::CaptureWait => {
                a.idle_batch = usize::try_from(decimal(value)?).ok()?;
                if ![measures::IDLE_BATCH, measures::EXPERIMENT_IDLE_BATCH].contains(&a.idle_batch)
                {
                    return None;
                }
            }
            "--budget-secs" => a.budget = Some(Duration::from_secs(decimal(value)?)),
            "--entries" => a.entries = decimal(value)?,
            "--most" => a.most = decimal(value)?,
            _ => return None,
        }
    }
    match root {
        Some(r) => a.root = r,
        None if m.at_size() => return None,
        None => {}
    }
    (a.runs > 0 && (!a.repeat_windows || a.idle_batch == measures::IDLE_BATCH)).then_some(a)
}

/// Samples in microseconds, summed up as `timings.json` gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// The samples, sorted.
    sorted: Vec<u64>,
}

impl Summary {
    /// The summary of these samples.
    pub fn of(mut samples: Vec<u64>) -> Summary {
        samples.sort_unstable();
        Summary { sorted: samples }
    }

    /// How many.
    pub fn count(&self) -> usize {
        self.sorted.len()
    }

    /// The sample at nearest rank `percent`: the smallest sample at or
    /// above that share of them, or 0 when there is none.
    pub fn rank(&self, percent: u64) -> u64 {
        let n = self.sorted.len() as u64;
        // ceil(percent * n / 100), at least 1.
        let r = (percent * n).div_ceil(100).max(1);
        self.sorted
            .get(usize::try_from(r - 1).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or(0)
    }

    /// The median, at nearest rank 50.
    pub fn median(&self) -> u64 {
        self.rank(50)
    }

    /// The 95th percentile, at nearest rank 95.
    pub fn p95(&self) -> u64 {
        self.rank(95)
    }

    /// The largest sample, or 0.
    pub fn max(&self) -> u64 {
        self.sorted.last().copied().unwrap_or(0)
    }

    /// Their sum.
    pub fn total(&self) -> u64 {
        self.sorted.iter().fold(0u64, |a, &b| a.saturating_add(b))
    }

    /// The members `timings.json` gives a measure's samples.
    pub fn to_value(&self) -> Value {
        json!({
            "samples": self.count().to_string(),
            "median_us": self.median().to_string(),
            "p95_us": self.p95().to_string(),
            "max_us": self.max().to_string(),
            "total_us": self.total().to_string(),
        })
    }
}

/// A measure's line: its name, the records and the given members, with the
/// summary's.
pub fn line(m: Measure, records: u64, s: &Summary, more: Value) -> Value {
    let mut out = Map::new();
    out.insert("measure".into(), json!(m.name()));
    out.insert("records".into(), json!(records.to_string()));
    if let Value::Object(summary) = s.to_value() {
        out.extend(summary);
    }
    if let Value::Object(more) = more {
        out.extend(more);
    }
    Value::Object(out)
}

/// Run a measure with its arguments: its line, or the error that stopped
/// it.
pub fn run(m: Measure, a: &Args) -> Result<Value, RunError> {
    match m {
        Measure::Write => measures::write(a),
        Measure::Index => measures::index(a),
        Measure::Recall => measures::recall(a),
        Measure::Verify => measures::verify(a),
        Measure::Memory => measures::memory(a),
        Measure::Checkpoint => measures::checkpoint(a),
        Measure::Recount => measures::recount(a),
        Measure::CaptureWait => measures::capture_wait(a),
        Measure::Erase => measures::erase(a),
        Measure::Similarity => similar::measure(a),
        Measure::Fate => fate::measure(a),
    }
}

/// A measure binary's `main`: 0 with its line on standard output, 2 with
/// the usage or the error on standard error.
pub fn main(m: Measure) -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(a) = parse(m, &args) else {
        eprintln!("{}", usage(m));
        return ExitCode::from(2);
    };
    match run(m, &a).and_then(|v| print_line(&v).map_err(RunError::from)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pneuma-time-{}: {e}", m.name());
            ExitCode::from(2)
        }
    }
}

/// A line on standard output. These binaries are not the MCP server, whose
/// channel standard output will carry (foundation 4.2): their output is
/// their result.
#[allow(
    clippy::disallowed_methods,
    reason = "a binary of its own, never the MCP server: its output is its result"
)]
fn print_line(v: &Value) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    out.write_all(v.to_string().as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::{parse, usage, Measure};

    #[test]
    fn only_the_standard_capture_wait_can_repeat_the_window() {
        let args = ["--root", "r", "--repeat-windows"].map(str::to_string);
        for m in Measure::ALL {
            assert_eq!(
                usage(m).contains("[--repeat-windows]"),
                m == Measure::CaptureWait
            );
            if m != Measure::CaptureWait {
                assert!(parse(m, &args).is_none(), "{m:?}");
            }
        }
        assert!(parse(Measure::CaptureWait, &args).unwrap().repeat_windows);
        assert!(
            !parse(Measure::CaptureWait, &args[..2])
                .unwrap()
                .repeat_windows
        );
        let experiment =
            ["--root", "r", "--idle-batch", "64", "--repeat-windows"].map(str::to_string);
        assert!(parse(Measure::CaptureWait, &experiment).is_none());
    }

    #[test]
    fn only_capture_wait_accepts_and_advertises_the_idle_batch_option() {
        let args = |cap| ["--root", "r", "--idle-batch", cap].map(str::to_string);
        for (cap, expected) in [("64", 64), ("200", 200)] {
            assert_eq!(
                parse(Measure::CaptureWait, &args(cap)).unwrap().idle_batch,
                expected
            );
        }
        assert!(parse(Measure::CaptureWait, &args("128")).is_none());
        for m in Measure::ALL {
            assert_eq!(
                usage(m).contains("[--idle-batch <64|200>]"),
                m == Measure::CaptureWait
            );
            if m != Measure::CaptureWait {
                assert!(parse(m, &args("64")).is_none(), "{m:?}");
            }
        }
    }
}
