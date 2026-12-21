# E44-T03 · Compare incremental state with a fresh recount

## Record

```record
trace = "ticket-walk/0"
subject = "task:fold-equivalence"
context = "epic-44"
goal = "E09-T06 at d7120ae, state contract T17 and audit §1.3. Compare incremental state with a fresh recount."
commit = "1791ea55e27ef0800a0d6db84249ab6c3d552b51"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-03"
says = "All tested prefixes agree exactly on grades, places, links, standing, access, due events and ordering. A deliberately missed wake-up fails comparison and settled records keep the existing work bound."
artifacts = [
  { path = "crates/pneuma-state/src/layers.rs", sha256 = "05ff7cd7678dd0a54f14fd8b114d7e127d6180491d208aa15765d98126cf4c65" },
  { path = "crates/pneuma-state/tests/layered.rs", sha256 = "db055945358cf8a21d7e86a053a9d48c2ad62b450b6582de1a7179d14679e555" },
  { path = "crates/pneuma-state/tests/generated.rs", sha256 = "58322b9bcabd17368cda478b5c483f8205c2726de74e3494c6649bd0c517fd35" },
  { path = "docs/contracts/state.md", sha256 = "64c95a5b0de34bb571de991f641a742e32d95d8d7b933101df21202b280ec010" },
  { path = "tools/hand_mutants.toml", sha256 = "bfb25a4895e8f9d45ee28479a48bfcad64c068c46a0e68f1500b50ae01df9b69" }
]
checks = [
  { command = "hence plan validate development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl --strict", by = "local" },
  { command = "hence query explain ready-fold-equivalence development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -B tools/toolchain.py check", by = "local" },
  { command = "cargo fmt --check --package pneuma-state", by = "local" },
  { command = "cargo clippy --locked -p pneuma-state --test layered -- -D warnings", by = "local" },
  { command = "cargo test --locked -p pneuma-state --test layered --test generated --test vectors --test props", by = "local" },
  { command = "cargo test --locked --release -p pneuma-state --test layered --test generated --test vectors --test props", by = "local" },
  { command = "cargo test --locked --release -p pneuma-state --test layered --test generated --test vectors", by = "local", note = "Combined tree 572681bce87bb49dac3bc421a32352a67144dbd0 from E44-T03 28ea1a14a79697183cc514fdec390b7d2c66490c and E09-T07 b9588c989081ef39c98015e3f61df037fcbcf35c. Passed 8 layered, 3 generated and 7 vector tests. The report parser confirmed all three planned case IDs after normalizing the Windows test binary paths to the CI path format." },
  { command = "cargo test --locked -p pneuma-state --test layered e44_t03_a_thin_record_wakes_at_the_rolloff_boundary -- --exact", by = "local", note = "With the wake-up delayed, failed the view comparison at seq 8." },
  { command = "cargo test --locked -p pneuma-state --test layered e44_t03_mixed_history_matches_fresh_recount_at_every_prefix -- --exact", by = "local", note = "With only the first fade tick scheduled, failed the view comparison at rotation 0, seq 250." },
  { command = "python3 -B tools/hand_mutants.py --check", by = "local", note = "Validated all 268 entries." },
  { command = "python3 -B tools/hand_mutants.py E44-T03", by = "local", note = "The original tests passed and the hand list killed both scheduler mutants on the local retry." },
  { command = "python3 -I development/tools/plan_walk.py --no-hence --offline --strict development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" },
]
captured = [
  { run = "50761910718", job = "rust", test = "pneuma-state::layered::e44_t03_a_thin_record_wakes_at_the_rolloff_boundary", report = "c7f209a8f6127c664d0620c4e148ef4b3db8439388b976b2c77d1c30f31565a7" },
  { run = "50761910718", job = "rust", test = "pneuma-state::layered::e44_t03_mixed_history_matches_fresh_recount_at_every_prefix", report = "c7f209a8f6127c664d0620c4e148ef4b3db8439388b976b2c77d1c30f31565a7" },
  { run = "50761910718", job = "rust", test = "pneuma-state::layered::t27_an_item_s_work_does_not_grow_with_the_log", report = "c7f209a8f6127c664d0620c4e148ef4b3db8439388b976b2c77d1c30f31565a7" },
  { run = "50761919744", workflow = "mutants", job = "hand-mutants" }
]
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** E09-T06 at d7120ae, state contract T17 and audit §1.3. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Inventory layered, generated and vector tests. Add generated mixed histories for supersession, retraction, joined families, dispute, taint clear, withdrawal, erasure, same-period writes, long jumps and fade boundaries.
2. At each sequence compare the incremental view and due events against independent from-scratch derivation using identical rule and model versions. Include restart and split batches. Preserve a minimal synthetic failing case.
3. Retain the work-count guard. Demonstrate a missed dependency or period transition is detected and run mutation checks on changed logic.

## Acceptance criteria

- [ ] RULE-44-03. All tested prefixes agree exactly on grades, places, links, standing, access, due events and ordering. A deliberately missed wake-up fails comparison and settled records keep the existing work bound.

## Verification

```sh
hence query explain ready-fold-equivalence development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
cargo test --locked -p pneuma-state --test layered --test generated --test vectors
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

