# E56-T02 · Put terms first seen inside a window after every ranked term

## Record

```record
trace = "ticket-walk/0"
subject = "task:window-rule"
context = "epic-56"
goal = "Third audit section 4.4 and the decision of 2026-12-23 on the order of terms. Show a change of order inside a window that moves no existing branch."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-56-02"
says = "A change of order inside a measuring window that only adds new terms after every ranked term moves no record between existing branches: shown on every case of a small tree and by a property test, with a checker that refuses any other change. A run adds skewed records inside a window with the order held, extended and recounted, and reports the records moved, the branches begun and the saturation mark each gives."
artifacts = [
  { path = "tools/ref/record_tree.py" },
  { path = "development/epics/epic-56-term-order-and-saturation/findings/02-window-rule.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E56-T01](E56-T01-bounded-orders.md).

**Origin** Third audit section 4.4 and the decision of 2026-12-23 on the order of terms. Read the [contract](../epic-56.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the checker: the new order begins with the whole old order. Anything else is a new order, taken only between windows as a logged change of rule version.
2. Test every case of a tree over five terms read three deep, and a property test over larger ones. Include a record with fewer ranked terms than the tree reads, which the rule may split further.
3. Rerun the audit's comparison on the corpus of E56-T01: its own run moved 0, 21 and 61 of 120 records.
4. Show the effect on a mark. In a window of 60 gained records with 50 adding nothing, 3 × 50 ≥ 2 × 60 and the category is saturated. If recounting makes 16 of them begin a branch, 34 add nothing, 3 × 34 < 2 × 60, and the mark does not turn.
5. Say what the rule does with a record erased inside the window, which E30-T06 also asks.

## Acceptance criteria

- [ ] RULE-56-02. A change of order inside a measuring window that only adds new terms after every ranked term moves no record between existing branches: shown on every case of a small tree and by a property test, with a checker that refuses any other change. A run adds skewed records inside a window with the order held, extended and recounted, and reports the records moved, the branches begun and the saturation mark each gives.

## Verification

```sh
hence query explain ready-window-rule development/epics/epic-56-term-order-and-saturation/epic-56-term-order-and-saturation.spl
python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
