# E44-T04 · Check rule conflicts and evidence admission

## Record

```record
trace = "ticket-walk/0"
subject = "task:admission-cases"
context = "epic-44"
goal = "Audit §§7 and 8.2 case R-T1, design §§7 and 9. Check rule conflicts and evidence admission under the owner-approved scope. The earlier disputed criterion is in this ticket at 92e74ceb40f4771fa4d69723e03c0d9740f48d58."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-04-guarded-trust"
says = "In the guarded synthetic R-T1 cases, use requires a checked request and a held positive trust conclusion. Both engine versions withhold admission when trust is unresolved or missing. In the second version, those states can request a check. Rust and Python agree on the decisions and explanations across the tested permutations. Conflicting fixed candidates fail the run without a partial result."
artifacts = [
  { path = "development/epics/epic-44-replay-and-admission/epic-44.contract.yaml" },
  { path = "development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl" },
  { path = "development/epics/epic-44-replay-and-admission/findings/01-admission.md", section = "Earlier disputed criterion" },
  { path = "docs/decisions.md", section = "Acceptance scope for E44-T04" },
  { path = "docs/contracts/reason.md", section = "Cases" },
  { path = "tools/make_reason_vectors.py" },
  { path = "spikes/vectors/reason/conformance.json" },
  { path = "spikes/vectors/reason/lints.json" },
  { path = "crates/pneuma-rules/tests/runs.rs" },
  { path = "crates/pneuma-rules/tests/vectors.rs" },
  { path = "crates/pneuma-decide/tests/shipped.rs" },
  { path = "tools/ref/tests/test_reason.py" }
]
checks = [
  { command = "python3 -I development/tools/spl_lint.py --root . --strict development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --no-hence --strict --offline development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -B tools/make_reason_vectors.py --check", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test runs --test vectors", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
]

[[claim]]
id = "rule-44-04-shipped-evidence"
says = "In the shipped evidence batch decision, both implementations require a checked quote or id match and verification of the cited record at the reply's write for citation items. A tainted reply gives neither record any citation items. The person's clearance lifts taint on the named reply and preserves received taint already recorded downstream. Refusal explanations and the order of recall abstention reasons agree across implementations."
artifacts = [
  { path = "development/epics/epic-44-replay-and-admission/epic-44.contract.yaml" },
  { path = "development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl" },
  { path = "development/epics/epic-44-replay-and-admission/findings/01-admission.md", section = "Shipped evidence and recall CI citations" },
  { path = "docs/contracts/decide.md", section = "4. The evidence set" },
  { path = "docs/contracts/recall.md", section = "5. Abstention" },
  { path = "rules/evidence.toml" },
  { path = "rules/recall.toml" },
  { path = "spikes/vectors/decide/evidence.json" },
  { path = "spikes/vectors/decide/recall.json" },
  { path = "spikes/vectors/recall/queries.json" },
  { path = "crates/pneuma-decide/tests/vectors.rs" },
  { path = "crates/pneuma-rules/tests/decide.rs" },
  { path = "crates/pneuma-recall/tests/vectors.rs" },
  { path = "tools/ref/tests/test_decide.py" },
  { path = "tools/ref/tests/test_capture.py" },
  { path = "tools/ref/tests/test_recall.py" }
]
checks = [
  { command = "cargo test --locked -p pneuma-rules -p pneuma-decide -p pneuma-recall", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" },
  { command = "cargo test --locked -p pneuma-decide --test vectors d26_each", by = "local" },
  { command = "cargo test --locked -p pneuma-recall --test vectors queries", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test decide each_abstain_order_is_the_sets_outranking_data", by = "local" },
  { command = "Python reference replay of V1, V2, V2-unverified, V2-unverified-quote, V3, V3-id, V3-received, V3-cleared, V3-cleared-one-turn, V3-cleared-passed-on, V11-bad-input-cleared-member and L8-all-five comparing full outputs", by = "local" }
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

- [ ] RULE-44-04-GUARDED-TRUST. In the guarded synthetic R-T1 cases, use requires a checked request and a held positive trust conclusion. Both engine versions withhold admission when trust is unresolved or missing. In the second version, those states can request a check. Rust and Python agree on the decisions and explanations across the tested permutations. Conflicting fixed candidates fail the run without a partial result.
- [ ] RULE-44-04-SHIPPED-EVIDENCE. In the shipped evidence batch decision, both implementations require a checked quote or id match and verification of the cited record at the reply's write for citation items. A tainted reply gives neither record any citation items. The person's clearance lifts taint on the named reply and preserves received taint already recorded downstream. Refusal explanations and the order of recall abstention reasons agree across implementations.

## Verification

```sh
hence query explain ready-admission-cases development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
cargo test --locked -p pneuma-rules -p pneuma-decide -p pneuma-recall
python3 -B -m unittest discover -s tools/ref/tests -t tools
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

[Admission findings](../findings/01-admission.md) map the vector cases to tests in the existing `rust` and `vectors` reports. The [earlier disputed criterion](../findings/01-admission.md#earlier-disputed-criterion) links the old record and the default-admit counterexamples. The [decision log](../../../../docs/decisions.md#acceptance-scope-for-e44-t04) records the approved scope.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
