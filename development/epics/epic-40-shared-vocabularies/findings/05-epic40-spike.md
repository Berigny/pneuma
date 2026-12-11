# Epic 40 shared-vocabulary spike

This spike implements the requirement-change query and the design-system kind
using the reference rule engine. It is a concrete, runnable artifact that
covers [E40-T04](../tickets/E40-T04-requirement-query.md),
[E40-T05](../tickets/E40-T05-design-system-kind.md) and
[E40-T06](../tickets/E40-T06-linked-replay.md).

## Run it

From the repository root with Python 3.11 or later:

```sh
python3 -B tools/spike_epic40_query.py
```

The script reads the rule set in `spikes/epic40-query.toml`, runs seven
synthetic snapshots through the engine, checks the expected outcomes and
verifies that every saved derivation replays unchanged.

## Rule set overview

`spikes/epic40-query.toml` declares:

- Checked inventory predicates: requirement revision, API release,
  implementation link, test results, entity classification and pattern version.
- Derived predicates: `applicable_requirement`, `api_linked`, the four
  software-case satisfactions, `software_satisfies`, `obligation_satisfied`,
  and the three design-system conclusions.
- Fixed and default rules that derive the obligation and software conclusions.
- Overturn conditions for the design-system `unknown` default when either
  optional or required guidance is present.

All values are declared as enums so the synthetic identifiers are valid in the
reference engine without bending the kind system.

## Snapshots and expected results

| Snapshot | Obligation | Software | Design-system | Why |
|---|---|---|---|---|
| A baseline | satisfied | not derived | not derived | Baseline revision permits submission without evidence. |
| B revised + old pattern | satisfied | satisfies | review-needed | API meets the revised requirement; old pattern guidance is stale. |
| C revised + corrected pattern | satisfied | satisfies | satisfied | API and corrected pattern both support the requirement. |
| D revised + pattern omitted | satisfied | satisfies | unknown | API evidence is present; pattern evidence is absent from inventory. |
| wrong-version | not satisfied | not satisfies | n/a | Baseline API is not linked to the revised requirement. |
| wrong-entity | not satisfied | not satisfies | n/a | Receipt test names `entity:UNRELATED-RECEIPT`, not a verified receipt. |
| missing-receipt | not satisfied | not satisfies | n/a | Default receipt case has no checked evidence. |

## Controls exercised

- **Wrong version:** `api:reor-api/1.2.0` only implements the baseline revision;
  its tests cannot satisfy the revised requirement.
- **Wrong entity:** `entity:UNRELATED-RECEIPT` shares a display name but is not
  classified as a receipt, so the receipt case fails.
- **Missing support:** omitting the receipt test leaves `software_satisfies`
  unsupported.
- **Missing inventory entry:** snapshot D has no `snapshot_pattern` fact, so the
  design-system kind reports unknown rather than stale or satisfied.

## Replay (E40-T06)

The script serialises each run's derivation to JSON, re-runs the engine with
the same facts and compares the new derivation to the saved one. Every
snapshot reproduces exactly, including the wrong-version, wrong-entity and
missing-evidence cases.

## Relation to the design artifacts

The spike uses the durable identifiers and relation contract from
[04-entity-and-relation-contract.md](04-entity-and-relation-contract.md) and
the kind profiles from [03-kind-profiles.md](03-kind-profiles.md). It shows
that the profiles and contract can be turned into a checked, replayable rule
set.
