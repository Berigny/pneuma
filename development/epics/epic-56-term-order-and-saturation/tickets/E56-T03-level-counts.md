# E56-T03 · Count saturation at each level of a place

## Record

```record
trace = "ticket-walk/0"
subject = "task:level-counts"
context = "epic-56"
goal = "Third audit section 4.3 and design section 8. Find which place under a category holds the records that add nothing."
commit = "1e07b4281294cd64ec21b189a7e5f82a619645cb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-56-03"
says = "For each gained record the counts of gained and of adding nothing rise at its place and at each place above it, at most three additions. The reference reports each child's share of its parent's count as exact fractions that add back to the parent's, on a synthetic run with one child at 9 in 10 and its siblings near 3 in 10, and says what this shows that each open category's own mark does not."
artifacts = [
  { path = "tools/ref/saturation.py", sha256 = "e27c720006842d26bdb420d2935a2f1facd91b114dddd9f50fc5af36513b2bcc" },
  { path = "tools/ref/tests/test_saturation.py", sha256 = "2c660ad228a71c871e183957966889e801da4f15e35c9f08148985b18f5bb04f" },
  { path = "development/epics/epic-56-term-order-and-saturation/findings/03-level-counts.md", sha256 = "8f62f1be51d1fd415452e4749c5fd5382d3f4ecf9c3a53ed8e268c357901e660" }
]
captured = [
  { run = "51448184441", job = "vectors", test = "ref.tests.test_saturation.AddTest.test_a_record_counts_at_its_place_and_each_place_above", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_saturation.AddTest.test_at_most_three_additions_a_record", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_saturation.SharesTest.test_every_place_adds_back_on_drawn_records", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_saturation.SharesTest.test_the_ticket_s_vector", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_saturation.RunTest.test_one_kind_at_nine_in_ten", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" },
  { run = "51448184441", job = "vectors", test = "ref.tests.test_saturation.SourceTest.test_no_float_no_division_no_root", report = "58b6344e7f570140d036ae8a8372846e2526df9bb048f3c1f0cb2c9be8e267ec" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 4.3 and design section 8. Read the [contract](../epic-56.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Keep the two counts at each of a path's levels, in whole numbers.
2. Add the vector: three children with 1 of 5, 2 of 5 and 9 of 10 adding nothing give their parent 12 of 20.
3. A kind is a category and has a mark of its own (design section 8), so a kind at 9 in 10 is already marked. Report whether level counts add anything for records placed where no kind is open, or only a quicker way to find the child.
4. The audit's further measures of spread by level are optional. Include one only if a step of the run uses it. No floats and no square roots.

## Acceptance criteria

- [x] RULE-56-03. For each gained record the counts of gained and of adding nothing rise at its place and at each place above it, at most three additions. The reference reports each child's share of its parent's count as exact fractions that add back to the parent's, on a synthetic run with one child at 9 in 10 and its siblings near 3 in 10, and says what this shows that each open category's own mark does not.

## Verification

```sh
hence query explain ready-level-counts development/epics/epic-56-term-order-and-saturation/epic-56-term-order-and-saturation.spl
python3 -I -m unittest discover -s tools/ref/tests -p 'test_saturation.py' -v
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

**Closed on 2026-12-24 at `1e07b42`**, the merge commit on main that holds this work. CI run [51448184441](https://github.com/Berigny/pneuma/actions/runs/51448184441) at that commit passed in every job, the macOS job among them. Its `vectors` job ran the reference package's tests, and the record cites six of this ticket's by name: the counts at a place and above it, the three additions, the shares that add back and the run with one kind at 9 in 10. What was run by hand, below, is as it was and supports nothing.

**Built, not closed (2026-12-23).** It waits for a CI run that passed; no criterion is ticked and the record is not pinned. On branch `e56-term-order`, on top of E56-T02's commit:

- `tools/ref/saturation.py`: `LevelCounts`, which adds each gained record's two counts at its place and at each place above it, one to three additions and never more; `shares`, each kind's exact share of its parent's counts with a row for the records placed at the parent itself; `adds_back`; `mark`; and two seeded runs.
- `tools/ref/tests/test_saturation.py`, 17 tests, added to this record's artifacts. They run in the `vectors` job's step "Reference package tests"; `.github/workflows/ci.yml` did not change.
- [Finding 03](../findings/03-level-counts.md).

Measured by hand on one Mac (Python 3.13.3); these checks support nothing until CI passes:

- `python3 -I -m unittest discover -s tools/ref/tests -p 'test_saturation.py' -v`: 17 tests, OK, in under a second.
- `python3 -B -m unittest discover -s tools/ref/tests -t tools`: the whole package at this commit, 686 tests, OK.
- `pneuma-scan leak` and `pneuma-scan primes`: no findings. `spl_lint.py`: 0 errors. `plan_walk.py --strict --offline --no-hence`: no problem.
- The vector: 1 of 5, 2 of 5 and 9 of 10 give the parent 12 of 20, with shares 1/12, 1/6 and 3/4 of the records that add nothing.
- Run `one-kind` (seed 5631, 900 records, 1,880 additions): the kind at 180 of 200, its siblings at 67, 67 and 74 of 200, the category at 417 of 900. The kind holds 2/9 of the gained records and 60/139 of those that add nothing.
- Run `no-kind` (seed 5632, 1,000 records): every kind near 3 in 10, the category at 426 of 1,000, and the 200 records that fit no kind at 180 of 200.
- The parts add back to the whole at every place of both runs and of 3,000 drawn records (seed 5633).

Where it is weaker than the audit hoped:

- For a kind at 9 in 10 the level counts show nothing its own mark does not: design section 8 already marks it.
- What they add is small: the counts of the records placed at a category itself, by subtraction; each kind's share in one read; and a check that the counts add back. The first matters only if a category's mark is judged with its kinds' records. Design section 8 does not say which, and this is left to E30-T06 and the owner.
- They do not say which branch of the record tree holds the records that add nothing where no kind is open. The same counts kept by a record's path in the tree would; that was not built.

Not done: the audit's optional measures of spread, since no step of the run uses one; dormant and closed kinds, moved and erased records; no Rust and no vectors.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
