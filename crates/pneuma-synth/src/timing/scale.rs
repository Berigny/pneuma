//! The `scale` job's driver, `pneuma-time-scale` (contract section 10.5):
//! every measure, each in a process of its own, at each size in turn,
//! inside one deadline, then `timings.json` with each measure's limit from
//! foundation 5.11 and its verdict.
//!
//! The fate cases and similarity come first, similarity twice so the two
//! runs' lists can be compared; then, at each size, `write` builds the
//! plan's vault under a folder of its own and the other measures read it,
//! those that write to it last. A measure the deadline reaches is killed
//! and recorded as such; `write` and `recount` are given what is left as
//! their budget, so each stops itself and says how far it got. A size
//! whose vault was not written whole ends the sizes: every later one is
//! larger.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::measures::{EXPERIMENT_IDLE_BATCH, IDLE_BATCH};
use super::{decimal, Measure};
use crate::runner::micros;
use crate::RunError;

/// The format `timings.json` names.
pub const FORMAT: &str = "pneuma-timings/0";

/// The sizes the job runs unless told: the doublings from 2,000 records,
/// then foundation 5.11's 50,000.
pub const SIZES: [u64; 5] = [2_000, 4_000, 8_000, 16_000, 50_000];

/// The deadline unless told: five hours.
pub const DEADLINE_SECS: u64 = 5 * 60 * 60;

/// The index load limit includes the vault's open-time check.
const INDEX_LOAD_LIMIT_US: u64 = 2_000_000;

/// The most memory a load may add at its peak, a short spike apart from
/// the indexes' 300 MB held after it (owner's decision, 2026-12-24; it
/// was 512 MB from 2026-12-22 until the saved form held each record id
/// once). Measured on Linux only; elsewhere a load's memory is
/// `not-measured`.
const INDEX_LOAD_PEAK_LIMIT_BYTES: u64 = 256_000_000;

/// A measure's limit (foundation 5.11): the member of its line compared,
/// and the most it may be.
pub fn limit(m: Measure) -> Option<(&'static str, u64)> {
    match m {
        Measure::Recall | Measure::Similarity => Some(("p95_us", 50_000)),
        Measure::CaptureWait => Some(("p95_us", 250_000)),
        Measure::Erase => Some(("p95_us", 5_000_000)),
        Measure::Index | Measure::Verify => Some(("p95_us", 60_000_000)),
        Measure::Recount => Some(("total_us", 60_000_000)),
        Measure::Memory => Some(("indexes_bytes", 300_000_000)),
        Measure::Write | Measure::Checkpoint | Measure::Fate => None,
    }
}

/// A value against its limit: `within`, `within-3-times` or
/// `beyond-3-times`.
pub fn verdict(value: u64, most: u64) -> &'static str {
    if value <= most {
        "within"
    } else if value <= most.saturating_mul(3) {
        "within-3-times"
    } else {
        "beyond-3-times"
    }
}

/// A measure's line with its limit and verdict added. A line that says it
/// is not complete holds a lower bound: it is `beyond-3-times` when even
/// that is past three times the limit, else `not-measured`. Capture
/// waits are judged on the 200-event samples alone. Similarity's lists
/// must be the same in both runs, else `lists-differ`.
pub fn judged(m: Measure, mut line: Value) -> Value {
    if m == Measure::CaptureWait {
        let batch = line["idle_batch"].as_str().and_then(decimal);
        if batch == Some(EXPERIMENT_IDLE_BATCH as u64) {
            line["verdict"] = json!("report-only");
            return line;
        }
        if batch != Some(IDLE_BATCH as u64) {
            line["verdict"] = json!("not-measured");
            return line;
        }
    }
    let Some((member, most)) = limit(m) else {
        line["verdict"] = json!("report-only");
        return line;
    };
    let value = line[member].as_str().and_then(decimal);
    line["limit"] = json!({ "member": member, "most": most.to_string() });
    // The observed p95 of a short capture series is not a lower bound.
    // Keep an observed miss visible, but require the full series to pass.
    if m == Measure::CaptureWait {
        let samples = line["samples"].as_str().and_then(decimal).unwrap_or(0);
        let requested = line["requested_samples"].as_str().and_then(decimal);
        line["verdict"] = json!(match value {
            Some(x) if samples > 0 && x > most => verdict(x, most),
            Some(x) if samples > 0 && line["complete"] == true && requested == Some(samples) => {
                verdict(x, most)
            }
            _ => "not-measured",
        });
        return line;
    }
    let complete = line.get("complete").and_then(Value::as_bool) != Some(false);
    let v = match value {
        None => "not-measured",
        Some(x) if complete => verdict(x, most),
        Some(x) if verdict(x, most) == "beyond-3-times" => "beyond-3-times",
        Some(_) => "not-measured",
    };
    line["verdict"] = json!(v);
    if line.get("identical").and_then(Value::as_bool) == Some(false) {
        line["verdict"] = json!("lists-differ");
    }
    if m == Measure::Index {
        if !line["load"].is_object() {
            line["load"] = json!({});
        }
        judge_index_load(&mut line["load"]);
    }
    line
}

