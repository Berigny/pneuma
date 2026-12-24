//! The measures over the generated vault (contract section 10.2). Each
//! opens the vault a `write` run built under its root, does what is not
//! the measure, then times the measure alone.

use std::path::Path;
use std::time::Instant;

use pneuma_capture::Capturer;
use pneuma_profile::{FactLog, Kind, RecordId, Seq};
use pneuma_recall::{Caller, ExactIndex, OpenedIndex, Query, Reply, LIMIT};
use pneuma_similar::{SimilarIndex, TestModel};
use pneuma_state::State;
use pneuma_store::{Head, LogRead, Receipt, ScriptClock, SqliteLog};
use pneuma_vault::{
    ErasureReason, Ledger, SeededEntropy, Vault, Written, X25519Seal, EXACT_INDEX_FILE,
};
use pneuma_verify::verify_vault;
use serde_json::{json, Value};

use super::vault::{items, store, Bench};
use super::{line, Args, Measure, Summary};
use crate::generate::{Plan, CALLER, CLIENT, SCOPE};
use crate::runner::{advance, copy_dir, micros, Runner, KEK, VAULT};
use crate::texts::VaultTexts;
use crate::words::Words;
use crate::RunError;

/// The events a recount or an idle pass writes in one batch (foundation
/// 5.11).
pub const IDLE_BATCH: usize = 200;

/// The experimental cap, with the capture served between idle batches.
pub const EXPERIMENT_IDLE_BATCH: usize = 64;

/// The person whose erasures the erase measure makes: `human:` and 32
/// lowercase hex, as a scenario's erase step names one.
pub const PERSON: &str = "human:7e57ab1e7e57ab1e7e57ab1e7e57ab1e";

fn plan(a: &Args) -> Result<Plan, RunError> {
    Ok(Plan::new(a.seed, a.records)?)
}

fn open(a: &Args) -> Result<Bench, RunError> {
    Bench::open(&a.root, plan(a)?)
}

/// Write: the plan's vault built under the root through the real write
/// path, each batch timed from its event's delivery to its receipt
/// (section 10.2). With a budget, it stops at the first event past it.
pub fn write(a: &Args) -> Result<Value, RunError> {
    let plan = plan(a)?;
    // A scenario needs a step; the runner is only delivered events here.
    let steps = crate::generate::queries(&plan)?;
    let mut runner = Runner::<SqliteLog>::with_syncs(&plan.scenario(steps)?, &a.root, true)?;
    let events = (0..plan.sessions.len()).flat_map(|k| match plan.session_events(k) {
        Ok(v) => v.into_iter().map(Ok).collect::<Vec<_>>(),
        Err(e) => vec![Err(e)],
    });
    let d = runner.deliver_timed(events, a.budget)?;
    let head = runner.head()?;
    Ok(line(
        Measure::Write,
        a.records,
        &Summary::of(d.micros),
        json!({
            "batches": d.batches.to_string(),
            "written": d.records.to_string(),
            "planned": plan.records.to_string(),
            "head": head.to_string(),
            "elapsed_us": d.total.to_string(),
            "complete": d.complete,
        }),
    ))
}

/// Index rebuild over the original vault, with separate load timings over
/// a checkpointed copy. Preparing that copy happens outside both timers.
pub fn index(a: &Args) -> Result<Value, RunError> {
    let b = open(a)?;
    let mut samples = Vec::new();
    let mut bytes = 0;
    let mut prepared_index = None;
    for run in 1..=a.runs {
        let t = Instant::now();
        let ix = b.index()?;
        samples.push(micros(t.elapsed()));
        bytes = ix.bytes().len();
        if run == a.runs {
            prepared_index = Some(ix);
        }
    }
    let ix = prepared_index.ok_or_else(|| RunError::run("no-index-samples"))?;
    let parts = snapshot_parts(&ix.bytes());
    let ix_saved = ix.saved().len();
    let plan = b.plan.clone();
    let head = b.head()?;
    drop(b);
    let load = match snapshot_loads(a, &plan, ix) {
        Ok(load) => load,
        Err(e) => json!({
            "samples": "0",
            "requested_samples": a.runs.to_string(),
            "complete": false,
            "setup_refusal": e.to_string()
        }),
    };
    Ok(line(
        Measure::Index,
        a.records,
        &Summary::of(samples),
        json!({
            "head": head.0.to_string(),
            "index_bytes": bytes.to_string(),
            "saved_bytes": ix_saved.to_string(),
            "snapshot_parts": parts,
            "load": load,
        }),
    ))
}

fn snapshot_loads(a: &Args, plan: &Plan, ix: ExactIndex) -> Result<Value, RunError> {
    let scratch = tempfile::tempdir_in(&a.root)?;
    let root = scratch.path();
    for dir in [VAULT, KEK] {
        copy_dir(&a.root.join(dir), &root.join(dir))?;
    }
    let mut b = Bench::open(root, plan.clone())?;
    let signer = b
        .vault
        .store_signer()?
        .ok_or_else(|| RunError::run("no-store-signer"))?;
    b.tick();
    b.vault.checkpoint(&signer)?;
    drop(b);

    // A reopen checks the checkpoint we just wrote. The snapshots model
    // a clean close with the idempotency map already persisted.
    let mut b = Bench::open(root, plan.clone())?;
    b.vault.seal_map()?;
    ix.seal_snapshot(&mut b.vault, b.shipped)?;
    drop(ix);
    drop(b);
    let sealed = std::fs::metadata(root.join(VAULT).join(EXACT_INDEX_FILE))?.len();
    let mut load = time_snapshot_opens(root, plan, a.runs);
    load["sealed_file_bytes"] = json!(sealed.to_string());
    Ok(load)
}

