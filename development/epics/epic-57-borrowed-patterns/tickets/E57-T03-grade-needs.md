# E57-T03 · Say what a record still needs for its next grade

## Record

```record
trace = "ticket-walk/0"
subject = "task:grade-needs"
context = "epic-57"
goal = "Third audit section 2.3, design section 5 and E52-T08. Explain what a record's counts lack for a named grade."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-57-03"
says = "From a record's counts and the level bands, plain code gives the fewest more items each factor needs for a named grade, in whole numbers, the same in the Python reference and in Rust, with vectors that include a prompt with no transcript copy. It explains and changes no grade, and no tool result or screen carries it until the owner's decision says so."
artifacts = [
  { path = "crates/pneuma-grade/src/level.rs" },
  { path = "tools/ref/grades.py" },
  { path = "docs/contracts/grades.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E57-T01](E57-T01-patterns-decision.md).

**Origin** Third audit section 2.3, design section 5 and E52-T08. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Work from the grades contract, not the audit: the bands of items for each level, the lowest level setting the grade, and constraint-and-adaptation at 0 while either half is empty.
2. Add the audit's two cases as vectors once checked against the contract: a prompt with no constraint item needs one, its transcript copy, to leave Collapsed; a reply with 3 linked items, 1 constraint item and 2 adaptation items needs 3 more linked items, and 3 more of constraint or adaptation, to be Durable.
3. Where an item can come only from the person's later acts, say so. The explanation never asks a model to supply evidence.
4. `why` gives what holds and what would overturn it. Keep this beside it as a candidate, outside every tool result.

## Acceptance criteria

- [ ] RULE-57-03. From a record's counts and the level bands, plain code gives the fewest more items each factor needs for a named grade, in whole numbers, the same in the Python reference and in Rust, with vectors that include a prompt with no transcript copy. It explains and changes no grade, and no tool result or screen carries it until the owner's decision says so.

## Verification

```sh
hence query explain ready-grade-needs development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
cargo test --locked -p pneuma-grade
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
