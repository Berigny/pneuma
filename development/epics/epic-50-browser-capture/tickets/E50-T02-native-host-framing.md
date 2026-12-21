# E50-T02 · Spike the native host's message framing

## Record

```record
trace = "ticket-walk/0"
subject = "task:native-host-framing"
context = "epic-50"
goal = "Second audit section 3.2. Spike the native host's message framing."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-50-02"
says = "A host on standard input and output reads and writes length-prefixed frames, refuses oversized, truncated and malformed frames, works in binary mode on each platform, and makes no network call, shown in the `no-network` job."
artifacts = [
  { path = "spikes/browser-capture/README.md" },
  { path = "spikes/browser-capture/tests/framing.rs" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** [E50-T01](E50-T01-extension-decision.md).

**Origin** Second audit section 3.2. Read the [contract](../epic-50.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the host under `spikes/browser-capture/` with its own manifest.
2. Test frame limits, a cut frame, a wrong length and binary mode.
3. Run its tests inside the `no-network` job.

## Acceptance criteria

- [ ] RULE-50-02. A host on standard input and output reads and writes length-prefixed frames, refuses oversized, truncated and malformed frames, works in binary mode on each platform, and makes no network call, shown in the `no-network` job.

## Verification

```sh
hence query explain ready-native-host-framing development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test framing
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
