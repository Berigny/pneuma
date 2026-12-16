# E42-T06 · Record every completed ticket

## Summary

**Role** engineer. **Target** a pinned record in every ticket whose task Hence has completed. **Depends on** [E42-T08](E42-T08-baseline-built-code.md).

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. List the completed tasks across all plans.
2. Write a record for each, claims taken from its acceptance criteria and artifacts from its Result. Where a Result names no artifact, record the claim unpinned, so that its status is unknown, rather than guessing.
3. Pin each record and run `plan_walk --strict`.

## Acceptance criteria

- [x] Every completed task has a record, and `plan_walk --strict` reports no revisit and no unrecorded notice.
- [x] Each claim that cannot be pinned is listed in the Result with its ticket.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete backfill-records development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Records written on 2026-12-16, from `570d87f`. No CI run has passed yet.

- **Completed tasks.** Hence completes 92 of the 226 tasks in the 39 plans. 47 already had a record, E08-T07's among them, which closed on main during this work. The other 45 now have one, each with one claim per acceptance criterion: 148 claims in all. No completed task's ticket is missing, and no criterion was too vague to make a claim from.
- **Left alone.** Tickets with a record, the open tickets E08-T07, E08-T99, E14-T07 and E42-T13, and every ticket whose task is not completed. No Result, criterion, Summary or other text was changed: each ticket gains only its `## Record` section.
- **Pins.** Every claim is pinned, so none is unknown. Each record is pinned at the commit where its ticket closed, or where its artifacts are as its claims describe:
  - Epics 01 to 03 at `7da99aa`, the commit their Results and E42-T08's baselines name, with CI run 47816222469;
  - Epics 04 to 06 at `006cf90`, where their tasks were completed in Hence, with CI run 48942257594;
  - E07-T99 at `e86bbd6`, its merge, with CI run 49275724031;
  - E18-T01, E18-T02 and E18-T99 at `a626d84`, and E18-T03 at `2f81412`, the commits that recorded their Results;
  - E34-T07 at `0808b92`, with CI run 48923717666;
  - E40-T01 at `1089032`, E40-T02 and E40-T03 at `f4f2cbf`, and E40-T04 to E40-T06 at `0f87cbc`, the commits that recorded their Results.
- **Captures.** 84 claims cite whole jobs of the run at their record's commit, each a job that runs the claim's checks, and GitHub's record confirms every one: they are strictly established as of their commits. The other 64 cite nothing and are defeasibly warranted, listed below. No test is cited: test reports began on 2026-12-13, after all of these commits but `e86bbd6`, where whole jobs suffice.
- **Checks.** `plan_walk.py --strict`, with Hence and online, reports all 39 plans agreeing, no revisit and no unrecorded notice. Many records report "changed since" their commit, a notice only.

Claims that cannot be established, by ticket. None is unpinned.

- **Mutants run outside `ci.yml`** (17), so no `ci.yml` run covers them. E42-T13 lets a record cite the `mutants` workflow.
  - E01-T01 `rule-01-01-walks-survivors`
  - E01-T03 `rule-01-01-mutants`
  - E01-T04 `rule-01-01-mutants`
  - E01-T05 `rule-01-01-hand-runner`, the hand mutants runner
  - E02-T03, E02-T04, E02-T05 and E02-T06 `rule-02-01-mutants`
  - E03-T02 and E03-T05 `rule-03-01-mutants`
  - E04-T01, E04-T02 and E04-T03 `rule-04-01-mutants`
  - E05-T06 `rule-05-03-scan-and-hand-mutants`, the hand mutants for rule text
  - E06-T01 `rule-06-01-agree-and-mutants`
  - E06-T03 and E06-T04 `rule-06-01-mutants`
