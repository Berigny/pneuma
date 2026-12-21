# E09-T07 · Verify the complete log with bounded lookups

## Record

```record
trace = "ticket-walk/0"
subject = "task:indexed-verification"
context = "epic-09"
goal = "Decision of 2026-12-18 on verification and audit §1.3. Verify the complete log with bounded lookups."
commit = "4a79a22456d519bde766cb4cbd42f9254dfd0d3f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-10"
says = "On valid logs one layered replay with indexed earlier-event lookups replaces repeated prefix scans. At every tested cut the reference and candidate agree on canonical findings, refusals and counts, including invalid histories. A work counter fails on a reintroduced prefix scan."
artifacts = [
  { path = "crates/pneuma-verify/src/recompute.rs", sha256 = "bc1b2d42bdf070defaa34c43d60596204192c04606efec4d4ea4695cafbaa278" },
  { path = "crates/pneuma-state/src/replay.rs", sha256 = "18d5b8d3e0cb5cd274e0283732087e15a22040e1faf9eb723c3bff9be74edba6" },
  { path = "crates/pneuma-state/src/lib.rs", sha256 = "adada8ee31e9f6f8934ffabae1c63bb3a6f5efd3a0f5ff7a149f39742bc95f51" },
  { path = "crates/pneuma-state/src/replay/tests.rs", sha256 = "0f5a8099560f3e5ee7e759e8040b10f46a663fc95bf2af3b1a84046e34f4bfcf" },
  { path = "crates/pneuma-verify/tests/contract.rs", sha256 = "6941758b90212cf66e72f31c5063233a266771a274011404d5d405dc35002565" },
  { path = "docs/contracts/verify.md", section = "5. The replay", sha256 = "acad01857fee0d472ee51b707cdc5e0afb4fdf02ecfb4601f478c489b2ada69b" }
]
checks = [
  { command = "cargo test --locked -p pneuma-state --lib indexed_tests", by = "local" },
  { command = "cargo test --locked -p pneuma-verify --test contract canonical_reports", by = "local" },
  { command = "cargo clippy --locked -p pneuma-state -p pneuma-verify --all-targets -- -D warnings", by = "local" },
  { command = "python -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl", by = "local" }
]
captured = [
  { run = "50723693194", job = "rust", test = "pneuma-state::lib::replay::indexed_tests::a_clean_log_folds_once_and_a_repaired_event_uses_the_original_fold" },
  { run = "50723693194", job = "rust", test = "pneuma-state::lib::replay::indexed_tests::indexed_replay_matches_prefix_scans_at_every_cut" },
  { run = "50723693194", job = "rust", test = "pneuma-state::lib::replay::indexed_tests::written_replay_counts_index_work_instead_of_inspecting_prefixes" },
  { run = "50723693194", job = "rust", test = "pneuma-verify::contract::canonical_reports_match_the_separate_folds_at_every_cut" },
  { run = "50723693194", job = "rust", test = "pneuma-verify::withdrawal::a_withdrawal_and_a_restore_give_no_finding_and_change_no_grade" },
  { run = "50723693194", job = "no-network" }
]
```

## Summary

**Role** engineer. **Depends on** E09-T06.

**Origin** Decision of 2026-12-18 on verification and audit §1.3. Read the [contract](../epic-09.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Profile valid replay separately from the invalid-item retry path. Trace recompute, verify_written and lookups of earlier events by sequence, kind and subject. Reuse any indexes already present.
2. Build any missing indexes from checked input as it is read. Keep as-of boundaries and refusal order. Compare with a slow reference over synthetic duplicate, absent, future, withdrawn and malformed events. Count work at increasing sizes.
3. Report full verification including the store at 50,000 in E09-T03. An overrun goes back to the owner before any checkpoint shortcut. Never trust a stored answer.

## Acceptance criteria

- [x] RULE-09-10. On valid logs one layered replay with indexed earlier-event lookups replaces repeated prefix scans. At every tested cut the reference and candidate agree on canonical findings, refusals and counts, including invalid histories. A work counter fails on a reintroduced prefix scan.

## Verification

```sh
hence query explain ready-indexed-verification development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
cargo test --locked -p pneuma-verify -p pneuma-state
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Revision `4a79a22` passed the pinned Rust job in debug and release and the release suite with no network. The reports compare the original prefix scans, the separately folded state, and canonical vault reports at the tested cuts. The tests also cover invalid reads, repeated records and withdrawal. [CI run 50723693194](https://github.com/Berigny/pneuma/actions/runs/50723693194)

At 20 and 41 items in the scripted work test, the old lookup inspected 51 and 187 earlier items. The indexed replay used 4 and 8 lookups and indexed 4 and 8 due events, respectively. The mutation workflow passed all eight shards and the hand list after tests were added for the single fold and cache expiry. A second fold on a valid log, a revived prefix scan or a difference in the reference comparison would overturn the claim. [Mutation run 50723697913](https://github.com/Berigny/pneuma/actions/runs/50723697913)

One local Windows erasure test hit a file lock. The Linux Rust job passed it. The 50,000-record timing remains with [E09-T03](E09-T03-timings-and-gate-c.md).

Hence 0.7.0 on Ubuntu under WSL validated the epic plan in strict mode, concluded `ready-indexed-verification`, and recorded `completed-indexed-verification` for the engineer.
