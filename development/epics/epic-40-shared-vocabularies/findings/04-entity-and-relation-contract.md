# Entity and relation contract for Epic 40

This contract defines how the obligation, software and design-system kinds join
on durable identifiers and typed, scoped relations. It supports
[RULE-40-03](../../epic-40-shared-vocabularies/epic-40.contract.yaml) and the
controls in the [reporting fixture](../fixtures/reporting-case.md).

## Identity model

Every entity in the Epic 40 fixture is identified by a durable, app-owned key.
The key is scoped to the fixture and never derived from a display name,
similarity score or word.

| Entity class | Key pattern | Example |
|---|---|---|
| Requirement | `req:<REQUIREMENT-ID>` | `req:REOR-EVIDENCE-001` |
| Requirement revision | `rev:<REQUIREMENT-ID>/<VERSION>` | `rev:REOR-EVIDENCE-001/2.0` |
| API release | `api:<API-NAME>/<VERSION>` | `api:reor-api/1.3.0` |
| Pattern version | `ui:<PATTERN-NAME>/<VERSION>` | `ui:upload-field/4.2.0` |
| Test evidence | `test:<SUITE>/<VERSION>#<CASE>` | `test:reor-api-tests/1.3.0#submit-receipt` |
| Concrete entity | `entity:<ENTITY-ID>` | `entity:RECEIPT-2026-Q1` |

A revision key always includes its requirement key as a prefix. A release or
pattern key includes the artifact name as a durable identity, with a distinct
version segment. Test evidence keys name the suite, version and case so that a
later suite version does not silently inherit an old case result.

## Relation types

Relations are typed, scoped to a snapshot and backed by checked evidence. A
model may propose a relation; it contributes no support until the check passes.

| Relation | Signature | Checked basis | Scope |
|---|---|---|---|
| `has-revision` | `(requirement, requirement-revision)` | The revision record names the requirement key and is pinned in the snapshot inventory. | Snapshot-wide. |
| `applies-to-revision` | `(report-entity, requirement-revision)` | The inventory declares the report and the applicable revision. | Per report. |
| `implements-revision` | `(api-release, requirement-revision)` | The API release notes or test manifest name the requirement revision. | Per release. |
| `uses-pattern` | `(api-release, pattern-version)` | The release dependency manifest names the pattern version. | Per release. |
| `pattern-version-of` | `(pattern-version, pattern)` | The design-system catalog lists the version under the pattern identity. | Per pattern. |
| `verified-by` | `(api-release, test-run)` | The test run is recorded against the release and the case passes. | Per test run. |
| `references-entity` | `(test-run, concrete-entity)` | The test output names the entity by its durable key. | Per test run. |
| `exception-allows` | `(requirement-revision, entity-class)` | The requirement revision text explicitly states the exception and the allowed entity class. | Per revision. |
| `same-display-name-not-identity` | `(entity-a, entity-b)` | The two entities have different durable keys despite a shared display name. | Fixture control. |

### Relation scope rules

1. A relation supports a conclusion only when its subject and object keys are
   both in the snapshot inventory.
2. A relation whose source artifact is not the pinned version for the snapshot
   contributes no support.
3. A relation used outside its declared direction contributes no support unless
   a separate checked authority for that direction is provided.
4. A missing relation in the declared inventory scope produces an unknown or
   inventory-scoped missing-entry result, never a refutation.

## Join semantics

The obligation kind and the software kind join on the requirement revision:

```
obligation.subject = req:REOR-EVIDENCE-001
obligation.revision = rev:REOR-EVIDENCE-001/2.0
software.implements-revision(api:reor-api/1.3.0, rev:REOR-EVIDENCE-001/2.0)
```

The joined conclusion holds only when:

- the requirement revision is the same durable key in both walks;
- the API release is the pinned release for the snapshot;
- the link is supported by a checked artifact (release notes or test manifest);
- no overturn condition applies (wrong entity, wrong version, unsupported relation).

The design-system kind later joins on the same requirement revision and, where
relevant, on the pattern version linked to the API release:

```
software.uses-pattern(api:reor-api/1.3.0, ui:upload-field/4.2.0)
design-system.pattern-version = ui:upload-field/4.2.0
```

## Controls

### Wrong-entity control

`entity:UNRELATED-RECEIPT` shares the display name "Q1 receipt" with
`entity:RECEIPT-2026-Q1`. A join that used the display name would wrongly
attribute evidence. The contract requires `references-entity` to use the durable
key. The fixture includes an explicit `same-display-name-not-identity` fact so
that a model proposal based on name similarity can be checked and refused.

### Wrong-version control

`api:reor-api/1.2.0` is the baseline release. Its test evidence must not support
conclusions about `rev:REOR-EVIDENCE-001/2.0`. The contract requires
`implements-revision` to name the exact requirement revision; a different
revision breaks the join.

### Correction and carry-forward

If a proposed join is wrong, a correction event records:

- the original proposed relation;
- the reason it was refused (wrong entity, wrong version, unsupported relation);
- the corrected relation;
- the snapshot and profile versions in force.

Prior traces stay available at their original sequence. The corrected relation
is used for new conclusions, but the old trace remains replayable.

## Evidence and replay

Each relation assertion is recorded as a checked fact with:

- the durable keys of subject and object;
- the relation type;
- the snapshot identifier;
- the source artifact identifier and version;
- a digest of the source content used to derive the relation;
- the fact-log sequence at which it was admitted.

Offline replay verifies the same keys, relation types, source artifacts and
digests. A changed source at a pinned identity fails verification. An erased
source is reported as unavailable evidence.

## Mapping to the subject walk contract

The subject walk contract requires scoped subjects, typed assertions and
explicit conflict keys. This contract supplies them:

- The subject key is the requirement or artifact durable key.
- The context is the snapshot identifier.
- Assertions are the relations above.
- Conflict keys match on subject + context + relation type.
- Coordinates (kind addresses) describe where the assertion is examined and
carry no evidential weight.

The next ticket, [E40-T04](../tickets/E40-T04-requirement-query.md), uses this
contract to run the requirement-change query across the joined kinds.
