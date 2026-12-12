# E42-T02 · Walk tickets as subjects with record blocks

## Summary

**Role** engineer. **Target** the [ticket records contract](../../../ticket-records.md), record checking in `plan_walk`, and records for E41-T01 to E41-T04. **Depends on** [E42-T01](E42-T01-plans-on-engine.md).

[Finding 01](../findings/01-self-application.md).

## Tasks

1. Define the record block: a `record` fence of TOML holding the trace, subject, context, goal, walk path and claims with pinned artifacts and checks.
2. Read the walk for a ticket: O holds the plan's requirements and the checked artifacts; X holds the defaults that work proceeded and that each claim holds, with their overturn conditions.
3. Derive each claim's status, and the ticket's, with the engine. Compare it with Hence's `completed-TASK`, giving `revisit` or `unrecorded` notices, which are failures under `--strict`.
4. Add `--pin`, which takes the snapshot when a ticket closes.
5. Write and pin records for E41-T01 to E41-T04 and for this epic's done tickets.

## Acceptance criteria

- [x] RULE-42-02. No status is written in a record; the engine derives it. A local check supports nothing.
- [x] RULE-42-03. A changed or missing artifact, a dispute or an upstream block overturns the claim, and the test names the condition.
- [x] Every record in the repository checks with no error.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/epic-41-external-ontologies/*.spl development/epics/epic-42-plan-with-own-logic/*.spl
python3 -I -m unittest discover -s development/tools -p 'test_*.py'
HENCE_AGENT=engineer hence task complete ticket-records development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0f87cbc` with the changes uncommitted.

- E41-T01 to E41-T04 were `unknown` against a completed plan before pinning, and defeasibly warranted after it. None is strictly established, since no check is captured by CI.
- `test_plan_walk.py` has 10 record tests: warranted, each of the four overturn conditions named, unpinned and not-ready as unknown, a local check never establishing, the weakest claim deciding, and validation.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:ticket-records"
context = "epic-42"
goal = "A ticket's closure is a status the engine derives from pinned, checked evidence."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-42-02"
says = "No status is written in a record; the engine derives it, and a local check supports nothing."
artifacts = [{ path = "development/ticket-records.md", sha256 = "64a1395de7fb54679aea703d7825a6c21b4b26c255ec8ccc52c5213cbe2af374" }, { path = "development/tools/plan_walk.py", sha256 = "bbeb5255f1c47c9f7e09bb576f593ea26819c162ab2724ffcc4cda2612224d46" }]

[[claim]]
id = "rule-42-03"
says = "A changed or missing artifact, a dispute or an upstream block overturns the claim, named in the result."
artifacts = [{ path = "development/tools/test_plan_walk.py", sha256 = "c02db0abb06b2884a819ced5e15fdfe32b6ff43b442bdb1702cf6a1a9369a391" }]
checks = [{ command = "python3 -I -m unittest discover -s development/tools -p test_*.py", by = "local" }]
```
