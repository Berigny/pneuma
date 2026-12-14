# Reusing this repository for a design system for AI coding

**Status.** Advice, written on 2026-12-14 in answer to a question from another project: what to take from this repository to build a design system for AI coding that is both strict and flexible. It was revised the same day against the [design-system evidence pilot](spikes/design-system-pagination.md) (`68cd2c0`), which already does much of what it recommends. It changes nothing in pneuma. Where it and [design.md](design.md) disagree, the design wins.

## 1. What the pilot already shows

The pilot checks one component, `CerPagination`, against a package test's keyboard report, with synthetic fixtures. It is the pattern this note recommends, working at small scale:

- **A rule set of its own**, `spikes/design-system-pagination.toml`, under the engine `pneuma-reason/1`. Its default rules decide `satisfied` when both checked viewports (320 and 1440 CSS pixels) pass, and `review-needed` when any checked viewport fails.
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

Epic 40 already has a design-system kind.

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

Where the spec is silent, the agent writes a numbered reading in the contract and lists it in [decisions.md](decisions.md), rather than guessing silently. For a design system this is the release valve for flexibility: a departure is allowed, but it is written down where someone can review it.

### 2.5 Tickets that close only on evidence

A ticket's record block has one claim per acceptance criterion. At close it is pinned at a commit and cites named tests from CI's reports, and `development/tools/plan_walk.py --strict` derives the status, so nothing is marked done by hand ([ticket records](../development/ticket-records.md)). With `--root`, a sibling repository gets the same checking for its own `SNN-TNN` tickets. A component is conformant only when its claims cite passing checks, such as visual, accessibility or token-lint tests.

One gap: CI's jobs run named test files, and none runs `tools/tests/test_design_system_evidence.py` yet. Until a job does, its tests appear in no report, and no record can cite them.

### 2.6 A reference implementation, vectors, and hand mutants

- **Reference and vectors:** a small Python reference generates the test vectors, and the real implementation must match them byte for byte (`tools/ref/`, `spikes/vectors/`, `tools/check_vectors.py`). The pilot's tests already run on the reference engine.
- **Hand mutants:** each change to rule text adds a mutant that a test must kill (`tools/hand_mutants.toml`). For a design system, each strict rule comes with a test proving its check actually catches a violation.

## 3. The memory domain: later, not first

The memory domain would mostly slow the project down at the start. It earns its place only at the pilot's phase 3, which admits captured reports through the ingester and replays the trace from an export.

- **The vault and CER**: the encrypted append-only log, blobs, keys, idempotency and export checks. Until phase 3, pinned reports in git are enough.
- **The lattice, codes and places**: pneuma's way of placing meaning. A design system already has its own structure (tokens, then components, then patterns), and the pilot rightly keeps component names out of the coordinate keyspace.
- **Capture and the secret screen**: these exist because pneuma records chats. A design system records code and design decisions, which git already keeps.

## 4. Ideas from the memory domain to take now, as plain data

1. **Patterns earn their status by use.** Pneuma grades a record from Thin to Established through repeated, verified use, and the accepted growth proposal puts new categories on probation until use justifies them ([proposed-growth.md](proposed-growth.md)). For a design system, a new component or a recurring departure starts provisional and is promoted once it has been used, and has passed its checks, enough times. This keeps the flexible side from sprawling.
2. **Every change is an event that can be reproduced.** Each override or departure is logged with the version of the rules and of the model that made it, so anyone can replay why an agent did something. The pilot does this for evidence already: a result names the build, the viewport and the rule set. A JSONL file in the repository is enough for decisions too.
3. **Similarity proposes, rules confirm.** An agent may find "a past decision like this one", but only a fixed rule or a check can approve using it. That stops the agent from treating precedent as permission (design section 9).

## 5. Use pneuma rather than rebuilding it

Once pneuma's first slice ships with its MCP server ([Epic 24](../development/epics/epic-24-mcp-server/README.md)), the design-system project could connect to pneuma as its memory: past decisions, departures and why each was made. That gives the memory side, and the pilot's phase 3 replay, without building or keeping it.

## 6. Recommendation

1. **Keep the pilot's shape**: strict admission, default rules for the verdict, and a request for a check whenever the evidence is unknown or conflicting.
2. **Add fixed rules** for whatever must never bend.
3. **Run the pilot's tests in a CI job**, so its records can cite them, and keep the plans in the sibling repository checked with `plan_walk.py --root`.
4. **Add the kind profiles as versioned data, and the CI scans.**
5. **Take the three ideas of section 4 as plain files.**
6. **Bring in the vault and the ingester at phase 3, or connect pneuma**, once replay from captured evidence is needed.
