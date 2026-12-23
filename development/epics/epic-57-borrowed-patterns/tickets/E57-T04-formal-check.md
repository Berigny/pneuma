# E57-T04 · Spike a formal second check of the rule engine

## Record

```record
trace = "ticket-walk/0"
subject = "task:formal-check"
context = "epic-57"
goal = "Third audit section 2.3 and the reason contract. Find what a formal model of the rule engine shows that two implementations do not."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-57-04"
says = "A formal model of the rule engine's stages, for a stated part of `pneuma-reason/0`, agrees with the Python reference and the Rust crate on that part's vectors, run by hand and outside CI. The findings say what it found that two implementations and 2,000 random rule sets had not, and what keeping it would cost."
artifacts = [
  { path = "spikes/reason-formal/README.md" },
  { path = "development/epics/epic-57-borrowed-patterns/findings/04-formal-check.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E57-T01](E57-T01-patterns-decision.md).

**Origin** Third audit section 2.3 and the reason contract. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Choose the part: checked facts, fixed and default rules, overturn conditions and outranking, without requests for a check.
2. State in the model that a conflict nothing outranks is undecided and passes that on, and prove or test it there.
3. Compare its results with the vectors under `spikes/vectors/reason/`.
4. It adds a tool to install. Keep it out of CI and of the `no-network` job, and record the versions used.

## Acceptance criteria

- [ ] RULE-57-04. A formal model of the rule engine's stages, for a stated part of `pneuma-reason/0`, agrees with the Python reference and the Rust crate on that part's vectors, run by hand and outside CI. The findings say what it found that two implementations and 2,000 random rule sets had not, and what keeping it would cost.

## Verification

```sh
hence query explain ready-formal-check development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