fn judge_index_load(load: &mut Value) {
    let field = |key: &str| load[key].as_str().and_then(decimal);
    let samples = field("samples").filter(|&n| n > 0);
    let requested = field("requested_samples");
    let measured = load["complete"] == true && samples.is_some() && samples == requested;
    let result = field("p95_us")
        .filter(|_| measured)
        .map_or("not-measured", |us| verdict(us, INDEX_LOAD_LIMIT_US));
    let peak = field("peak_added_bytes")
        .filter(|_| measured)
        .map_or("not-measured", |bytes| {
            verdict(bytes, INDEX_LOAD_PEAK_LIMIT_BYTES)
        });
    load["limit"] = json!({ "member": "p95_us", "most": INDEX_LOAD_LIMIT_US.to_string() });
    load["verdict"] = json!(result);
    load["memory"] = json!({
        "limit": {
            "member": "peak_added_bytes",
            "most": INDEX_LOAD_PEAK_LIMIT_BYTES.to_string(),
        },
        "verdict": peak,
    });
}

#[cfg(test)]
mod snapshot_tests {
    use super::{judged, table, Measure};
    use serde_json::json;

    #[test]
    fn snapshot_load_requires_all_requested_samples_and_uses_its_own_limit() {
        let judged_load = |samples: &str, requested: &str, complete: bool, us: &str| {
            judged(
                Measure::Index,
                json!({
                    "p95_us": "60000000",
                    "load": {"samples": samples, "requested_samples": requested, "complete": complete, "p95_us": us},
                }),
            )
        };
        let within = judged_load("5", "5", true, "2000000");
        assert_eq!(within["verdict"], "within");
        assert_eq!(within["load"]["verdict"], "within");
        // No peak reported, as off Linux: its memory is not measured.
        assert_eq!(within["load"]["memory"]["verdict"], "not-measured");
        let peaked = |complete: bool, bytes: &str| {
            judged(
                Measure::Index,
                json!({"load": {"samples": "5", "requested_samples": "5", "complete": complete,
                    "p95_us": "1", "peak_added_bytes": bytes}}),
            )["load"]["memory"]
                .clone()
        };
        assert_eq!(peaked(true, "256000000")["verdict"], "within");
        assert_eq!(
            peaked(true, "256000000")["limit"],
            json!({"member": "peak_added_bytes", "most": "256000000"})
        );
        assert_eq!(peaked(true, "256000001")["verdict"], "within-3-times");
        assert_eq!(peaked(true, "768000001")["verdict"], "beyond-3-times");
        assert_eq!(peaked(false, "1")["verdict"], "not-measured");
        assert_eq!(
            judged_load("5", "5", true, "2000001")["load"]["verdict"],
            "within-3-times"
        );
        assert_eq!(
            judged_load("5", "5", true, "6000001")["load"]["verdict"],
            "beyond-3-times"
        );
        for (samples, complete) in [("4", false), ("5", false), ("0", true), ("4", true)] {
            assert_eq!(
                judged_load(samples, "5", complete, "1")["load"]["verdict"],
                "not-measured"
            );
        }
        assert_eq!(
            judged_load("0", "0", true, "1")["load"]["verdict"],
            "not-measured"
        );
        assert_eq!(
            judged(Measure::Index, json!({"p95_us": "1", "load": "not-timed"}))["load"]["verdict"],
            "not-measured"
        );
    }
    #[test]
    fn snapshot_load_table_shows_times_only_when_there_are_load_samples() {
        let render = |records: &str, samples: &str, median: &str, p95: &str, total: &str| {
            table(&json!({"measures": [{
                "measure": "index",
                "records": records,
                "outcome": "ran",
                "load": {
                    "samples": samples,
                    "median_us": median,
                    "p95_us": p95,
                    "total_us": total
                },
            }]}))
        };
        let ran = render("40", "2", "11", "19", "30");
        assert!(
            ran.contains("| index-load | 40 | 11 | 19 | 30 | p95_us ≤ 2000000 |"),
            "{ran}"
        );
        assert!(
            ran.contains(
                "| index-load-peak | 40 |  |  |  | peak_added_bytes ≤ 256000000 | not-measured |"
            ),
            "{ran}"
        );
        let peak = table(&json!({"measures": [{
            "measure": "index", "records": "40", "outcome": "ran",
            "load": {"samples": "2", "peak_added_bytes": "183750656",
                "memory": {"verdict": "within"}},
        }]}));
        assert!(
            peak.contains("| index-load-peak | 40 |  |  |  | peak_added_bytes ≤ 256000000 | within (183750656 bytes) |"),
            "{peak}"
        );
        let fallback = render("80", "0", "0", "0", "0");
        assert!(
            fallback.contains("| index-load | 80 |  |  |  | p95_us ≤ 2000000 |"),
            "{fallback}"
        );
    }
}

