# E18-T03 · Backfill the work already done

## Summary

**Role** reviewer. **Target** the backfilled plans of Epics 01 to 07, from the commands in [backfill.md](../../../backfill.md), with a closure query for each. **Depends on** [E18-T02](E18-T02-hence-validation.md).

## Tasks

1. Read the ticket Results each block of backfill.md rests on. Stop if one no longer holds at the checked revision.
2. Run the blocks for Epics 01, 02 and 03 in order, then the block for the handoffs of Epics 04 to 07. Each `task complete` there runs behind backfill.md's `ready` check, because Hence 0.7.0 does not refuse a task that is not ready ([finding 02](../findings/02-hence-linux-run.md)). Keep the check's output.
3. Run the last block, for Epics 04 to 06, only once the fixes from their milestone review, `6975414` to `ddd7fcc`, are pushed and CI is green on GitHub at a revision that holds them; otherwise record it as not run. The milestone review is recorded in the Results of E04-T99, E05-T99 and E06-T99. F3 is pushed: CI run 48001745889 at `7af4f68` passed 10 of 10 jobs, and so did CI run 48066842546 at `64bdc67`, which brought the state review's later fixes.
4. Check `hence query explain` for Epics 01 to 03 and `hence query why-not` for Epics 04 to 06.
5. Record in the Result the commands run, the Hence version, the revision and the ticket Results each command rests on.

## Acceptance criteria

- [x] RULE-18-04. Backfill follows dependency order and the recorded Results, and each task was ready when completed.
- [x] RULE-18-04. `hence query explain epic-NN-closure-ready` shows Epics 01 to 03 closure-ready.
- [x] RULE-18-04. Until the last block runs, `hence query why-not epic-NN-closure-ready` shows Epics 04 to 06 waiting only on their open tasks, the epic-04 and epic-05 handoffs and their closure facts.
- [x] RULE-18-03. The Result names the Hence version, the revision and the ticket Results each command rests on.

## Verification

On the owner's Mac, from the repository root, after running the blocks of backfill.md:

```sh
E=development/epics
hence query explain epic-01-closure-ready $E/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl
hence query explain epic-02-closure-ready $E/epic-02-rule-engine/epic-02-rule-engine.spl
hence query explain epic-03-closure-ready $E/epic-03-profile-and-grades/epic-03-profile-and-grades.spl
hence query why-not epic-04-closure-ready $E/epic-04-place-and-match/epic-04-place-and-match.spl
hence query why-not epic-05-closure-ready $E/epic-05-rule-sets/epic-05-rule-sets.spl
hence query why-not epic-06-closure-ready $E/epic-06-decide-and-state/epic-06-decide-and-state.spl
```

Then `HENCE_AGENT=reviewer hence task complete backfill-done-work development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl --agent reviewer`.

## Notes

