# E56-T01 · Write two bounded candidate orders of terms

## Record

```record
trace = "ticket-walk/0"
subject = "task:bounded-orders"
context = "epic-56"
goal = "Third audit section 4.4, design section 8 and the decision of 2026-12-23 on the order of terms. Give E46-T03 two candidate orders with stated limits."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-56-01"
says = "The Python reference gives two named candidate orders in whole numbers only: fewest records first among eligible terms, and a co-occurrence score over at most 128 terms and 16 terms of each record, compared by cross-multiplying. Each states its limit and what happens past it, ends its ties with the term id, maps no term to a prime, gives the same order under 20 shuffles of records and terms, and stays linear in the record count from 500 to 50,000 synthetic records."
artifacts = [
  { path = "tools/ref/record_tree.py" },
  { path = "development/epics/epic-56-term-order-and-saturation/findings/01-bounded-orders.md" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 4.4, design section 8 and the decision of 2026-12-23 on the order of terms. Read the [contract](../epic-56.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Define eligibility by a least record count, and the limit of each order: what is left out when a category has more than 128 eligible terms or a record more than 16.
2. The audit's text gives the score's bounds but not its formula. Define one, state it in the findings, and report how the result depends on it.
3. Build a synthetic corpus of planted topics with shared common words and noise, with multilingual, sparse and long-record cases. The audit's corpus is not available.
4. Report purity with coverage, missed groups, memory and pair count together, as RULE-46-03 asks. A pure order that loses useful branches does not win on purity alone.

## Acceptance criteria

- [ ] RULE-56-01. The Python reference gives two named candidate orders in whole numbers only: fewest records first among eligible terms, and a co-occurrence score over at most 128 terms and 16 terms of each record, compared by cross-multiplying. Each states its limit and what happens past it, ends its ties with the term id, maps no term to a prime, gives the same order under 20 shuffles of records and terms, and stays linear in the record count from 500 to 50,000 synthetic records.

## Verification

```sh
hence query explain ready-bounded-orders development/epics/epic-56-term-order-and-saturation/epic-56-term-order-and-saturation.spl
python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