/// The driver's arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    /// The folder each size's vault and each measure's line go under.
    pub root: PathBuf,
    /// Where `timings.json` goes.
    pub out: PathBuf,
    /// Where a Markdown table of the lines goes, if anywhere.
    pub summary: Option<PathBuf>,
    /// The plan's records at each size, in order.
    pub sizes: Vec<u64>,
    /// The time every measure must end within.
    pub deadline: Duration,
    /// The seed.
    pub seed: u64,
    /// Similarity's entries.
    pub entries: u64,
    /// The fate cases' largest count.
    pub most: u64,
    /// Every measure's runs, when given; else each its own.
    pub runs: Option<u64>,
}

/// The driver's usage line.
pub const USAGE: &str = "usage: pneuma-time-scale --root <folder> --out <timings.json> [--summary <file>] [--sizes <n>,<n>...] [--deadline-secs <n>] [--seed <n>] [--entries <n>] [--most <n>] [--runs <n>]";

/// The driver's arguments, or `None` for any it does not take, a value
/// that is not a decimal, an empty or zero size, no root or no out.
pub fn parse(args: &[String]) -> Option<Args> {
    let mut a = Args {
        root: PathBuf::new(),
        out: PathBuf::new(),
        summary: None,
        sizes: SIZES.to_vec(),
        deadline: Duration::from_secs(DEADLINE_SECS),
        seed: crate::generate::SEED,
        entries: super::similar::ENTRIES,
        most: super::fate::MOST,
        runs: None,
    };
    let (mut root, mut out) = (None, None);
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let value = rest.next()?;
        match flag.as_str() {
            "--root" => root = Some(PathBuf::from(value)),
            "--out" => out = Some(PathBuf::from(value)),
            "--summary" => a.summary = Some(PathBuf::from(value)),
            "--sizes" => {
                a.sizes = value.split(',').map(decimal).collect::<Option<Vec<_>>>()?;
            }
            "--deadline-secs" => a.deadline = Duration::from_secs(decimal(value)?),
            "--seed" => a.seed = decimal(value)?,
            "--entries" => a.entries = decimal(value)?,
            "--most" => a.most = decimal(value)?,
            "--runs" => a.runs = Some(decimal(value)?),
            _ => return None,
        }
    }
    a.root = root?;
    a.out = out?;
    (!a.sizes.is_empty() && !a.sizes.contains(&0)).then_some(a)
}

/// How often [`run_for`] looks at its process: a process the deadline
/// reaches is stopped at most this late.
const POLL: Duration = Duration::from_millis(10);

