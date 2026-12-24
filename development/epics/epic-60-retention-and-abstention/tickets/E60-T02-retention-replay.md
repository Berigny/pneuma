# E60-T02 · Replay retention without repeated use

## Record

```record
trace = "ticket-walk/0"
subject = "task:retention-replay"
context = "epic-60"
goal = "E60-T01 and E52-T04. Identify which sources remain eligible to recover after the ordinary index forgets a turn."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-02"
says = "An isolated reader replays a rare fact with and without subsequent use and reports whether its evidence remains eligible before and after fade and roll-off. Lookup never increases a grade or serves tainted, withdrawn, erased, replaced or unsupported evidence."
artifacts = [
  { path = "spikes/lasting-facts/tests/retention.rs" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/02-replay.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T01](E60-T01-retrieval-diagnosis.md).

**Origin** E60-T01 and E52-T04. Identify which sources remain eligible to recover after the ordinary index forgets a turn. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Build paired synthetic histories with the same clock and calls. Vary only the source, later use and whether an independently supported current fact survives. Include a Thin source and a record missing from the ordinary index.
2. Compare the plain window, ordinary recall, the E52 lasting policy and a derived lookup rebuilt from eligible current sources. Record the exact loss event and distinguish missing evidence from an index miss. No reads write use events in the comparison.
3. Replay at each lifecycle cut and after a restore. Show erasure and withdrawal dominate any old copy. Check identical output on rebuild and fail on a single blocked source.

4. Supply the actual period of supersession to the lasting policy. Show the last state where evidence holds and the first where it does not, independently of whether a newer value appears in the displayed set.

## Acceptance criteria

- [ ] RULE-60-02. An isolated reader replays a rare fact with and without subsequent use and reports whether its evidence remains eligible before and after fade and roll-off. Lookup never increases a grade or serves tainted, withdrawn, erased, replaced or unsupported evidence.

## Verification

```sh
hence query explain ready-retention-replay development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test retention
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

Record the revision, evidence, exclusions and reopening conditions at review.
