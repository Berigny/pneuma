
# Subject ontology and reasoning

## 1. Purpose

A domain-independent ontology for describing any subject and determining which
descriptions are currently warranted.

- **S1:** Universal foundational description.
- **S2:** Optional second-order description of transformations in S1.
- **Defeasible logic:** Governs support, defeat, priority, assertion status and revision.
- **Constraint and adaptation:** Govern requirements and authorised exceptions within the logic.

This ontology is integrated with the Pneuma design. The record-walk centre halves
previously called *Truth* and *Care* are now named **Constraint** and
**Adaptation**: Constraint is the checked-evidence half (the model's bytes and
verified sources), Adaptation is the person's-later-acts half. In the logic the
same words name two roles: constraint is what a pass requires, and adaptation
is what can give way within it (section 8). The grade's halves are one
instance of each. The subject walk
reuses the same eight kind positions but interprets them through S1/S2 and the
O (constraint) → X (adaptation) passes described here.

Ontological coordinates organise assertions. They confer no truth or evidential
authority. Coordinate assignments are themselves defeasible assertions.

## 2. Subject and Assertion

A **subject** is anything identifiable within a context, including a thing,
state, relationship or action. This implies no shared substance, existence mode
or developmental capacity.

An **assertion** contains:

```text
Assertion = ⟨
  subject,
  predicate,
  context,
  ontological_coordinate,
  evidence_and_provenance
⟩
```

Every assertion receives its status through derivation, not classification.

## 3. S1: Foundational Constitution

| Position | Dimension | Describes |
|---|---|---|
| 0 | **Origin** | Source, identity reference or conditions of identification |
| 1 | **Distinction** | Boundaries, attributes or differentiae within a context |
| 2 | **Relation** | Connections, dependencies, participation or belonging |
| 3 | **Manifestation** | Observable condition, expression, behaviour, instantiation or record |

```text
S1(C) = ⟨Origin, Distinction, Relation, Manifestation⟩
```

S1 is universal as a frame of enquiry, not as a requirement for complete
knowledge. Any position may contain assertions that are unknown, disputed or
defeated. Assertions across positions may support, constrain or defeat one another.

## 4. S2: Transformative Organisation

S2 describes second-order operations upon an S1 configuration:

```text
S1: C at a particular context or time
S2: C₀ → C₁ under specified conditions
```

| Position | Dimension | Higher-order question |
|---|---|---|
| 4 | **Variation** | Which alternative configurations or successor states are available? |
| 5 | **Regulation** | What maintains, constrains, selects or revises transitions? |
| 6 | **Coupling** | How do relations enable, inhibit or co-determine transitions? |
| 7 | **Actualisation** | When does a possible configuration become manifest, stable or repeatable? |

S2 is optional and applies equally to subjects with and without agency or consciousness.
It covers transitions regardless of whether they improve the subject.

The locus of transformation may be:

- **Endogenous:** Produced substantially within the subject.
- **Relational:** Produced through interaction.
- **Exogenous:** Produced principally by external conditions.
- **Mixed:** Produced through combined loci.

SDT is one possible domain interpretation:

- Capacity for new experiences → psychological Variation.
- Self-direction → substantially self-originating Regulation.
- Relatedness → Coupling expressed as connection or belonging.
- Proficiency → Actualisation expressed as competent performance.

These interpretations are not defining dependencies of S2.

A well-formed S2 assertion identifies:

1. The relevant S1 configuration.
2. The transformation or capacity for transformation.
3. Its conditions and locus.
4. Its supporting evidence.
5. Its possible overturn conditions.

## 5. Defeasible Theory

A reasoning state contains:

```text
Theory = ⟨Assertions, FixedRules, DefaultRules, OverturnConditions, Priorities⟩
```

### Fixed rules

```text
A → q
```

If `A` is strictly established, `q` necessarily follows. Fixed rules express
invariants and non-defeasible consequences.

### Default rules

```text
B ⇒ q
```

If `B` holds, `q` ordinarily follows unless an overturn condition applies or
an applicable conflicting rule outranks it.

### Overturn conditions

```text
C ⇝ q
```

An overturn condition blocks or qualifies a conclusion without necessarily establishing
its negation.

### Priorities

```text
r₁ > r₂
```

Rule `r₁` takes precedence over `r₂` where both are applicable and in conflict.

Priorities must be explicit. They must not be silently inferred from authority,
recency, confidence, rhetorical strength or ontological position.

Evidence affects conclusions only through represented assertions, applicability
conditions, rules, overturn conditions and priorities.

## 6. Derivation

To determine an assertion's status:

1. Identify its subject, predicate, context and ontological coordinates.
2. Establish the premises available in the current reasoning state.
3. Find applicable fixed rules, default rules and overturn conditions.
4. Examine derivations for both the claim and its negation.
5. Apply explicit priorities where available.
6. Assign a status and preserve its derivation.

A strict conclusion requires a strict derivation path. A derivation containing
a defeasible step cannot acquire strict status merely because its conclusion is
currently uncontested.

A conflict between fixed rules exposes an inconsistency in the governing
theory. It cannot be concealed by retrospectively treating one rule as defeasible.

## 7. Assertion status

