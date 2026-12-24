# E53-T02 · Spike an external timestamp for checkpoints

## Record

```record
trace = "ticket-walk/0"
subject = "task:timestamp"
context = "epic-53"
goal = "Second audit section 6.1. Spike an external timestamp for checkpoints."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-53-02"
says = "A separate opt-in tool sends only a checkpoint root to the chosen service and stores the returned proof beside the checkpoint, and a verifier checks it offline. The vault and every test make no network call."
artifacts = [
  { path = "spikes/timestamp/README.md" },
  { path = "spikes/timestamp/tests/verify.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E53-T01](E53-T01-durability-decision.md).

**Origin** Second audit section 6.1. Read the [contract](../epic-53.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

The 2026-12-25 decision defers this work. Only a further owner decision naming a permitted service can supply `timestamp-service-approved`. The folder approval does not supply it.

## Tasks

1. Write the tool under `spikes/timestamp/`.
2. Test the offline verifier on recorded synthetic proofs, including a wrong root and a cut proof.

## Acceptance criteria

- [ ] RULE-53-02. A separate opt-in tool sends only a checkpoint root to the chosen service and stores the returned proof beside the checkpoint, and a verifier checks it offline. The vault and every test make no network call.

## Verification

```sh
hence query explain ready-timestamp development/epics/epic-53-durable-across-years/epic-53-durable-across-years.spl
cargo test --manifest-path spikes/timestamp/Cargo.toml --locked --test verify
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
