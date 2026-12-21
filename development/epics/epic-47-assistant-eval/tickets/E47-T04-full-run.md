# E47-T04 · Run the eval over five simulated years

## Record

```record
trace = "ticket-walk/0"
subject = "task:full-run"
context = "epic-47"
goal = "Proposal sections 5 and 7. Run the eval over five simulated years."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-04"
says = "Every measure of the proposal is reported over five simulated years with its bounds, with recall time and index size per simulated year against Gate C's limits, and with the same results when a second client reads the vault over MCP."
artifacts = [
  { path = "development/epics/epic-47-assistant-eval/findings/02-full-run.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E47-T03](E47-T03-first-run.md), E15-T99 accepted, E16-T99 accepted.

**Origin** Proposal sections 5 and 7. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Rerun with recall in full and the idle pass at their accepted revisions.
2. Report rare facts at 3, 12 and 60 months, stale values, abstention, removal and taint, and text handed to the model, for the vault and each baseline.
3. Read the same vault from two MCP clients and compare hits, order and explanations byte for byte.

## Acceptance criteria

- [ ] RULE-47-04. Every measure of the proposal is reported over five simulated years with its bounds, with recall time and index size per simulated year against Gate C's limits, and with the same results when a second client reads the vault over MCP.

## Verification

```sh
hence query explain ready-full-run development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
cargo run --manifest-path spikes/assistant-eval/Cargo.toml --locked --release -- --seed 47 --years 5
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
