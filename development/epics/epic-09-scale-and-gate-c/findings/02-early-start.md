# Finding 02 · F6.1 can run beside F5

- **Kind** Fact from the work list and the plan's guards.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E09-T01, E09-T04, RULE-09-02 and CLAIM-09-02.

## What was checked

- The `depends_on` of F6.1 to F6.4 in [foundation-steps.json](../../../../docs/foundation-steps.json).
- The opening paragraph of [foundation 7.1](../../../../docs/foundation.md#71-milestones-and-steps).
- [Foundation 3.2](../../../../docs/foundation.md#32-dependencies-and-guards), and [3.3, `pneuma-similar`](../../../../docs/foundation.md#pneuma-similar-f6).

## What was found

| Step | Needs |
|---|---|
| F6.1 `pneuma-similar` | F3.2 only ([E04-T03](../../epic-04-place-and-match/tickets/E04-T03-match-part-one.md)). Foundation 7.1: "F6.1 can run beside F5". |
| F6.2 generator | F4.7 and F6.1. |
| F6.3 timings and gate C | F6.2 and F5.4, so gate B comes first. |
| F6.4 model comparison spike | F6.1. It runs outside CI and the workspace. |
| `pneuma-scan deps` (F0.4) | No path from a deciding crate to `pneuma-similar`. Floats live only in its adapter module. |

## Consequence

Under whole-epic handoffs, E09-T01 waits for E04-T99, though the work list needs only F3.2. Once Epic 04 is accepted, F6.1 and F6.4 can run while Epic 08 is built; F6.2 and F6.3 wait for Epics 07 and 08. CLAIM-09-02 rests on the `deps` guard, which Epic 01 proved on fixtures, run over the new crate.
