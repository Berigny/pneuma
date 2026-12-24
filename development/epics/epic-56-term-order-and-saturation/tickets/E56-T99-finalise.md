# E56-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-56"
goal = "Epic 56 contract and claim register. Finalise and hand off."
commit = "b6e3f58bb10ccfa7e5d2bf88bf95d16d53de21c3"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-56-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-56-term-order-and-saturation/findings/99-review.md", sha256 = "0e6c25e99cd0d4cf312a143cd8428b3eb108f140ec6b4c8c540a9f832b3869e4" },
  { path = "development/epics/epic-56-term-order-and-saturation/claim-register.yaml", sha256 = "b2fc2242bbb913981734afbf56c691512ddea93dfa6f61242fdc77d47c5d0314" },
  { path = "development/epics/epic-56-term-order-and-saturation/epic-56.contract.yaml", sha256 = "8bd4f0b97b30cfa4478737ad582eca83082730e8383791310af25d3bd948ebb2" }
]
captured = [
  { run = "51478012445", job = "vectors", test = "ref.tests.test_record_tree.ShuffleTest.test_twenty_shuffles_of_records_and_terms_give_the_same_order_and_tree", report = "81251abac27a4fbd02561cbb824bc332d6a524b038a504a7973a6b9c1888050c" },
  { run = "51478012445", job = "vectors", test = "ref.tests.test_record_tree.SmallTreeTest.test_every_other_change_is_refused_and_moves_some_record", report = "81251abac27a4fbd02561cbb824bc332d6a524b038a504a7973a6b9c1888050c" },
  { run = "51478012445", job = "vectors", test = "ref.tests.test_record_tree.SourceTest.test_no_float_no_division_no_root", report = "81251abac27a4fbd02561cbb824bc332d6a524b038a504a7973a6b9c1888050c" },
  { run = "51478012445", job = "vectors", test = "ref.tests.test_saturation.AddTest.test_at_most_three_additions_a_record", report = "81251abac27a4fbd02561cbb824bc332d6a524b038a504a7973a6b9c1888050c" },
  { run = "51478012445", job = "vectors", test = "ref.tests.test_saturation.SharesTest.test_every_place_adds_back_on_drawn_records", report = "81251abac27a4fbd02561cbb824bc332d6a524b038a504a7973a6b9c1888050c" },
  { run = "51478012445", job = "vectors", test = "ref.tests.test_saturation.SourceTest.test_no_float_no_division_no_root", report = "81251abac27a4fbd02561cbb824bc332d6a524b038a504a7973a6b9c1888050c" }
]
```

## Summary

**Role** reviewer. **Depends on** [E56-T01](E56-T01-bounded-orders.md), [E56-T02](E56-T02-window-rule.md), [E56-T03](E56-T03-level-counts.md).

**Origin** Epic 56 contract and claim register. Read the [contract](../epic-56.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Check each order under shuffles of records and terms, its stated limit, the every-case test of the window rule, and that no reference maps a term to a prime or uses a float.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E46-T03 the two candidates, the window rule and their failure cases, and E30-T06 the checker for a change of order inside a window. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [x] RULE-56-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-56-term-order-and-saturation/epic-56-term-order-and-saturation.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-56-term-order-and-saturation/epic-56-term-order-and-saturation.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

Reviewed `f3b4632` against the pinned records for E56-T01 to T03. The online strict plan walk checked their citations and 79 local Python tests passed. The finding records the rule and overturn checks, the limits of the experiment and the material for E46-T03 and E30-T06. [Review](../findings/99-review.md)

The review is pinned at `b6e3f58`. Its vectors job passed all 79 record-tree and saturation tests and reproduced the project plans on the Rust engine. The same workflow's timed recall miss pertains to scale, outside this review. Hence 0.7.0 was used through WSL. Each receiving reviewer records acceptance separately. [Vectors job](https://github.com/Berigny/pneuma/actions/runs/51478012445/job/159083413095) · [Test report](https://github.com/Berigny/pneuma/actions/runs/51478012445/artifacts/17725770445)
