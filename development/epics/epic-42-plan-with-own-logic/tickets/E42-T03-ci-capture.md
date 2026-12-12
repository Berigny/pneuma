# E42-T03 · Admit check results captured by CI

## Summary

**Role** engineer. **Target** claims that cite a CI run, checked by plain code against GitHub's own record of it, so that `check_captured` can hold. **Depends on** [E42-T07](E42-T07-commit-section-pins.md).

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. The capture is GitHub's own record of a CI run, which no model can write. A claim cites `captured = [{ run = "ID", job = "KEY" }]`, where KEY is a job in `.github/workflows/ci.yml` at the record's commit.
2. Plain code checks each citation through the GitHub API: the run's head commit is the record's commit, and the named job concluded `success`. Only then does it assert `check_captured(c)`. A run on another commit, a failed or missing job, or an unknown job key gives no fact and is reported.
3. Without network, or with `--offline`, nothing is verified. Captured claims fall back to defeasibly warranted, and the output says so.
4. Test the check with recorded API answers, and verify one real past run.

## Acceptance criteria

- [x] RULE-42-04. A claim is strictly established only with a run that GitHub's record confirms at the pinned commit.
- [x] A typed report, a run on another commit, a failed job or an unknown job gives no `check_captured` fact.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete ci-capture development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0808b92` with the changes uncommitted.

- A claim cites `captured = [{ run, job }]`. Plain code reads the run and its jobs through `gh api` and checks four things: the head commit is the record's commit, the workflow is `ci.yml`, the job key exists at that commit, and that job concluded `success`. Only then is `check_captured` asserted.
- No new store was needed. GitHub's record of a run is the capture, and no model can write it.
- Verified live against run 48782538085 at `0f87cbc`: `rust`, `vectors` and `scan` were confirmed. An unknown job, the run checked against another commit, and a missing run were each refused, with the reason given.
- Tests use recorded answers: confirmed, five kinds of refusal, offline, and a capture with no commit.
- Fixed after closing: refusals were counted by looking for the word "refused" in each note. So a claim named `inconsistent-refused` (E41-T04) counted as a refused capture, offline under `--strict`, and would have failed CI. Refusals are now counted directly, with a regression test. The record caught it: both pinned files changed, so the ticket read `revisit` until re-pinned.
- The first strictly established claims are the 23 rules of Epics 01 to 03 (E42-T08).
- CI run 48923717666 passed 10 of 10 jobs at `0808b92`. Citing its `vectors`, `scan` and `rust` jobs makes E41-T03 and E41-T04 the first tickets strictly established as a whole. E41-T01 and the rest of E41-T02 stay defeasibly warranted: no CI job checks a decision's wording or a link.


## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:ci-capture"
context = "epic-42"
goal = "Only a run GitHub's record confirms at the pinned commit makes a claim strictly established."
commit = "ca3765ea16ccbf1be4510662c0031ac48f06a2bc"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-04"
says = "A claim is strictly established only with a run that GitHub's record confirms at the pinned commit."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "60af4105ce4dfa47d0b41af2d7d3631edb241d39cc30dd6d47d5b4cf7461755a" }]
captured = [{ run = "48930349112", job = "vectors" }]

[[claim]]
id = "refusals"
says = "A typed report, a run on another commit, a failed job or an unknown job gives no check_captured fact."
artifacts = [{ path = "development/tools/test_plan_walk.py", sha256 = "12e4e7eae558c7c646a95a715a340a0acaf1f97a47b250c7d0edc1b8c2f1aeba" }]
captured = [{ run = "48930349112", job = "vectors" }]
checks = [{ command = "python3 -I -m unittest discover -s development/tools -p test_*.py", by = "local" }]
```
