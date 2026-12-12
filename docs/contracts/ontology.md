# External ontology modules: contract

This contract fixes how external ontologies take part in subject walks. They take part as pinned modules, curated mapping sets and the admitted reports of tools that run outside the app. External ontologies stay native. Their tools reason over them and validate against them in the person's project or CI. The app admits their reports as checked facts at O and keeps defaults, exceptions and outranking at X. S1 and S2 stay the frame of inquiry, not a rival class hierarchy. It implements design §9 ("Tool reports"), the [subject walk contract](subject-walk.md) §1 and [Epic 41 finding 01](../../development/epics/epic-41-external-ontologies/findings/01-federation-review.md). No crate is built on it yet. The rule engine runs the rule text it generates. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design §3 ("Words are never primes"), §9 ("Inference proposes, determinism confirms" and "Tool reports"); `docs/decisions.md`, 2026-12-12 ("Outside tools' reports: captured runs only" and "Constraint and adaptation: two roles, one name"); [proposed.md](../proposed.md) §§1, 5 and 7; Epic 40 findings [01](../../development/epics/epic-40-shared-vocabularies/findings/01-shared-meaning.md), [03](../../development/epics/epic-40-shared-vocabularies/findings/03-kind-profiles.md) and [04](../../development/epics/epic-40-shared-vocabularies/findings/04-entity-and-relation-contract.md). SSSOM's mapping predicates and the SEMAPV justification terms are cited for orientation; no file of either is used.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_ontology_vectors.py` | The generator, over `tools/ref/ontology.py` and `tools/ref/reason.py`. Before writing, it asserts every case's outcome, that each generated rule set loads and passes the rule checker with no lint, and that no generated rule text holds a mapping's confidence. |
| `tools/ref/ontology.py` | The reference: traversal of a mapping row, the rule text a mapping set adds, report admission and projection checks. |
| `spikes/vectors/ontology/mappings.json` | N cases: mapping rows, a query and fact snapshots; the traversal verdicts, the generated rule text and what each snapshot holds. |
| `spikes/vectors/ontology/reports.json` | H cases: reports and their admission context; the admitted facts, missing entries and inapplicable classes, or a refusal code, and for some cases a rule set run over the admitted facts. |
| `spikes/vectors/ontology/projections.json` | J cases: node projections and their checks. |
| `crates/pneuma-rules/tests/ontology.rs` | Loads every generated rule set in these files, checks it with `pneuma_rules::check`, runs each snapshot and compares what is held. |

Every seq, hash and node in these files is a JSON string.

## 1. Boundaries

### 1.1 Rules

- The app runs no outside tool and opens no network connection (design §9; MVP check (f)). Reasoners, validators and module extraction run outside it.
- The app never fetches a module, a mapping set or a report. Each arrives as bytes through a capture path or an import, and is pinned by its SHA-256.
- Replay verifies pinned bytes and reruns rules. Rerunning a tool is a separate, optional check that the verifier never needs.

### 1.2 Tests

None in vectors: these are properties of the app, checked by the `no-network` job and the purity checks for crates built on this contract.

## 2. Modules

A **module** is a slice of an external ontology, extracted outside the app. It carries: `module` (an app-owned id), `source_iri`, `version_iri`, `licence`, `sha256` of its bytes, and `extraction` (`tool`, `version`, `method`). A module's terms get term ids in their own keyspace and never a lattice prime or code (design §3). Its licence is checked before it is put in an export.

## 3. Mapping sets

### 3.1 Rows

A **mapping set** is a pinned table in a subset of SSSOM. Each row has:

- `key`: an app-owned name, the mapping's own assertion key, which can be curated, reviewed, disputed and retracted.
- `local`: the rule-engine predicate of the local term, read first. The direction words below are always read from the local term.
- `predicate`: `exact`, `narrower` (local is narrower than external), `broader` (local is broader than external) or `related`. Any other value is refused with `bad-mapping`.
- `external`: the external term's id, and `external_name`, the rule-engine predicate a projection gives it.
- `module`: the module the external term comes from.
- `justification`: a SEMAPV term. Only `semapv:ManualMappingCuration` is curated.
- `reviewed`: `yes` or `no`.
- `loss`: the constructs a projection through this row drops, such as `existential-restriction` or `participation-node`.
- `confidence`: text, never read.

### 3.2 Traversal

A query asks to traverse rows in one direction, `local-to-external` or `external-to-local`, with a module in force and the constructs it requires. Each row gets the first matching verdict:

1. Its module is not the one in force: no rule, `other-module-version`.
2. Its justification is not curated: no rule, `not-curated`. Similarity is never evidence (AGENTS.md), so lexical, similarity and unspecified matches only propose.
3. It is `related`: no rule, `related-match`.
4. The direction is against the predicate: no rule, `against-direction`. An `exact` row goes both ways. A `narrower` row goes only `local-to-external`, and a `broader` row only `external-to-local`.
5. Its `loss` holds a construct the query requires: no rule, `projection-loss`.
6. `reviewed` is `yes`: a **fixed** rule, `reviewed`. Its body is the source predicate and `mapping_reviewed(key)`.
7. Otherwise a **default** rule, `curated-unreviewed`. Its body is the source predicate and `mapping_curated(key)`. An overturn condition reads `mapping_disputed(key)`.

Subsumption is sound in its own direction, so a reviewed row gives a fixed conclusion. What can be defeated is the mapping: a dispute overturns an unreviewed row's default. A reviewed row whose `mapping_reviewed` fact is no longer present, because it was retracted or its module was replaced, supports nothing, and the support returns when the fact does.

