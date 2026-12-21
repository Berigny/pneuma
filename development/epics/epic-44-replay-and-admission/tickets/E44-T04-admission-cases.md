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
artifacts = [
  { path = "docs/contracts/reason.md" },
  { path = "docs/contracts/recall.md" },
  { path = "crates/pneuma-rules/tests/admission.rs" },
  { path = "tools/ref/tests/test_admission.py" }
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

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
