# E52-T04 · Keep lasting facts from fading

## Record

```record
trace = "ticket-walk/0"
subject = "task:lasting-class"
context = "epic-52"
goal = "Second audit section 5.1 and design section 5. Keep lasting facts from fading."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-04"
says = "A candidate policy marks facts as lasting by a closed list of predicates or by the person's act. A lasting fact at Established or above takes no fade ticks until it is superseded, withdrawn or erased, and the policy uses integers only."
artifacts = [
  { path = "spikes/lasting-facts/tests/lasting.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 5.1 and design section 5. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the policy beside the current decay as a candidate.
2. Test a fact stated once and probed at 3, 12 and 60 months, and a superseded lasting fact.

## Acceptance criteria

- [ ] RULE-52-04. A candidate policy marks facts as lasting by a closed list of predicates or by the person's act. A lasting fact at Established or above takes no fade ticks until it is superseded, withdrawn or erased, and the policy uses integers only.

## Verification

```sh
hence query explain ready-lasting-class development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test lasting
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
