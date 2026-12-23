# E56-T02 · Put terms first seen inside a window after every ranked term

## Record

```record
trace = "ticket-walk/0"
subject = "task:window-rule"
context = "epic-56"
goal = "Third audit section 4.4 and the decision of 2026-12-23 on the order of terms. Show a change of order inside a window that moves no existing branch."
commit = "1e07b4281294cd64ec21b189a7e5f82a619645cb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-56-02"
says = "A change of order inside a measuring window that only adds new terms after every ranked term moves no record between existing branches: shown on every case of a small tree and by a property test, with a checker that refuses any other change. A run adds skewed records inside a window with the order held, extended and recounted, and reports the records moved, the branches begun and the saturation mark each gives."
artifacts = [
  { path = "tools/ref/record_tree.py", sha256 = "34688c21d9ab4ba943e8705ee4f20f4e753ffa6f5e9f1bd40ba70867e18d731b" },
  { path = "tools/ref/tests/test_record_tree.py", sha256 = "d75aec217f22b7a20a6ce649590a75b42de3745c4f10df7a4deba031c73dc564" },
  { path = "development/epics/epic-56-term-order-and-saturation/findings/02-window-rule.md", sha256 = "a1718af021e8260d5b08cdd27a13bdbbd6518ec9b0a644f9f3b73e151942b9db" }
]
captured = [
  { run = "51448184441", job = "vectors", test = "ref.tests.test_record_tree.SmallTreeTest.test_an_extension_moves_no_record_between_existing_branches", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_record_tree.SmallTreeTest.test_every_other_change_is_refused_and_moves_some_record", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_record_tree.LargerCasesTest.test_an_extension_moves_nothing_and_any_other_change_can", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_record_tree.CheckerTest.test_every_other_change_is_refused_with_its_reason", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_record_tree.WindowTest.test_the_window_run", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_record_tree.WindowTest.test_a_recount_alone_can_turn_the_mark", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" }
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

- [x] RULE-56-02. A change of order inside a measuring window that only adds new terms after every ranked term moves no record between existing branches: shown on every case of a small tree and by a property test, with a checker that refuses any other change. A run adds skewed records inside a window with the order held, extended and recounted, and reports the records moved, the branches begun and the saturation mark each gives.

## Verification

```sh
hence query explain ready-window-rule development/epics/epic-56-term-order-and-saturation/epic-56-term-order-and-saturation.spl
python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

**Closed on 2026-12-24 at `1e07b42`**, the merge commit on main that holds this work. CI run [51448184441](https://github.com/Berigny/pneuma/actions/runs/51448184441) at that commit passed in every job, the macOS job among them. Its `vectors` job ran the reference package's tests, and the record cites six of this ticket's by name: the small tree's every case, the drawn larger cases, the checker's refusals and the window run. E56-T01, which this builds on, closed the same day. What was run by hand, below, is as it was and supports nothing.

**Built, not closed (2026-12-23).** It waits for a CI run that passed and for E56-T01 to close; no criterion is ticked and the record is not pinned. On branch `e56-term-order`, on top of E56-T01's commit:

- In `tools/ref/record_tree.py`: `check_change`, which allows a new order only when it begins with the whole old one and gives a reason for each refusal; `extend`, which builds that one allowed change; `moved`, which counts the records a change moves between existing branches; `mark`, the two-thirds and one-third rule; and `window`, which counts a window under the order held at its end, with records erased inside it left out.
- In `tools/ref/tests/test_record_tree.py`, 23 more tests, 62 in the file, added to this record's artifacts. They run in the `vectors` job's step "Reference package tests"; `.github/workflows/ci.yml` did not change.
- [Finding 02](../findings/02-window-rule.md).

Measured by hand on one Mac (Python 3.13.3); these checks support nothing until CI passes:

- `python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v`: 62 tests, OK, in about 18 seconds.
- `python3 -B -m unittest discover -s tools/ref/tests -t tools`: the whole package at this commit, 669 tests, OK.
- `pneuma-scan leak` and `pneuma-scan primes`: no findings. `spl_lint.py`: 0 errors. `plan_walk.py --strict --offline --no-hence`: no problem.
- Every case of a tree on five terms read three deep: 326 orders, 1,631 extensions, 32 records. No record moved in 52,192 pairings; 31,000 went deeper by new terms only. The checker refuses the other 104,645 changes of order, and each of them moves some record.
- 300 larger cases with seed 5630: no record moved under an extension.
- On the corpus: extending moved 0 of 120 and 0 of 1,200 records for both orders. Recounting moved 64 of 120 by frequency and 21 of 120 by score, and 97 and 65 of 1,200.
- The ticket's worked case is a test: 60 gained with 50 adding nothing is saturated, and with 34 the mark does not turn.

Where it differs from the ticket, or is weaker than hoped:

- The audit's run moved 0, 21 and 61 of 120, the score moving more. Here the recount by frequency moves more, 64 against 21. The corpus differs, and the score's formula is this epic's.
- In this run a recount turned a mark the other way from the worked case: from clear to saturated, in one of four runs (120 records, the score). Three of four marks did not change with the recount.
- The rule has a price. A group first seen inside a window gets no branch of its own until the next window: 0 of 20 of its records in one branch with the order held or extended, against 8 or 14 of 20 recounted.
- The rule as built is wider than "first seen inside the window": any term the order does not rank at the window's start goes to the end, a term seen earlier in too few records included.
- Two things are left open for E30-T06 and the owner, and are not decided here: at which level a new branch counts toward the mark (finding 02, section 7), and whether the order as taken is kept through an erasure or a rebuild may recount it (section 8).

Not done: no replies or levels of a grade, so a record adds something by branch alone; the floor of 20 gained records is a stand-in; no Rust and no vectors.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