#[cfg(test)]
fn compare_snapshot_recall(
    bench: &Bench,
    rebuilt: &ExactIndex,
    loaded: &ExactIndex,
    runs: u64,
) -> Result<Value, RunError> {
    if rebuilt.bytes() != loaded.bytes() {
        return Err(RunError::run("snapshot-index-bytes-differ"));
    }
    let state = bench.fold()?;
    let caller = Caller {
        client: CLIENT.into(),
        scope: SCOPE.into(),
        session: CALLER.into(),
    };
    let now = bench.vault.last_received();
    let same_answer = |query: &Query, caller: &Caller| -> Result<Reply, RunError> {
        let expected = pneuma_recall::recall(rebuilt, &state, &bench.vault, query, caller, now)?;
        let actual = pneuma_recall::recall(loaded, &state, &bench.vault, query, caller, now)?;
        if expected != actual {
            return Err(RunError::run("snapshot-recall-differs"));
        }
        Ok(actual)
    };
    let mut hits = 0;
    let mut abstentions = 0;
    let queries = queries(&bench.plan, runs)?;
    for query in &queries {
        let Reply::Answered(reply) = same_answer(query, &caller)? else {
            return Err(RunError::run("snapshot-comparison-refused-query"));
        };
        hits += reply.answer.hits.len();
        abstentions += usize::from(reply.answer.abstain.is_some());
    }
    let other_scope = Caller {
        scope: "0".repeat(32),
        ..caller
    };
    let probe = queries
        .first()
        .ok_or_else(|| RunError::run("snapshot-comparison-no-queries"))?;
    let Reply::Answered(other) = same_answer(probe, &other_scope)? else {
        return Err(RunError::run("snapshot-comparison-refused-scope"));
    };
    Ok(json!({
        "complete": true,
        "samples": queries.len().to_string(),
        "hits": hits.to_string(),
        "abstentions": abstentions.to_string(),
        "other_scope_abstained": other.answer.abstain.is_some(),
    }))
}

/// What the index's saved bytes are made of (E54-T01): the header, the
/// record lines, and each posting row split into its scope and term id
/// and the record ids it spells, with a count of each. Every byte of the
/// input is counted once, its line ends included. Report only.
fn snapshot_parts(bytes: &[u8]) -> Value {
    let (mut header, mut records, mut record_bytes) = (0, 0_u64, 0);
    let (mut rows, mut row_bytes, mut ids, mut id_bytes) = (0_u64, 0, 0_u64, 0);
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        if line.starts_with(b"doc ") {
            records += 1;
            record_bytes += line.len();
        } else if line.starts_with(b"term ") {
            // `term`, the client, the scope and the term id, then the ids.
            rows += 1;
            let mut spaces = line.iter().enumerate().filter(|(_, b)| **b == b' ');
            let Some((lead, _)) = spaces.nth(3) else {
                // A row that spells no id is all scope and term id.
                row_bytes += line.len();
                continue;
            };
            let spelled = line.len() - 1 - lead;
            row_bytes += lead + 1;
            ids += line[lead..].iter().filter(|b| **b == b' ').count() as u64;
            id_bytes += spelled;
        } else {
            header += line.len();
        }
    }
    json!({
        "header_bytes": header.to_string(),
        "records": records.to_string(),
        "record_bytes": record_bytes.to_string(),
        "rows": rows.to_string(),
        "row_bytes": row_bytes.to_string(),
        "posting_ids": ids.to_string(),
        "posting_id_bytes": id_bytes.to_string(),
    })
}

fn time_snapshot_opens(root: &Path, plan: &Plan, runs: u64) -> Value {
    let mut loaded = Vec::new();
    let mut rebuilt = Vec::new();
    let mut refused = Vec::new();
    let mut peaks = Vec::new();
    let mut held = Vec::new();
    for _ in 0..runs {
        let plan = plan.clone();
        let before = reset_peak();
        let t = Instant::now();
        let opened = Bench::open(root, plan);
        let index = match &opened {
            Ok(b) => ExactIndex::open_snapshot(&b.vault, b.shipped, &VaultTexts(&b.vault))
                .map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        let took = micros(t.elapsed());
        if let (Ok(OpenedIndex::Loaded(_)), Some(before)) = (&index, before) {
            // The vault and the index are still held here. What is held
            // is read before the peak, so that memory another thread takes
            // between the two readings counts toward the peak. The kernel
            // keeps both counts approximately, so the lesser of the two is
            // taken: a load holds no more than its peak.
            let now = resident_now();
            if let Some(peak) = peak_resident() {
                peaks.push((peak, peak.saturating_sub(before)));
                if let Some(now) = now {
                    held.push(now.min(peak).saturating_sub(before));
                }
            }
        }
        match index {
            Ok(OpenedIndex::Loaded(_)) => loaded.push(took),
            Ok(OpenedIndex::Rebuilt(_)) => rebuilt.push(took),
            Err(e) => refused.push(e),
        }
    }
    let mut load = Summary::of(loaded).to_value();
    load["requested_samples"] = json!(runs.to_string());
    load["complete"] = json!(runs > 0 && rebuilt.is_empty() && refused.is_empty());
    load["rebuilt"] = Summary::of(rebuilt).to_value();
    load["refused"] = json!(refused);
    // Report only: the most resident memory any load reached, and the most
    // it added to what the process held before the vault's open.
    if let (Some(peak), Some(added)) = (
        peaks.iter().map(|p| p.0).max(),
        peaks.iter().map(|p| p.1).max(),
    ) {
        load["peak_resident_bytes"] = json!(peak.to_string());
        load["peak_added_bytes"] = json!(added.to_string());
    }
    // What a finished load still holds of that: the open vault and the
    // index. The peak less this is what the load held only while it ran.
    if let Some(held) = held.iter().max() {
        load["held_added_bytes"] = json!(held.to_string());
    }
    load
}

/// Reset this process's peak resident memory to what it holds now, and
/// give that: Linux's `/proc/self/clear_refs` with `5`, then `VmRSS`.
/// None where there is no such file, so no load's peak is reported.
fn reset_peak() -> Option<u64> {
    std::fs::write("/proc/self/clear_refs", "5").ok()?;
    resident_now()
}

/// What this process holds resident now, in bytes: `VmRSS`.
fn resident_now() -> Option<u64> {
    status_kib("VmRSS:").map(|k| k * 1024)
}

/// This process's peak resident memory since the last reset: `VmHWM`.
fn peak_resident() -> Option<u64> {
    status_kib("VmHWM:").map(|k| k * 1024)
}

/// A field of `/proc/self/status` given in KiB.
fn status_kib(field: &str) -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    s.lines()
        .find_map(|l| l.strip_prefix(field))
        .and_then(|r| r.trim().trim_end_matches("kB").trim().parse().ok())
}

