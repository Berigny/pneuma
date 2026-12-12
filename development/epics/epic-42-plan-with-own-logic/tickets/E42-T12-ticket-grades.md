# E42-T12 · Grade each ticket toward the full score

## Summary

**Role** engineer. **Target** a grade for each ticket's record in `development/tools/plan_walk.py`, counted with the reference grade functions. **Depends on** [E42-T03](E42-T03-ci-capture.md).

## Tasks

1. Count each factor's items for a ticket as [INITIATION.md](../../../INITIATION.md), "Aim for the full score", lists them, from the record, git, the plans and GitHub's record. A pin that does not match sets intact to 0.
2. Derive the levels, the counted grade and the score with `tools/ref/grades.py` (`levels`, `constraint_and_adaptation`, `counted_grade`, `score`), never with bands of the tool's own. A disputed claim makes the grade disputed through `final_grade`.
3. Print each ticket's grade beside its status, with each factor's count, its lowest factor and what would raise it. Add the grade to the `--emit` output.
4. Leave grades out of `--strict`: a low grade is a notice, never a failure, as the design's grade is never a gate.
5. Test each item kind by removal: dropping it changes some ticket's count in a fixture. Test a mismatched pin, a missing half, a disputed claim, and a ticket that reaches the full score only through uptake.

## Acceptance criteria

- [ ] RULE-42-07. Each ticket's grade is counted from its items with the reference grade functions, printed with its lowest factor, and never written.
- [ ] RULE-42-07. Removing any one item kind changes some fixture's count, and a mismatched pin sets intact to 0.
- [ ] RULE-42-02. The checker's tests pass, and `plan_walk.py --strict` reports no problem on every plan.

## Verification

From the repository root:

```sh
python3 -I -m unittest discover -s development/tools -p 'test_*.py'
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete ticket-grades development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer`.

## Notes

Design 5 (levels, the lowest-level rule and the full score) and design 10, "Built with its own logic"; [decisions](../../../../docs/decisions.md), 2026-12-12, "Tickets aim for the full score". Design 9's rule that every rule must change some outcome is why each item kind has a removal test.

The items that need later events (later citations, completion, handoff, later tickets) are counted as of the working tree and the plans now, and as of the record's commit for the snapshot. Like a first turn, a ticket starts at established at best.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:ticket-grades"
context = "epic-42"
goal = "Each ticket's grade is counted with the vault's own bands and lowest-level rule, and never written."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-07"
says = "Each ticket's grade is counted from its items with the reference grade functions."
artifacts = [{ path = "development/tools/plan_walk.py" }, { path = "development/INITIATION.md", section = "Aim for the full score" }]
checks = []
captured = []

[[claim]]
id = "removal"
says = "Removing any one item kind changes some fixture's count."
artifacts = [{ path = "development/tools/test_plan_walk.py" }]
checks = []
captured = []
```
