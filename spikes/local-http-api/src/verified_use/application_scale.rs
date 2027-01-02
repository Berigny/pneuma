//! Synthetic application benchmark using the real capture and verified search
//! paths. Sizes count persisted profile records, including metadata.
//! Gate C uses a different workload and its own 200-event batches.

use super::*;
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PROBE: &str = "verified_use::application_scale::durable_application_read_probe";
const CHILD: &str = "PNEUMA_E94_APPLICATION_SAMPLE";
const PREFIX: &str = "application-read-";
const PLAN_LIMIT: usize = 64 * 1024;
const RESTARTS: usize = 5;
const LIMIT: usize = 6;

#[derive(Deserialize, Serialize)]
struct Plan {
    requested: usize,
    rows: usize,
    turns: usize,
    restart: usize,
    cold_id: String,
    selective: Vec<(usize, String)>,
    common_ids: Vec<String>,
}

#[derive(Serialize)]
struct Lookup {
    end_to_end_us: u128,
    actor: SearchTiming,
}

#[test]
#[ignore = "creates a large throwaway on-disk vault"]
fn durable_application_read() {
    run_series(&[8_000, 50_000], 200);
}

#[tokio::test]
#[ignore = "opt-in measurement with a small throwaway on-disk vault"]
async fn durable_application_read_probe() {
    if std::env::var_os(CHILD).is_none() {
        run_series(&[64], 8);
        return;
    }
    let root = std::env::current_dir().expect("fixture directory");
    let root = root.canonicalize().expect("resolve fixture directory");
    let temp = std::env::temp_dir()
        .canonicalize()
        .expect("resolve temp root");
    assert_eq!(root.parent(), Some(temp.as_path()));
    assert!(root
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(PREFIX)));
    assert!(root.join("vault").is_dir() && root.join("keys").is_dir());

    let mut bytes = Vec::new();
    std::io::stdin()
        .take((PLAN_LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .expect("read fixture plan");
    assert!(bytes.len() <= PLAN_LIMIT);
    let plan: Plan = serde_json::from_slice(&bytes).expect("decode fixture plan");
    assert!(plan.restart < RESTARTS);
    assert!(plan.selective.len() <= 200);
    assert_eq!(plan.common_ids.len(), LIMIT);
    measure_restart(&root, plan).await;
}

fn run_series(sizes: &[usize], warm_samples: usize) {
    let root = tempfile::Builder::new()
        .prefix(PREFIX)
        .tempdir()
        .expect("temporary fixture");
    let mut sources = Vec::new();
    let mut capture = Vec::new();
    for &requested in sizes {
        let rows = in_vault(&root, |c| {
            while c.vault().facts().items().len() < requested {
                let n = sources.len();
                let session = format!("fixture{}", n / 100);
                let turn = format!("turn-{}", n % 100 + 1);
                let mut record = request(
                    &session,
                    &turn,
                    &format!("Inspect item{n} in group{}.", n % 100),
                );
                record.prompt = format!("Check fixture {n}");
                let now = Instant::now();
                let saved = record_turn_inner(c, record, &[]).expect("write");
                capture.push(now.elapsed().as_micros());
                assert_eq!(saved.written, "new");
                sources.push(saved.reply_id.expect("captured"));
                if sources.len().is_multiple_of(500) {
                    eprintln!(
                        "progress turns={} rows={}",
                        sources.len(),
                        c.vault().facts().items().len()
                    );
                }
            }
            c.vault().facts().items().len()
        });
        let turns = sources.len();
        emit(json!({
            "phase": "capture", "requested": requested, "rows": rows, "turns": turns,
            "cohort": "cumulative_from_first_write",
            "elapsed": distribution(capture.clone(), warm_samples == 200),
        }));

        for restart in 0..RESTARTS {
            let selective = if restart == 0 {
                (1..=warm_samples)
                    .map(|i| {
                        let n = (i * 7919) % turns;
                        (n, sources[n].clone())
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let plan = Plan {
                requested,
                rows,
                turns,
                restart,
                cold_id: sources[0].clone(),
                selective,
                common_ids: sources.iter().rev().take(LIMIT).cloned().collect(),
            };
            // Alternate which arm goes first on the same durable cut.
            let reference = cfg!(feature = "trial-lookup") && restart % 2 == 0;
            let first = run_child(root.path(), &plan, reference);
            if cfg!(feature = "trial-lookup") {
                let second = run_child(root.path(), &plan, !reference);
                assert_eq!(
                    first.len(),
                    1 + 2 * plan.selective.len() + usize::from(restart == 0)
                );
                assert_eq!(first, second, "ordered responses differed");
            }
        }
    }
}

fn run_child(root: &Path, plan: &Plan, reference: bool) -> Vec<String> {
    let input = serde_json::to_vec(plan).expect("encode fixture plan");
    assert!(input.len() <= PLAN_LIMIT);
    let started = Instant::now();
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    let mut signatures = Vec::new();
    if reference {
        command.env("PNEUMA_TEST_REFERENCE_SEARCH", "1");
    } else {
        command.env_remove("PNEUMA_TEST_REFERENCE_SEARCH");
    }
    let mut child = command
        .args(["--exact", PROBE, "--ignored", "--nocapture"])
        .env(CHILD, "1")
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start fresh test process");
    let sent = child.stdin.take().expect("fixture pipe").write_all(&input);
    let report = child.stderr.take().expect("timing pipe");
    let mut saw_cold = false;
    for line in BufReader::new(report).lines() {
        let read_at = started.elapsed().as_micros();
        let line = line.expect("read restart output");
        if let Some(signature) = line.strip_prefix("response-hash ") {
            signatures.push(signature.to_owned());
        }
        if let Some(row) = line.strip_prefix("application ") {
            let mut row: Value = serde_json::from_str(row).expect("decode timing row");
            if cfg!(feature = "trial-lookup") {
                row["reader"] = json!(if reference { "map" } else { "rows" });
            }
            if row["phase"] == "cold" {
                assert!(!saw_cold);
                saw_cold = true;
                // Includes process launch, fixture-plan delivery and timing-row output.
                row["spawn_to_first_report_us"] = json!(read_at);
            }
            emit(row);
        }
    }
    let status = child.wait().expect("join test process");
    sent.expect("send fixture plan");
    assert!(status.success() && saw_cold, "restart probe failed");
    signatures
}

async fn measure_restart(root: &Path, plan: Plan) {
    let now = Instant::now();
    let bridge = CaptureBridge::start(root.join("vault"), root.join("keys")).expect("bridge");
    let open_ack_us = now.elapsed().as_micros();
    let cold = lookup(&bridge, "item0".into(), [&*plan.cold_id]).await;
    let startup = bridge.startup_times.get().expect("actor startup timing");
    assert!(startup.open_started <= startup.open_ended);
    assert!(startup.open_ended <= startup.ready);
    let actor_startup = startup.ready.duration_since(startup.open_ended);
    assert!(startup.capturer_new_us <= actor_startup.as_micros());
    assert!(cold.actor.read.projection_build_us.is_some());
    let vault_open_us = startup
        .open_ended
        .duration_since(startup.open_started)
        .as_micros();
    assert_eq!(startup.stages_us.len(), 10);
    assert!(startup.stages_us.values().sum::<u128>() <= vault_open_us);
    emit(json!({
        "phase": "cold", "requested": plan.requested, "rows": plan.rows, "turns": plan.turns,
        "restart": plan.restart,
        "open_ack_us": open_ack_us,
        "vault_open_us": vault_open_us,
        "vault_stages_us": startup.stages_us,
        "actor_ready_us": startup.ready.duration_since(now).as_micros(),
        "actor_startup_after_open_us": actor_startup.as_micros(),
        "capturer_new_us": startup.capturer_new_us,
        "lookup": cold,
    }));

    let mut selective = Vec::new();
    for (n, expected) in &plan.selective {
        selective.push(lookup(&bridge, format!("item{n}"), [&**expected]).await);
    }
    let mut common = Vec::new();
    for _ in &plan.selective {
        common.push(
            lookup(
                &bridge,
                "Inspect".into(),
                plan.common_ids.iter().map(String::as_str),
            )
            .await,
        );
    }
    for (workload, samples) in [("selective", selective), ("common", common)] {
        if !samples.is_empty() {
            assert!(samples
                .iter()
                .all(|sample| sample.actor.read.projection_build_us.is_none()));
            emit(json!({
                "phase": "warm", "requested": plan.requested, "rows": plan.rows, "turns": plan.turns,
                "restart": plan.restart, "workload": workload,
                "latency": warm_distributions(&samples),
            }));
        }
    }
    if plan.restart == 0 {
        let miss = lookup(&bridge, "unaligned".into(), []).await;
        assert!(miss.actor.read.projection_build_us.is_none());
        emit(json!({
            "phase": "miss", "requested": plan.requested, "rows": plan.rows, "turns": plan.turns,
            "restart": plan.restart, "lookup": miss,
        }));
    }
    bridge.shutdown().expect("close");
}

async fn lookup<'a>(
    bridge: &CaptureBridge,
    query: String,
    expected: impl IntoIterator<Item = &'a str>,
) -> Lookup {
    let (tx, rx) = std_mpsc::channel();
    let now = Instant::now();
    let result = bridge
        .search_inner(
            RecallRequest {
                query,
                limit: LIMIT,
            },
            Some(tx),
        )
        .await
        .expect("lookup");
    let end_to_end_us = now.elapsed().as_micros();
    assert!(
        result
            .records
            .iter()
            .map(|record| record.id.as_str())
            .eq(expected),
        "unexpected search sources"
    );
    assert!(result.receipt.is_none());
    let actor = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("search timing");
    let read = &actor.read;
    assert!(
        read.head_start_us
            + read.projection_build_us.unwrap_or(0)
            + read.lookup_rank_us
            + read.source_check_and_excerpt_us
            + read.head_finish_us
            <= actor.actor_read_us
    );
    assert!(actor.queue_us + actor.actor_read_us <= end_to_end_us);
    #[cfg(feature = "trial-lookup")]
    eprintln!(
        "response-hash {}",
        pneuma_vault::content_hash(&serde_json::to_vec(&result).expect("encode complete response"))
    );
    Lookup {
        end_to_end_us,
        actor,
    }
}

fn warm_distributions(samples: &[Lookup]) -> Value {
    let summarize = |field: fn(&Lookup) -> u128| {
        distribution(samples.iter().map(field).collect(), samples.len() >= 200)
    };
    json!({
        "end_to_end": summarize(|s| s.end_to_end_us),
        "queue": summarize(|s| s.actor.queue_us),
        "actor_read": summarize(|s| s.actor.actor_read_us),
        "head_start": summarize(|s| s.actor.read.head_start_us),
        "lookup_rank": summarize(|s| s.actor.read.lookup_rank_us),
        "source_check_and_excerpt": summarize(|s| s.actor.read.source_check_and_excerpt_us),
        "head_finish": summarize(|s| s.actor.read.head_finish_us),
    })
}

fn distribution(mut samples: Vec<u128>, p95: bool) -> Value {
    samples.sort_unstable();
    let count = samples.len();
    json!({
        "samples": count,
        "median_us": (samples[(count - 1) / 2] + samples[count / 2]) / 2,
        "p95_us": p95.then(|| samples[(count * 95).div_ceil(100) - 1]),
    })
}

fn emit(row: Value) {
    eprintln!("application {row}");
}