#[cfg(test)]
mod snapshot_tests {
    use super::{compare_snapshot_recall, index, time_snapshot_opens, write, Args, Bench, Measure};
    use crate::generate::Plan;
    use crate::texts::VaultTexts;
    use pneuma_recall::{ExactIndex, OpenedIndex};
    use serde_json::{json, Value};

    fn built(records: &str) -> (tempfile::TempDir, Args) {
        let dir = tempfile::tempdir().expect("a scratch vault");
        let root = dir.path().join("source");
        let flags = [
            "--root",
            root.to_str().expect("a UTF-8 path"),
            "--records",
            records,
            "--runs",
            "2",
        ]
        .map(str::to_string);
        let a = super::super::parse(Measure::Index, &flags).expect("valid timing arguments");
        assert_eq!(write(&a).expect("a generated vault")["complete"], true);
        (dir, a)
    }

    #[test]
    fn snapshot_load_matches_rebuild_and_thin_recall_on_a_checked_vault() {
        let (_dir, a) = built("40");
        let result = index(&a).expect("real rebuild and snapshot load timings");
        let load = &result["load"];
        assert_eq!(result["samples"], "2");
        assert_eq!(load["samples"], "2", "{load}");
        assert_eq!(load["rebuilt"]["samples"], "0", "{load}");
        assert_eq!(load["refused"], json!([]), "{load}");
        // Every byte of the index's text form is in exactly one part.
        let part = |key: &str| -> u64 {
            result["snapshot_parts"][key]
                .as_str()
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| panic!("a count for {key}: {result}"))
        };
        let whole: u64 = result["index_bytes"].as_str().unwrap().parse().unwrap();
        assert_eq!(
            part("header_bytes")
                + part("record_bytes")
                + part("row_bytes")
                + part("posting_id_bytes"),
            whole
        );
        assert!(part("records") > 0 && part("rows") > 0 && part("posting_ids") >= part("rows"));
        // An id is spelled as a space, `sha256:` and 64 hex digits.
        assert_eq!(part("posting_id_bytes"), part("posting_ids") * 72);
        let sealed: u64 = load["sealed_file_bytes"].as_str().unwrap().parse().unwrap();
        // The file holds the saved form, which spells each id once.
        let saved: u64 = result["saved_bytes"].as_str().unwrap().parse().unwrap();
        assert!(sealed > saved && saved < whole, "{load}");

        let plan = Plan::new(a.seed, a.records).expect("a plan");
        let mut b = Bench::open(&a.root, plan.clone()).expect("an untouched vault");
        assert!(b.vault.open_check().checkpoint.is_none());
        assert_eq!(b.head().unwrap().0.to_string(), result["head"]);
        let ix = b.index().unwrap();
        let signer = b.vault.store_signer().unwrap().unwrap();
        b.tick();
        let cp = b.vault.checkpoint(&signer).unwrap();
        drop(b);
        let mut b = Bench::open(&a.root, plan).unwrap();
        assert_eq!(b.vault.open_check().checkpoint, Some(cp.size));
        assert!(b.vault.open_check().root);
        assert!(b.vault.open_check().tail > 0);
        ix.seal_snapshot(&mut b.vault, b.shipped).unwrap();
        let OpenedIndex::Loaded(loaded) =
            ExactIndex::open_snapshot(&b.vault, b.shipped, &VaultTexts(&b.vault)).unwrap()
        else {
            panic!("the checked snapshot should load");
        };
        let rebuilt = b.index().unwrap();
        assert_eq!(rebuilt, ix);
        let comparison = compare_snapshot_recall(&b, &rebuilt, &loaded, 5).unwrap();
        assert_eq!(comparison["complete"], true);
        assert_eq!(comparison["samples"], "5");
        assert!(comparison["hits"].as_str().unwrap().parse::<u64>().unwrap() > 0);
        assert_eq!(comparison["other_scope_abstained"], true);

