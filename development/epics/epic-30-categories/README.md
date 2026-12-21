# Epic 30 · Categories and reasoned rules

The [roadmap](../../roadmap.md) also requires [E46-T99](../epic-46-category-experiments/tickets/E46-T99-finalise.md). Accept the reviewed Result and record `epic-46-handoff-accepted` before the first task.

Add model-proposed pairs and trios as category claims with budgets, and the eligibility, distinctness suggestion and reasoned-rule sets. Scope to refine before starting.

**Exit check** Category claims, budgets and the eligibility, distinctness and reasoned-rule sets pass their cases, and calibrated distinctness bands are recorded.

**Entry** In addition to [E46-T99](../epic-46-category-experiments/tickets/E46-T99-finalise.md), accept [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), and assert `epic-29-handoff-accepted` in this plan. E30-T01 is the root task inside it. E30-T03 follows E30-T02. E30-T05 and E30-T06 follow E30-T02; the owner accepted [proposed growth](../../../docs/proposed-growth.md) into design 8 on 2026-12-13, and `growth-proposal-approved` is asserted. E30-T04 follows E30-T05.

**Handoff** Provide the category claims and their tools, the eligibility, distinctness suggestion and reasoned-rule sets with their cases, `Open` built from logged decisions, rule sets loaded from the vault, the calibrated bands as a new rule version, and the ticket Results at the checked revision to Epic 34. Continue with [Epic 34](../epic-34-kinds/README.md) after review.

## Demo

Propose a category, run the distinctness test, and pick an outcome as the person.

1. On a synthetic vault where a closed pair is eligible, a model calls `open_category` with a definition, a scope, aliases and evidence. The proposal is pending and claims no position.
2. The app runs the distinctness test and shows every band that holds, with the candidate's definition beside each sibling's and the parent's.
3. The person picks one of the four outcomes in the app. The decision is logged as a reasoned rule with its overturn condition.
4. A second proposal on the same day is refused, and `why_not` lists `budget`.

## Reuse from earlier work

| Earlier work | What Epic 30 reuses |
|---|---|
| [E04-T01](../epic-04-place-and-match/tickets/E04-T01-place-crate.md) | `Open` as an input of the place API, which shipped calls pass as `Open::none()`. |
| [E04-T02](../epic-04-place-and-match/tickets/E04-T02-overlap-bands.md) | The overlap bands as whole-count facts with vectors, which the distinctness suggestion reads. |
| [E02-T03](../epic-02-rule-engine/tickets/E02-T03-rules-loader-and-checker.md) | The loader, checker, canonical hash and removal seam that every new set must pass. |
| [E05-T06](../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md) | The six shipped sets and their cases, the pattern the new sets follow. |
| [E07-T02](../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md) | Rule-set records written when a vault is made or opened, which E30-T03 loads back. |
| [E16-T01](../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md) and [E27-T02](../epic-27-viewer/tickets/E27-T02-map-and-places.md) | The idle pass that keeps the uncovered counts current, and the map that shows them. |

## Planning artifacts

- [Contract](epic-30.contract.yaml)
- [Hence SPL plan](epic-30-categories.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E30-T01 · Add category claims and their tools](tickets/E30-T01-category-claims.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) and [E46-T99](../epic-46-category-experiments/tickets/E46-T99-finalise.md) | Outline |
| [E30-T02 · Write the eligibility, distinctness and reasoned-rule sets](tickets/E30-T02-category-rule-sets.md) | engineer | [E30-T01](tickets/E30-T01-category-claims.md) | Outline |
| [E30-T03 · Build Open from logged decisions and load sets from the vault](tickets/E30-T03-logged-open-and-loaded-sets.md) | engineer | [E30-T02](tickets/E30-T02-category-rule-sets.md) | Outline |
| [E30-T04 · Calibrate the distinctness bands](tickets/E30-T04-distinctness-calibration.md) | engineer | [E30-T02](tickets/E30-T02-category-rule-sets.md) and [E30-T05](tickets/E30-T05-probation.md) | Outline |
| [E30-T05 · Open distinct categories on probation and keep them by use](tickets/E30-T05-probation.md) | engineer | [E30-T02](tickets/E30-T02-category-rule-sets.md) | Outline |
| [E30-T06 · Propose candidates from a record tree in the idle pass](tickets/E30-T06-record-tree.md) | engineer | [E30-T02](tickets/E30-T02-category-rule-sets.md) | Outline |
| [E30-T99 · Finalise and hand off](tickets/E30-T99-finalise.md) | reviewer | [E30-T03](tickets/E30-T03-logged-open-and-loaded-sets.md), [E30-T04](tickets/E30-T04-distinctness-calibration.md), [E30-T05](tickets/E30-T05-probation.md) and [E30-T06](tickets/E30-T06-record-tree.md) | Outline |

Epic 34 adds kinds on top of these sets. RULE-30-03 keeps the budgets of design 8 until the owner decides design 12 item 10.
