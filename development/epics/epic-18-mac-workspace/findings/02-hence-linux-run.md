# Finding 02 · Hence 0.7.0 validates every plan on Linux; the Mac run is still to do

- **Kind** Fact from runs of Hence.
- **Checked** 2026-12-08 with Hence 0.7.0, the linux-x86_64 release (tarball SHA-256 `0123c0398ac3b9632169e2abe422a44457f8c15de8e98ee06598012af2c87fef`), on the plans as committed with this finding. The site publishes no checksum to compare it with.
- **Bears on** E18-T02, E18-T03, RULE-18-03, RULE-18-04 and CLAIM-18-02.

## What was checked

- `hence plan validate <plan> --strict --json` on all 36 plans, before and after the pending defaults.
- Hence's own example plan, from `hence llm`, under `--strict`.
- Epic 06's plan in a scratch copy, through its whole life: the handoffs, every task, the review facts, an overturn trigger and its remediation.
- Every command in [backfill.md](../../../backfill.md), replayed in order in a scratch copy, with `hence query explain ready-<task>` checked before each `task complete`.
- Which agent `task complete` records with `--agent`, with and without `HENCE_AGENT`.

## What was found

| Check | Result |
|---|---|
| First run | Every plan was refused under `--strict` (exit 3): 351 errors, each "Literal '…' used in rule body but never defined". They were the handoff, review, claim, gate, approval, stretch-selection and overturn facts a reviewer records later. Without `--strict` they are warnings. |
| Pending defaults | Each such fact now has `(normally r-pending-<fact> agent-reviewer-available (not <fact>))`, which keeps it false until `hence task assert '(given <fact>)'` records it. All 36 plans then pass `--strict`: exit 0, no errors. |
| Warnings left | 944, each "Rule '…' has no source annotation (defaults to anonymous)", one per rule. Hence's own example plan gives the same warnings and still passes `--strict`. Wrapping rules in `(claims …)` or adding `(meta <rule> (source …))` did not remove them. |
| Epic 06's plan, start to end | Its tasks became ready only after both handoffs were asserted. The closure held once the review facts were asserted. Asserting `grade-replay-unproven` withdrew `claim-06-01-cleared` and the closure, and asserting `claim-06-01-remediation-verified` restored both. |
| The backfill replay | Every `task complete` found its task ready, and each appended `(claims …)` block named the intended role and carried the time of recording as `:at`. `epic-01-closure-ready` to `epic-06-closure-ready` were concluded, and Epic 07 showed `vault-core` and `secret-screen` ready. Every plan still passed `--strict` with the appended blocks. |
| `--agent` | `--agent` alone recorded its role, and it overrode a different `HENCE_AGENT`. |
| Readiness | Hence completed a task whose ready rule did not hold, without refusing it. `hence query explain` and `why-not` exit 0 whether or not the literal is concluded; the output says "is NOT concluded" when it is not. |

## Consequence

The plans validate in Hence 0.7.0 on Linux. [E18-T02](../tickets/E18-T02-hence-validation.md) repeats the validation on the Mac with the version the owner keeps, and [E18-T03](../tickets/E18-T03-backfill-done-work.md) runs the backfill there. Since Hence does not refuse a task that is not ready, E18-T03 checks each task's ready literal before completing it. A new fact a plan waits on needs its pending default, or `--strict` refuses the plan; the structural lint checks this.
