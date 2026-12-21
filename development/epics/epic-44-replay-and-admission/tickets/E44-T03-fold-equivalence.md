# E44-T03 · Compare incremental state with a fresh recount

## Record

```record
trace = "ticket-walk/0"
subject = "task:fold-equivalence"
context = "epic-44"
goal = "E09-T06 at d7120ae, state contract T17 and audit §1.3. Compare incremental state with a fresh recount."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-03"
says = "All tested prefixes agree exactly on grades, places, links, standing, access, due events and ordering. A deliberately missed wake-up fails comparison and settled records keep the existing work bound."
artifacts = [
  { path = "crates/pneuma-state/tests/layered.rs" },
  { path = "crates/pneuma-state/tests/generated.rs" },
  { path = "docs/contracts/state.md" }
]
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** E09-T06 at d7120ae, state contract T17 and audit §1.3. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Inventory layered, generated and vector tests. Add generated mixed histories for supersession, retraction, joined families, dispute, taint clear, withdrawal, erasure, same-period writes, long jumps and fade boundaries.
2. At each sequence compare the incremental view and due events against independent from-scratch derivation using identical rule and model versions. Include restart and split batches. Preserve a minimal synthetic failing case.
3. Retain the work-count guard. Demonstrate a missed dependency or period transition is detected and run mutation checks on changed logic.

## Acceptance criteria

- [ ] RULE-44-03. All tested prefixes agree exactly on grades, places, links, standing, access, due events and ordering. A deliberately missed wake-up fails comparison and settled records keep the existing work bound.

## Verification

```sh
hence query explain ready-fold-equivalence development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
cargo test --locked -p pneuma-state --test layered --test generated --test vectors
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
