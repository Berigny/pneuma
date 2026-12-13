# Kind profiles and mappings for Epic 40

This design gives the first two kind profiles for the Epic 40 synthetic case:
**obligation** (the reporting requirement) and **software** (the API release).
Each profile has eight nodes, constraint and adaptation passes, and a versioned
scope. A third profile for the design-system kind is drafted for [E40-T05](../tickets/E40-T05-design-system-kind.md).

Since [E40-T07](../tickets/E40-T07-profile-data.md) the profiles are versioned
data that the spike's run reads: one TOML file per kind and version under
[`fixtures/profiles/`](../fixtures/profiles/), each pinned by the sha256 of its
bytes in `profiles.toml` there. Where this page and a file differ, the file is
the profile, and a change to a file is a new version. This page describes
version 0.1.0.

The profiles are ready to attach to real kind addresses once Epic 34 opens the
parent category. Until then the addresses are symbolic placeholders; the node
questions, rule references and mapping decisions are fixed.

## Profile format

A profile is a versioned document referenced by the kind address it describes.
It declares:

- `profile_id`: a stable, app-owned identifier (e.g. `pneuma-epic40-obligation/0.1.0`).
- `kind_address`: the lattice address of the kind (symbolic here).
- `scope`: in/out note for the profile.
- `nodes`: eight node questions, each with a constraint pass (O) and an adaptation pass (X).
- `defaults`: defeasible rules that apply when no exception is established.
- `exceptions`: explicit overturn conditions that keep fixed requirements in force.
- `evidence_kinds`: which checked artifacts support each pass.
- `mappings`: directional vocabulary mappings used by the profile.

Node numbering follows the [subject walk contract](../../../../docs/contracts/subject-walk.md):
S1 nodes 0–3, S2 nodes 4–7. A descriptive goal ends at node 3; a transition
goal reaches node 7.

---

## Obligation kind profile

**Profile id:** `pneuma-epic40-obligation/0.1.0`

**Kind address:** `kind:obligation/0` (symbolic; to be bound to a real lattice slot by Epic 34).

**Scope:** Requirements that govern what evidence must accompany a quarterly output report. In: regulator obligations, their revisions and explicit exceptions. Out: implementation details of any API or UI pattern.

| Node | Question | O (constraint) | X (adaptation) |
|---|---|---|---|
| 0 Origin | What requirement applies to this report? | The requirement identifier is declared in the inventory. | The identifier resolves to a durable subject key. |
| 1 Distinction | Which revision is in scope? | A revision record is pinned for the snapshot. | The revision is the one applicable to the report period. |
| 2 Relation | What report or entity is the subject? | The report entity is named in the inventory. | The entity key matches the requirement subject class. |
| 3 Manifestation | What does the revision say about evidence? | The revision text states the evidence rule. | The rule is read in the declared scope (draft vs submit). |
| 4 Variation | Has the requirement changed from baseline? | Both revisions are available and differ in evidence rule. | The change affects the submission stage. |
| 5 Regulation | What fixed constraints and exceptions apply at submission? | Fixed text requires a verified reference; an exception is explicitly stated. | The default route and the exception route are both identified. |
| 6 Coupling | Which implementation and pattern versions are linked? | Linked API release and pattern version are declared and checked. | The link is in scope for this requirement revision. |
| 7 Actualisation | Does the checked behaviour satisfy the requirement? | Evidence shows the submission outcome under each route. | The outcome is established for the pinned revision. |

**Defaults and exceptions**

- Default: a submitted report must carry a verified evidence reference.
- Exception: an approved existing reference from an authorised source satisfies the requirement.
- Fixed: drafts may still be saved without evidence in every revision.

**Evidence kinds**

- Requirement revision text (fixture).
- Inventory declaration of the applicable revision.
- Exception clause text from the requirement revision.

---

## Software kind profile

**Profile id:** `pneuma-epic40-software/0.1.0`

**Kind address:** `kind:software/0` (symbolic).

**Scope:** API releases and their tested behaviour for the reporting obligation. In: API releases, test runs and entity references that verify the release. Out: design-system guidance or unrelated systems.

| Node | Question | O (constraint) | X (adaptation) |
|---|---|---|---|
| 0 Origin | What implementation artifact is under test? | The API release is declared in the inventory. | The release resolves to a durable subject key. |
| 1 Distinction | Which release/revision is being exercised? | A release version is pinned for the snapshot. | The version is the one linked to the requirement revision. |
| 2 Relation | Which requirement revision does it implement? | A typed link names the requirement revision. | The link is verified by the release notes or test manifest. |
| 3 Manifestation | What endpoints or operations are in scope? | The test manifest names draft save and submit operations. | The operations cover the cases in the requirement. |
| 4 Variation | How does this release differ from the baseline? | The baseline and revised releases are both pinned. | The change is in submission handling. |
| 5 Regulation | What fixed rules govern the operations? | Fixed rules match draft, receipt, exception and refusal cases. | Each rule is supported by a checked test. |
| 6 Coupling | Which test evidence and entity references support the operations? | Test runs and entity references are declared and checked. | References use durable identifiers, not display names. |
| 7 Actualisation | Do the checked tests demonstrate compliance? | Each test passes for the pinned release. | The result matches the applicable requirement revision. |

**Defaults and exceptions**

