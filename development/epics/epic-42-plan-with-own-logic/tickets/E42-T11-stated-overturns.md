# E42-T11 · Say what would change each claim

## Summary

**Role** engineer. **Target** each claim's line in `plan_walk.py`'s output. **Depends on** [E42-T03](E42-T03-ci-capture.md).

## Tasks

1. For each claim, print what would change its status: an unknown claim, the artifacts to pin; a defeasibly warranted one, the capture that would establish it and the overturn conditions that would defeat it; a defeated one, the condition that holds and what lifts it; a strictly established one, the changes that would reopen it.
2. Take each from the record's rules and facts, not from fixed text, so a new overturn condition shows without a code change.
3. Add the same to the `--emit` output, and a test for each status.

## Acceptance criteria

- [ ] RULE-42-06. Every claim's line names what would establish or defeat it, taken from the record's rules.
- [ ] RULE-42-02. The checker's tests pass, and `plan_walk.py --strict` reports no problem on every plan.

## Verification

From the repository root:

```sh
python3 -I -m unittest discover -s development/tools -p 'test_*.py'
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete stated-overturns development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer`.

## Notes

Design 9 ("each outcome says why and what would overturn it") and design 10; [decisions](../../../../docs/decisions.md), 2026-12-12. From the review of the BCP-2026 draft (section 4.4, a decision record's `what_would_overturn`). Today an overturn condition shows only once it fires.

## Result

Done on 2026-12-12; see the record for the commit and CI run it closed on.

1. An engineer agent built the first version on branch `E42-T11` (`1549dd9` to `a441930`), merged into main in `9d16533`: each claim's line in `plan_walk.py` gains what would change its status, and `--emit` carries it under `stated`. Review found that only the overturn conditions came from the rules; the conditions to become warranted or established, and to reopen, were fixed text in the checker (task 2).
2. `stated_overturns` now reads every condition from the compiled rule set: the default rule that warrants a claim, the fixed rule that establishes it, and the overturn conditions that target the default rule. An established claim's text names the fixed rule's atoms, since no overturn condition targets the fixed rule. Plain code adds only the list of unpinned artifacts.
3. `test_plan_walk.py`'s `StatedOverturns` covers each status, and `test_conditions_come_from_the_rules` adds a body atom and an overturn condition to the rules and finds both in the text with no code change. [Ticket records](../../../ticket-records.md) section 3 describes the stated text.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:stated-overturns"
context = "epic-42"
goal = "Each claim's status line says what would establish it and what would defeat it."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-06"
says = "Each claim names what would establish or defeat it, from the record's rules."
artifacts = [{ path = "development/tools/plan_walk.py" }, { path = "development/ticket-records.md", section = "3. Rules and statuses" }, { path = "docs/design.md", section = "9. How decisions are made: the rule engine" }, { path = "docs/design.md", section = "10. Build phases" }]
checks = []
captured = []

[[claim]]
id = "tested"
says = "A test covers each status."
artifacts = [{ path = "development/tools/test_plan_walk.py" }]
checks = []
captured = []
```
