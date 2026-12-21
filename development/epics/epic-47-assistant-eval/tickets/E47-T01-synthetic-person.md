# E47-T01 · Generate a synthetic person over simulated years, with its key

## Record

```record
trace = "ticket-walk/0"
subject = "task:synthetic-person"
context = "epic-47"
goal = "Proposal sections 3 and 7, second audit section 7.2. Generate a synthetic person over simulated years, with its key."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-01"
says = "The generator writes the same chats, events, probes and key for the same seed and parameters, in Rust and in a Python reference. Every fact kind, event kind, noise ratio and injection of the proposal is present, the key comes from the generator's fact table only, and nothing real is used."
artifacts = [
  { path = "spikes/assistant-eval/README.md" },
  { path = "spikes/assistant-eval/ref/person.py" },
  { path = "spikes/assistant-eval/tests/person.rs" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Proposal sections 3 and 7, second audit section 7.2. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the generator under `spikes/assistant-eval/` with its own manifest, outside the workspace's crates. Model each fact with an id, a value and the periods it holds: stable, changing, rare but important, preferences with exceptions, and facts about other people.
2. Script events: introduce, restate in other words, change, contradict, retract and erase. Add turns with no lasting fact and tainted reads of outside content that carry false facts. Each turn's time comes from a supplied clock, never the machine's.
3. Write probes at set periods, each with its key: the ids that must return, the ids that must not (stale, retracted, erased, tainted) or abstention. Show byte-equal output from the Python reference for the same seed.

## Acceptance criteria

- [ ] RULE-47-01. The generator writes the same chats, events, probes and key for the same seed and parameters, in Rust and in a Python reference. Every fact kind, event kind, noise ratio and injection of the proposal is present, the key comes from the generator's fact table only, and nothing real is used.

## Verification

```sh
hence query explain ready-synthetic-person development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test person
python3 -I spikes/assistant-eval/ref/person.py --seed 47 --check
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