/// How a measure's process ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// It exited 0 and wrote this line.
    Line(Value),
    /// It exited otherwise, with this code if it had one.
    Failed(Option<i32>),
    /// The deadline came first, after this many microseconds.
    Killed(u64),
}

/// Run `bin` with `args`, its standard output to `out`, for at most
/// `within`.
pub fn run_for(
    bin: &Path,
    args: &[String],
    out: &Path,
    within: Duration,
) -> Result<Ended, RunError> {
    let mut child = Command::new(bin)
        .args(args)
        .stdout(Stdio::from(File::create(out)?))
        .stderr(Stdio::inherit())
        .spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Ok(Ended::Failed(status.code()));
            }
            let text = std::fs::read_to_string(out)?;
            return serde_json::from_str(text.trim())
                .map(Ended::Line)
                .map_err(|_| RunError::run("bad-line"));
        }
        let gone = start.elapsed();
        if gone >= within {
            child.kill()?;
            child.wait()?;
            return Ok(Ended::Killed(micros(gone)));
        }
        std::thread::sleep(POLL);
    }
}

/// The driver's state: when it started, where the binaries are, and the
/// lines so far.
struct Driver<'a> {
    a: &'a Args,
    bin: PathBuf,
    start: Instant,
    lines: Vec<Value>,
    failed: bool,
    n: usize,
}

impl Driver<'_> {
    fn left(&self) -> Duration {
        self.a.deadline.saturating_sub(self.start.elapsed())
    }

    /// Record a measure that did not run.
    fn skip(&mut self, m: Measure, records: u64, why: &str) {
        self.lines.push(json!({
            "measure": m.name(),
            "records": records.to_string(),
            "outcome": "not-run",
            "why": why,
        }));
    }

    /// Run one measure and record how it ended; its line when it wrote
    /// one.
    fn measure(
        &mut self,
        m: Measure,
        records: u64,
        mut args: Vec<String>,
    ) -> Result<Option<Value>, RunError> {
        let left = self.left();
        if left.is_zero() {
            self.skip(m, records, "deadline");
            return Ok(None);
        }
        if let Some(r) = self.a.runs {
            args.extend(["--runs".into(), r.to_string()]);
        }
        if matches!(m, Measure::Write | Measure::Recount) {
            args.extend(["--budget-secs".into(), left.as_secs().to_string()]);
        }
        if m == Measure::CaptureWait {
            args.push("--repeat-windows".into());
        }
        self.n += 1;
        let lines = self.a.root.join("lines");
        std::fs::create_dir_all(&lines)?;
        let out = lines.join(format!("{:02}-{}-{records}.json", self.n, m.name()));
        let bin = self.bin.join(format!("pneuma-time-{}", m.name()));
        let ended = run_for(&bin, &args, &out, left)?;
        let line = match ended {
            Ended::Line(l) => {
                let mut l = judged(m, l);
                l["outcome"] = json!("ran");
                self.lines.push(l.clone());
                return Ok(Some(l));
            }
            Ended::Failed(code) => {
                self.failed = true;
                json!({"outcome": "failed", "exit": code.map_or("none".into(), |c| c.to_string())})
            }
            Ended::Killed(us) => json!({"outcome": "killed", "after_us": us.to_string()}),
        };
        let mut l = json!({"measure": m.name(), "records": records.to_string()});
        if let (Value::Object(o), Value::Object(more)) = (&mut l, line) {
            o.extend(more);
        }
        self.lines.push(l);
        Ok(None)
    }
}

fn s(v: u64) -> String {
    v.to_string()
}

/// How a drive ended: whether every measure that ran exited 0, and
/// whether `timings.json` shows every limit held ([`holds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Driven {
    /// No measure failed.
    pub ran: bool,
    /// Every limit held.
    pub held: bool,
}

