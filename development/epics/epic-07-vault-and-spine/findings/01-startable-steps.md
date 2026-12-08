# Finding 01 · F4.1 and F4.3 have their prerequisites met now

- **Kind** Fact from the work list and git.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`, and the F3 work past it.
- **Bears on** E07-T01, E07-T04 and the entry of every other E07 ticket.

## What was checked

- The `depends_on` of F4.1 to F4.7 in [foundation-steps.json](../../../../docs/foundation-steps.json).
- The opening paragraph of [foundation 7.1](../../../../docs/foundation.md#71-milestones-and-steps).
- `git log` to `665f331` and past it, for F3.4, F3.2 and F3.6.
- [backfill.md](../../../backfill.md), "Epic 07".

## What was found

| Step | Needs, and their state when checked |
|---|---|
| F4.1 vault core | F2.2 ([E03-T02](../../epic-03-profile-and-grades/tickets/E03-T02-profile-crate.md)) and F0.5 ([E01-T05](../../epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md)): done and pushed. |
| F4.3 secret screen | F0.4 and F0.2: done and pushed. Foundation 7.1 says F4.3 needs only F0. |
| F4.2a vault writes | F4.1, and F3.4 ([E06-T01](../../epic-06-decide-and-state/tickets/E06-T01-decide-crate.md)): committed and in `665f331`, not pushed. |
| F4.2b vault reads | F4.2a only. |
| F4.4 thin capture | F4.2b, F4.3, F3.6 and F3.2. F3.2 is in `665f331`; F3.6 is in progress past it. Neither is pushed. |
| F4.5 thin recall | F4.2b, F3.6 and F3.2. |
| F4.6 thin verify | F4.2b and F3.6. |
| F4.7 spine | F4.4, F4.5 and F4.6. |

## Consequence

E07-T01 and E07-T04 become ready once the epic-01 and epic-03 handoffs are asserted here, which [backfill.md](../../../backfill.md) does. Every other step waits for the F3 epics: E07-T02 for E06-T99, and E07-T05 to E07-T07 for E06-T99 and, for capture and recall, E04-T99. Handoffs are whole-epic, so F4.2a waits for all of Epic 06, not only F3.4.

## Since then

F3.2, F3.4 and F3.6 have been in main since the merge `7af4f68`, pushed on 2026-12-08, and GitHub Actions CI run 48001745889 passed 10 of 10 jobs there. The state review's later fixes, to `6c87ed4`, were pushed to main at `64bdc67` the same day, and CI run 48066842546 there passed 10 of 10 jobs. E04-T99 and E06-T99 are not yet accepted, so the steps that need F3 still wait for them.

The state crate contract's reading 1 is now [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner)'s question 28, "Distinct batch times (F4.2a)", and the plan takes its default: the vault opens each batch past the last batch's `received_at`, waiting for its clock or refusing the write. F4.2a's acceptance asks that under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at`, and F4.4's that two captures under a `ScriptClock` that repeats a reading (and one within the same millisecond) are two write batches to `pneuma-state` ([E07-T02](../tickets/E07-T02-vault-writes.md), [E07-T05](../tickets/E07-T05-thin-capture.md)). The question's alternative, a batch marker in the profile fixed at gate D, would remove those criteria; the owner may still choose it before the profile freezes.
