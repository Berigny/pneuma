# Subject walks

This contract specifies the trace for reasoning about the subject of a turn.
The ontology is front-loaded from Phase 3: the walk is integrated with the
existing rule engine and record walk now rather than deferred. [Design §4](../design.md#subject-walks) governs the walk, [design §9](../design.md#9-how-decisions-are-made-the-rule-engine) governs reasoning and replay, and the [proposal](../proposed.md) describes the themes.

The record-walk centre halves previously called *Truth* and *Care* are now
**Constraint** and **Adaptation** in the design. The subject walk's O
(constraint) and X (adaptation) passes use the same names: O records the
checked requirements and premises, X records the evaluation of a default or
exception within those requirements. These are the roles the
[decision of 2026-12-12](../decisions.md) gives the words: constraint is what a
pass requires, and adaptation is what can give way within it. Only a fixed
rule's conclusion over checked premises is beyond defeat; a requirement
admitted through a default rule, like a grade's constraint item, is not.

## 1. Input and scope

During the turn the harness proposes a subject, a context, a goal and typed
assertions, with source references. The prompt reference supports the recorded
interpretation of the request. Checked evidence about the subject comes from
admitted sources, with any quote or tool evidence checked by plain code.
Tool evidence is a captured report of a run the person or CI started, with the
tool's version and the hashes of its pinned inputs and output (design §9,
"Tool reports"). A report a model ran, wrote or pasted is inferred.
External ontology modules, mappings and reports follow the
[ontology contract](ontology.md).
Similarity may suggest a source. A model proposal, including a proposed
coordinate, retains its inferred provenance. An assertion about the world
requires checked support to be established or warranted.

Scope the subject to a stable, app-owned key anchored to the originating turn.
Link revisions of that subject explicitly. Equal display names alone give no
identity across turns or contexts. The subject key, context and predicate
arguments identify the claim. Positive and opposing claims have explicit,
matching conflict keys. Coordinates describe where the assertion is examined
and carry no evidential weight. A coordinate can itself be claimed and revised.
An unavailable kind leaves the trace pending until a valid open kind can be
addressed. Capture and the reply can complete independently.

## 2. Transitions and passes

| Path | Sequence | Condition |
|---|---|---|
| Foundational | 0 Origin → O → X → 1 Distinction → 2 Relation → O → X → 3 Manifestation | Every valid subject walk |
| Transformative | 4 Variation → O → X → 5 Regulation → 6 Coupling → O → X → 7 Actualisation | Enter from node 3 when the goal is about a transition and the frame applies |

O records applicable requirements, checked premises and gaps. X records the
result of evaluating a default or exception within those requirements. If
there is no applicable default or exception, record that outcome. An open
claim does not prevent the next question from being asked. An S2 assertion
identifies its S1 configuration, the possible transformation, its conditions
and locus, evidence references and what can overturn it. Actualisation
requires observed adoption or operation as specified by the claim.

A pass map beside the rule set names, for each pass (0 to 1, 2 to 3, 4 to 5
and 6 to 7), the rules and overturn conditions that serve it and the
predicates it reads that are neither checked facts nor its own conclusions:
an earlier pass's conclusions and inferred facts such as the proposal. The
map is the app's data, not rule text, so the rule set's id and hash do not
depend on it. Plain code checks it before a walk: each rule and overturn
condition is in one pass, an overturn condition is in its target's pass, and
a rule that reads an undeclared predicate from an earlier pass, or any
predicate from a later pass, is refused with its id. Each pass's O and X are
then derived from the run, the map and the facts at the sequence, never
written by hand. O lists the checked premises present, the fixed-rule
conclusions held and each gap, named by "why not" as a rule's missing body
atoms, with room for admitted outside tools' reports. X lists each default
rule with a candidate, its fate, the overturn condition or outranking rule
involved and the resulting status, or records no applicable adaptation.
The Python reference is `tools/ref/passes.py`.

The transition checker uses an ordered trace and the resolved kind address.
Record positions and O/X markers in that trace. Any exported coordinate code
uses coordinate/0 decimal strings. Subject trace steps do not enter the
record's placement product. The two walks have independent transition rules.

## 3. Derivation and carry-forward

A later factual premise consumes a held earlier conclusion in the relevant
subject and context. A rule may require support from fixed rules and checked
premises throughout the derivation. Following a default with a fixed rule
preserves the underlying default support. A rule can also explicitly inspect
the status of a registered claim, for example to request a check for an
unknown or unresolved point. Compute that status from a completed earlier
stage. A status of this kind gives no support for the claim or its opposite.
The rule engine `pneuma-reason/1` reads it with the built-ins
`unknown:<predicate>` and `unresolved:<predicate>`, in a rule whose head is a
request for a check ([reason contract](reason.md), section 4.4, readings 68
to 72). Use the existing engine's acyclic stages. Revisit an earlier claim by deriving
a new snapshot.

The trace classifies each applicable claim using the first matching condition
below.

1. A held claim is **strictly established** when at least one complete
   derivation uses only checked premises and fixed rules. Otherwise a held
   claim with checked support is **defeasibly warranted**.
2. A held opposite makes the claim **refuted**. Declare the opposing assertion
   and its conflict explicitly.
3. A material conflict left undecided is **unresolved**.
4. Applicable support blocked by an overturn condition, with no held
   opposite, is **defeated**.
5. Insufficient support on either side is **unknown**.

Record **not applicable** only when the scope or schema check establishes
inapplicability. A fixed-rule conflict fails the run with its traceable error.
An overturned candidate alone cannot establish the opposite. Overturn
conditions must satisfy the engine's checked-input restrictions.

## 4. Portable evidence and revision

The app schema carries the trace version, turn and prompt references, subject
key and context, goal, resolved kind address, ordered positions and passes,
and assertions with statuses, evidence references and derivation references.
Each run records the fact-log sequence, engine and rule-set versions and
hashes, and the harness model version for any consumed proposal. Save the
proposal itself as a versioned input before evaluating it. Offline replay
uses that input, the rule set and the facts available at the named sequence.
Deduplicate retries on the same saved input, versions and fact-log snapshot.

Recompute affected conclusions when evidence changes. Link to the prior
trace, keeping its claims and statuses as of its original sequence. Apply the
vault's erasure handling to the proposal, evidence and derived views. Seal
sensitive payloads and keep source text out of clear trace metadata. A verifier
reports when erasure has made a referenced input unavailable.

## 5. Conformance

The [synthetic spike](../spikes/subject-walk.md) exercises S1 completion, S2 with a
warranted recommendation and later defeat without refutation. Implementation
conformance includes deterministic, offline export replay of both snapshots,
idempotence, a check for unresolved conflicts and fixed-only support, failed
verification on tampering, unavailable erased inputs, and a regression for
the placement query “exactly at”.