        // Seal invalid bytes with the current key and a valid log binding,
        // so the decoder itself must send each case to the rebuild.
        let bytes = String::from_utf8(ix.saved()).unwrap();
        let first_doc = bytes.lines().find(|line| line.starts_with("doc ")).unwrap();
        let rules = b.shipped.sets().map(|set| set.hash());
        let invalid = [
            // The text form, which a snapshot held before the saved form.
            String::from_utf8(ix.bytes()).unwrap(),
            bytes.replacen("pneuma-exact-index/1", "pneuma-exact-index/0", 1),
            bytes.replacen("pneuma-exact-index/1", "pneuma-exact-index/9", 1),
            bytes.replacen(&format!("seq {}\n", ix.seq().0), "seq 0\n", 1),
            bytes.replacen(first_doc, &format!("{first_doc}\n{first_doc}"), 1),
            bytes.trim_end_matches('\n').to_string(),
        ];
        for bad in invalid {
            b.vault
                .seal_index_snapshot(ix.seq(), &rules, bad.into_bytes())
                .unwrap();
            assert!(matches!(
                ExactIndex::open_snapshot(&b.vault, b.shipped, &VaultTexts(&b.vault)).unwrap(),
                OpenedIndex::Rebuilt(rebuilt) if rebuilt == ix
            ));
        }
        let mut stale_rules = rules;
        stale_rules[0] = "previous rule hash";
        b.vault
            .seal_index_snapshot(ix.seq(), &stale_rules, ix.saved())
            .unwrap();
        assert!(matches!(
            ExactIndex::open_snapshot(&b.vault, b.shipped, &VaultTexts(&b.vault)).unwrap(),
            OpenedIndex::Rebuilt(rebuilt) if rebuilt == ix
        ));
    }

    #[test]
    fn the_snapshot_s_parts_count_every_byte_once() {
        // A header line, two records, a row that spells two ids, one that
        // spells one, and one that spells none.
        let text =
            "format\nseq 9\ndoc a 1\ndoc bb 2\nterm c s t1 a bb\nterm c s t2 bb\nterm c s t3\n";
        let parts = super::snapshot_parts(text.as_bytes());
        assert_eq!(
            parts,
            json!({
                "header_bytes": "13",
                "records": "2",
                "record_bytes": "17",
                "rows": "3",
                // `term c s t1` and its line end, twice over, and all of
                // the last row.
                "row_bytes": "36",
                "posting_ids": "3",
                // ` a bb` and ` bb`.
                "posting_id_bytes": "8",
            })
        );
        assert_eq!(13 + 17 + 36 + 8, text.len());
    }

    #[test]
    #[ignore = "the on-demand comparison writes 50,000 synthetic records"]
    fn snapshot_recall_matches_rebuild_at_50000_records() {
        let records = crate::generate::RECORDS;
        let (_dir, a) = built(&records.to_string());
        let plan = Plan::new(a.seed, a.records).expect("the review plan");
        let mut bench = Bench::open(&a.root, plan.clone()).expect("the generated vault");
        let rebuilt = bench.index().expect("the initial rebuild");
        let signer = bench
            .vault
            .store_signer()
            .expect("read the signer")
            .expect("store signer");
        bench.tick();
        let checkpoint = bench
            .vault
            .checkpoint(&signer)
            .expect("sign the checkpoint");
        drop(bench);

        let mut bench = Bench::open(&a.root, plan.clone()).expect("reopen the checkpointed vault");
        bench.vault.seal_map().expect("seal the idempotency map");
        rebuilt
            .seal_snapshot(&mut bench.vault, bench.shipped)
            .expect("seal the index");
        drop(rebuilt);
        drop(bench);

        let bench = Bench::open(&a.root, plan).expect("open the sealed vault");
        assert_eq!(bench.vault.open_check().checkpoint, Some(checkpoint.size));
        assert!(bench.vault.open_check().root && bench.vault.open_check().tail > 0);
        let rebuilt = bench.index().expect("rebuild from the checked vault");
        let OpenedIndex::Loaded(loaded) =
            ExactIndex::open_snapshot(&bench.vault, bench.shipped, &VaultTexts(&bench.vault))
                .expect("open the snapshot")
        else {
            panic!("the checked snapshot should load");
        };
        let review = compare_snapshot_recall(&bench, &rebuilt, &loaded, 200)
            .expect("snapshot and rebuild give the same recall replies");
        assert_eq!(
            review,
            json!({
                "complete": true,
                "samples": "200",
                "hits": "1622",
                "abstentions": "78",
                "other_scope_abstained": true,
            })
        );
    }

    #[test]
    fn snapshot_load_prepares_the_index_with_one_requested_run() {
        let (_dir, mut a) = built("40");
        a.runs = 1;
        let result = index(&a).expect("one rebuild supplies the index to seal");
        assert_eq!(result["samples"], "1");
        assert_eq!(result["load"]["samples"], "1", "{}", result["load"]);
        assert_eq!(result["load"]["requested_samples"], "1");
        assert_eq!(result["load"]["complete"], true);
        // Linux reports the load's peak memory; elsewhere it is left out.
        let load = &result["load"];
        let peak = |key: &str| load.get(key).and_then(Value::as_str).map(str::parse::<u64>);
        if cfg!(target_os = "linux") {
            let Some(Ok(held)) = peak("held_added_bytes") else {
                panic!("a Linux load reports what it still holds: {load}");
            };
            let (Some(Ok(peak)), Some(Ok(added))) =
                (peak("peak_resident_bytes"), peak("peak_added_bytes"))
            else {
                panic!("a Linux load reports its peak: {load}");
            };
            // The test harness was already resident. A tiny load can reuse its pages.
            assert!(
                peak.checked_sub(added)
                    .is_some_and(|before| before >= 1 << 20),
                "{load}"
            );
            assert!(held <= added, "{load}");
        } else {
            assert_eq!(peak("peak_resident_bytes"), None);
            assert_eq!(peak("peak_added_bytes"), None);
            assert_eq!(peak("held_added_bytes"), None);
        }
    }

    #[test]
    fn snapshot_load_reports_rebuilds_and_refusals_without_counting_them_as_loads() {
        let (dir, a) = built("40");
        let plan = Plan::new(a.seed, a.records).unwrap();
        let rebuilt = time_snapshot_opens(&a.root, &plan, 2);
        assert_eq!(rebuilt["samples"], "0");
        assert_eq!(rebuilt["complete"], false);
        assert_eq!(rebuilt["rebuilt"]["samples"], "2");
        assert_eq!(rebuilt["refused"], json!([]));
        let refused = time_snapshot_opens(&dir.path().join("missing"), &plan, 2);
        assert_eq!(refused["samples"], "0");
        assert_eq!(refused["complete"], false);
        assert_eq!(refused["rebuilt"]["samples"], "0");
        assert_eq!(refused["refused"].as_array().unwrap().len(), 2);
    }
}

/// The whole words of a text: all but the last, which a reply's cut may
/// have shortened.
fn whole_words(text: &[u8]) -> Vec<String> {
    let s = String::from_utf8_lossy(text);
    let mut w: Vec<String> = s.split(' ').map(str::to_string).collect();
    w.pop();
    w
}

/// `n` queries of one to three words of the plan's replies, in turn with
/// no filter, under the place `b1`, including mode `b1`, and citing at
/// least 1: query k has k mod 3 + 1 words, each the middle word of a reply
/// drawn with seed 1 (section 10.2).
pub fn queries(plan: &Plan, n: u64) -> Result<Vec<Query>, RunError> {
    let mut pool = Vec::new();
    for t in plan.turns().filter(|t| t.reply) {
        let w = whole_words(&t.reply_text()?);
        if w.len() >= 3 {
            pool.push(w[w.len() / 2].clone());
        }
    }
    if pool.is_empty() {
        return Err(RunError::run("no-query-words"));
    }
    let mut g = Words::new(1)?;
    let mut out = Vec::new();
    for k in 0..n {
        let words: Vec<String> = (0..=k % 3)
            .map(|_| {
                pool[usize::try_from(crate::generate::below(&mut g, pool.len() as u64))
                    .unwrap_or(0)]
                .clone()
            })
            .collect();
        let mut q = Query::new(&words.join(" "));
        q.limit = LIMIT;
        match k % 4 {
            1 => q.place = Some("b1".into()),
            2 => q.includes = Some("b1".into()),
            3 => q.cites = Some("1".into()),
            _ => {}
        }
        out.push(q);
    }
    Ok(out)
}