/// Whether `timings.json` shows every limit of foundation 5.11 held, as
/// the `scale` job must to pass (foundation 4.5): no line is outside its
/// limit or has lists that differ, and at the largest size each measure
/// with a limit ran and is within it; similarity, which has no size,
/// wherever it ran.
pub fn holds(t: &Value) -> bool {
    let empty = Vec::new();
    let lines = t["measures"].as_array().unwrap_or(&empty);
    let largest = t["sizes"].as_array().and_then(|s| s.last());
    let outside = lines.iter().any(|l| {
        [l, &l["load"], &l["load"]["memory"]]
            .into_iter()
            .any(|result| {
                matches!(
                    result["verdict"].as_str(),
                    Some("within-3-times" | "beyond-3-times" | "lists-differ")
                )
            })
    });
    let shown = Measure::ALL
        .into_iter()
        .filter(|&m| limit(m).is_some())
        .all(|m| {
            lines.iter().any(|l| {
                l["measure"] == m.name()
                    && (!m.at_size() || Some(&l["records"]) == largest)
                    && l["verdict"] == "within"
                    && (m != Measure::Index
                        || (l["load"]["verdict"] == "within"
                            && l["load"]["memory"]["verdict"] == "within"))
            })
        });
    !outside && shown
}

/// Run every measure and write `timings.json`.
pub fn drive(a: &Args) -> Result<Driven, RunError> {
    let exe = std::env::current_exe()?;
    let bin = exe
        .parent()
        .ok_or_else(|| RunError::run("no-binary-folder"))?
        .to_path_buf();
    std::fs::create_dir_all(&a.root)?;
    let mut d = Driver {
        a,
        bin,
        start: Instant::now(),
        lines: Vec::new(),
        failed: false,
        n: 0,
    };
    d.measure(Measure::Fate, a.most, vec!["--most".into(), s(a.most)])?;
    let sim = vec!["--entries".into(), s(a.entries)];
    let first = d.measure(Measure::Similarity, a.entries, sim.clone())?;
    let second = d.measure(Measure::Similarity, a.entries, sim)?;
    if let (Some(x), Some(y)) = (first, second) {
        let same = x["lists_sha256"] == y["lists_sha256"];
        for l in d.lines.iter_mut().rev().take(2) {
            l["identical"] = json!(same);
            if !same {
                l["verdict"] = json!("lists-differ");
            }
        }
    }
    let mut later: Option<&str> = None;
    for &n in &a.sizes {
        let root = a.root.join(n.to_string());
        let common = vec![
            "--root".into(),
            root.to_string_lossy().into_owned(),
            "--records".into(),
            s(n),
            "--seed".into(),
            s(a.seed),
            // Every binary takes these, so a measure run at a size by
            // mistake stays as small as asked.
            "--most".into(),
            s(a.most),
            "--entries".into(),
            s(a.entries),
        ];
        let mut why = later;
        for m in Measure::ALL.into_iter().filter(|m| m.at_size()) {
            if let Some(w) = why {
                d.skip(m, n, w);
                continue;
            }
            let line = d.measure(m, n, common.clone())?;
            let whole = line.as_ref().and_then(|l| l["complete"].as_bool()) == Some(true);
            // Once the deadline has come, every measure left says so.
            if m == Measure::Write && !whole && !d.left().is_zero() {
                why = Some("the vault was not written whole");
                later = Some("a smaller vault was not written whole");
            }
        }
    }
    let out = json!({
        "format": FORMAT,
        "seed": s(a.seed),
        "sizes": a.sizes.iter().map(|n| n.to_string()).collect::<Vec<_>>(),
        "deadline_secs": s(a.deadline.as_secs()),
        "elapsed_us": s(micros(d.start.elapsed())),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "cpus": std::thread::available_parallelism().map_or(0, |n| n.get()).to_string(),
        "measures": d.lines,
    });
    std::fs::write(&a.out, format!("{out:#}\n"))?;
    if let Some(path) = &a.summary {
        std::fs::write(path, table(&out))?;
    }
    Ok(Driven {
        ran: !d.failed,
        held: holds(&out),
    })
}