- **Run against CER by hand** (1). E03-T01 `rule-03-04-cer-ids`: no `ci.yml` job runs the Python reference against CER.
- **A recorded comparison** (1). E03-T04 `rule-03-06-dss`: the comparison with DSS's truth table was made once, by hand.
- **A reviewer's record** (5). `review-evidence` of E04-T99, E05-T99, E06-T99, E07-T99 and E18-T99.
- **Hence and checks on the owner's Mac** (18). CI cannot run Hence, and Epic 18's checks ran on the Mac:
  - `handoff-reproducible` of E04-T99, E05-T99, E06-T99, E07-T99 and E18-T99;
  - E18-T01: `rule-18-01-toolchain`, `rule-18-02-no-credential`, `rule-18-01-fetch`, `rule-18-03-checks` and `rule-18-01-msrv-and-deny`;
  - E18-T02: `rule-18-03-validate`, `rule-18-03-lint` and `rule-18-03-refusals`;
  - E18-T03: `rule-18-04-order`, `rule-18-04-closure-01-to-03`, `rule-18-04-why-not-04-to-06` and `rule-18-03-result-names`;
  - E18-T99: `rule-18-01-to-04`.
- **Documents no job checks** (12):
  - E34-T07: `decision-recorded`, `one-meaning` and `s1-s2-defined`;
  - E40-T01: `rule-40-01-fixture`, `stale-unknown-and-controls` and `inputs-reusable`;
  - E40-T02: `rule-40-02-profiles`, `directional-mapping` and `bounded-exception`, design whose runtime checks wait for Epic 34;
  - E40-T03: `rule-40-03-join`, `no-support-from-near-misses` and `reason-names-source`, likewise.
- **A spike no job ran at its commit** (10). The Epic 40 spike's tests came to the `vectors` job with E40-T07, after its script had changed:
  - E40-T04: `rule-40-04-revised-query`, `planted-faults-unsupported`, `earlier-conclusion-kept` and `removed-support-open`;
  - E40-T05: `rule-40-05-kind-opens`, `stale-guidance-flagged` and `correction-and-addresses`;
  - E40-T06: `rule-40-06-replay`, `older-snapshot-reproducible` and `retry-and-erasure`.

For the owner:
- E18-T01's Result records that `Cargo.lock` had to change, since serde 1.0.229 was yanked, while its criterion says the fetch leaves it unchanged. The claim keeps the criterion's words and is warranted by the Result's record.
- The Results of E01-T01 to E03-T05 still say "Hence: not yet recorded", and those of E04-T01 to E06-T04 still say "Open". Hence completed them at E18-T03. Past Results are not rewritten.

## Closed

**Closed on 2026-12-16.** Pull request 34's CI and mutants runs passed 29 of 29 checks. Merged to main as `074f690`, after E42-T13, whose CI run 49756039602 passed 10 of 10 jobs; the record is pinned at that commit. The first claim cites the `vectors` job whole, which runs `plan_walk --no-hence --offline --strict` over every plan; the online `plan_walk --strict` over all 39 plans at `074f690` reported 0 problems when run plan by plan. The second claim rests on this Result alone, which no job checks, so it stays defeasibly warranted. E18-T01's claim on `Cargo.lock` is left as its criterion words it, with the conflict noted above, until the owner decides it. The plan's task `backfill-records` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:backfill-records"
context = "epic-42"
goal = "Every ticket whose task Hence has completed carries a pinned record."
commit = "074f690929312b393e656a156789271ab1f87ef4"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "every-completed-task-recorded"
says = "Every completed task has a record, and plan_walk --strict reports no revisit and no unrecorded notice."
artifacts = [{ path = "development/epics/epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md", section = "Result", sha256 = "f233186f30592b3d0f715c80dd847c016801eaf7e9576ac63f63482f8cd4299f" }]
checks = [{ command = "python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl", by = "local" }]
captured = [
  { run = "49756039602", job = "vectors" },
]

[[claim]]
id = "unpinned-claims-listed"
says = "Each claim that cannot be pinned is listed in the Result with its ticket."
artifacts = [{ path = "development/epics/epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md", section = "Result", sha256 = "f233186f30592b3d0f715c80dd847c016801eaf7e9576ac63f63482f8cd4299f" }]
checks = []
captured = []
```
