# E55-T05 · Prototype the range filter and the finer near

## Record

```record
trace = "ticket-walk/0"
subject = "task:filter-and-order"
context = "epic-55"
goal = "Third audit sections 4.1 and 4.2 and E15-T01. Measure the range filter and the finer order behind a switch."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-05"
says = "Behind a switch, a place filter answers 'under X' and 'exactly at X' from one list sorted by path number with two searches, and returns exactly the records the slot-by-slot filter returns on every vector and on the 50,000-record vault. Its size and time are reported beside the layout E15-T01 ships, both measured."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs" },
  { path = "docs/contracts/recall.md" },
  { path = "development/epics/epic-55-place-paths/findings/05-filter-and-order.md" }
]

[[claim]]
id = "rule-55-05-order"
says = "Behind the same switch, `near` orders by shared depth, then fewer steps, then more shared modes, then fewer unshared modes, before the rest of design section 7's order, and every tie still ends in the record id. The eval runs with the switch on and off and reports each query whose order changed. With it off recall is byte-equal."
artifacts = [
  { path = "crates/pneuma-recall/src/recall.rs" },
  { path = "docs/contracts/recall.md" },
  { path = "development/epics/epic-55-place-paths/findings/05-filter-and-order.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E55-T04](E55-T04-near-decision.md), E15-T99 accepted.

**Origin** Third audit sections 4.1 and 4.2 and E15-T01. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Build the sorted list from the log. Keep records captured since the last idle pass in a small list beside it, merged at the pass, so a rebuild gives the same list.
2. Measure, do not model. The audit's saving of 18 to 54 times is against rows the index does not hold.
3. Add the order's keys behind the switch, with the modes two blocks share read from the lattice. Codes stay coordinate/0 strings wherever they appear.
4. Run Epic 47's eval with the switch on and off and list each query whose order changed, for the owner.

## Acceptance criteria

- [ ] RULE-55-05. Behind a switch, a place filter answers 'under X' and 'exactly at X' from one list sorted by path number with two searches, and returns exactly the records the slot-by-slot filter returns on every vector and on the 50,000-record vault. Its size and time are reported beside the layout E15-T01 ships, both measured.
- [ ] RULE-55-05-ORDER. Behind the same switch, `near` orders by shared depth, then fewer steps, then more shared modes, then fewer unshared modes, before the rest of design section 7's order, and every tie still ends in the record id. The eval runs with the switch on and off and reports each query whose order changed. With it off recall is byte-equal.

## Verification

```sh
hence query explain ready-filter-and-order development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-recall
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
