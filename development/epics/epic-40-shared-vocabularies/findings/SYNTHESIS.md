# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Share vocabulary and entities across kinds](01-shared-meaning.md) | Design reading | A profile gives a kind its domain questions and rules. Shared identifiers and versioned mappings let another kind use checked claims about the same entity. |
| [02 · Follow a reporting requirement into code and design](02-reporting-case.md) | Proposed synthetic case | The requirement change supplies baseline and revised expectations for joins, status, adding a kind and offline replay. |
| [03 · Kind profiles and mappings](03-kind-profiles.md) | Designed | Obligation, software and a draft design-system profile with eight nodes, O/X passes, versioned scope and a small external-term mapping register. |
| [04 · Entity and relation contract](04-entity-and-relation-contract.md) | Designed | Durable identifiers, typed relations, join semantics, wrong-entity/wrong-version controls and correction carry-forward. |
| [05 · Epic 40 shared-vocabulary spike](05-epic40-spike.md) | Implemented; revised 2026-12-12 | A runnable reference-engine spike covering the requirement-change query, design-system kind and offline replay. Test results now enter as admitted CI-captured reports, and replay detects altered and erased inputs. |
| [06 · Handoff readiness](06-handoff-readiness.md) | Pre-review, 2026-12-12 | RULE-40-05 is not met and RULE-40-02 and RULE-40-04 are partial until Epic 34 builds kinds and the subject walk. `epic-40-handoff-accepted` should not be recorded yet. |

## Resolution order

1. Specify the competency question and synthetic fixture in [E40-T01](../tickets/E40-T01-reporting-fixture.md).
2. After the Epic 34 handoff, accept the profile and entity contract in [E40-T02](../tickets/E40-T02-kind-profiles.md) and [E40-T03](../tickets/E40-T03-entity-links.md).
3. Derive and explain the impact from the first two kinds in [E40-T04](../tickets/E40-T04-requirement-query.md), then add the design-system kind in [E40-T05](../tickets/E40-T05-design-system-kind.md).
4. Verify exports in [E40-T06](../tickets/E40-T06-linked-replay.md) and review both claims in [E40-T99](../tickets/E40-T99-finalise.md).

## Current status

All engineer tasks (T01–T06) are complete in Hence. `epic-34-handoff-accepted`
was recorded to unblock T02. The implementation is a reference-engine spike in
`tools/spike_epic40_query.py` and `spikes/epic40-query.toml`.

The only remaining ticket is [E40-T99](../tickets/E40-T99-finalise.md), which
is ready for the reviewer. It needs an independent run of the spike from a
fresh checkout, review of both claims, and the Hence reviewer assertions
listed in its verification section.

## Plan verification

On 2026-12-11, Hence 0.7.0 on Linux validated the plan under `--strict`
with 30 missing-source warnings. A scratch copy exercised the root task,
the Epic 34 handoff, all seven task completions and both claim reviews.
Each overturn fact blocked closure until its remediation fact was recorded.
The ticket Results track implementation evidence separately.
