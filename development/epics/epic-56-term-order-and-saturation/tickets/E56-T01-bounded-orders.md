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
  { path = "tools/ref/tests/test_record_tree.py" },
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

**Built, not closed (2026-12-23).** It waits for a CI run that passed; no criterion is ticked and the record is not pinned. On branch `e56-term-order`:

- `tools/ref/record_tree.py`: a seeded generator of synthetic records in planted groups, with shared words, noise, and multilingual, sparse and long-record cases, its term ids keyed hashes; the tree, read three terms deep; and three named orders in whole numbers only, `fewest-records-first/0`, `co-occurrence/0` and the baseline `keyed-lexical/0`. Each keeps at most 128 eligible terms, those held by the most records, and ends its ties with the term id. The score counts pairs among at most 16 terms of a record, so at most 120 pairs a record.
- `tools/ref/tests/test_record_tree.py`, 39 tests, added to this record's artifacts. They run in the `vectors` job's step "Reference package tests", which discovers every test under `tools/ref/tests`, so `.github/workflows/ci.yml` did not change.
- [Finding 01](../findings/01-bounded-orders.md): the limits and what happens past each, the score's formula, the corpus, and the measures.

The audit gave the score's bounds and not its formula. The one defined here: two terms are bound when the records that took both are at least twice what chance would give and above it by at least three times its square root, both tests cross-multiplied into whole numbers; a term's score is the sum of its pair counts over the terms it is bound to. Finding 01, section 7, shows how the result moves with the formula and each setting.

Measured by hand on one Mac (Python 3.13.3); these checks support nothing until CI passes:

- `python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v`: 39 tests, OK.
- `python3 -B -m unittest discover -s tools/ref/tests -t tools`: the whole package at this commit, 646 tests, OK.
- `pneuma-scan leak` and `pneuma-scan primes`: no findings. `spl_lint.py`: 0 errors. `plan_walk.py --strict --offline --no-hence`: no problem.
- On 120 records in four groups: fewest-first is 50 of 50 pure at the first level, covers 50 of 120 records and finds 0 of 4 groups; the score is 111 of 111 pure, covers 111 and finds 4 of 4. On 1,200 mixed records: 990 of 1,006 and 0 of 6, against 1,102 of 1,126 and 5 of 6.
- 20 shuffles of records and of each record's terms give the same order and tree, for all three orders on three corpora.
- Steps counted at 500, 5,000 and 50,000 records stay within 2 × the terms read + 120 × the records + 128 × 127; the score took 36,604, then 251,785, then 2,443,713 steps.

Where it differs from the ticket, or is weaker than hoped:

- The score needs two tests, not one. Either alone fails a corpus here: twice chance alone at a lower factor, and the root test alone at 5,000 records.
- Neither order finds a group written in two languages, a group with no leading word, or groups among records of 1 to 3 terms. The score also misses a group that holds more than half its category. Finding 01, section 10, lists each failure with its figure.
- The count of records for each term has no limit: one whole number for each different term. The limits bound the order, the pair table and the pairs.
- Linear in the record count holds for records of bounded length. A record's own cost is its length.

Not done: no real records, no idle time in the app, no Rust and no vectors; step 1's sessions and days are not modelled. The planted groups and the score were written by the same hand, so E46-T03's own corpora are the independent test.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
