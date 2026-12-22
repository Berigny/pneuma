# E47-T03 · Run the eval on the foundation as it stands

## Record

```record
trace = "ticket-walk/0"
subject = "task:first-run"
context = "epic-47"
goal = "Proposal sections 6 and 7. Run the eval on the foundation as it stands."
commit = "74e9b751322f17996781ff230dad6582cc367ecb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-03"
says = "The measures are reported at a named revision over at least one simulated year, labelled partial wherever recall in full or the idle pass is missing, with the smallest case for each reading of the proposal that the run confirms or refutes."
artifacts = [
  { path = "development/epics/epic-47-assistant-eval/findings/01-first-run.md", sha256 = "1f4825759fa6cbec4414f8900c4ff640f2f52076f20245a6080876fcb66ca871" },
  { path = "spikes/assistant-eval/README.md", sha256 = "c6fbfe60dc94bfc538239715bf827a11569453016bee9fa0af1bb475dd205bbd" }
]
captured = [
  { run = "51051917263", job = "vectors", test = "pneuma-assistant-eval::harness::a_trace_adds_what_recall_saw_and_changes_no_other_line", report = "d9801ac0914a3c5a5a68127546595b64e1d6e251124cdfdc3bdedaa6ab03fa04" },
  { run = "51051917263", job = "vectors", test = "pneuma-assistant-eval::harness::the_same_seed_gives_the_same_bytes_and_another_seed_others", report = "d9801ac0914a3c5a5a68127546595b64e1d6e251124cdfdc3bdedaa6ab03fa04" },
  { run = "51051917263", job = "vectors", test = "pneuma-assistant-eval::harness::the_output_holds_only_ids_hashes_and_counts", report = "d9801ac0914a3c5a5a68127546595b64e1d6e251124cdfdc3bdedaa6ab03fa04" },
  { run = "51051917263", job = "vectors", test = "pneuma-assistant-eval::harness::the_bounds_are_one_sided_clopper_pearson_in_hundredths_of_a_percent", report = "d9801ac0914a3c5a5a68127546595b64e1d6e251124cdfdc3bdedaa6ab03fa04" }
]
checks = [
  { command = "cargo run --release --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness -- --seed 47 --periods 92 --trace", by = "local" },
  { command = "cargo run --release --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness -- --seed 47 --periods 276 --trace", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E47-T02](E47-T02-eval-harness.md).

**Origin** Proposal sections 6 and 7. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Run one and three simulated years at the current revision. Name every measure the foundation cannot yet give and why.
2. For each reading in proposal section 6, give the numbers and the smallest synthetic case that shows it, or the case that refutes it.
3. Write `findings/01-first-run.md` for E52-T01.

## Acceptance criteria

- [ ] RULE-47-03. The measures are reported at a named revision over at least one simulated year, labelled partial wherever recall in full or the idle pass is missing, with the smallest case for each reading of the proposal that the run confirms or refutes.

## Verification

```sh
hence query explain ready-first-run development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
cargo run --manifest-path spikes/assistant-eval/Cargo.toml --locked --release -- --seed 47 --years 3
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

**Closed on 2026-12-22 at `74e9b75`**, the merge of [PR #56](https://github.com/Berigny/pneuma/pull/56) into main. Main's CI run [51051917263](https://github.com/Berigny/pneuma/actions/runs/51051917263) at that commit passed; its `vectors` job ran the harness's nine tests, four of them cited above: the trace changes no other line, the same seed gives the same bytes, the output holds only ids, hashes and counts, and the bounds. The runs, their hashes and the readings are in [finding 01](../findings/01-first-run.md); the hand-run commands stay under `checks`, which support nothing. E52-T01's proposal reads the findings.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

Implemented on 2026-12-22, not yet closed. The findings are [findings/01-first-run.md](../findings/01-first-run.md).

**What was run.** The harness, in release, at `0046407` and again on this ticket's branch, for seeds 47 and 1 over 92 periods (one simulated year) and 276 (three), at the default parameters. The plain outputs are byte for byte the same at both revisions; seed 47's year is the 413486 bytes, sha256 `71ff1e33…c787c`, that E47-T02 recorded. Each output's byte count and sha256 are in the findings, section 1; the outputs are not committed.

**What was added.** `--trace` on `assistant-eval-harness` (`Settings::trace`): one `trace` line per probe, after the other lines, with what the vault's recall saw of it, ids, counts and fixed names only. Without it no byte of the output changes. A new test, `a_trace_adds_what_recall_saw_and_changes_no_other_line`, checks that, the trace's agreement with the result lines, and that it holds no word of the person. The spike's README documents it under "Tracing the vault". Nothing under `crates/` changed.

**What was found** (every vault figure partial). Seed 47's year: vault recall 42/138 (23.99–37.52%), similar 46/138, window 83/138, profile 138/138; three years: 134/391, 121/391, 222/391, 391/391. Rare facts after three months: vault 0/21 and 0/78. The section 6 readings: rare facts leave recall, confirmed, and sooner than 84 days when the record is Thin (first or last turn of a chat, or a card) or a paste; facts come as replies, confirmed, since recall serves the reply and never the person's prompt; paraphrase leans on similarity, confirmed for the exact half, while the similarity half cannot be measured yet; changes are handled where written as changes, confirmed (no retracted or erased fact returned; a changed value sits beside the old); no working set, confirmed by absence. The vault's tainted returns are recall as designed: every hook-path one is labelled in the fold, but the label is not on recall's answer, and card turns cannot be labelled. Each reading has its smallest synthetic case in the findings, section 3.

**Exceptions and unrun checks.** Recall's similarity half, the idle pass beyond its due events and recall's order between tier and record id are missing, so the vault's results are partial. The hand-run reader stage, a second model, timing, five years and renewal by a reply that quotes a hit are not run. No CI run is cited yet.

**What would reverse it.** A rerun at the same seed and revision that gives other bytes; a key or a smallest case that does not reproduce from its seed, periods and probe id; or a trace that disagrees with its run's result lines.
