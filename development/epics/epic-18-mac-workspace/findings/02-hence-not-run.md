# Finding 02 · Hence has not been run on these plans yet; only the structural lint has

- **Kind** Fact from the development folder.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E18-T02, E18-T03, RULE-18-03, RULE-18-04 and CLAIM-18-02.

## What was checked

- [INITIATION.md](../../../INITIATION.md#work-the-plan-with-hence), "Work the plan with Hence" and "The structural lint".
- [The structural lint](../../../tools/spl_lint.py) and what it checks.
- [backfill.md](../../../backfill.md).

## What was found

| Check | State on 2026-12-08 |
|---|---|
| The structural lint | Runs offline over every plan and checks its forms, ticket files and closure coverage. It is a pre-check, not Hence. |
| `hence plan validate <plan> --strict` | Not run. Hence runs on the owner's Mac, and the Mac is not set up yet. |
| Warnings Hence may give | Handoff, approval, review and claim literals that nothing derives until a reviewer records them. INITIATION.md expects these. |
| The backfill | Written, not run. It completes the tasks of Epics 01 to 03 and asserts the handoffs that hold today. Hence writes the time of recording as `:at`. |
| Hence itself | In beta. Its version goes in every Result. |

## Consequence

No plan is known to validate in Hence until [E18-T02](../tickets/E18-T02-hence-validation.md) runs it on every plan. A refusal is fixed as a recorded scope change in its epic, and the lint still reports 0 errors after the fix. The backfill runs only after every plan validates ([E18-T03](../tickets/E18-T03-backfill-done-work.md)).
