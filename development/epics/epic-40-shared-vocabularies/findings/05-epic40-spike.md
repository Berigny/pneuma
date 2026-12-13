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

The script reads the rule set in `spikes/epic40-query.toml`, runs eight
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
| pasted-tests | not satisfied | not satisfies | n/a | The test report was pasted, so it is inferred and admits nothing. |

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

## Test reports, altered inputs and erasure (revised 2026-12-12)

The software kind's test results now enter as CI-captured test-run reports,
admitted under the [ontology contract](../../../../docs/contracts/ontology.md)
§4 and the decision of 2026-12-12 (captured runs only). An eighth snapshot,
`pasted-tests`, carries the same tests as B in a pasted report: it is refused
as `inferred-path`, and neither the software nor the obligation result holds.
The first seven snapshots give the same results as before the change.

Each snapshot's inputs are pinned: its inventory facts by their canonical
hash, and its test report by its output hash and its pinned input. Replay
reads the bundle back from JSON and checks it before running. A changed
inventory fact or a changed report output is `altered-input`, and an erased
report is `unavailable`. Either is reported before any rule runs (RULE-40-06).

## Relation to the design artifacts

The spike uses the durable identifiers and relation contract from
[04-entity-and-relation-contract.md](04-entity-and-relation-contract.md) and
the kind profiles from [03-kind-profiles.md](03-kind-profiles.md). It shows
that the profiles and contract can be turned into a checked, replayable rule
set.

## Profiles as data (E40-T07)

The run reads each kind's profile from its versioned file under
[`fixtures/profiles/`](../fixtures/profiles/), refuses a file whose bytes differ
from the sha256 that `profiles.toml` pins, checks each profile against the rule
set (eight nodes, each entry's rules, each status's atom, each external term),
and reads each kind's result through its profile's statuses. Every snapshot
names the id and sha256 of each profile and of the rule set it was read under,
and replay uses those versions. A synthetic 0.2.0 of the design-system profile,
made in the run, shows a changed profile as a new version: snapshot B replays
under 0.1.0 to `review-needed`, and under 0.2.0 to `contradicts`, naming 0.2.0.
CI's `vectors` job runs the spike through `tools/tests/test_spike_epic40_query.py`.