/// Recall: each query answered in the generated vault's scope by its
/// caller, per-hit verification included; the fold and the index it
/// reads are built first, and the fold's time given beside.
pub fn recall(a: &Args) -> Result<Value, RunError> {
    let b = open(a)?;
    let t = Instant::now();
    let state = b.fold()?;
    let fold = micros(t.elapsed());
    let ix = b.index()?;
    let caller = Caller {
        client: CLIENT.into(),
        scope: SCOPE.into(),
        session: CALLER.into(),
    };
    let now = b.vault.last_received();
    let (mut samples, mut hits, mut answered) = (Vec::new(), 0usize, 0u64);
    for q in queries(&b.plan, a.runs)? {
        let t = Instant::now();
        let reply = pneuma_recall::recall(&ix, &state, &b.vault, &q, &caller, now)?;
        samples.push(micros(t.elapsed()));
        if let Reply::Answered(x) = reply {
            hits += x.answer.hits.len();
            answered += 1;
        }
    }
    Ok(line(
        Measure::Recall,
        a.records,
        &Summary::of(samples),
        json!({
            "head": b.head()?.0.to_string(),
            "answered": answered.to_string(),
            "hits": hits.to_string(),
            "fold_us": fold.to_string(),
        }),
    ))
}

/// Verify: the vault's verification as of its head, the store's check and
/// pneuma's replay together.
pub fn verify(a: &Args) -> Result<Value, RunError> {
    let b = open(a)?;
    let head = b.head()?;
    let mut samples = Vec::new();
    let mut found = 0;
    for _ in 0..a.runs {
        let t = Instant::now();
        let r = verify_vault(&b.vault, head)?;
        samples.push(micros(t.elapsed()));
        found = r.findings.len();
    }
    Ok(line(
        Measure::Verify,
        a.records,
        &Summary::of(samples),
        json!({"head": head.0.to_string(), "findings": found.to_string()}),
    ))
}

/// The similarity index of the test model over every record the exact
/// index holds, each record's text its parts joined by a line feed.
pub(crate) fn similarity_index<L: Ledger>(
    v: &Vault<L>,
    ix: &ExactIndex,
) -> Result<SimilarIndex, RunError> {
    let texts = VaultTexts(v);
    let mut docs = Vec::new();
    for item in FactLog::upto(v.facts(), Seq(u64::MAX)) {
        let id = RecordId::parse(item.id.as_str()).ok_or_else(|| RunError::run("bad-id"))?;
        if ix.doc(&id).is_none() {
            continue;
        }
        let parts = pneuma_recall::TextSource::parts(&texts, &id)?.unwrap_or_default();
        let text: Vec<String> = parts.into_iter().map(|(_, t)| t).collect();
        docs.push((id.as_str().to_string(), text.join("\n")));
    }
    let (index, _) = SimilarIndex::build(&TestModel::new(), &mut docs.into_iter())
        .map_err(|e| RunError::run(e.code()))?;
    Ok(index)
}

/// This process's resident memory in bytes: `VmRSS` from
/// `/proc/self/status` on Linux, else `ps -o rss=` for this process, each
/// in KiB.
pub fn resident() -> Result<u64, RunError> {
    let kib = if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        s.lines()
            .find_map(|l| l.strip_prefix("VmRSS:"))
            .and_then(|r| r.trim().trim_end_matches("kB").trim().parse().ok())
    } else {
        let out = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()?;
        String::from_utf8_lossy(&out.stdout).trim().parse().ok()
    };
    kib.map(|k: u64| k * 1024)
        .ok_or_else(|| RunError::run("no-resident-memory"))
}

/// Memory: the resident memory the exact index and the similarity index
/// add to a process that holds the open vault, and their files' sizes.
pub fn memory(a: &Args) -> Result<Value, RunError> {
    let b = open(a)?;
    let before = resident()?;
    let ix = b.index()?;
    let sim = similarity_index(&b.vault, &ix)?;
    let after = resident()?;
    Ok(json!({
        "measure": Measure::Memory.name(),
        "records": a.records.to_string(),
        "head": b.head()?.0.to_string(),
        "resident_before_bytes": before.to_string(),
        "resident_after_bytes": after.to_string(),
        "indexes_bytes": after.saturating_sub(before).to_string(),
        "exact_file_bytes": ix.bytes().len().to_string(),
        "similarity_file_bytes": sim.to_bytes().len().to_string(),
        "similarity_entries": sim.len().to_string(),
    }))
}

/// Checkpoint: a checkpoint over every entry, signed by the store key,
/// each run a batch of its own.
pub fn checkpoint(a: &Args) -> Result<Value, RunError> {
    let mut b = open(a)?;
    let signer = b
        .vault
        .store_signer()?
        .ok_or_else(|| RunError::run("no-store-signer"))?;
    let mut samples = Vec::new();
    let mut size = 0;
    for _ in 0..a.runs {
        b.tick();
        let t = Instant::now();
        let info = b.vault.checkpoint(&signer)?;
        samples.push(micros(t.elapsed()));
        size = info.size;
    }
    Ok(line(
        Measure::Checkpoint,
        a.records,
        &Summary::of(samples),
        json!({"size": size.to_string()}),
    ))
}

