# E54-T01 · Measure what the snapshot's bytes and a load's peak are made of

## Record

```record
trace = "ticket-walk/0"
subject = "task:snapshot-parts"
context = "epic-54"
goal = "Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Measure where the snapshot's bytes and a load's peak memory are."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-54-01"
says = "A report run with the scale job breaks the 50,000-record snapshot's bytes into record lines, term ids and the record ids of its posting rows, and a load's peak into the buffers held at once, on Linux, with the figures in a findings file."
artifacts = [
  { path = "development/epics/epic-54-snapshot-in-pieces/findings/01-snapshot-parts.md" },
  { path = "docs/contracts/synth.md" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Read the [contract](../epic-54.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Count the bytes of each part of `pneuma-exact-index/0` at 8,000 and 50,000 records: the header, each record's line, each scope's term ids, and the record ids spelled in every posting row.
2. Report which buffers a load holds at its peak: the sealed bytes, the opened bytes, the decoded rows and the built index. Use the scale job's `peak_added_bytes` on Linux.
3. Model nothing. Where the third audit's figures differ, say which of its assumptions the index does not meet.

## Acceptance criteria

- [ ] RULE-54-01. A report run with the scale job breaks the 50,000-record snapshot's bytes into record lines, term ids and the record ids of its posting rows, and a load's peak into the buffers held at once, on Linux, with the figures in a findings file.

## Verification

```sh
hence query explain ready-snapshot-parts development/epics/epic-54-snapshot-in-pieces/epic-54-snapshot-in-pieces.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