### Cases for the `rust` report

T17 in `props.rs` already compares incremental and scratch folds at every scripted and random vector prefix. T26 in `generated.rs` samples cuts, batch order, due writes and refusals. The `vectors.rs` tests check outcomes against the Python reference's checked-in steps. The new layered cases combine those histories and use the existing work guard.

| Test | What it checks |
|---|---|
| `pneuma-state::layered::e44_t03_mixed_history_matches_fresh_recount_at_every_prefix` | Interleaves the existing synthetic histories at four rotations of their start periods. Compares 1,212 prefixes across supersession, retraction, dispute and expiry, place moves and links, copy and session family joins, taint clearance, withdrawal and restore, and erasure. |
| `pneuma-state::layered::e44_t03_a_thin_record_wakes_at_the_rolloff_boundary` | Checks the last millisecond of the write period and the first instant of the next period. The Thin record rolls off at the latter even when the item opening the period names no record. |
| `pneuma-state::layered::t27_an_item_s_work_does_not_grow_with_the_log` | Retains the work-count comparison over sixty periods, including the separate count for scheduled changes. |

Both folds read the same log and shipped sets. The scratch fold re-derives each prefix without the layered schedule or retained runs. The comparison includes the complete ordered record views, standing decisions and canonical bytes of due events in order. The history also reopens via `State::as_of` between writes and inside a stored batch. Two rotations split a two-grade write into separate batches within one period. Clock probes exercise ages 1, 2, 7, 14 and 21 on both sides of the boundary, followed by a jump to age 209 and the boundary at age 210.

The existing `rust` job runs these cases in its debug and release workspace tests and retains `test-report-rust`. Repeat the comparison at the combined revision after E09-T07 is accepted.

### Reproduce the missed wake-ups

Apply each replacement independently in `crates/pneuma-state/src/layers.rs` and run the corresponding exact test from `checks`. Restore the original source after each attempt.

| Replacement | First differing prefix seen locally |
|---|---|
| `if at > now.0 {` to `if at >= now.0 {` | The eight-item roll-off case. The Thin turn stays in recall at the first instant of the next period. |
| `multiple_from(start.max(1).max(age.saturating_add(1)), every)` to `multiple_from(start.max(1), every)` | Rotation 0 at seq 250. The Established turn misses its second fade tick. |

The hand list runs both replacements against the focused layered tests. For closure, pin the scheduler source and the hand list with the tests, then cite the passing `hand-mutants` job alongside the named `rust` cases at the pin. [Hand list](../../../../tools/hand_mutants.toml)

```sh
python3 -B tools/hand_mutants.py E44-T03
```

The local checks used pinned Rust 1.100.1 on Windows and Hence 0.7.0 in Ubuntu on WSL. The local dev profile disabled debug information and incremental compilation and used optimization level 1 to limit build artifacts.

## Result

CI passed at `55edbc27c338bd47c3b6be0da63abd7d4d3da933` (tree `63b257d91335e9e8c401f9b268c22645becf44b3`). The `rust` report records `ok` in both debug and release for each of the three named cases above. [CI run 50742567079](https://github.com/Berigny/pneuma/actions/runs/50742567079)

The report's `test-report.json` has SHA-256 `9e71736f7e9bed4a17e472d31c235501b5fd47f1d4b59c57818e978845fc73ba`. The downloaded archive matched GitHub's SHA-256 `a485401d07224590d7e226acbe4d9a351502b30200afa21551d60977f616a22d`. [Rust report](https://github.com/Berigny/pneuma/actions/runs/50742567079/artifacts/17414843004)

The hand list at `b9588c9` caught both scheduler replacements. The capture check rejects that run for `55edbc2` because `crates/pneuma-state/tests/layered.rs` differs. RULE-44-03 still needs a passing `hand-mutants` job at the intended pin or an eligible ancestor with matching artifact bytes. That evidence is required before pinning the claim and completing the plan task. [Earlier hand list job](https://github.com/Berigny/pneuma/actions/runs/50727416814/job/156533313860)

### Captured missed wake-ups

The Rust report at `1791ea5` records the mixed-history comparison, the roll-off boundary and the existing work bound. The hand list at the same revision caught the missed Thin roll-off wake-up and the missed second Established fade tick with their focused layered tests. [CI run 50761910718](https://github.com/Berigny/pneuma/actions/runs/50761910718) · [Hand mutation job](https://github.com/Berigny/pneuma/actions/runs/50761919744/job/156643160203)