/// Recount: a fold of the whole log from scratch, one item at a time, then
/// the events it lists as due at the head written in batches of 200, all
/// timed as one; with a budget, the fold stops at the first item past it
/// and nothing is written.
pub fn recount(a: &Args) -> Result<Value, RunError> {
    let mut b = open(a)?;
    let head = b.head()?;
    let all = items(&b.vault);
    let t = Instant::now();
    let mut state = State::new(b.shipped);
    let mut folded = 0usize;
    for item in FactLog::upto(b.vault.facts(), head) {
        if a.budget.is_some_and(|x| t.elapsed() >= x) {
            break;
        }
        state.apply(item)?;
        folded += 1;
    }
    let fold = micros(t.elapsed());
    let complete = folded == all;
    let mut due = 0;
    let mut batches = 0u64;
    if complete {
        let period = state
            .head_period()
            .ok_or_else(|| RunError::run("empty-fold"))?;
        let events = state.due_events(period)?;
        due = events.len();
        for chunk in events.chunks(IDLE_BATCH) {
            b.tick();
            b.vault.append_events(chunk)?;
            batches += 1;
        }
    }
    let total = micros(t.elapsed());
    Ok(line(
        Measure::Recount,
        a.records,
        &Summary::of(vec![total]),
        json!({
            "head": head.0.to_string(),
            "items": all.to_string(),
            "folded": folded.to_string(),
            "fold_us": fold.to_string(),
            "due": due.to_string(),
            "batches": batches.to_string(),
            "complete": complete,
        }),
    ))
}

/// What one capture's wait was made of.
struct WaitSample {
    total: u64,
    queue: u64,
    idle_write: u64,
    fold: u64,
    capture: u64,
    idle_events: usize,
    capture_events: usize,
    pending: usize,
}

impl WaitSample {
    fn to_value(&self) -> Value {
        json!({
            "total_us": self.total.to_string(),
            "queue_us": self.queue.to_string(),
            "idle_write_us": self.idle_write.to_string(),
            "fold_us": self.fold.to_string(),
            "capture_us": self.capture.to_string(),
            "idle_events": self.idle_events.to_string(),
            "capture_events": self.capture_events.to_string(),
            "pending": self.pending.to_string(),
        })
    }
}

struct WaitWindow {
    start: Head,
    setup_us: u64,
    remaining_due: usize,
    samples: Vec<WaitSample>,
}

fn wait_summary(samples: &[&WaitSample]) -> Value {
    let summary = |part: fn(&WaitSample) -> u64| {
        Summary::of(samples.iter().map(|sample| part(sample)).collect()).to_value()
    };
    json!({
        "total": summary(|s| s.total),
        "queue": summary(|s| s.queue),
        "idle_write": summary(|s| s.idle_write),
        "fold": summary(|s| s.fold),
        "capture": summary(|s| s.capture),
        "idle_events": samples.iter().map(|s| s.idle_events).sum::<usize>().to_string(),
        "capture_events": samples.iter().map(|s| s.capture_events).sum::<usize>().to_string(),
        "max_pending": samples.iter().map(|s| s.pending).max().unwrap_or(0).to_string(),
    })
}

fn check_wait_receipts(
    expected_idle: usize,
    idle: &[Receipt],
    capture: &[Receipt],
) -> Result<(), RunError> {
    if idle.len() != expected_idle
        || capture.is_empty()
        || idle.iter().chain(capture).any(|receipt| receipt.duplicate)
        || !idle
            .iter()
            .chain(capture)
            .is_sorted_by(|before, after| before.seq < after.seq)
    {
        return Err(RunError::run("capture-wait-receipts"));
    }
    Ok(())
}

/// Capture wait: further sessions of the same seed's plan captured into
/// the vault, and before each batch they write, one batch of up to 200 of
/// the events the capturer's fold lists as due, written by the writer an
/// idle pass would be. A capture that arrives as that batch starts waits
/// for it, then for its own fold of what the log gained, then for its own
/// batch; each sample is the three together (section 10.2). When fewer than
/// 200 events are due, the partial sample is reported outside the full
/// batch summary. The 64-event experiment yields to capture after one
/// smaller batch and derives remaining work at the next head.
pub fn capture_wait(a: &Args) -> Result<Value, RunError> {
    let plan = plan(a)?;
    // The same seed's plan, 50,000 records longer: the sessions past the
    // vault's own are its next ones.
    let more = Plan::new(a.seed, a.records.saturating_add(crate::generate::RECORDS))?;
    // Save the closed checkpointed vault before the first capture writes to it.
    let fixture = if a.repeat_windows {
        Some(copy_wait_fixture(&a.root, &a.root)?)
    } else {
        None
    };
    let first = capture_window(a, Bench::open(&a.root, plan.clone())?, &more, None)?;
    let start = first.start.clone();
    let mut windows = vec![first];
    if let Some(fixture) = fixture {
        let full = windows[0]
            .samples
            .iter()
            .filter(|sample| sample.idle_events == IDLE_BATCH)
            .count() as u64;
        // Each copy replays the same deliveries from the same start. Use
        // the first window to set the count before timing any repeats.
        let total = std::num::NonZeroU64::new(full).map_or(1, |n| a.runs.div_ceil(n.get()));
        for _ in 1..total {
            let copy = copy_wait_fixture(&a.root, fixture.path())?;
            let bench = Bench::open(copy.path(), plan.clone())?;
            windows.push(capture_window(a, bench, &more, Some(&start))?);
        }
    }
    Ok(wait_line(a, &windows))
}

fn copy_wait_fixture(root: &Path, source: &Path) -> Result<tempfile::TempDir, RunError> {
    let copy = tempfile::tempdir_in(root)?;
    for dir in [VAULT, KEK] {
        copy_dir(&source.join(dir), &copy.path().join(dir))?;
    }
    Ok(copy)
}

