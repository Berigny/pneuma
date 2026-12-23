# E55-T03 · Write down what this arithmetic must not be used for

## Record

```record
trace = "ticket-walk/0"
subject = "task:arithmetic-limits"
context = "epic-55"
goal = "Third audit section 3. Record three uses of the path and code arithmetic that give wrong answers."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-03"
says = "The codes-and-walks spike says, with a test that recomputes a case for each, that the difference of two record codes is no distance, that grades are ordered only as fractions, and that a path's number orders places and nothing else. Each case shows the wrong use ranking unrelated records ahead of related ones, or reversing two grades."
artifacts = [
  { path = "docs/spikes/codes-and-walks.md" },
  { path = "crates/pneuma-codes/tests/limits.rs" },
  { path = "crates/pneuma-grade/tests/order.rs" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 3. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Recompute the audit's table here instead of trusting it: for each pair of top-level blocks at one citation, how often a prime divides the difference of their codes more often than it divides the difference of one block's codes at one and two citations. Keep one such pair as a vector.
2. Show that reducing the 11 exact grade products modulo 29^4 reverses 26 of their 55 pairs, as recomputed on 2026-12-23, so a grade is compared as a fraction, as `pneuma-grade` does.
3. State the three limits in the spike's text in plain words, and that codes stay for divisibility and verification.
4. Draft one line for AGENTS.md, under Meaning, for the owner in E55-T04. Do not edit AGENTS.md here.

## Acceptance criteria

- [ ] RULE-55-03. The codes-and-walks spike says, with a test that recomputes a case for each, that the difference of two record codes is no distance, that grades are ordered only as fractions, and that a path's number orders places and nothing else. Each case shows the wrong use ranking unrelated records ahead of related ones, or reversing two grades.

## Verification

```sh
hence query explain ready-arithmetic-limits development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-codes -p pneuma-grade
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
