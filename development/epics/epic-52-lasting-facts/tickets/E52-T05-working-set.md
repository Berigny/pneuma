# E52-T05 · Assemble brief within a token budget

## Record

```record
trace = "ticket-walk/0"
subject = "task:working-set"
context = "epic-52"
goal = "Second audit section 5.2 and design section 7. Assemble brief within a token budget."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-05"
says = "Given a budget, a candidate assembler fills open conflicts, lasting facts, current project facts and query hits in a fixed order with integer shares, never exceeds the budget, leaves out tainted records and gives the same bytes for the same inputs."
artifacts = [
  { path = "spikes/lasting-facts/tests/brief.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 5.2 and design section 7. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the assembler with a fixed integer token estimate.
2. Test an empty vault, a budget smaller than one item and a tainted record.

## Acceptance criteria

- [ ] RULE-52-05. Given a budget, a candidate assembler fills open conflicts, lasting facts, current project facts and query hits in a fixed order with integer shares, never exceeds the budget, leaves out tainted records and gives the same bytes for the same inputs.

## Verification

```sh
hence query explain ready-working-set development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test brief
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
