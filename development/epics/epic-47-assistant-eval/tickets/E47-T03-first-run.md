# E47-T03 · Run the eval on the foundation as it stands

## Record

```record
trace = "ticket-walk/0"
subject = "task:first-run"
context = "epic-47"
goal = "Proposal sections 6 and 7. Run the eval on the foundation as it stands."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-03"
says = "The measures are reported at a named revision over at least one simulated year, labelled partial wherever recall in full or the idle pass is missing, with the smallest case for each reading of the proposal that the run confirms or refutes."
artifacts = [
  { path = "development/epics/epic-47-assistant-eval/findings/01-first-run.md" },
  { path = "spikes/assistant-eval/README.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E47-T02](E47-T02-eval-harness.md).

**Origin** Proposal sections 6 and 7. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Run one and three simulated years at the current revision. Name every measure the foundation cannot yet give and why.
2. For each reading in proposal section 6, give the numbers and the smallest synthetic case that shows it, or the case that refutes it.
3. Write `findings/01-first-run.md` for E52-T01.

## Acceptance criteria

- [ ] RULE-47-03. The measures are reported at a named revision over at least one simulated year, labelled partial wherever recall in full or the idle pass is missing, with the smallest case for each reading of the proposal that the run confirms or refutes.

## Verification

```sh
hence query explain ready-first-run development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
cargo run --manifest-path spikes/assistant-eval/Cargo.toml --locked --release -- --seed 47 --years 3
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