- Default: the API refuses submission without a verified reference.
- Exception: the API accepts an approved existing reference.
- Fixed: draft save succeeds without evidence.

**Evidence kinds**

- API test manifest (fixture).
- Test run results for draft, receipt, exception and refusal cases.
- Entity references from test output (`entity:RECEIPT-2026-Q1`, `entity:APPROVED-REF-42`).

---

## Design-system kind profile (draft for E40-T05)

**Profile id:** `pneuma-epic40-design-system/0.1.0`

**Kind address:** `kind:design-system/0` (symbolic).

**Scope:** UI patterns and their checked guidance for the reporting obligation. In: pattern versions, rendered guidance and stories. Out: API behaviour.

| Node | Question | O (constraint) | X (adaptation) |
|---|---|---|---|
| 0 Origin | What pattern is being reviewed? | The pattern is declared in the inventory. | The pattern resolves to a durable subject key. |
| 1 Distinction | Which pattern version and guidance revision are checked? | A pattern version is pinned for the snapshot. | The version is the one linked to the API release. |
| 2 Relation | Which requirement revision does the pattern support? | A typed link names the requirement revision. | The link is verified by the pattern catalog. |
| 3 Manifestation | What UI behaviour does the guidance describe? | The guidance text or rendered artifact is pinned. | The behaviour concerns evidence at submission. |
| 4 Variation | How does this version differ from the baseline version? | Both versions are pinned. | The change is in whether evidence is optional or required. |
| 5 Regulation | What fixed requirement must the pattern communicate? | Fixed requirement text demands a verified reference at submission. | The pattern guidance either supports or contradicts it. |
| 6 Coupling | Which rendered artifact or story verifies the guidance? | A story, render or equivalent artifact is declared. | The artifact is checked for the pinned pattern version. |
| 7 Actualisation | Does the checked guidance match the requirement? | The artifact supports the requirement or a correction is observed. | The result is established for the pinned version. |

**Defaults and exceptions**

- Default: pattern guidance must match the fixed requirement at submission.
- Exception: a documented variant with an explicit override is allowed if it still leads to a verified reference.
- Fixed: the requirement revision governs, not the pattern's own older guidance.

---

## Directional mappings

Mappings connect the predicates used in the profiles to a small set of external
terms. They are directional: a narrower term supports a broader classification;
the reverse needs its own evidence. Every direction word is read from the local
term, as the [ontology contract](../../../../docs/contracts/ontology.md) §3.1
fixes: "narrower" means the local term is narrower than the external one. The
register below states the same pairs from the external side, so its
"broader" names the external term's role (corrected 2026-12-12, Epic 41
finding 01, V02).

| Local predicate | Broader external term | Direction | Rationale |
|---|---|---|---|
| `requirement-revision` | `iao:information-content-entity` | narrower | A specific requirement revision is an information content entity. |
| `api-release` | `swo:software` | narrower | A release is a versioned piece of software. |
| `api-release-version` | `swo:software-version` | narrower | A release version is a software version. |
| `test-run` | `iao:information-content-entity` | narrower | A test run report is an information content entity. |
| `document-entity` | `iao:document` | narrower | A receipt or reference document is a document. |
| `pattern-version` | `iao:information-content-entity` | narrower | A pattern version's guidance is an information content entity. |
| `implements-revision` | `swo:is-version-of` | reference only | Relation is app-owned; the external term is cited only for orientation and enters no rule. |

Adopted terms keep their external identifier, version and licence in the
mapping register. Reference-only terms are not baked into rules; they only
orient a reader.

### Mapping register

| Source | Term id | Version | Licence | Local id | Direction | Adopted? |
|---|---|---|---|---|---|---|
| IAO | `iao:0000030` information content entity | 2020-08-24 | CC BY 4.0 | `information-content-entity` | broader | yes |
| IAO | `iao:0000310` document | 2020-08-24 | CC BY 4.0 | `document` | broader | yes |
| SWO | `swo:0000001` software | 1.7 | CC BY 4.0 | `software` | broader | yes |
| SWO | `swo:0000045` software version | 1.7 | CC BY 4.0 | `software-version` | broader | yes |
| SWO | `swo:0000002` software entity | 1.7 | CC BY 4.0 | `software-entity` | broader | reference only |

No external term affects a conclusion of the spike: `spikes/epic40-query.toml`
reads only local predicates, and no IAO or SWO content is pinned in the
repository. The term ids and versions above have not been checked against the
sources. A term that comes to affect a conclusion is pinned as a module under
the [ontology contract](../../../../docs/contracts/ontology.md) §2, and is
traversed only as its §3.2 allows (Epic 41 finding 01, V01).

---

## Rule references

The profiles exercise these Epic 40 contract rules:

- **RULE-40-02**: eight nodes, versioned scope, O/X passes and explicit priorities.
- **RULE-40-03**: shared entity joins use durable identifiers and typed, scoped relations.
- **RULE-40-04**: the requirement-change answer names the applicable revision, checked evidence and rule outcome.
- **RULE-40-05**: the design-system kind reuses shared references and reports its own checked state.
- **RULE-40-06**: offline replay uses pinned profile, vocabulary, mapping, rule and evidence versions.

The next ticket, [E40-T03](../tickets/E40-T03-entity-links.md), turns the durable
identifiers and typed relations into a contract that the walks can use.
