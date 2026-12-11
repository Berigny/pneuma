# Finding 01 · F8 delivers MVP (p), (l), (q), (s) and (j)

- **Kind** Fact from the plan's MVP table and work list.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E14-T01 to E14-T05, RULE-14-02 to RULE-14-06, CLAIM-14-01 and CLAIM-14-02.

## What was checked

- The MVP checks in [foundation 8.2](../../../../docs/foundation.md#82-mvp-checks).
- Milestone F8 in [foundation 7.1](../../../../docs/foundation.md#71-milestones-and-steps), and steps F8.1a to F8.3 in [foundation-steps.json](../../../../docs/foundation-steps.json).
- The scenarios of [foundation 6.2](../../../../docs/foundation.md#62-later-scenarios).

## What was found

| MVP check | Where F8 shows it |
|---|---|
| (p) Every capture is in the signed log at its grade with no person action | F4.4 shows it on the spine ([E07-T05](../../epic-07-vault-and-spine/tickets/E07-T05-thin-capture.md)). F8.1a adds siblings, display copies, idle-timeout close and lateness ([E14-T01](../tickets/E14-T01-turn-close.md)). |
| (l) Automated prompts are never recorded as human | F8.1b: a non-person actor and no adaptation ([E14-T02](../tickets/E14-T02-adaptation-events.md)). |
| (q) A later next prompt, copy or reuse raises the grade by a lineage event | F3.5b's fold writes the event. F8.1b's acts and F8.2's scenarios show it ([E14-T02](../tickets/E14-T02-adaptation-events.md) and [E14-T04](../tickets/E14-T04-verified-use.md)). |
| (s) A verified quote adds link and constraint items to both records; an id alone a link item only; an unused return changes no grade | F3.3b's V1 and V2 cases, then `quoting-turns` at F8.2 ([E14-T04](../tickets/E14-T04-verified-use.md)). |
| (j) Place corrections leave turns untouched | F3.3a's P cases, then a correction compared byte for byte at F8.3 ([E14-T05](../tickets/E14-T05-model-written-records.md)). |
| (b) and (w), the write side | F8.3 writes supersessions and the taint from received records ([E14-T05](../tickets/E14-T05-model-written-records.md)). The read side and `lineage` are F9, and the recount is F10.2. |

## Consequence

F8 closes five MVP checks and the write sides of two more. Each acceptance names its check, so a ticket Result shows which check it delivers. MVP (m) lists F8.1c among its steps: F8.1c supplies the taint sources, and the brief that (m) tests is F9.2 ([E15-T03](../../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md)).
