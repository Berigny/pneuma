# E52-T02 · Derive facts that cite exact spans

## Record

```record
trace = "ticket-walk/0"
subject = "task:derived-facts"
context = "epic-52"
goal = "Second audit section 4.1 and E14-T05. Derive facts that cite exact spans."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-02"
says = "A derived fact names its subject, a predicate from a closed versioned list, a value and the exact byte spans and hashes of the records it rests on, is held as ordinary evidence, starts at most Thin when a model proposes it, and is refused when any span is erased, withdrawn, tainted or does not match."
artifacts = [
  { path = "spikes/lasting-facts/README.md" },
  { path = "spikes/lasting-facts/tests/derived.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T01](E52-T01-facts-proposal.md).

**Origin** Second audit section 4.1 and E14-T05. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the fact shape and its checks under `spikes/lasting-facts/`.
2. Test spans on character boundaries, a changed byte, an erased source and a tainted source.
3. Show that no stored byte changes.

## Acceptance criteria

- [ ] RULE-52-02. A derived fact names its subject, a predicate from a closed versioned list, a value and the exact byte spans and hashes of the records it rests on, is held as ordinary evidence, starts at most Thin when a model proposes it, and is refused when any span is erased, withdrawn, tainted or does not match.

## Verification

```sh
hence query explain ready-derived-facts development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test derived
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
