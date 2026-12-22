# E46-T03 · Compare branch quality, coverage and cost

## Record

```record
trace = "ticket-walk/0"
subject = "task:branch-study"
context = "epic-46"
goal = "Audit §§4.4 and 6.3 and design §8. Compare branch quality, coverage and cost."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-46-03"
says = "Every run reports purity, coverage, cost and deterministic replay together. A pure subset that loses useful branches cannot win on purity alone. E30-T06 receives the comparison and its failure cases."
artifacts = [
  { path = "development/epics/epic-46-category-experiments/findings/04-branches.md" },
  { path = "tools/tests/test_branch_order.py" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** E45-T99 accepted.

**Origin** Audit §§4.4 and 6.3 and design §8. Read the [contract](../epic-46.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Compare the specified record tree with keyed lexical order, filtered frequency and exact co-occurrence scoring. Define candidate eligibility, singleton handling, integer bounds, an overflow strategy and stable ties. Never map terms to primes. Judge each order against design section 8: it can be named and versioned, held throughout a measuring window, and worked out within a stated limit. Pair counting grows with the square of a record's terms, so report where each order stops being linear in the record count.
2. Run the two audit-sized synthetic corpora and held-out multilingual, sparse and long-record cases. Permute document and term order at least 20 ways. Measure purity alongside coverage, missed groups, memory, pair count and idle time.
3. Add records one at a time inside a window and count the branches that move, with the order held and with it recounted. Give a rule for terms first seen inside the window and for a record erased inside it.
4. Test concentrated gains and repeated citations by joined families as diagnostics only. Never discount citation multiplicity in a coordinate. Bound expensive inputs and retain the baseline if cost or coverage regresses without a justified trade.

## Acceptance criteria

- [ ] RULE-46-03. Every run reports purity, coverage, cost and deterministic replay together. A pure subset that loses useful branches cannot win on purity alone. E30-T06 receives the comparison and its failure cases.

## Verification

```sh
hence query explain ready-branch-study development/epics/epic-46-category-experiments/epic-46-category-experiments.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_branch_order.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
