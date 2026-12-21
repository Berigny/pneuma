# E47-T02 · Run the probes against the vault and three baselines

## Record

```record
trace = "ticket-walk/0"
subject = "task:eval-harness"
context = "epic-47"
goal = "Proposal sections 4 and 5, second audit section 7.1. Run the probes against the vault and three baselines."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-02"
says = "Each probe runs against the vault, a plain similarity store, a recent window and a running profile, each given the same turns. The harness writes only ids, hashes and counts, and the same seed and revision give the same output."
artifacts = [
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/tests/harness.rs" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** [E47-T01](E47-T01-synthetic-person.md).

**Origin** Proposal sections 4 and 5, second audit section 7.1. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Drive each turn through the vault's real write path with the supplied clock, and through the idle pass where it exists.
2. Build the baselines: the same replies in a similarity store with the same similarity model and a fixed top k; the newest turns within a fixed token budget; and a profile rewritten after each chat by a fixed script over the generator's fact table, labelled an upper bound on freshness.
3. Score each probe with the proposal's measures and one-sided 95% bounds. Count the text handed to the model in bytes and in a fixed integer token estimate. Keep the hand-run reader stage out of CI and report it apart.

## Acceptance criteria

- [ ] RULE-47-02. Each probe runs against the vault, a plain similarity store, a recent window and a running profile, each given the same turns. The harness writes only ids, hashes and counts, and the same seed and revision give the same output.

## Verification

```sh
hence query explain ready-eval-harness development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test harness
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
