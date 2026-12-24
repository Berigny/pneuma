# E44-T06 · Reconcile all seventeen audit examples

## Record

```record
trace = "ticket-walk/0"
subject = "task:vector-crosswalk"
context = "epic-44"
goal = "Audit §§2–4 and 8.2. Reconcile all seventeen audit examples."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-06"
says = "CI checks all 17 dispositions and the applicable reference and Rust vectors. Each divergence is explained or blocks handoff. Experimental examples are separated from current guarantees."
artifacts = [
  { path = "tools/tests/test_audit_cases.py" },
  { path = "crates/pneuma-walks/tests/walks.rs" },
  { path = "crates/pneuma-grade/tests/counting_replay.rs" },
  { path = "spikes/vectors/walks.json" },
  { path = "spikes/vectors/reason/conformance.json" },
  { path = "spikes/vectors/round-trip.json" },
  { path = "crates/pneuma-synth/tests/shared_depth.rs" },
  { path = "development/epics/epic-44-replay-and-admission/findings/03-cases.md" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-walks --test walks -p pneuma-grade --test counting_replay", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** E44-T01, E44-T04, E44-T05.

**Origin** Audit §§2–4 and 8.2. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Map W-T1 through W-T13 to actual R1–R11 fixtures, accepted paths or specific refusals. Check stopped walks, closed blocks, citation limits, 194-bit string round trips and equal products from differently ordered full walks. Preserve the sequence.
2. Use the existing exhaustive shared-depth test. Map G-T1 and R-T1 to measured results. Give D-T1 and P-T1 explicit experimental expectations for E46, outside shipped vectors.
3. Record input, version, expected and observed outputs, test id and discrepancy per row. Reject a missing or duplicate id. Document where the audit omits equations or proposes new behaviour.

## Acceptance criteria

- [ ] RULE-44-06. CI checks all 17 dispositions and the applicable reference and Rust vectors. Each divergence is explained or blocks handoff. Experimental examples are separated from current guarantees.

## Verification

```sh
hence query explain ready-vector-crosswalk development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py
cargo test --release --locked -p pneuma-synth --test shared_depth
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

On 2026-12-24, Hence 0.7.0 concluded `ready-vector-crosswalk` after the grade replay at `ad61852` entered the integration branch. On Windows with Rust 1.100.1 and Python 3.13, the working tree over `8d2e896` passed all seven first-table checks, the twelve walk tests and the four counting cases. [The case table](../findings/03-cases.md) names the fixtures and the experimental expectations. The full depth sweep runs on release CI.

The three distinct walk inputs now have exact Rust cases. The report's grade requires a cap, and admission depended on the guard in both tested rule versions. E46 owns the empty vote and mode comparison. Reopen the comparison for any changed verdict, lost history or missing example. Named `rust` and `vectors` reports are required for closure.
