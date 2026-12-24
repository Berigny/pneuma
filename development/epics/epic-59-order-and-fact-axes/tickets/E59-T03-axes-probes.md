# E59-T03 · Add probes across subjects, about the past and about what changed

## Record

```record
trace = "ticket-walk/0"
subject = "task:axes-probes"
context = "epic-59"
goal = "Fourth audit's condition for keeping the index and the eval proposal. Give the eval the questions that would tell an index on several axes from plain recall."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-03"
says = "Behind a switch, the eval generates three more kinds of probe from the seed, each with its answer taken from the synthetic person's profile: a question across two subjects, a question about a stated past period, and a question about what changed between two dates. The vault and each baseline are scored on them. With the switch off the stream, the probes and every figure of the first run are byte-equal."
artifacts = [
  { path = "spikes/assistant-eval/src/lib.rs" },
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/README.md" },
  { path = "docs/proposed-assistant-eval.md" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/03-axes-probes.md" },
  { path = "spikes/assistant-eval/src/main.rs" },
  { path = "spikes/assistant-eval/src/bin/harness.rs" },
  { path = "spikes/assistant-eval/src/axes.rs" },
  { path = "spikes/assistant-eval/tests/harness.rs" },
  { path = "spikes/assistant-eval/axes_report.py" },
  { path = "spikes/assistant-eval/order_report.py" },
  { path = "spikes/assistant-eval/rerun.py" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml", by = "local" },
  { command = "python3 -B spikes/assistant-eval/axes_report.py target/measure", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Fourth audit's condition for keeping the index and the eval proposal. **Feeds** Its probes join the measures [E47-T04](../../epic-47-assistant-eval/tickets/E47-T04-full-run.md) reports over five years. It closes no earlier ticket. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Define each kind in the eval proposal first: what is asked, what counts as right, as stale and as false, and what a right abstention is when the profile holds no answer.
2. Generate them from the seed with no clock and no unseeded choice, in direct and paraphrased wording.
3. Score the vault, the recent window, the similarity store and the profile on them for seeds 47 and 1. These are the figures E59-T07 compares against.
4. Use made-up subjects and values only.

## Acceptance criteria

- [ ] RULE-59-03. Behind a switch, the eval generates three more kinds of probe from the seed, each with its answer taken from the synthetic person's profile: a question across two subjects, a question about a stated past period, and a question about what changed between two dates. The vault and each baseline are scored on them. With the switch off the stream, the probes and every figure of the first run are byte-equal.

## Verification

```sh
hence query explain ready-axes-probes development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

On 2026-12-25, Hence 0.7.0 on Linux concluded `ready-axes-probes` at `e0b3347`. The [comparison](../findings/03-axes-probes.md) over `ce8edfe` with Rust 1.100.1 on Windows scored all four readers on 1,128 extra questions. All four ordinary controls retained the first run's input and result hashes. The vault recalled 215/564 complete answers and gave no right silence on 564 controls. A missing score, a wrong subject or period in a key or a changed ordinary stream would overturn this result. Confirm the two new harness cases in the vectors report before closure.
