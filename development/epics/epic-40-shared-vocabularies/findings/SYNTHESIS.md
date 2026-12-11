# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Share vocabulary and entities across kinds](01-shared-meaning.md) | Design reading | A profile gives a kind its domain questions and rules. Shared identifiers and versioned mappings let another kind use checked claims about the same entity. |
| [02 · Follow a reporting requirement into code and design](02-reporting-case.md) | Proposed synthetic case | The requirement change supplies baseline and revised expectations for joins, status, adding a kind and offline replay. |

## Resolution order

1. Specify the competency question and synthetic fixture in [E40-T01](../tickets/E40-T01-reporting-fixture.md).
2. After the Epic 34 handoff, specify profiles, mappings and entity links in [E40-T02](../tickets/E40-T02-kind-profiles.md) and [E40-T03](../tickets/E40-T03-entity-links.md).
3. Derive and explain the impact from the first two kinds in [E40-T04](../tickets/E40-T04-requirement-query.md), then add the design-system kind in [E40-T05](../tickets/E40-T05-design-system-kind.md).
4. Verify exports in [E40-T06](../tickets/E40-T06-linked-replay.md) and review both claims in [E40-T99](../tickets/E40-T99-finalise.md).

## Plan verification

On 2026-12-11, Hence 0.7.0 on Linux validated the plan under `--strict`
with 30 missing-source warnings. A scratch copy exercised the root task,
the Epic 34 handoff, all seven task completions and both claim reviews.
Each overturn fact blocked closure until its remediation fact was recorded.
The ticket Results track implementation evidence separately.