| Status | Meaning |
|---|---|
| **Strictly established** | A valid strict derivation establishes the claim |
| **Defeasibly warranted** | A supporting derivation survives applicable defeat and conflict |
| **Refuted** | The claim's negation is established or defeasibly warranted |
| **Defeated** | Support is blocked without necessarily establishing the negation |
| **Unresolved** | Competing derivations remain without a decisive priority |
| **Unknown** | Neither the claim nor its negation has sufficient support |
| **Not applicable** | The predicate or schema does not apply in this context |

Status is relative to the current assertions, rules, priorities and context.

No closed-world assumption applies:

- Failure to derive a claim does not establish its falsity.
- Absence of evidence is not evidence of absence.
- Absence of a known overturn condition is not independent proof of truth.

## 8. Constraint and adaptation

| Principle | Function within the logic |
|---|---|
| **Constraint** | Sets what a pass requires: checked premises, fixed rules and admissibility checks |
| **Adaptation** | Gives way within those requirements: default rules, exceptions, priorities, recovery and revision |

Within constraint, only a fixed rule's conclusion over checked premises cannot
be defeated within the current governing theory. A requirement admitted
through a default rule holds unless one of its overturn conditions applies.

Adaptation operates through represented default rules, exceptions and
priorities. Authorised adaptation has explicit conditions and an examinable
derivation.

In the record walk's grade, the constraint half is the checked evidence a
centre pass requires: the bytes are the model's and the source is verified.
The evidence rules admit each item through a default rule, because admission
has exceptions (tainted, model-written, already counted), so a constraint item
can be defeated. The adaptation half is the person's later acts, which keep or
use the record. Both halves are one instance of the roles above; neither makes
a grade item a fixed conclusion.

Constraint and adaptation govern the reasoning pass shared by the nodes.

## 9. Revision

New assertions, evidence, overturn conditions, priorities or rules may:

- Support a previously unknown assertion.
- Defeat a previously warranted conclusion.
- Resolve or create an unresolved conflict.
- Establish that a predicate was incorrectly applied.
- Restore a conclusion when a defeating condition no longer applies.
- Expose an inconsistency in the governing theory.

Revision requirements:

- Preserve prior assertions, derivations and statuses.
- Record the reasoning state in which each status held.
- Do not silently overwrite defeated or superseded conclusions.
- Treat changes to fixed rules as revision of the governing theory.
- Recompute affected conclusions without assuming unrelated conclusions change.

## 10. Subject-Type Neutrality

| Subject type | S1 application |
|---|---|
| **Thing** | Source, distinctions, relations and manifestations |
| **State** | Arising conditions, differentiae, dependencies and expression |
| **Relationship** | Origin, identifying conditions, participants and expression |
| **Action** | Initiation, distinguishing features, participants and consequences |

Relationships and actions may themselves be subjects.

Only predicates and domain rules change between subject types. The ontology and
reasoning method remain unchanged.

## 11. Rules of Attribution

1. **Universal frame:** Examine every subject through S1.
2. **Applicability:** Apply S2 and specialised predicates only where applicable.
3. **Evidence:** Give every assertion an identifiable and examinable basis.
4. **Non-attribution:** Never interpret an unpopulated position as zero or false.
5. **Explicit derivation:** Make support, defeat and priority examinable.
6. **Revision:** Keep defeasible conclusions open to challenge and restoration.
7. **No psychological presumption:** Do not infer agency from transformation.
8. **No evaluative hierarchy:** Higher-order description does not mean higher value.

## 12. Governing Proposition

Every subject can be described through Origin, Distinction, Relation and
Manifestation. S2 optionally describes the Variation, Regulation, Coupling and
Actualisation through which that configuration may transform.

Fixed rules establish necessary consequences. Default rules support
provisional conclusions. Overturn conditions can block a conclusion and leave
its opposite open. Explicit priorities resolve conflicts where possible.
Constraint and authorised adaptation govern the reasoning passes.

Every status remains relative to the current reasoning state and open to
recorded revision.

**Design principle:** Describe through a universal frame, transform through
explicit second-order operations, and accept only through an examinable
derivation. Never confuse the unknown with the absent, the defeated with the
false, the unresolved with the refuted, or the higher-order with the superior.

## 13. A subject walk during a turn

The harness establishes what the evidence warrants about the subject of the
turn. When the person asks about a change, it establishes which transition
is warranted, under what conditions and what would overturn it.
Infer a candidate subject and goal from the prompt and cite the prompt for
that interpretation. Cite checked sources for claims about the subject.

Each rest position leads through O (constraint) and X (adaptation). At O,
identify the governing requirements and the checked evidence available. At X,
evaluate a default or exception within those requirements and record the
result. A pass can report missing evidence, an unresolved conflict or no
applicable adaptation. Later nodes can still ask their questions. Each rule
declares what it may consume from the earlier pass.

S1 follows `0 → O → X → 1 → 2 → O → X → 3`. End there for a descriptive
goal. For a goal about a transition, continue through
`4 → O → X → 5 → 6 → O → X → 7`. Reaching node 7 records the status of
actualisation, which can be unknown even when a recommendation is warranted.

The portable evidence object carries the subject, goal, assertions, statuses
and derivation. A later checked observation can change a status without
erasing the earlier derivation. The [subject walk contract](contracts/subject-walk.md)
defines the harness, transition, evidence and replay requirements.