### 3.3 Tests

- **T-N.** Each N case's verdicts, generated rule text, lints (none) and held atoms per snapshot, in Python and in `crates/pneuma-rules/tests/ontology.rs`.

## 4. Reports and admission

### 4.1 Admission

A **report** carries `tool`, `tool_version`, `kind` (`entailment`, `test-run`, `conformance`, `consistency` or `coherence`), `path` (how it reached the log), `inputs` (the SHA-256s of its pinned inputs), `output_sha256` and `output`. It is admitted, in this order, unless:

1. its `path` is `model` or `paste`: `inferred-path`. Only `hook-capture` and `ci-capture` are paths a model cannot write ([decision of 2026-12-12](../decisions.md));
2. an input is not pinned: `input-not-pinned`;
3. the SHA-256 of its output's canonical text is not `output_sha256`: `output-hash-mismatch`;
4. its tool at that version is withdrawn: `tool-withdrawn`;
5. an earlier report from the same tool and version on the same inputs has a different output: `report-disagrees`;
6. it is a consistency report that finds the module inconsistent: `module-inconsistent`. The module is refused, and its facts never reach a rule run as conflicting fixed facts.

### 4.2 What an admitted report yields

- **Entailment.** Each entailed `[predicate, entity]` is a checked fact. A profile's fixed rules consume it at O.
- **Test run.** Each passed case, written as an atom, is a checked fact. Epic 40's software kind takes its test results this way.
- **Conformance (SHACL).** A result on a value that is present (`datatype`, `in`, `pattern`, `max-count`) yields the checked fact `shape_violation(focus)`, which an overturn condition may read. A result on absence (`min-count`) yields a **missing entry**: focus, path, the declared inventory and the read seq. It is never a fact, never refutes and never overturns.
- **Coherence.** Each unsatisfiable class is listed. A claim that uses one is **not applicable** (subject walk contract §3).
- **Consistency.** A consistent result yields nothing more.

### 4.3 Tests

- **T-H.** Each H case's admission outcome, and where it carries a rule set, the held atoms per snapshot in Python and Rust.

## 5. Projections

A kind profile maps rule-engine predicates to **node positions** `"0"` to `"7"` within its kind, per competency question. A node outside them, such as a prime or a lattice code, is refused with `bad-node`. Placing an assertion at a node is a claim that can be revised. A projection never enters a rule, so moving an assertion to another node changes no status.

- **T-J.** Each J case's check, and that its held atoms are the same under both projections.

## 6. Replay and export

Export pins each module's bytes and SHA-256, its source and version IRIs and licence, its extraction tool, version and method, each mapping set's SHA-256, and each report with its tool, version, input hashes and output hash. Replay verifies them and reruns the rules with no tool and no network. A changed case fact and a revised module or mapping set then show as different changed hashes.

## Cases

| Case | Input | Expected |
|---|---|---|
| N1 | Exact, reviewed, local to external | Fixed rule; the external predicate holds |
| N2 | Exact, reviewed, external to local | Fixed rule; the local predicate holds |
| N3 | Narrower, reviewed, local to external | Fixed rule; holds |
| N4 | Narrower, external to local | No rule, against-direction; nothing holds |
| N5 | Broader, reviewed, external to local | Fixed rule; holds |
| N6 | Related, reviewed | No rule, related-match |
| N7 | Exact, lexical matching | No rule, not-curated |
| N8 | Exact, similarity matching with a confidence | No rule, not-curated; no rule text holds the confidence |
| N9 | Exact, curated, unreviewed, then disputed | Default rule; held, then overturned |
| N10 | Exact, reviewed, retracted then restored | Held, not held, held again |
| N11 | Row of an earlier module version | No rule, other-module-version |
| N12 | Row with a declared loss, queried with and without the lost construct | No rule, projection-loss; then a fixed rule |
| N13 | Unknown mapping predicate | bad-mapping |

| Case | Input | Expected |
|---|---|---|
| H1 | Hook-captured entailment report, pinned inputs | Admitted; a profile fixed rule holds over its facts |
| H2 | Report by a model, and one pasted | inferred-path |
| H3 | Report with an unpinned input | input-not-pinned |
| H4 | Report whose output hash differs | output-hash-mismatch |
| H5 | Report from a withdrawn tool version | tool-withdrawn |
| H6 | Report that disagrees with an earlier one on the same inputs | report-disagrees |
| H7 | SHACL value violation | shape_violation fact; the default it bears on is overturned |
| H8 | SHACL min-count violation | A scoped missing entry; no fact; the default still holds |
| H9 | Consistency report finding the module inconsistent | module-inconsistent |
| H10 | Coherence report with an unsatisfiable class | Admitted; claims using the class are not applicable |
| H11 | CI-captured test-run report | Admitted; each passed case is a checked fact |

| Case | Input | Expected |
|---|---|---|
| J1 | A projection, then the same assertion moved to another node | Valid; held atoms unchanged |
| J2 | A node that is a prime, and one that is a lattice code | bad-node |

## Claims

None. The design quotes no number for this part.

## Conformance

`tools/make_ontology_vectors.py --check` covers every case id above. `crates/pneuma-rules/tests/ontology.rs` runs every generated rule set in Rust. The error codes are `tools/ref/ontology.py`'s `ERRORS`; the crate that implements admission takes them as its enum's `ALL`, in this order.
