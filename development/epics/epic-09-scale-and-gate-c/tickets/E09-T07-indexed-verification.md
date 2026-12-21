# E09-T07 · Verify the complete log with bounded lookups

## Record

```record
trace = "ticket-walk/0"
subject = "task:indexed-verification"
context = "epic-09"
goal = "Decision of 2026-12-18 on verification and audit §1.3. Verify the complete log with bounded lookups."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-10"
says = "On valid logs one layered replay with indexed earlier-event lookups replaces repeated prefix scans. At every tested cut the reference and candidate agree on canonical findings, refusals and counts, including invalid histories. A work counter fails on a reintroduced prefix scan."
artifacts = [
  { path = "crates/pneuma-verify/src/recompute.rs" },
  { path = "crates/pneuma-state/src/replay.rs" },
  { path = "crates/pneuma-state/src/lib.rs" },
  { path = "crates/pneuma-state/src/replay/tests.rs" },
  { path = "crates/pneuma-verify/tests/contract.rs" },
  { path = "docs/contracts/verify.md", section = "5. The replay" }
]
checks = [
  { command = "cargo test --locked -p pneuma-state --lib indexed_tests", by = "local" },
  { command = "cargo test --locked -p pneuma-verify --test contract canonical_reports", by = "local" },
  { command = "cargo clippy --locked -p pneuma-state -p pneuma-verify --all-targets -- -D warnings", by = "local" },
  { command = "python -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl", by = "local" }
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

- [ ] RULE-09-10. On valid logs one layered replay with indexed earlier-event lookups replaces repeated prefix scans. At every tested cut the reference and candidate agree on canonical findings, refusals and counts, including invalid histories. A work counter fails on a reintroduced prefix scan.

## Verification

```sh
hence query explain ready-indexed-verification development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
cargo test --locked -p pneuma-verify -p pneuma-state
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
