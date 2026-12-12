# E41-T01 · Decide when a tool's report counts as checked

## Summary

**Role** reviewer, for the owner's decision. **Target** one rule for when an outside tool's report (reasoner, validator, test run) is a checked fact, recorded in the decisions and carried into design §9 and the subject walk contract §1. **Depends on** nothing. It can run now.

[Finding 01](../findings/01-federation-review.md), X01 and X02.

## Tasks

1. Put the choice to the owner. Recommended: the app runs no outside tool. A report is checked only when it reaches the log through a path a model cannot write: a hook or CI capture of a tool the person or CI ran, with the tool's name and version and the hashes of its pinned inputs and output. Plain code checks the bytes and hashes; the report's conclusions are trusted as the pinned tool's, and the report is labelled with it. A report a model ran, wrote, quoted or pasted is inferred: it can propose a check and supports nothing. Alternatives: the app runs a bundled tool itself (needs a runtime and breaks "calls no outside program"), or tool reports are always inferred (Epic 40's test runs then support nothing).
2. Record the choice in `docs/decisions.md`, dated.
3. Add it to design §9 ("Inference proposes, determinism confirms") and define "tool evidence" in the [subject walk contract](../../../../docs/contracts/subject-walk.md) §1.
4. State the overturn conditions every admitted report carries: its pinned input changed, its tool version is withdrawn, or a later report from the same tool on the same inputs disagrees.

## Acceptance criteria

- [x] The decision log states the rule and why, dated.
- [x] Design §9 and the contract say which reports are checked and which are inferred, and the overturn conditions a report carries.
- [x] Epic 40's test runs are classified under the same rule, and its Result says whether they meet it.
- [x] `cargo run -p pneuma-scan -- leak` reports nothing on the changed files.

## Verification

Record the owner's words, the changed files and the leak scan in the Result.

```sh
HENCE_AGENT=reviewer hence task complete admit-tool-reports development/epics/epic-41-external-ontologies/epic-41-external-ontologies.spl --agent reviewer
```

## Result

Completed on 2026-12-12, on `0f87cbc` with the changes uncommitted.

The owner asked for the recommended choice ("Your pick please"): captured runs only.

- `docs/decisions.md` has the dated entry "Outside tools' reports: captured runs only", with the rule, the overturn conditions and why it was chosen over a bundled tool or treating every report as inferred.
- Design §9 has a "Tool reports" paragraph, and the subject walk contract §1 defines tool evidence and links the [ontology contract](../../../../docs/contracts/ontology.md).
- **Epic 40's test runs** come under the same rule. The spike now takes them from CI-captured test-run reports, and a pasted report (`pasted-tests`) supports nothing ([Epic 40 finding 05](../../epic-40-shared-vocabularies/findings/05-epic40-spike.md)). The fixture's reports are synthetic; a real case needs a hook or CI capture.
- `cargo run -p pneuma-scan -- leak`: no findings.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:admit-tool-reports"
context = "epic-41"
goal = "Decide when an outside tool's report counts as checked."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "decision-logged"
says = "The decision log states the rule and why, dated 2026-12-12."
artifacts = [{ path = "docs/decisions.md", section = "2026-12-12", sha256 = "93397ed8441055b5bec5539eb61f6aaf4341481bb9c630b5cff8bdd6737c77df" }]

[[claim]]
id = "design-and-contract"
says = "Design 9 and the subject walk contract say which reports are checked, which are inferred, and what overturns an admitted one."
artifacts = [{ path = "docs/design.md", section = "Inference proposes, determinism confirms", sha256 = "ed16ffd4210e006040a73fb69eae8e2ca2543d808e5a0ff5c2735964482fbd57" }, { path = "docs/contracts/subject-walk.md", section = "1. Input and scope", sha256 = "2e7fa8bb556a7f650cad99588c5eb5ff3916df72d157100a8034f7b9bf9d0403" }]

[[claim]]
id = "epic-40-tests-classified"
says = "Epic 40's test runs come under the rule: captured reports admitted, a pasted one supports nothing."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "4f85b0976626b7709ab46b074d8be440b700212a36962c193058bece371d5013" }, { path = "development/epics/epic-40-shared-vocabularies/findings/05-epic40-spike.md", sha256 = "10631a82fe7ea3cf9df7a47550acf02cd6bf0edb08b0fe0db20df0333fdbe664" }]
checks = [{ command = "python3 -B tools/spike_epic40_query.py", by = "local" }]
```
