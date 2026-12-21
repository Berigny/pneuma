# E44-T04 · Check rule conflicts and evidence admission

## Record

```record
trace = "ticket-walk/0"
subject = "task:admission-cases"
context = "epic-44"
goal = "Audit §§7 and 8.2 case R-T1, design §§7 and 9. Check rule conflicts and evidence admission under the owner-approved scope. The earlier disputed criterion is in this ticket at 92e74ceb40f4771fa4d69723e03c0d9740f48d58."
commit = "7f7588b17671761f40755a15b0fff0cf152b8a5d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-04-guarded-trust"
says = "In the guarded synthetic R-T1 cases, use requires a checked request and a held positive trust conclusion. Both engine versions withhold admission when trust is unresolved or missing. In the second version, those states can request a check. Rust and Python agree on the decisions and explanations across the tested permutations. Conflicting fixed candidates fail the run without a partial result."
artifacts = [
  { path = "development/epics/epic-44-replay-and-admission/epic-44.contract.yaml", sha256 = "e128d91b967861b6544a580860a81d288e912ba251a85e97a79c606067a894ae" },
  { path = "development/epics/epic-44-replay-and-admission/findings/01-admission.md", section = "Earlier disputed criterion", sha256 = "c3317f1ee96fd258bc06e76e5e04b6848056d7759cffc35069f91c0d0546edaf" },
  { path = "docs/decisions.md", section = "Acceptance scope for E44-T04", sha256 = "f5a9ca96f446332229a4d765f5b166db5782cb4252d68d45919e13f994d38444" },
  { path = "docs/contracts/reason.md", section = "Cases", sha256 = "66720f9cf3b44e7c846341e9d767f377f17c84d5520fbb8ae30707c4bc285fcc" },
  { path = "tools/make_reason_vectors.py", sha256 = "6da910c173fba437734d7f55487d5d4c8879336a98bd65ecfe95c8715ad5044c" },
  { path = "spikes/vectors/reason/conformance.json", sha256 = "cb61f5e2063eac8d526154f7259dca0844be1eead182f977de203f92134ce049" },
  { path = "spikes/vectors/reason/lints.json", sha256 = "56466d9622774fe347f0a530d2a3bd08205beb97da48b3861c20896fc06665fa" },
  { path = "crates/pneuma-rules/tests/runs.rs", sha256 = "f1a023c4d80d7ae1a1aa88f4b2830d41cfa11c1811f2ebe5e19acbb9eb275b5f" },
  { path = "crates/pneuma-rules/tests/vectors.rs", sha256 = "550a35e3455e377a16c9be568318bb795df6589ad15a963f5ccb289aaf652927" },
  { path = "crates/pneuma-decide/tests/shipped.rs", sha256 = "bde33bad8a2d8635abc64116ff23c774e23c7383933ab31ec2b1e5bc09dcbb51" },
  { path = "tools/ref/tests/test_reason.py", sha256 = "7dda352508d939513499e2085775a160f1136adb0d6fe1d822940a03f5f163ef" }
]
checks = [
  { command = "python3 -I development/tools/spl_lint.py --root . --strict development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --no-hence --strict --offline development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -B tools/make_reason_vectors.py --check", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test runs --test vectors", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
]
captured = [
  { run = "50742955929", job = "rust", test = "pneuma-rules::runs::every_case_gives_its_run_why_and_why_not", report = "9082d374f2aea45764b0eb87a64bd4ca1831589da56718fc9042841c92886e10" },
  { run = "50742955929", job = "rust", test = "pneuma-rules::runs::every_list_shuffled_at_once", report = "9082d374f2aea45764b0eb87a64bd4ca1831589da56718fc9042841c92886e10" },
  { run = "50742955929", job = "rust", test = "pneuma-rules::runs::a_run_that_fails_concludes_nothing", report = "9082d374f2aea45764b0eb87a64bd4ca1831589da56718fc9042841c92886e10" },
  { run = "50742955929", job = "vectors", test = "ref.tests.test_reason.Coverage.test_the_committed_vectors_match_a_fresh_run", report = "3848223423c30a38bb34dac3b6153c9e1b717b5a00953300c2cbf00078a92d34" },
  { run = "50742955929", job = "vectors", test = "ref.tests.test_reason.Engine.test_a_failed_run_concludes_nothing", report = "3848223423c30a38bb34dac3b6153c9e1b717b5a00953300c2cbf00078a92d34" }
]

[[claim]]
id = "rule-44-04-shipped-evidence"
says = "In the shipped evidence batch decision, both implementations require a checked quote or id match and verification of the cited record at the reply's write for citation items. A tainted reply gives neither record any citation items. The person's clearance lifts taint on the named reply and preserves received taint already recorded downstream. Refusal explanations and the order of recall abstention reasons agree across implementations."
artifacts = [
  { path = "development/epics/epic-44-replay-and-admission/epic-44.contract.yaml", sha256 = "e128d91b967861b6544a580860a81d288e912ba251a85e97a79c606067a894ae" },
  { path = "development/epics/epic-44-replay-and-admission/findings/01-admission.md", section = "Shipped evidence and recall CI citations", sha256 = "9b212d35c9afe69f43aee8e0b23f1515eb4a23f2c27d7c848f86be129b7cfc6a" },
  { path = "docs/contracts/decide.md", section = "4. The evidence set", sha256 = "c0c30dcb2ad03dec6d47ae112f52142dac79646fa378a79e8297277b6d55518c" },
  { path = "docs/contracts/recall.md", section = "5. Abstention", sha256 = "0edc49c167cf2640898a5acad0bc4cf5140f80da1494169657be780aae932b2b" },
  { path = "rules/evidence.toml", sha256 = "8453735cea30047c6d8e40aba80308b2d57ca839b0c8ba1a65e742ebd8e37c93" },
  { path = "rules/recall.toml", sha256 = "00e7dc4b45f415c2181452a5c67b5e81ebecdfa60a6ae6984d5944851cccffc5" },
  { path = "spikes/vectors/decide/evidence.json", sha256 = "e0e194ad6ea1e3605d495aeee01adde8dc74e97b59f5ad91965adf0a2ee8c9ef" },
  { path = "spikes/vectors/decide/recall.json", sha256 = "d24bf1f1648d98f3e343b2386e8764c2e91534a03f4fabcff82979214a831a14" },
  { path = "spikes/vectors/recall/queries.json", sha256 = "70ff0f956f1039ac0bece21d1d614ad66682f31cc7e2611f218cc359731fdc15" },
  { path = "crates/pneuma-decide/tests/vectors.rs", sha256 = "2c0c959bbbb7e8718408f1fcf24dda75c298d9af70c5b50546fc6eb14d4fc285" },
  { path = "crates/pneuma-rules/tests/decide.rs", sha256 = "d65a5b659ba14e773d3b5d9d3721391bb59f4f1a16a58b7d22353d86b70cb14b" },
  { path = "crates/pneuma-recall/tests/vectors.rs", sha256 = "d064ab46618d9491ea3a1848f4542819910ec2d6a097f157f5fc63a0a6bbc7dc" },
  { path = "tools/ref/tests/test_decide.py", sha256 = "9487e98f60a0b56ca4240c0a1d6ad9ea1f02266adc21c9becd189ee352352677" },
  { path = "tools/ref/tests/test_capture.py", sha256 = "33c58ffdc93142d5cbd80e4f5112f91174400f9eb97687365d47519a25b4d7c9" },
  { path = "tools/ref/tests/test_recall.py", sha256 = "6cfeb8c4efb26814c38ce19d676f8c349d78a025754c1a8a502b5c450d0dc61a" }
]
checks = [
  { command = "cargo test --locked -p pneuma-rules -p pneuma-decide -p pneuma-recall", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" },
  { command = "cargo test --locked -p pneuma-decide --test vectors d26_each", by = "local" },
  { command = "cargo test --locked -p pneuma-recall --test vectors queries", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test decide each_abstain_order_is_the_sets_outranking_data", by = "local" },
  { command = "Python reference replay of V1, V2, V2-unverified, V2-unverified-quote, V3, V3-id, V3-received, V3-cleared, V3-cleared-one-turn, V3-cleared-passed-on, V11-bad-input-cleared-member and L8-all-five comparing full outputs", by = "local" }
]
captured = [
  { run = "50742955929", job = "rust", test = "pneuma-decide::vectors::d26_each_evidence_case_agrees", report = "9082d374f2aea45764b0eb87a64bd4ca1831589da56718fc9042841c92886e10" },
  { run = "50742955929", job = "rust", test = "pneuma-decide::vectors::d26_each_recall_case_agrees", report = "9082d374f2aea45764b0eb87a64bd4ca1831589da56718fc9042841c92886e10" },
  { run = "50742955929", job = "rust", test = "pneuma-rules::decide::each_abstain_order_is_the_sets_outranking_data", report = "9082d374f2aea45764b0eb87a64bd4ca1831589da56718fc9042841c92886e10" },
  { run = "50742955929", job = "rust", test = "pneuma-recall::vectors::queries", report = "9082d374f2aea45764b0eb87a64bd4ca1831589da56718fc9042841c92886e10" },
  { run = "50742955929", job = "vectors", test = "ref.tests.test_decide.GeneratorTest.test_files_and_case_counts", report = "3848223423c30a38bb34dac3b6153c9e1b717b5a00953300c2cbf00078a92d34" },
  { run = "50742955929", job = "vectors", test = "ref.tests.test_decide.RecallDecisionTest.test_reasons_in_the_set_s_order", report = "3848223423c30a38bb34dac3b6153c9e1b717b5a00953300c2cbf00078a92d34" },
  { run = "50742955929", job = "vectors", test = "ref.tests.test_capture.Taint.test_a_clearing_lifts_one_turn_s_taint", report = "3848223423c30a38bb34dac3b6153c9e1b717b5a00953300c2cbf00078a92d34" },
  { run = "50742955929", job = "vectors", test = "ref.tests.test_recall.GeneratorTest.test_committed_files_match", report = "3848223423c30a38bb34dac3b6153c9e1b717b5a00953300c2cbf00078a92d34" }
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

At `7f7588b`, the `rust` and `vectors` reports confirm both scoped claims. The held-trust cases cover the guarded synthetic rule. The shipped batch cases cover verified matches, taint, clearance and abstention order. Tests of full recall and prior-batch verified use remain with their owning work. The earlier dispute remains reproducible at `92e74ce`. [CI run 50742955929](https://github.com/Berigny/pneuma/actions/runs/50742955929)