[backfill.md](../../../backfill.md) holds the commands, and [INITIATION.md, Record work already done](../../../INITIATION.md#record-work-already-done) says to run them once.

Hence writes the time of recording as `:at` ([finding 02](../findings/02-hence-linux-run.md)). The ticket Results keep the real dates and commits.

The backfill completes nothing in F3 until the milestone review's fixes are pushed with CI green; the review is recorded, F3 has been in main since the merge `7af4f68`, and the state review's later fixes since `64bdc67`. The tasks `hence task next` offers in Epic 07 are new work, not backfill.

## Result

Run on the owner's Mac on 2026-12-11 at revision `6dbcae3332ccbd07cce46f8f26ba48539977a588`, Hence 0.7.0.

The backfill blocks for Epics 01, 02 and 03, and the handoff block for Epics 04 to 07, were run from `development/backfill.md`. Each `hence task complete` was preceded by the `ready` check shown in backfill.md. The ticket Results those blocks rest on (E01-T99, E02-T99, E03-T99, E04-T99, E05-T99, E06-T99, E07-T01) were read and held at the checked revision.

- Epic 01: `epic-01-closure-ready` is derivable. `hence query explain` shows all tasks, claims, contract rules and review evidence satisfied.
- Epic 02: `epic-02-closure-ready` is derivable, including the `epic-01-handoff-accepted` prerequisite.
- Epic 03: `epic-03-closure-ready` is derivable, including the `epic-01-handoff-accepted` prerequisite.
- Epics 04 to 07: only the handoff facts they can receive today were asserted.
- Epics 04 to 06 final-completion block: **not run**. `backfill.md` requires the milestone-review fixes (`6975414` to `ddd7fcc`) to be pushed and CI green on GitHub first. The user asked to keep all work local for now, so this block remains pending until the fixes are pushed and CI passes.

`hence query why-not epic-NN-closure-ready` for Epics 04 to 06 shows them blocked only on their own open tasks, the required handoffs (`epic-04-handoff-accepted` for Epic 05, `epic-05-handoff-accepted` for Epic 06), and their own closure facts (`completed-finalise`, `contract-rules-hold`, `review-evidence-recorded`, claims), exactly as expected while the last backfill block is deferred.

**Epics 04 to 06 final-completion block: run on 2026-12-12** at `006cf90`, with Hence 0.7.0, on the owner's Mac. Its condition held: `6975414` to `ddd7fcc` are on main, and CI run 48942257594 at `006cf90`, 10 of 10 jobs, holds them. The block ran as written, each `task complete` behind the `ready` check, and no task was found unready. `hence query explain` derives `epic-04-closure-ready`, `epic-05-closure-ready` and `epic-06-closure-ready`, and the block asserted `epic-04-handoff-accepted` and `epic-06-handoff-accepted` in Epic 07's plan. Every plan then passed `hence plan validate --strict`, and `plan_walk.py --strict` found all 39 plans agreeing with Hence.

Ticket marked complete with `HENCE_AGENT=reviewer hence task complete backfill-done-work development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl --agent reviewer`.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `2f81412`, the commit that recorded its last Result; its checks ran on the owner's Mac, which no CI run covers.

```record
trace = "ticket-walk/0"
subject = "task:backfill-done-work"
context = "epic-18"
goal = "The work done before Hence is recorded in the plans, in dependency order, from the Results it rests on."
commit = "2f81412673d117a1bdb05e479b50959b7381f021"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-18-04-order"
says = "Backfill follows dependency order and the recorded Results, and each task was ready when completed."
artifacts = [{ path = "development/backfill.md", sha256 = "412658c456f6f9016736ae1c0c90af55e75db4e6f4229b7edaf01d7b1a6fd6b5" }, { path = "development/epics/epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md", section = "Result", sha256 = "52f221e6a3217bec5c77db2c1af6e1d444eb1b0adc469fbb7a99435388fef6f6" }]
checks = [{ command = "hence query explain epic-01-closure-ready development/epics/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl", by = "local" }, { command = "hence query explain epic-02-closure-ready development/epics/epic-02-rule-engine/epic-02-rule-engine.spl", by = "local" }, { command = "hence query explain epic-03-closure-ready development/epics/epic-03-profile-and-grades/epic-03-profile-and-grades.spl", by = "local" }, { command = "hence query why-not epic-04-closure-ready development/epics/epic-04-place-and-match/epic-04-place-and-match.spl", by = "local" }, { command = "hence query why-not epic-05-closure-ready development/epics/epic-05-rule-sets/epic-05-rule-sets.spl", by = "local" }, { command = "hence query why-not epic-06-closure-ready development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl", by = "local" }]
captured = []

[[claim]]
id = "rule-18-04-closure-01-to-03"
says = "hence query explain epic-NN-closure-ready shows Epics 01 to 03 closure-ready."
artifacts = [{ path = "development/epics/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl", sha256 = "3b2ed49879c6caa90b49d55b39799cc185b1b2f64c82876831b8e347363e1ea1" }, { path = "development/epics/epic-02-rule-engine/epic-02-rule-engine.spl", sha256 = "bfb16bc532284f18b98dad82a35fb895b71d94eb321c149a1896a220838f5fba" }, { path = "development/epics/epic-03-profile-and-grades/epic-03-profile-and-grades.spl", sha256 = "9d33e894c5e55caefc1f06919fa235f4c8398e6ccb630d3aafa5ea7ac9e20048" }]
checks = [{ command = "hence query explain epic-01-closure-ready development/epics/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl", by = "local" }, { command = "hence query explain epic-02-closure-ready development/epics/epic-02-rule-engine/epic-02-rule-engine.spl", by = "local" }, { command = "hence query explain epic-03-closure-ready development/epics/epic-03-profile-and-grades/epic-03-profile-and-grades.spl", by = "local" }]
captured = []

[[claim]]
id = "rule-18-04-why-not-04-to-06"
says = "Until the last block runs, hence query why-not epic-NN-closure-ready shows Epics 04 to 06 waiting only on their open tasks, the epic-04 and epic-05 handoffs and their closure facts."
artifacts = [{ path = "development/epics/epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md", section = "Result", sha256 = "52f221e6a3217bec5c77db2c1af6e1d444eb1b0adc469fbb7a99435388fef6f6" }]
checks = [{ command = "hence query why-not epic-04-closure-ready development/epics/epic-04-place-and-match/epic-04-place-and-match.spl", by = "local" }, { command = "hence query why-not epic-05-closure-ready development/epics/epic-05-rule-sets/epic-05-rule-sets.spl", by = "local" }, { command = "hence query why-not epic-06-closure-ready development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl", by = "local" }]
captured = []

[[claim]]
id = "rule-18-03-result-names"
says = "The Result names the Hence version, the revision and the ticket Results each command rests on."
artifacts = [{ path = "development/epics/epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md", section = "Result", sha256 = "52f221e6a3217bec5c77db2c1af6e1d444eb1b0adc469fbb7a99435388fef6f6" }]
captured = []
```
