# E44-T04 · Check rule conflicts and evidence admission

## Record

```record
trace = "ticket-walk/0"
subject = "task:admission-cases"
context = "epic-44"
goal = "Audit §§7 and 8.2 case R-T1, design §§7 and 9. Check rule conflicts and evidence admission."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-04"
says = "The two implementations agree for the applicable versions. Unresolved trust cannot admit use, fixed conflicts fail, and a personal clearance grants no retrospective downstream clearance. Refusal reasons are deterministic."
disputed = "X33-default-0 and X33-default-1 admit use when clean and taint checks are tied. The guarded cases require held trust. Review the admission premise before relying on the criterion as written."
artifacts = [
  { path = "docs/contracts/reason.md", section = "Cases" },
  { path = "docs/contracts/recall.md", section = "5. Abstention" },
  { path = "tools/make_reason_vectors.py" },
  { path = "spikes/vectors/reason/conformance.json" },
  { path = "spikes/vectors/reason/lints.json" },
  { path = "crates/pneuma-rules/tests/runs.rs" },
  { path = "crates/pneuma-rules/tests/vectors.rs" },
  { path = "tools/ref/tests/test_reason.py" },
  { path = "spikes/vectors/decide/evidence.json" },
  { path = "spikes/vectors/decide/recall.json" },
  { path = "crates/pneuma-decide/tests/vectors.rs" },
  { path = "crates/pneuma-decide/tests/shipped.rs" },
  { path = "tools/ref/tests/test_decide.py" },
  { path = "development/epics/epic-44-replay-and-admission/findings/01-admission.md" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --no-hence --strict --offline development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -B tools/make_reason_vectors.py --check", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test runs every_case_gives_its_run_why_and_why_not", by = "local" },
  { command = "cargo test --locked -p pneuma-rules -p pneuma-decide -p pneuma-recall", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_reason.py", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test runs", by = "local" },
  { command = "cargo test --locked -p pneuma-decide --test vectors d26_each_evidence_case_agrees", by = "local" },
  { command = "Python reference replay of the named shipped evidence cases and L8-all-five, comparing the full outputs", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** Audit §§7 and 8.2 case R-T1, design §§7 and 9. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Reproduce a tainted-source conflict as a legal rule set. Compare versions separately. Check actual restrictions on unknown and unresolved premises and requests for checks. Do not infer a general logic variant from a status name.
2. Permute facts and rules. Cover fixed conflicts, cycles, missing evidence, ties, precedence, explicit personal clearing and prior downstream taint. Reject inferred-only or reported-only evidence. Check both the decision and its explanation in Rust and the reference.
3. Check the proposed abstention order against the contract with overlapping causes. Escalate any mismatch before changing a default. Add hand mutants for any changed rule text.

## Acceptance criteria

- [ ] RULE-44-04. The two implementations agree for the applicable versions. Unresolved trust cannot admit use, fixed conflicts fail, and a personal clearance grants no retrospective downstream clearance. Refusal reasons are deterministic.

## Verification

```sh
hence query explain ready-admission-cases development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
cargo test --locked -p pneuma-rules -p pneuma-decide -p pneuma-recall
python3 -B -m unittest discover -s tools/ref/tests -t tools
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

[Admission findings](../findings/01-admission.md) map the vector cases to tests in the existing `rust` and `vectors` reports. The [proposed acceptance wording](../findings/01-admission.md#proposed-acceptance-wording) is for owner review.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
