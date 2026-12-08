# Epic 33 · Links, hints and recalibration

**Status** Outline. Starts after acceptance of [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md). Scope to refine before starting.

Add similarity-proposed links in the idle pass, recalibrate decay and counting by replay, and add hints to models only if a test shows models use them. Scope to refine before starting.

**Exit check** Similarity-proposed links are confirmed only by the rule engine, and decay and counting are recalibrated by replay as a new rule version.

**Entry** Accept [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), and assert `epic-29-handoff-accepted` in this plan. E33-T01 and E33-T02 are root tasks inside it and can run side by side. E33-T03 is a stretch task after E33-T99.

**Handoff** Provide similarity-proposed links confirmed only by the links set, the decay windows and counting checks recalibrated by replay as a new rule version, and the ticket Results at the checked revision.

## Demo

Run the idle pass with similarity proposals: every confirmed link names the links set.

1. On a synthetic vault, the idle pass proposes links between similarity neighbours, and its run report lists the pairs and the model version.
2. A pair becomes a link only on a checked fact, such as a verified quote or the person's joint use, and each link is an event naming the links set.
3. A pair proposed by similarity alone stays a proposal and changes no grade.
4. A re-run on the same log, rules and model writes nothing new.

## Reuse from earlier work

| Earlier work | What Epic 33 reuses |
|---|---|
| [E16-T01](../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md) | The idle pass, which already proposes links from shared category paths and joint use. |
| [E16-T02](../epic-16-idle-pass-and-verifier/tickets/E16-T02-links-and-relinking.md) and [E05-T05](../epic-05-rule-sets/tickets/E05-T05-links-set.md) | Links end to end with relinking, and the links set that confirms them. |
| [E28-T02](../epic-28-similarity-runtime/tickets/E28-T02-floor-step-and-index.md) | The similarity index with the chosen model, its floor and its step. |
| [E05-T06](../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md) | The decay windows as a parameters-only rule set, which recalibration replaces with a new version. |
| [E16-T03](../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md) | The full verifier, which replays a rule set on the facts at each seq. |

## Planning artifacts

- [Contract](epic-33.contract.yaml)
- [Hence SPL plan](epic-33-links-hints-and-recalibration.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E33-T01 · Propose links from similarity in the idle pass](tickets/E33-T01-similarity-proposed-links.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E33-T02 · Recalibrate decay and counting by replay](tickets/E33-T02-decay-recalibration.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E33-T99 · Finalise and hand off](tickets/E33-T99-finalise.md) | reviewer | [E33-T01](tickets/E33-T01-similarity-proposed-links.md) and [E33-T02](tickets/E33-T02-decay-recalibration.md) | Outline |

## Stretch

- [E33-T03 · Test and add hints to models](tickets/E33-T03-model-hints.md) runs after [E33-T99](tickets/E33-T99-finalise.md), once the owner selects it and a reviewer asserts `stretch-model-hints-selected`. Hints ship only if its test shows models use them, and they are never a gate.
