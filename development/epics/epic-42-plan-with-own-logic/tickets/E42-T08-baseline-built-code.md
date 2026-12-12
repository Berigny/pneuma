# E42-T08 · Baseline built code from past CI runs

## Summary

**Role** engineer. **Target** a baseline record per finished epic of built code (Epics 01 to 06), whose claims are the contracts' rules, pinned at a commit that CI passed. **Depends on** [E42-T03](E42-T03-ci-capture.md) and [E42-T07](E42-T07-commit-section-pins.md).

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. For each finished epic, take the commit and CI run its T99 Result names. Write one record on its finalise ticket. Its claims are the epic's rules. Its artifacts are the contracts' sections, the case files and the Rust tests, pinned at that commit. Its captured checks are the jobs of that run.
2. Where a Result names no CI run or no artifact, leave the claim unpinned, so that it is unknown, and list it.
3. Do not rewrite past code or past Results. Old code with no record gets one when it is next changed (E42-T09).

## Acceptance criteria

- [x] Every finished epic of built code has a baseline record. Each claim is strictly established from a verified past run, or listed as unknown with the reason.
- [x] No claim is marked established without a run that GitHub's record confirms at the pinned commit.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/epic-0[1-6]*/*.spl
HENCE_AGENT=engineer hence task complete baseline-built-code development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0808b92` with the changes uncommitted.

- Of Epics 01 to 06, only 01 to 03 are finished; 04 to 06 wait for their T99, and get their records then, under E42-T09's rule.
- E01-T99, E02-T99 and E03-T99 each have a baseline record. Its claims are the epic's rules, pinned at `7da99aa`, the commit all three Results name. They cite the jobs of CI run 47816222469, which GitHub's record confirms passed 10 of 10 jobs there.
- **23 claims are strictly established.** Each epic's first rule also requires zero unexplained mutants. That part is a separate claim, defeasibly warranted, because mutants run in the mutants workflow and no `ci.yml` run covers them. So each ticket is defeasibly warranted overall.
- Since `7da99aa`, much of that code has changed, so every record reports "changed since". A snapshot at a later green commit would bring them up to date. The Results were not rewritten.


## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:baseline-built-code"
context = "epic-42"
goal = "Every finished epic of built code has a baseline record established from a verified past run."
commit = "ca3765ea16ccbf1be4510662c0031ac48f06a2bc"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "baselines"
says = "E01-T99, E02-T99 and E03-T99 carry baseline records pinned at 7da99aa citing CI run 47816222469."
artifacts = [{ path = "development/epics/epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md", section = "Record", sha256 = "12bc5d6239f5798b5e111889c8f4bc4efc3a4aa969c1fa4520007ed5d8c8f37a" }, { path = "development/epics/epic-02-rule-engine/tickets/E02-T99-finalise.md", section = "Record", sha256 = "b04ffe21f86a20eacea34aa09dea8f49318b2848b7f9f4d224d1f8f11e798abe" }, { path = "development/epics/epic-03-profile-and-grades/tickets/E03-T99-finalise.md", section = "Record", sha256 = "e33d9ff6544a8000f0709feaa2172bd736e01cc89fa65cd51b3b61891a359490" }]
captured = [{ run = "48930349112", job = "vectors" }]
```
