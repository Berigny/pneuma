# E57-T02 · Spike a fingerprint of term ids as a similarity fallback

## Record

```record
trace = "ticket-walk/0"
subject = "task:term-fingerprint"
context = "epic-57"
goal = "Third audit section 2.3 and design section 7. Measure a 64-bit fingerprint against the test model at finding near-copies."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-57-02"
says = "A 64-bit fingerprint is counted in whole numbers from a record's keyed term ids, holds no word, is derived, and goes when the record is erased. On the eval's records it is compared with the test model at finding near-copies and pastes: found, falsely matched, size and time. It feeds `inferred[]` alone: no hit, rule, grade or record tree reads it."
artifacts = [
  { path = "spikes/term-fingerprint/README.md" },
  { path = "development/epics/epic-57-borrowed-patterns/findings/02-term-fingerprint.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E57-T01](E57-T01-patterns-decision.md).

**Origin** Third audit section 2.3 and design section 7. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. For each of 64 positions, add 1 for each distinct term id whose bit there is set and subtract 1 otherwise. The fingerprint's bit is set where the sum is above 0, and two fingerprints differ by the bits that differ.
2. Write vectors here. The audit's cannot be reproduced: it names a key and three sets of words without giving the words.
3. Measure on Epic 47's records beside the test model of `pneuma-similar`, and report where it fails: short records, shared common words, another language.
4. It shows that two records share words, as the similarity index can. Treat it the same way: sealed at rest, rebuilt from the log, erased with the record.
5. It counts differing bits and is no tree: the audit found the tree rule broken on 29,810 of 100,000 sampled triples. It never groups records for the record tree.

## Acceptance criteria

- [ ] RULE-57-02. A 64-bit fingerprint is counted in whole numbers from a record's keyed term ids, holds no word, is derived, and goes when the record is erased. On the eval's records it is compared with the test model at finding near-copies and pastes: found, falsely matched, size and time. It feeds `inferred[]` alone: no hit, rule, grade or record tree reads it.

## Verification

```sh
hence query explain ready-term-fingerprint development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
cargo test --manifest-path spikes/term-fingerprint/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
