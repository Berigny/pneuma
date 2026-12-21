# E52-T03 · Resolve facts by valid time and record time

## Record

```record
trace = "ticket-walk/0"
subject = "task:valid-time"
context = "epic-52"
goal = "Second audit section 4.2. Resolve facts by valid time and record time."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-03"
says = "A candidate rule set, outside the shipped engine versions, answers what held on a given day as known at a given log position, keeps the older value for the past when a fact changes, removes a retracted value from every later answer, reports two equal values as undecided, and gives the same answer under every order of the same events."
artifacts = [
  { path = "spikes/lasting-facts/tests/valid_time.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 4.2. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the candidate rules with default rules, overturn conditions and outranks only.
2. Test a move, a retraction read before and after it, two equal claims and a tainted claim.
3. Replay all orders of each case and compare.

## Acceptance criteria

- [ ] RULE-52-03. A candidate rule set, outside the shipped engine versions, answers what held on a given day as known at a given log position, keeps the older value for the past when a fact changes, removes a retracted value from every later answer, reports two equal values as undecided, and gives the same answer under every order of the same events.

## Verification

```sh
hence query explain ready-valid-time development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test valid_time
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
