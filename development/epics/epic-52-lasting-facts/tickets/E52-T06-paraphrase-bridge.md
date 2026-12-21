# E52-T06 · Bridge paraphrase over derived facts

## Record

```record
trace = "ticket-walk/0"
subject = "task:paraphrase-bridge"
context = "epic-52"
goal = "Second audit section 5.3 and design section 9. Bridge paraphrase over derived facts."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-06"
says = "When exact recall finds nothing, similarity may propose derived facts only. Each is returned only after the rules confirm its spans, its standing and its current value, in a list apart from hits, and abstention holds when none survives."
artifacts = [
  { path = "spikes/lasting-facts/tests/bridge.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 5.3 and design section 9. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Use the integer test model from E09-T01, not a chosen model.
2. Test a paraphrase with no shared words, a proposal over a tainted fact and a proposal the rules refuse.

## Acceptance criteria

- [ ] RULE-52-06. When exact recall finds nothing, similarity may propose derived facts only. Each is returned only after the rules confirm its spans, its standing and its current value, in a list apart from hits, and abstention holds when none survives.

## Verification

```sh
hence query explain ready-paraphrase-bridge development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test bridge
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