fn capture_window(
    a: &Args,
    mut b: Bench,
    more: &Plan,
    expected_start: Option<&Head>,
) -> Result<WaitWindow, RunError> {
    let start = LogRead::head(b.vault.log()).map_err(|e| store(&e))?;
    if expected_start.is_some_and(|expected| expected != &start) {
        return Err(RunError::run("capture-wait-start-head"));
    }
    let setup = b.plan.setup();
    let mut seed = crate::scenario::hex_bytes(&setup["capture_seed"], "capture_seed")?;
    // Salts not drawn when the vault was built.
    seed.reverse();
    let capture_clock = ScriptClock::from_timestamps([]);
    let t = Instant::now();
    let mut memory = Capturer::new(
        &mut b.vault,
        b.shipped,
        SCOPE,
        Box::new(SeededEntropy::new(&seed)),
        Box::new(capture_clock.clone()),
    )?
    .detach();
    let setup_us = micros(t.elapsed());
    let mut samples = Vec::new();
    let first = b.plan.sessions.len();
    'sessions: for k in first..more.sessions.len() {
        for d in more.session_events(k)? {
            let Some(at) = d.reading else {
                let mut c = Capturer::resume(&mut b.vault, memory)?;
                c.on_event(d.event)?;
                memory = c.detach();
                continue;
            };
            if samples.len() as u64 >= a.runs {
                break 'sessions;
            }
            // The events due as of the head, read before the clock starts.
            let c = Capturer::resume(&mut b.vault, memory)?;
            let head = c.state().head_period();
            let due = match head {
                Some(p) => c.state().due_events(p)?,
                None => Vec::new(),
            };
            memory = c.detach();
            let pending = due.len();
            let batch = &due[..pending.min(a.idle_batch)];
            let started = Instant::now();
            let mut idle_write = 0;
            let idle_receipts = if batch.is_empty() {
                Vec::new()
            } else {
                let idle_at = advance(b.vault.last_received(), 1);
                if idle_at >= at {
                    return Err(RunError::run("no-room-for-idle-batch"));
                }
                b.clock.push(idle_at);
                let write_start = Instant::now();
                let receipts = b.vault.append_events(batch)?;
                idle_write = micros(write_start.elapsed());
                receipts
            };
            let queued = started.elapsed();
            let c = Capturer::resume(&mut b.vault, memory)?;
            let folded = started.elapsed();
            b.clock.push(at);
            capture_clock.push(at);
            let mut c = c;
            let capture = c.on_event(d.event)?;
            let all = started.elapsed();
            memory = c.detach();
            let Written::New(capture_receipts) = capture else {
                return Err(RunError::run("capture-wait-no-capture"));
            };
            check_wait_receipts(batch.len(), &idle_receipts, &capture_receipts)?;
            samples.push(WaitSample {
                total: micros(all),
                queue: micros(queued),
                idle_write,
                fold: micros(folded.saturating_sub(queued)),
                capture: micros(all.saturating_sub(folded)),
                idle_events: idle_receipts.len(),
                capture_events: capture_receipts.len(),
                pending,
            });
        }
    }
    let capture = Capturer::resume(&mut b.vault, memory)?;
    let remaining_due = match capture.state().head_period() {
        Some(period) => capture.state().due_events(period)?.len(),
        None => 0,
    };
    Ok(WaitWindow {
        start,
        setup_us,
        remaining_due,
        samples,
    })
}

fn wait_line(a: &Args, windows: &[WaitWindow]) -> Value {
    let all: Vec<_> = windows.iter().flat_map(|window| &window.samples).collect();
    let (mut full, partial): (Vec<_>, Vec<_>) = all
        .iter()
        .copied()
        .partition(|sample| sample.idle_events == a.idle_batch);
    let observed = full.len();
    // Judge the first requested full batches in trial order.
    full.truncate(usize::try_from(a.runs).unwrap_or(usize::MAX));
    let all = wait_summary(&all);
    let setup_us: u64 = windows.iter().map(|window| window.setup_us).sum();
    let remaining_due = windows[0].remaining_due;
    let windows: Vec<_> = windows
        .iter()
        .map(|window| {
            json!({
                "start_seq": window.start.seq.to_string(),
                "start_entry_hash": window.start.entry_hash,
                "setup_us": window.setup_us.to_string(),
                "remaining_due": window.remaining_due.to_string(),
                "attempts": window.samples.iter().map(WaitSample::to_value).collect::<Vec<_>>(),
            })
        })
        .collect();
    line(
        Measure::CaptureWait,
        a.records,
        &Summary::of(full.iter().map(|sample| sample.total).collect()),
        json!({
            "setup_us": setup_us.to_string(),
            "idle_batch": a.idle_batch.to_string(),
            "experiment": a.idle_batch != IDLE_BATCH,
            "requested_samples": a.runs.to_string(),
            "idle_events": all["idle_events"],
            "remaining_due": remaining_due.to_string(),
            "full_batches": full.len().to_string(),
            "observed_full_batches": observed.to_string(),
            "full": wait_summary(&full),
            "partial": wait_summary(&partial),
            "all_batches": all,
            "complete": full.len() as u64 == a.runs,
            "windows": windows,
        }),
    )
}

/// The turn records of a vault's log, in log order: each reply, and each
/// display copy of one.
fn turns<L: Ledger>(v: &Vault<L>) -> Vec<RecordId> {
    FactLog::upto(v.facts(), Seq(u64::MAX))
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .filter_map(|i| RecordId::parse(i.id.as_str()))
        .collect()
}

/// The step between the turn records `runs` erasures take from `n`, so that
/// they spread across the log: n / runs, at least 1.
pub fn spread(n: usize, runs: u64) -> usize {
    (n / usize::try_from(runs).unwrap_or(usize::MAX)).max(1)
}