/// A Markdown table of `timings.json`'s lines: each measure, its records,
/// its median, p95 and total in microseconds or its other member, its
/// limit and its verdict or outcome.
pub fn table(t: &Value) -> String {
    let mut out = String::from(
        "| measure | records | median µs | p95 µs | total µs | limit | verdict |\n|---|---|---|---|---|---|---|\n",
    );
    let empty = Vec::new();
    for l in t["measures"].as_array().unwrap_or(&empty) {
        let get = |k: &str| l[k].as_str().unwrap_or("").to_string();
        let capture_wait = l["measure"] == Measure::CaptureWait.name();
        let time = |k: &str| {
            if capture_wait && l["samples"] == "0" {
                String::new()
            } else {
                get(k)
            }
        };
        let limit = l["limit"]["most"]
            .as_str()
            .map(|m| format!("{} ≤ {m}", l["limit"]["member"].as_str().unwrap_or("")))
            .unwrap_or_default();
        let total = if l["measure"] == Measure::Memory.name() {
            format!("{} bytes", get("indexes_bytes"))
        } else {
            time("total_us")
        };
        let verdict = match l["outcome"].as_str() {
            Some("ran") if capture_wait => format!(
                "{} ({}/{} full batches)",
                get("verdict"),
                get("full_batches"),
                get("requested_samples")
            ),
            Some("ran") => get("verdict"),
            Some(o) => format!("{o} {}", get("why")).trim().to_string(),
            None => String::new(),
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            get("measure"),
            get("records"),
            time("median_us"),
            time("p95_us"),
            total,
            limit,
            verdict
        ));
        if l["measure"] == Measure::Index.name() && l["outcome"] == "ran" {
            let load = &l["load"];
            let time = |key: &str| {
                if load["samples"] == "0" {
                    ""
                } else {
                    load[key].as_str().unwrap_or("")
                }
            };
            out.push_str(&format!(
                "| index-load | {} | {} | {} | {} | p95_us ≤ {} | {} |\n",
                get("records"),
                time("median_us"),
                time("p95_us"),
                time("total_us"),
                INDEX_LOAD_LIMIT_US,
                load["verdict"].as_str().unwrap_or("not-measured")
            ));
            let peak = load["peak_added_bytes"].as_str().unwrap_or("");
            out.push_str(&format!(
                "| index-load-peak | {} |  |  |  | peak_added_bytes ≤ {} | {} |\n",
                get("records"),
                INDEX_LOAD_PEAK_LIMIT_BYTES,
                match (load["memory"]["verdict"].as_str(), peak) {
                    (Some(v), "") => v.to_string(),
                    (Some(v), bytes) => format!("{v} ({bytes} bytes)"),
                    (None, _) => "not-measured".to_string(),
                }
            ));
        }
    }
    out
}

/// `pneuma-time-scale`'s `main`, once `timings.json` is written: 0 when
/// every measure that ran exited 0 and every limit held, 1 when a measure
/// failed, 3 when a limit did not hold; 2 on arguments it does not take or
/// a run that could not go on.
pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(a) = parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match drive(&a) {
        Ok(Driven { ran: false, .. }) => ExitCode::from(1),
        Ok(Driven { held: false, .. }) => ExitCode::from(3),
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pneuma-time-scale: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::table;
    use serde_json::json;

    #[test]
    fn the_table_reports_full_capture_samples_and_leaves_missing_times_blank() {
        let measures = [
            json!({
                "measure": "capture-wait", "records": "16000", "outcome": "ran",
                "samples": "0", "median_us": "0", "p95_us": "0", "total_us": "0",
                "verdict": "not-measured", "full_batches": "0", "requested_samples": "200",
            }),
            json!({
                "measure": "capture-wait", "records": "50000", "outcome": "ran",
                "samples": "93", "median_us": "150000", "p95_us": "177850", "total_us": "15026993",
                "verdict": "not-measured", "full_batches": "93", "requested_samples": "200",
            }),
            json!({
                "measure": "recall", "records": "16000", "outcome": "ran",
                "samples": "0", "median_us": "0", "p95_us": "0", "total_us": "0",
                "verdict": "not-measured",
            }),
        ];
        let summary = table(&json!({ "measures": measures }));
        let rows: Vec<_> = summary.lines().skip(2).collect();
        assert_eq!(rows, [
            "| capture-wait | 16000 |  |  |  |  | not-measured (0/200 full batches) |",
            "| capture-wait | 50000 | 150000 | 177850 | 15026993 |  | not-measured (93/200 full batches) |",
            "| recall | 16000 | 0 | 0 | 0 |  | not-measured |",
        ]);
    }
}
