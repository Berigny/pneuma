# E59-T04 · Index derived facts on four axes

## Record

```record
trace = "ticket-walk/0"
subject = "task:fact-axes"
context = "epic-59"
goal = "Fourth audit's proposal, E52-T02's derived facts and E55-T01's path numbers. Give each derived fact a position on four axes and answer ranges over them."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-04"
says = "In the lasting-facts spike each accepted derived fact gets a position on four axes: the place in force of the records it rests on, numbered as E55-T01 numbers a path; its subject, in a keyspace of its own; its predicate and revision from the closed list; and the day it holds from. Each axis is one sorted list of whole numbers and a range on it is two searches. A question over any of the axes returns exactly the facts a plain filter over all the facts returns, on every vector and on the eval's facts."
artifacts = [
  { path = "spikes/lasting-facts/src/axes.rs" },
  { path = "spikes/lasting-facts/tests/axes.rs" },
  { path = "spikes/lasting-facts/README.md" },
  { path = ".github/workflows/ci.yml" }
]

[[claim]]
id = "rule-59-04-derived"
says = "The index is derived and stores nothing in the vault: built from the log it has the same bytes whatever order the facts arrive in, and a fact leaves it when a record it rests on is tainted, withdrawn or erased. No word, subject or predicate is given a prime or a lattice place, no number stands for a set of facts, and no position is added to or subtracted from another."
artifacts = [
  { path = "spikes/lasting-facts/src/axes.rs" },
  { path = "spikes/lasting-facts/tests/axes.rs" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/04-fact-axes.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T01](E59-T01-axes-decision.md).

**Origin** Fourth audit's proposal, E52-T02's derived facts and E55-T01's path numbers. **Feeds** E59-T05 and E59-T06 read it, and E59-T07 measures it. It closes no earlier ticket. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. State how each axis is numbered before writing it. The place uses E55-T01's number. A subject's position comes from a keyed id in its own keyspace, as a term id does; say what, if anything, makes one subject lie under another. A predicate's is its position in `lasting-facts-predicates/0` with its revision. The day is a whole number.
2. Build each axis as a sorted list with the facts' ids beside it. Answer 'under X' and 'exactly at X' on one axis, and several axes together, in whole numbers.
3. Test against a plain filter over every fact: every vector, every fact of the eval's seeds, and a property test over generated facts.
4. Take a fact's standing from E52-T02's check and E52-T03's resolution, never from its position. Test a tainted, a withdrawn and an erased record.
5. Write the same facts as plain sorted columns and as one tree keyed by the four positions in turn. E59-T07 compares the three.
6. Add the tests to CI's `vectors` job beside the spike's others.

## Acceptance criteria

- [ ] RULE-59-04. In the lasting-facts spike each accepted derived fact gets a position on four axes: the place in force of the records it rests on, numbered as E55-T01 numbers a path; its subject, in a keyspace of its own; its predicate and revision from the closed list; and the day it holds from. Each axis is one sorted list of whole numbers and a range on it is two searches. A question over any of the axes returns exactly the facts a plain filter over all the facts returns, on every vector and on the eval's facts.
- [ ] RULE-59-04-DERIVED. The index is derived and stores nothing in the vault: built from the log it has the same bytes whatever order the facts arrive in, and a fact leaves it when a record it rests on is tainted, withdrawn or erased. No word, subject or predicate is given a prime or a lattice place, no number stands for a set of facts, and no position is added to or subtracted from another.

## Verification

```sh
hence query explain ready-fact-axes development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test axes
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
