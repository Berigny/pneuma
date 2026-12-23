# E56-T03 · Count saturation at each level of a place

## Record

```record
trace = "ticket-walk/0"
subject = "task:level-counts"
context = "epic-56"
goal = "Third audit section 4.3 and design section 8. Find which place under a category holds the records that add nothing."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-56-03"
says = "For each gained record the counts of gained and of adding nothing rise at its place and at each place above it, at most three additions. The reference reports each child's share of its parent's count as exact fractions that add back to the parent's, on a synthetic run with one child at 9 in 10 and its siblings near 3 in 10, and says what this shows that each open category's own mark does not."
artifacts = [
  { path = "tools/ref/saturation.py" },
  { path = "development/epics/epic-56-term-order-and-saturation/findings/03-level-counts.md" }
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

- [ ] RULE-56-03. For each gained record the counts of gained and of adding nothing rise at its place and at each place above it, at most three additions. The reference reports each child's share of its parent's count as exact fractions that add back to the parent's, on a synthetic run with one child at 9 in 10 and its siblings near 3 in 10, and says what this shows that each open category's own mark does not.

## Verification

```sh
hence query explain ready-level-counts development/epics/epic-56-term-order-and-saturation/epic-56-term-order-and-saturation.spl
python3 -I -m unittest discover -s tools/ref/tests -p 'test_saturation.py' -v
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
