# E41-T02 · Write the external ontology contract

## Summary

**Role** engineer. **Target** `docs/contracts/ontology.md`, which defines modules, mapping sets, reports and projections, and how each enters a subject walk. **Depends on** nothing. It can run now, beside E41-T01, and takes E41-T01's decision into §4 when it lands.

[Finding 01](../findings/01-federation-review.md), X01, X03, X08 and X09.

## Tasks

1. **Module.** A slice of an external ontology, extracted outside the app: its bytes and hash, source IRI and version IRI, licence, and the extraction tool, version and method. The app never fetches one.
2. **Mapping set.** A pinned table in a subset of SSSOM: subject and object ids, predicate (exact, narrower, broader, related), justification, author and reviewer, and confidence kept as text. Add a loss declaration per row naming what a projection drops (for example an existential restriction, or an intermediate participation node). Give each mapping an assertion key so it can be opposed and retracted.
3. **Report.** A tool's output, classified as entailment, consistency, coherence or conformance, with the tool, version, input hashes and output hash. Entailments and results enter as checked facts about the report, never as rules.
4. **Admission.** Carry E41-T01's rule: which reports are checked, which are inferred and what overturns an admitted one. Until E41-T01 closes, mark this section pending.
5. **Projection.** In a kind profile, map external predicates to node positions 0 to 7 per competency question, never to lattice primes or codes. External IRIs get term ids in their own keyspace. Placing an assertion at a node is a claim that can be revised.
6. **Replay and export.** List what export pins (finding 01, X09), what replay verifies, and that re-running a tool is an optional separate check. Licences are checked before a slice is exported.
7. Link the contract from design §9's decision table and from the subject walk contract, and list it in `docs/contracts/README.md`.

## Acceptance criteria

- [x] RULE-41-01, RULE-41-03 and RULE-41-05 are stated in the contract with the fields above.
- [x] No part of the contract needs the app to run an outside program or reach the network.
- [x] `pneuma-scan primes` and `leak` pass on the contract and any example tables in it.

## Verification

Record the revision, the contract's sections and the scan output in the Result.

```sh
cargo run -p pneuma-scan -- leak
cargo run -p pneuma-scan -- primes
HENCE_AGENT=engineer hence task complete ontology-contract development/epics/epic-41-external-ontologies/epic-41-external-ontologies.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0f87cbc` with the changes uncommitted.

[docs/contracts/ontology.md](../../../../docs/contracts/ontology.md) defines boundaries (§1), modules (§2), mapping sets and traversal (§3), reports and admission (§4, with E41-T01's rule), projections (§5) and replay and export (§6), with case tables N1–N13, H1–H11 and J1–J2. It is linked from design §9's decision table, the subject walk contract §1 and `docs/contracts/README.md`.

- Nothing in it needs the app to run an outside program or reach the network.
- `pneuma-scan primes` and `leak`: no findings.
- Case ids first used another letter, which the leak scan refused because it names the grade bands in design §2; they use `N` now.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:ontology-contract"
context = "epic-41"
goal = "Write the external ontology contract."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rules-41-01-03-05"
says = "The contract states RULE-41-01, RULE-41-03 and RULE-41-05 with modules, mapping rows, reports, projections and replay."
artifacts = [{ path = "docs/contracts/ontology.md", sha256 = "30a4837885ed2e171f7eb8534ad99f2f427dee9006f2346c3f53df6a1af4a176" }]

[[claim]]
id = "linked"
says = "The contract is linked from design 9's decision table, the subject walk contract and the contracts index."
artifacts = [{ path = "docs/design.md", section = "What it decides", sha256 = "f424516ce1414c33508799f85016f704b9300fb154b8a89f31265497dec9a81c" }, { path = "docs/contracts/subject-walk.md", section = "1. Input and scope", sha256 = "2e7fa8bb556a7f650cad99588c5eb5ff3916df72d157100a8034f7b9bf9d0403" }, { path = "docs/contracts/README.md", sha256 = "ecc615ab073313e9dcacbf29579115adcaf1db2033fcd00d69acd49c08027a07" }]

[[claim]]
id = "scans-clean"
says = "pneuma-scan leak and primes report nothing on the contract."
artifacts = [{ path = "docs/contracts/ontology.md", sha256 = "30a4837885ed2e171f7eb8534ad99f2f427dee9006f2346c3f53df6a1af4a176" }]
captured = [{ run = "48923717666", job = "scan" }]
checks = [{ command = "cargo run -p pneuma-scan -- leak", by = "local" }, { command = "cargo run -p pneuma-scan -- primes", by = "local" }]
```
