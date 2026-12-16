# E40-T01 · Specify the synthetic reporting case

## Summary

**Role** engineer. **Target** the competency question, fixture and expected answers. This is the root task (`no-deps-reporting-fixture`).

## Tasks

1. Turn the [reporting case](../findings/02-reporting-case.md) into scripted turns and checked fixture inputs in a throwaway project. Use fictional requirements, identifiers, source artifacts and test outputs. Supply synthetic category history and evidence for the [kind-opening checks](../../../../docs/design.md#step-1-eligibility).
2. Pin the baseline and revised snapshots. Include evidence for an old API release, an unrelated entity with the same display name and a snapshot with the upload-pattern evidence omitted.
3. Declare the inventory and read sequence for any completeness check. Define expected answers and supporting inputs for the obligation, software and design-system kinds, including the draft, submission and verified-reference exception cases.

## Acceptance criteria

- [x] RULE-40-01. The fixture specifies the question, input snapshots, scope and expected answers without needing a live workspace or external service.
- [x] The expected outcomes distinguish checked stale guidance from unknown behaviour, and include the wrong-entity and wrong-version controls.
- [x] The synthetic inputs can be reused by the domain and replay tickets without changing what the question means.

## Verification

Review the fixture and expected outcomes against the finding. Record the fixture path, revision and case identifiers in the Result.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-reporting-fixture "$P"
HENCE_AGENT=engineer hence task complete reporting-fixture "$P" --agent engineer
```

## Result

Specified on 2026-12-11.

The synthetic reporting case is recorded in `development/epics/epic-40-shared-vocabularies/fixtures/reporting-case.md`. It is entirely fictional: the regulator, program, requirement identifiers, API releases, design-system patterns and entity identifiers are invented for this fixture.

- **Competency question:** When a reporting evidence requirement changes, which implementation and design patterns need review, and which evidence shows whether they meet the revised requirement?
- **Baseline requirement (`rev:REOR-EVIDENCE-001/1.0`):** saving and submitting without evidence is permitted.
- **Revised requirement (`rev:REOR-EVIDENCE-001/2.0`):** drafts may still be saved without evidence; submission requires a verified reference, defaulting to an uploaded receipt, with an explicit exception for an approved existing reference.
- **Snapshots:** A (baseline), B (revised API with stale pattern guidance), C (revised API with corrected pattern guidance), D (revised API with pattern evidence omitted).
- **Controls:** a wrong-entity with the same display name (`entity:UNRELATED-RECEIPT`) and a wrong-version API release (`api:reor-api/1.2.0`) must contribute no support to revised conclusions.
- **Inventory and read sequence:** requirement → API release → pattern version → test evidence → entity references.
- **Expected outcomes:** distinguish checked stale guidance from unknown behaviour, and cover draft, receipt submission, approved-reference exception and refusal-without-reference cases.

The fixture requires no live workspace or external service. It is designed so that later tickets can reuse the synthetic inputs without changing the competency question.

Ticket marked complete with `HENCE_AGENT=engineer hence task complete reporting-fixture development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl --agent engineer`.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `1089032`, the commit that recorded its Result; no CI job checks its claims.

```record
trace = "ticket-walk/0"
subject = "task:reporting-fixture"
context = "epic-40"
goal = "A synthetic reporting case states the competency question, snapshots, scope and expected answers."
commit = "1089032b60d679e8efbf1be8cf29368007e87dec"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-01-fixture"
says = "The fixture specifies the question, input snapshots, scope and expected answers without needing a live workspace or external service."
artifacts = [{ path = "development/epics/epic-40-shared-vocabularies/fixtures/reporting-case.md", sha256 = "c391f5a49347ba84a135d5133af9eb7553451318cc8752bff8493d904949ef74" }]
checks = [{ command = "hence query explain ready-reporting-fixture \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }]
captured = []

[[claim]]
id = "stale-unknown-and-controls"
says = "The expected outcomes distinguish checked stale guidance from unknown behaviour, and include the wrong-entity and wrong-version controls."
artifacts = [{ path = "development/epics/epic-40-shared-vocabularies/fixtures/reporting-case.md", sha256 = "c391f5a49347ba84a135d5133af9eb7553451318cc8752bff8493d904949ef74" }]
checks = [{ command = "hence query explain ready-reporting-fixture \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }]
captured = []

[[claim]]
id = "inputs-reusable"
says = "The synthetic inputs can be reused by the domain and replay tickets without changing what the question means."
artifacts = [{ path = "development/epics/epic-40-shared-vocabularies/fixtures/reporting-case.md", sha256 = "c391f5a49347ba84a135d5133af9eb7553451318cc8752bff8493d904949ef74" }]
checks = [{ command = "hence query explain ready-reporting-fixture \"development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl\"", by = "local" }]
captured = []
```
