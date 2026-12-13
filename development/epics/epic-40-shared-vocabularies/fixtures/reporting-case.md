# Synthetic reporting case for Epic 40

This fixture is entirely fictional. It uses invented organisation names, requirement identifiers, API releases and design-system patterns so that the Epic 40 demo can run without a live workspace or external service.

## Competency question

When a reporting evidence requirement changes, which implementation and design patterns need review, and which evidence shows whether they meet the revised requirement?

## Fictional domain

- **Regulator:** Clean Energy Regulator (CER), invented for this fixture.
- **Program:** Renewable Energy Output Reporting (REOR).
- **Obligation:** REOR-EVIDENCE-001 — evidence must accompany each quarterly output report.
- **Implementations:**
  - API: `reor-api` (fictional REST service).
  - Design-system pattern: `upload-field` (fictional UI component).
  - Test suite: `reor-api-tests` (fictional automated tests).

## Durable identifiers

All identifiers are synthetic and scoped to this fixture.

| Identifier | Description |
|---|---|
| `req:REOR-EVIDENCE-001` | The obligation requirement, durable across revisions. |
| `rev:REOR-EVIDENCE-001/1.0` | Baseline requirement revision. |
| `rev:REOR-EVIDENCE-001/2.0` | Revised requirement revision. |
| `api:reor-api/1.2.0` | API release exercised against the baseline. |
| `api:reor-api/1.3.0` | API release exercised against the revised requirement. |
| `ui:upload-field/4.1.0` | Design-system pattern version, guidance says evidence is optional at submission. |
| `ui:upload-field/4.2.0` | Design-system pattern version, guidance explains verified reference is required at submission. |
| `test:reor-api-tests/1.3.0#draft` | Test evidence for the draft case. |
| `test:reor-api-tests/1.3.0#submit-receipt` | Test evidence for submitted with uploaded receipt. |
| `test:reor-api-tests/1.3.0#submit-exception` | Test evidence for submitted with approved existing reference. |
| `test:reor-api-tests/1.3.0#submit-refused` | Test evidence for submission refused without verified reference. |
| `entity:RECEIPT-2026-Q1` | A specific uploaded receipt document. |
| `entity:APPROVED-REF-42` | An approved existing reference from an authorised source. |
| `entity:UNRELATED-RECEIPT` | An unrelated entity that happens to share the display name "Q1 receipt". |

## Requirement revisions

### Baseline: `rev:REOR-EVIDENCE-001/1.0`

- A quarterly output report may be saved as a draft without evidence.
- A report may be submitted without evidence.
- No exception path is needed.

### Revised: `rev:REOR-EVIDENCE-001/2.0`

- A draft may still be saved without evidence.
- At submission, the report must carry a verified evidence reference.
- The default acceptable reference is an uploaded receipt.
- An explicit exception permits a verified existing reference from an approved source.
- Submission without any verified reference is refused.

## Snapshots

### Snapshot A — baseline

- Requirement: `rev:REOR-EVIDENCE-001/1.0`
- API: `api:reor-api/1.2.0`
- Pattern: `ui:upload-field/4.1.0`
- Evidence:
  - API test: draft saved without evidence (pass).
  - API test: submitted without evidence (pass under baseline).
  - Pattern test: guidance says evidence is optional at submission (consistent with baseline).

### Snapshot B — revised API

- Requirement: `rev:REOR-EVIDENCE-001/2.0`
- API: `api:reor-api/1.3.0`
- Pattern: `ui:upload-field/4.1.0` (unchanged from baseline)
- Evidence:
  - API test: draft saved without evidence (pass).
  - API test: submitted with uploaded receipt `entity:RECEIPT-2026-Q1` (pass).
  - API test: submitted with approved existing reference `entity:APPROVED-REF-42` (pass under exception).
  - API test: submitted without verified reference (refused).
  - Pattern test: guidance still says evidence is optional at submission (stale guidance finding).

### Snapshot C — revised API with design-system correction

- Requirement: `rev:REOR-EVIDENCE-001/2.0`
- API: `api:reor-api/1.3.0`
- Pattern: `ui:upload-field/4.2.0`
- Evidence:
  - API tests: same as Snapshot B.
  - Pattern test: guidance explains verified reference is required at submission (supports Actualisation).

### Snapshot D — pattern evidence omitted

- Requirement: `rev:REOR-EVIDENCE-001/2.0`
- API: `api:reor-api/1.3.0`
- Pattern: `ui:upload-field/4.1.0`
- The pattern evidence entry is absent from the inventory.
- Expected outcome: pattern behaviour is unknown. A missing entry, scoped to D's declared inventory and read sequence, is recorded beside the result (E40-T08); it is never a negative fact.

### Snapshot D, read later

- A later read of Snapshot D's case, which names D as its prior.
- Requirement, API and API evidence: same as Snapshot D.
- Pattern: `ui:upload-field/4.1.0`, now in the inventory with its checked guidance: evidence is optional at submission.
- Expected outcome: D's missing entry is gone and the design-system kind gives Snapshot B's review finding. D keeps its missing entry as of its own read sequence.

## Controls

### Wrong-entity control

`entity:UNRELATED-RECEIPT` shares the display name "Q1 receipt" with `entity:RECEIPT-2026-Q1` but has a different durable identifier. It must contribute no support to any join or conclusion.

### Wrong-version control

`api:reor-api/1.2.0` evidence must contribute no support to conclusions about `rev:REOR-EVIDENCE-001/2.0`.

## Inventory and read sequence

The inventory for each snapshot declares:

1. The applicable requirement revision.
2. The API release under test.
3. The design-system pattern version, if any.
4. The test evidence entries and their entity references.
5. The unrelated entity used for the wrong-entity control.

The read sequence is: requirement → API release → pattern version → test evidence → entity references.

## Expected outcomes

| Snapshot | Obligation kind | Software kind | Design-system kind |
|---|---|---|---|
| A | Actualisation: evidence not required. | Actualisation: draft and submit without evidence pass. | Actualisation: optional guidance matches baseline. |
| B | Actualisation: draft allowed; submit requires verified reference. | Actualisation: draft, receipt, exception pass; refusal without reference passes. | Review finding: stale optional guidance. |
| C | Actualisation: same as B. | Actualisation: same as B. | Actualisation: corrected guidance supports requirement. |
| D | Actualisation: same as B. | Actualisation: same as B. | Unknown: pattern evidence omitted. |
| D, read later | Actualisation: same as B. | Actualisation: same as B. | Review finding: stale optional guidance, as B. |

## Reuse assertions

- The same requirement identifier `req:REOR-EVIDENCE-001` is reused across snapshots.
- The same API entity identifier `api:reor-api` is reused with distinct releases.
- The same pattern identifier `ui:upload-field` is reused with distinct versions.
- Joins use durable identifiers and typed, scoped relations; equal display names and similar text give no support.
