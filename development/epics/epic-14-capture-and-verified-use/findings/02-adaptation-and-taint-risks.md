# Finding 02 · Inferred adaptation and injected content are design risks F8 narrows

- **Kind** Fact from the design's risks.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E14-T02 to E14-T05, RULE-14-03 to RULE-14-05 and CLAIM-14-01 to CLAIM-14-03.

## What was checked

- [Design 11](../../../../docs/design.md#11-risks).
- [Design 5](../../../../docs/design.md#5-the-grade): "Returned but unused" and "When a supersession or contradiction stands".
- [Design 7](../../../../docs/design.md#7-recall) on taint, and [foundation 3.3, `pneuma-capture`](../../../../docs/foundation.md#pneuma-capture-f4-thin-f8).

## What was found

| Risk in design 11 | How F8 narrows it |
|---|---|
| Inferred adaptation shows use, not agreement, and unmarked automated prompts can raise grades: hooks cannot always tell them from the person's. | F8.1b records a marked automated prompt with a non-person actor and no adaptation (MVP (l)). An unmarked one stays a risk until per-client signals exist (foundation 11). |
| Regrading can feed itself: a use raises a grade, the grade raises the recall tier, and a higher tier brings more returns. | F8.2 counts only a verified use from a captured, untainted reply, once per citing session. An id alone adds a link item only, and an unused return changes no grade. |
| A model that quotes every hit makes each one used, but adds at most one use per record per session, and its own recall adds nothing. | F8.2 tests that a model's own recall or `get` adds nothing. F8.3 writes model-written records no higher than Thin. |
| Injected content can steer a model's claims and proposals; taint labels and the person's corrections reduce this. | F8.1c taints every reply after an outside read. F8.3 taints a turn that receives a tainted record, and a tainted record's supersession never stands. |

## Consequence

F8 narrows these risks and does not close them. Adaptation stays inferred, and an unmarked automated prompt can still count as the person's until client tests give a signal ([Epic 19](../../epic-19-client-tests/README.md)). The checks here are the ones CI can run with synthetic clients.
