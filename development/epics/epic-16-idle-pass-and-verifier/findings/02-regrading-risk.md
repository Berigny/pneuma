# Finding 02 · Regrading can feed itself unless only verified use counts

- **Kind** Fact from the design's grade rules and risks.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E16-T01, E16-T02, RULE-16-02, RULE-16-03 and CLAIM-16-01.

## What was checked

- [Design 5](../../../../docs/design.md#5-the-grade): "Change over time", the idle pass, "Reproducible" and "Budgets and safety".
- [Design 11](../../../../docs/design.md#11-risks).
- Risk 2 in [foundation 7.3](../../../../docs/foundation.md#73-risk-register), and [foundation 3.3, `pneuma-idle`](../../../../docs/foundation.md#pneuma-idle-f10).

## What was found

| Source | What it says |
|---|---|
| Design 11 | Regrading can feed itself: a use raises a grade, the grade raises the recall tier, and a higher tier brings more returns. Only a verified use from a captured, untainted reply counts, once per citing session. |
| Design 5, the idle pass | It never counts a model-written record's citation toward the cited record, or a tainted record as evidence, and never deletes content. |
| Design 5, "Reproducible" | On the same log seq, rule version, similarity model version and period, the idle pass writes the same events, and a re-run writes nothing new. |
| Design 5, "Budgets and safety" | Budgets and the batch size are settings, never rule inputs: they decide where a run stops, never what an event says. |
| Risk 2, foundation 7.3 | Grades do not replay: a written grade differs from a recomputed one, decay depends on when a pass ran, or a re-run writes new events. Retired in F3.5a, F3.5b and F3.6. |

## Consequence

F10 puts these rules in the pass itself. The pass recounts from the log, where only verified uses add items, and an unused return, a similarity score or a tainted record adds none. A re-run that writes nothing (MVP (t)) and a resume equal to one run, for every k, show that budgets decide only where a run stops. The verifier then replays each run ([E16-T03](../tickets/E16-T03-full-verifier.md)).
