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

- [x] RULE-42-07. Each ticket's grade is counted from its items with the reference grade functions, printed with its lowest factor, and never written.
- [x] RULE-42-07. Removing any one item kind changes some fixture's count, and a mismatched pin sets intact to 0.
- [x] RULE-42-02. The checker's tests pass, and `plan_walk.py --strict` reports no problem on every plan.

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

Completed on 2026-12-12 at `452debf`, CI run 48941186720, which passed 10 of 10 jobs. In `vectors`, the checker's 34 tests passed, `plan_walk --no-hence --offline --strict` reported 39 plans and 0 problems, and the Rust plans test passed.

- `plan_walk.py` counts sixteen kinds of item (`ITEM_KINDS`) across intact, linked and constraint-and-adaptation, and derives levels, grade and score with `tools/ref/grades.py`. A mismatched pin sets intact to nothing. A dispute marks only a thin ticket disputed, through `final_grade`.
- Each ticket's grade prints under its status, with its counts, its lowest factor and what would raise it, and `--emit` writes it under `grades`. Grades never touch `--strict`.
- Tests: removing each item kind changes its factor's count; a mismatched pin; an empty half; a dispute; the full score reached only through uptake; an unknown kind refused; and inputs read from a throwaway repository's plans and tickets.
- On the day, of 24 recorded tickets, 3 reach the full score (the Epic 01 to 03 finalise baselines), 7 are established and 14 collapsed, most for want of a constraint item. The grade and the status are separate readings: E01-T99 is defeasibly warranted, because its mutants claim has no capture, and still at the full score.
- Hand checks on the owner's Mac, which support nothing: the same 34 tests and `plan_walk --strict` with Hence 0.7.0, 0 problems.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:ticket-grades"
context = "epic-42"
goal = "Each ticket's grade is counted with the vault's own bands and lowest-level rule, and never written."
commit = "452debf13633cb9604d8964bcacdb2cabce4e8ab"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-07"
says = "Each ticket's grade is counted from its items with the reference grade functions."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "4a925c5c90d36170ffee8f0b8b556de700d26bd1b3a254e86c94c6cfc44f6ef5" }, { path = "development/INITIATION.md", section = "Aim for the full score", sha256 = "64bc8d517242ecca71d6a1fe948dd6afcaece6b01a6b09528cab4225165de26b" }]
checks = []
captured = [{ run = "48941186720", job = "vectors" }]

[[claim]]
id = "removal"
says = "Removing any one item kind changes some fixture's count."
artifacts = [{ path = "development/tools/test_plan_walk.py", sha256 = "6e336f6bfbf4e275ab795886c18fa97db391f862f73086c1e280b35f805b9c9f" }]
checks = []
captured = [{ run = "48941186720", job = "vectors" }]
```
