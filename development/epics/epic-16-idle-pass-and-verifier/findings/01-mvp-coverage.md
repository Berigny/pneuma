# Finding 01 · F10 delivers MVP (t), (b), (u), (g) and (x)

- **Kind** Fact from the plan's MVP table and work list.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E16-T01 to E16-T03, RULE-16-02 to RULE-16-05, CLAIM-16-01 and CLAIM-16-02.

## What was checked

- The MVP checks in [foundation 8.2](../../../../docs/foundation.md#82-mvp-checks).
- Milestone F10 in [foundation 7.1](../../../../docs/foundation.md#71-milestones-and-steps), and steps F10.1 to F10.3 in [foundation-steps.json](../../../../docs/foundation-steps.json).
- "Idle" and "Verify" in [foundation 5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify).

## What was found

| MVP check | Where F10 shows it |
|---|---|
| (t) An idle-pass re-run writes nothing new | A second run appends nothing ([E16-T01](../tickets/E16-T01-idle-pass.md)). |
| (b) A supersession shows in lineage, demotes its target only while it stands, and its retraction restores it at the next recount | F8.3 writes it and F9.3 shows it in `lineage`. The recount in the idle pass completes it ([E16-T02](../tickets/E16-T02-links-and-relinking.md)). |
| (u) Every regrade and relink is an event | F3.6 for each change of the fold. Each change in an idle-pass run has its event ([E16-T02](../tickets/E16-T02-links-and-relinking.md)). |
| (g) A verifier recomputes every code and grade | The thin verifier at F4.6. Zero findings on every synthetic vault, and one per planted edit ([E16-T03](../tickets/E16-T03-full-verifier.md)). |
| (x) Every regrade, place and refusal event names its rule set and version | F3.4's run stamp and F4.2a's rule-set records. The verifier's check ([E16-T03](../tickets/E16-T03-full-verifier.md)). |

## Consequence

F10 completes five MVP checks. (b) is complete only after the recount of F10.2, since its write side is F8.3 and `lineage` is F9.3. (g) and (x) are the verifier's, so removing a check must lose a planted edit, or the check is not shown to work.
