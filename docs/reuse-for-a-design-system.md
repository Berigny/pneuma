# Reusing this repository for a design system for AI coding

The original advice dates from 2026-12-14. Sections 1 to 4 describe the historical pilot at `68cd2c0` and options considered then. The component project now owns the pilot, its fixtures and CI. Sections 5 and 6 describe the boundary as of 2026-12-18. [The design](design.md) governs this app.

## 1. What the pilot already shows

The pilot checks one component, `CerPagination`, against a package test's keyboard report, with synthetic fixtures. It is the pattern this note recommends, working at small scale:

- **A rule set of its own**, `design-system-pagination.toml` beside the pilot tests in the sibling repository, under `pneuma-reason/1`. Its default rules decide `satisfied` when both checked viewports (320 and 1440 CSS pixels) pass, and `review-needed` when any checked viewport fails. Conflicting conclusions remain unresolved.
- **A request for a check, never a guess.** When the evidence is missing, partial, for another build or for another version, the status is unknown, and the rule set requests a check. When checked observations conflict, the status is unresolved and it requests a check too. These requests use the status built-ins that [E34-T10](../development/epics/epic-34-kinds/tickets/E34-T10-status-built-ins.md) added, which give no support to either side.
- **Strict admission.** A pasted report, a report whose build is not independently pinned and a report whose output hash does not match are all refused before any rule runs ([ontology contract, 4.1](contracts/ontology.md#41-admission)).
- **An exact build identity.** A tested build is the component name, the package version and the sha256 of the package bytes, and each observation names its viewport. Component names stay out of the coordinate keyspace.
- **Sibling repositories.** `plan_walk.py` now takes `--root`, so a sibling repository can keep its plans under `spikes/spike-NN-*/`, name its tickets `SNN-TNN` and check its own records with pneuma's rule engine ([ticket records](../development/ticket-records.md)).

## 2. What to take

### 2.1 Strict admission, fixed rules and default rules

The strict part sits in two places, and the pilot so far uses only the first.

- **Admission is strict**: it decides what counts as evidence at all, as in section 1.
- **Fixed rules are strict too**: accessibility floors, the tokens and APIs that are allowed. Nothing outranks them.
- **Default rules are the flexible part**, such as "use the standard spacing scale unless…". Each names the overturn condition that may lift it, so an agent departs from a default only by meeting a condition that is written down.
- **The checker refuses misuse before anything runs**, such as a status read in a rule that concludes something other than a request for a check.

The pilot's rule set has only default rules. A fixed rule is the natural next step for anything that must never bend, such as a minimum contrast. Where to look: `crates/pneuma-rules`, `tools/ref/reason.py` and the "why" and "why not" explanations a reviewer or an agent can read ([contracts/reason.md](contracts/reason.md)).

### 2.2 Design-system profiles as versioned data

Epic 40 models a design-system kind in its integration spike. The opened kind is tracked in E40-T09.

- **Profiles as data** ([E40-T07](../development/epics/epic-40-shared-vocabularies/tickets/E40-T07-profile-data.md)): each kind's profile is a TOML file, pinned by sha256, holding its fixed requirements and its defaults. Every result names the profile version it was read under, so an old result still replays under its old version.
- **Missing entries** ([E40-T08](../development/epics/epic-40-shared-vocabularies/tickets/E40-T08-missing-entry.md)): when guidance for a pattern is not found, the result says "unknown, looked here, at this point", never "no rule". AI agents tend to read silence as permission, and this stops it. The pilot's requests for a check are the same idea at run time.
- **Opening the kind**: the pilot's phase 3 waits on [E40-T09](../development/epics/epic-40-shared-vocabularies/tickets/E40-T09-open-design-kind.md), which runs the design-system kind through the kind process with its eight nodes.

### 2.3 Guardrails as CI scans

`pneuma-scan` holds cheap, mechanical checks that an agent cannot argue its way past:

- **leak**: forbidden words and terms.
- **deps** and **purity**: which crate may depend on which, and what pure code may touch.
- **deletes**: a removal needs an explicit marker.
- **commits**: checks commit messages.

The design-system version would scan for hard-coded colours or spacing, imports of forbidden components, and tokens used outside their layer. See [contracts/scan.md](contracts/scan.md).

### 2.4 Contracts with numbered readings, and a decisions log

Where the spec is silent, write a proposed reading in the contract and log the decision when the responsible reviewer resolves it. For a design system, record the rule version, the approved scope and the evidence for any departure from a default. A change to a fixed requirement goes through a revision of the standard. See [decisions.md](decisions.md).

### 2.5 Tickets that close only on evidence

A ticket's record block has one claim per acceptance criterion. At close it is pinned at a commit and cites named tests from CI's reports, and `development/tools/plan_walk.py --strict` derives the status ([ticket records](../development/ticket-records.md)). With `--root`, a sibling repository gets the same checking for its own `SNN-TNN` tickets. The Level 3 design-system audit can use reviewed observations linked to exact revisions. Later automated conformance can cite passing checks for the properties those tests actually cover.

The design-system repository's `component_evidence` job runs the moved synthetic admission and keyboard rule tests and keeps `test-report-component_evidence`. A record can cite a named test from the hosted report after verifying its run and exact commit.

### 2.6 A reference implementation, vectors, and hand mutants

- **Reference and vectors:** a small Python reference generates the test vectors, and the real implementation must match them byte for byte (`tools/ref/`, `spikes/vectors/`, `tools/check_vectors.py`). The pilot's tests already run on the reference engine.
- **Hand mutants:** each change to rule text adds a mutant that a test must kill (`tools/hand_mutants.toml`). For a design system, each strict rule comes with a test proving its check actually catches a violation.

## 3. The memory domain: later, not first

The memory domain would mostly slow the project down at the start. It earns its place only at the pilot's phase 3, which admits captured reports through the ingester and replays the trace from an export.

- **The vault and CER**: the encrypted append-only log, blobs, keys, idempotency and export checks. Until phase 3, pinned reports in git are enough.
- **The lattice, codes and places**: pneuma's way of placing meaning. A design system already has its own structure (tokens, then components, then patterns), and the pilot rightly keeps component names out of the coordinate keyspace.
- **Capture and the secret screen**: these exist because pneuma records chats. A design system records code and design decisions, which git already keeps.

## 4. Ideas from the memory domain to take now, as plain data

1. **Patterns earn their status by use.** Pneuma grades a record from Thin to Established through repeated, verified use. In a design system, keep a new component or recurring departure provisional until a reviewer examines its checked use and approves a revision. See [proposed-growth.md](proposed-growth.md).
2. **Every change is an event that can be reproduced.** Record the handoff or departure with its evidence, rule version, scope and rationale. Record the deciding person or capture process, and the model version when used for a recorded result. The pilot already ties its evidence to the build, viewport and rule set. A JSONL file in the repository can store the decisions.
3. **Similarity proposes, rules confirm.** A past decision can suggest what to check. Applying it requires an applicable rule and evidence that its conditions hold for this subject. A reviewer decides a new interpretation or exception within their authority. See [design section 9](design.md#9-how-decisions-are-made-the-rule-engine).

## 5. What each project owns

The design system serves its rules, tokens, approvals and implementation checks through its own tools. Its handover identifies a release, a subject, a build, applicable rules and the evidence behind a result. A check for one release cannot establish coverage for a different release. Reproducing an unknown result still leaves a question open.

Pneuma can help an agent locate the earlier discussion. The [desktop trial](spikes/mcp-thin.md#windows-desktop-trial) rechecks a local reference without copying text. A record's grade describes its evidence as memory. It cannot authorize a departure or verify an implementation. Neither project requires the other's runtime.

## 6. How an agent should proceed

1. Recheck any local handover before searching. Use earlier decisions to identify questions.
2. Resolve the current project revision, package, subject, scope and policy from the producing project. Check for supersession, missing evidence and conflicts there.
3. Apply its rules to the current evidence. Preserve unknown or unresolved outcomes and name the missing check. Keep approvals, implementation results and departures separate.
4. Test the change. Keep the result, inputs and independent replay instructions in the producing project. Share only local memory references within their own scope.
5. For a future integration test, use synthetic profiles and missing-entry cases from [Epic 40](../development/epics/epic-40-shared-vocabularies/README.md). The formal kind still depends on Epic 34. Keep the component tests and the release material in the component project.