/// Erase: one turn record erased through the vault's seven steps, then
/// the exact index and the similarity index rebuilt from the log, all
/// timed as one; each run erases another, spread across the log.
pub fn erase(a: &Args) -> Result<Value, RunError> {
    let Bench {
        mut vault, clock, ..
    } = open(a)?;
    let all = turns(&vault);
    let step = spread(all.len(), a.runs);
    let why = ErasureReason {
        by: PERSON.into(),
        kept: None,
    };
    let mut samples = Vec::new();
    let mut sizes = (0, 0);
    for id in all
        .iter()
        .step_by(step)
        .take(usize::try_from(a.runs).unwrap_or(0))
    {
        clock.push(advance(vault.last_received(), 1));
        let t = Instant::now();
        let erased = vault.erase(id, &why, &X25519Seal, &mut []);
        vault = erased.vault.ok_or_else(|| RunError::run("vault-lost"))?;
        erased.result?;
        let head = pneuma_store::LogRead::head(vault.log())
            .map_err(|e| super::vault::store(&e))?
            .seq;
        let ix = ExactIndex::rebuild(
            vault.facts(),
            Seq(head),
            &VaultTexts(&vault),
            vault.term_key(),
        )?;
        let sim = similarity_index(&vault, &ix)?;
        samples.push(micros(t.elapsed()));
        sizes = (ix.bytes().len(), sim.len());
    }
    Ok(line(
        Measure::Erase,
        a.records,
        &Summary::of(samples),
        json!({
            "turns": all.len().to_string(),
            "exact_index_bytes": sizes.0.to_string(),
            "similarity_entries": sizes.1.to_string(),
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        capture_window, check_wait_receipts, open, wait_line, write, Head, LogRead, WaitSample,
        WaitWindow, IDLE_BATCH,
    };
    use crate::generate::Plan;
    use crate::timing::{parse, Measure};
    use pneuma_log::Kind;
    use pneuma_store::Receipt;
    use serde_json::json;

    #[test]
    fn capture_wait_reports_all_windows_and_judges_the_first_requested_full_batches() {
        let args = parse(
            Measure::CaptureWait,
            &["--root", "r", "--runs", "3", "--repeat-windows"].map(str::to_string),
        )
        .unwrap();
        let sample = |idle_events, total| WaitSample {
            total,
            queue: total - 3,
            idle_write: total - 4,
            fold: 1,
            capture: 2,
            idle_events,
            capture_events: 2,
            pending: idle_events + 1,
        };
        let start = Head {
            seq: 10,
            entry_hash: "synthetic head".into(),
        };
        let windows = [
            WaitWindow {
                start: start.clone(),
                setup_us: 7,
                remaining_due: 1,
                samples: vec![
                    sample(IDLE_BATCH, 10),
                    sample(64, 700_000),
                    sample(IDLE_BATCH, 30),
                ],
            },
            WaitWindow {
                start,
                setup_us: 8,
                remaining_due: 2,
                samples: vec![sample(IDLE_BATCH, 20), sample(IDLE_BATCH, 800_000)],
            },
        ];
        let short = wait_line(&args, &windows[..1]);
        assert_eq!(short["complete"], false);
        assert_eq!(short["samples"], "2");

        let measured = wait_line(&args, &windows);
        assert_eq!(measured["complete"], true);
        assert_eq!(measured["requested_samples"], "3");
        assert_eq!(measured["samples"], "3");
        assert_eq!(measured["full_batches"], "3");
        assert_eq!(measured["observed_full_batches"], "4");
        assert_eq!(measured["median_us"], "20");
        assert_eq!(measured["p95_us"], "30");
        assert_eq!(measured["full"]["idle_events"], "600");
        assert_eq!(measured["all_batches"]["total"]["samples"], "5");
        assert_eq!(measured["all_batches"]["total"]["p95_us"], "800000");
        assert_eq!(measured["partial"]["total"]["samples"], "1");
        assert_eq!(measured["setup_us"], "15");
        assert_eq!(measured["remaining_due"], "1");
        assert_eq!(measured["windows"][1]["start_seq"], "10");
        assert_eq!(measured["windows"][1]["start_entry_hash"], "synthetic head");
        assert_eq!(measured["windows"][1]["remaining_due"], "2");
        assert_eq!(
            measured["windows"][0]["attempts"][1],
            json!({
                "total_us": "700000",
                "queue_us": "699997",
                "idle_write_us": "699996",
                "fold_us": "1",
                "capture_us": "2",
                "idle_events": "64",
                "capture_events": "2",
                "pending": "65",
            })
        );
    }

    #[test]
    fn capture_wait_refuses_a_copy_with_a_different_starting_sequence_or_hash() {
        let root = tempfile::tempdir().unwrap();
        let args = parse(
            Measure::CaptureWait,
            &["--root", root.path().to_str().unwrap(), "--records", "40"].map(str::to_string),
        )
        .unwrap();
        write(&args).unwrap();
        let more = Plan::new(args.seed, 100).unwrap();
        let b = open(&args).unwrap();
        let start = LogRead::head(b.vault.log()).unwrap();
        drop(b);

        for expected in [
            Head {
                seq: start.seq - 1,
                ..start.clone()
            },
            Head {
                entry_hash: "different head".into(),
                ..start.clone()
            },
        ] {
            let b = open(&args).unwrap();
            let error = capture_window(&args, b, &more, Some(&expected))
                .err()
                .unwrap();
            assert_eq!(error.code, "capture-wait-start-head");
            let b = open(&args).unwrap();
            assert_eq!(LogRead::head(b.vault.log()).unwrap(), start);
        }
    }

    fn receipt(seq: u64) -> Receipt {
        Receipt {
            kind: Kind::Object,
            reference: String::new(),
            seq,
            entry_hash: String::new(),
            received_at: String::new(),
            duplicate: false,
        }
    }

    #[test]
    fn capture_wait_requires_complete_new_and_strictly_ordered_receipts() {
        assert!(check_wait_receipts(0, &[], &[receipt(2)]).is_ok());
        assert!(check_wait_receipts(1, &[receipt(2)], &[receipt(3), receipt(4)]).is_ok());

        let duplicate = Receipt {
            duplicate: true,
            ..receipt(2)
        };
        let cases = [
            ("missing idle event", 2, vec![receipt(2)], vec![receipt(3)]),
            ("empty capture", 1, vec![receipt(2)], vec![]),
            (
                "duplicate idle event",
                1,
                vec![duplicate.clone()],
                vec![receipt(3)],
            ),
            (
                "duplicate capture event",
                1,
                vec![receipt(1)],
                vec![duplicate],
            ),
            ("equal sequence", 1, vec![receipt(2)], vec![receipt(2)]),
            (
                "capture precedes idle",
                1,
                vec![receipt(2)],
                vec![receipt(1)],
            ),
        ];
        for (case, expected_idle, idle, capture) in cases {
            let err = check_wait_receipts(expected_idle, &idle, &capture).expect_err(case);
            assert_eq!(err.code, "capture-wait-receipts", "{case}");
        }
    }
}
