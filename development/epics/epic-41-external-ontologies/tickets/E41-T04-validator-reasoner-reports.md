# E41-T04 · Admit validator and reasoner reports

## Summary

**Role** engineer. **Target** the reference admission of SHACL conformance reports and OWL reasoner reports, the facts each yields at O, and vectors. **Depends on** [E41-T01](E41-T01-admit-tool-reports.md) and [E41-T02](E41-T02-ontology-contract.md). Uses the status reference of [E34-T08](../../epic-34-kinds/tickets/E34-T08-subject-status-reference.md) when it is there.

[Finding 01](../findings/01-federation-review.md), X02, X06 and X07.

## Tasks

1. Admit a report by E41-T01's rule: check its bytes, its tool and version, and the hashes of its pinned inputs. A report that fails or comes by an inferred path yields no checked fact.
2. **SHACL.** A violation about a value that is present is a checked fact an overturn condition may read. A violation about absence, such as `sh:minCount`, yields a missing entry scoped to the declared inventory and read sequence, never a refutation.
3. **OWL.** An entailment is a checked fact about the report, consumed at O by the profile's fixed rules. An inconsistent module is refused when admitted, with a verifier finding naming the module and the report's justification. An incoherent module is admitted with its unsatisfiable classes listed, and a claim that uses one is not applicable.
4. Use small synthetic reports and modules written for the vectors, with fictional IRIs. Run no reasoner or validator in CI; the reports are fixtures.
5. Add the cases to `spikes/vectors/ontology/` and show where each lands in the O record of [E34-T09](../../epic-34-kinds/tickets/E34-T09-derive-passes.md)'s pass map.

## Acceptance criteria

- [x] RULE-41-04. A value violation can defeat a default; an absence violation gives a scoped missing entry and never refutes.
- [x] An inconsistent module is refused at admission and never reaches a rule run as conflicting fixed facts.
- [x] An inferred report supports nothing, whatever it says.

## Verification

```sh
python3 tools/check_vectors.py
python3 -B -m unittest discover -s tools/ref/tests -t tools -v
HENCE_AGENT=engineer hence task complete validator-reasoner-reports development/epics/epic-41-external-ontologies/epic-41-external-ontologies.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0f87cbc` with the changes uncommitted.

- `ontology.admit` applies E41-T01's rule in contract §4.1's order and yields facts, scoped missing entries and unsatisfiable classes (§4.2). A `test-run` kind was added for Epic 40's tests.
- `reports.json` has 11 cases (H1–H11): a hook-captured entailment feeds a profile's fixed rule; model and pasted reports are `inferred-path`; unpinned input, changed output hash, withdrawn tool and a disagreeing earlier report are each refused; a value violation overturns a default; a min-count violation gives a missing entry with inventory and read seq and leaves the default holding; an inconsistent module is `module-inconsistent`; an unsatisfiable class makes its claim not applicable. All reports are synthetic with fictional IRIs; no tool runs in CI.
- Task 5 is left to [E34-T09](../../epic-34-kinds/tickets/E34-T09-derive-passes.md), which has no pass map yet; its task 6 now reserves the O record for admitted reports.
- Checks as in E41-T03.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:validator-reasoner-reports"
context = "epic-41"
goal = "Admit validator and reasoner reports under the captured-runs rule."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-41-04"
says = "A value violation can defeat a default; an absence violation gives a scoped missing entry and never refutes."
artifacts = [{ path = "tools/ref/ontology.py", sha256 = "76eb1acd6bd525f5da9346d38cfdda43ba4609f38e3ba3661533fd3c9cb5c79f" }, { path = "spikes/vectors/ontology/reports.json", sha256 = "f7dc8f5b397b003877a594e28ce5c564b65224091f64be3e8c66e7761b1de7a3" }]
captured = [{ run = "48923717666", job = "vectors" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_ontology.py", by = "local" }]

[[claim]]
id = "inconsistent-refused"
says = "An inconsistent module is refused at admission and never reaches a rule run as conflicting fixed facts."
artifacts = [{ path = "spikes/vectors/ontology/reports.json", sha256 = "f7dc8f5b397b003877a594e28ce5c564b65224091f64be3e8c66e7761b1de7a3" }]
captured = [{ run = "48923717666", job = "vectors" }]

[[claim]]
id = "inferred-supports-nothing"
says = "An inferred report supports nothing, whatever it says."
artifacts = [{ path = "spikes/vectors/ontology/reports.json", sha256 = "f7dc8f5b397b003877a594e28ce5c564b65224091f64be3e8c66e7761b1de7a3" }, { path = "crates/pneuma-rules/tests/ontology.rs", sha256 = "5501a2e8ec12026c07bcc550c35df8fae494f6a98b525915908d248c74fbd482" }]
captured = [{ run = "48923717666", job = "vectors" }, { run = "48923717666", job = "rust" }]
```
