# E42-T01 · Run every plan on pneuma's engine

## Summary

**Role** engineer. **Target** `development/tools/plan_walk.py`: each SPL plan translated to a `pneuma-reason/0` rule set, run, and compared with Hence. **Depends on** None.

[Finding 01](../findings/01-self-application.md).

## Tasks

1. Read plans with `spl_lint`'s reader. Translate given facts, defaults, fixed rules, negative rules and defeaters, and outranking pairs ([ticket records](../../../ticket-records.md) §1). Refuse any form that cannot be translated; never skip one.
2. Check the set with the reference checker and run it.
3. Compare the facts and held atoms with Hence's positive conclusions from `hence query trace`.
4. Test the translation on a synthetic plan.

## Acceptance criteria

- [x] RULE-42-01. Every plan in `development/epics` translates, passes the checker and agrees with Hence.
- [x] A form that cannot be translated fails the check.

## Verification

```sh
python3 -I development/tools/plan_walk.py development/epics/*/*.spl
python3 -I -m unittest discover -s development/tools -p 'test_*.py'
HENCE_AGENT=engineer hence task complete plans-on-engine development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0f87cbc` with the changes uncommitted.

- All 38 plans agree with Hence 0.7.0 on macOS. The one fix was for Hence's propagation labels, which are longer than pneuma's 64-character limit and now get a stable id from their hash.
- `test_plan_walk.py` covers chained defaults, `claims` blocks, a pending default needing no counterpart, outranked and unranked negative rules, long labels, and refusal of `import` and negative body literals.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:plans-on-engine"
context = "epic-42"
goal = "Every epic plan runs on pneuma's rule engine and agrees with Hence."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-01"
says = "Every plan translates, passes the checker and holds exactly Hence's positive conclusions."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "bbeb5255f1c47c9f7e09bb576f593ea26819c162ab2724ffcc4cda2612224d46" }, { path = "development/tools/spl_lint.py", sha256 = "01ac86f35a32f5192ab1dd4c15b34117982d070feb5ccd9b60d432834cd612d3" }]
checks = [{ command = "python3 -I development/tools/plan_walk.py development/epics/*/*.spl", by = "local" }]

[[claim]]
id = "refuses-untranslatable"
says = "A form that cannot be translated fails the check."
artifacts = [{ path = "development/tools/test_plan_walk.py", sha256 = "c02db0abb06b2884a819ced5e15fdfe32b6ff43b442bdb1702cf6a1a9369a391" }]
checks = [{ command = "python3 -I -m unittest discover -s development/tools -p test_*.py", by = "local" }]
```
