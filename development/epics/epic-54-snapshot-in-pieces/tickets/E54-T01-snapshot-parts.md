# E54-T01 · Measure what the snapshot's bytes and a load's peak are made of

## Record

```record
trace = "ticket-walk/0"
subject = "task:snapshot-parts"
context = "epic-54"
goal = "Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Measure where the snapshot's bytes and a load's peak memory are."
commit = "ed47ad14095c57b1f99e9ad0a200196391c3ca0d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-54-01"
says = "A report run with the scale job breaks the 50,000-record snapshot's bytes into record lines, term ids and the record ids of its posting rows, and a load's peak into the buffers held at once, on Linux, with the figures in a findings file."
artifacts = [
  { path = "development/epics/epic-54-snapshot-in-pieces/findings/01-snapshot-parts.md", sha256 = "974b5e30e65f1a3c565f852b6c813cfbe6386f07a26ad1c121af1c341fc6b800" },
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "03983bffaa93dbf11d0d40c4687182abd0d79254fe9095dae296c354769d3e80" },
  { path = "docs/contracts/synth.md", sha256 = "90f7398a0e7ae79729c0316c4435a424af95ebc908fe87ccf2151f28cac7fd18" }
]
captured = [
  { run = "51460743861", job = "scale" },
  { run = "51460743861", job = "rust", test = "pneuma-synth::lib::timing::measures::snapshot_tests::the_snapshot_s_parts_count_every_byte_once", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" }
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

- [x] RULE-54-01. A report run with the scale job breaks the 50,000-record snapshot's bytes into record lines, term ids and the record ids of its posting rows, and a load's peak into the buffers held at once, on Linux, with the figures in a findings file.

## Verification

```sh
hence query explain ready-snapshot-parts development/epics/epic-54-snapshot-in-pieces/epic-54-snapshot-in-pieces.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `ed47ad1`**, main's head. CI run [51460743861](https://github.com/Berigny/pneuma/actions/runs/51460743861), started by hand at that commit with the scale job at 8,000 and 50,000 records, passed in every job that ran: 11 jobs, the scale job among them. Its macOS job was cancelled with no step run, for want of a runner, so the run is marked failed; this record cites no macOS job, and the owner's decision of 2026-12-24 is to go by the Linux and Windows jobs. The scale job's index measure gave the text form's parts again at 50,000 records, byte for byte what Finding 01 has from the earlier run: 103 bytes of header, 1,446,565 of record lines, 47,611,041 of rows' scopes and term ids and 150,796,008 of record ids, 199,853,717 in all. The `rust` job ran the test that the parts count every byte once. The finding's figures for a load's peak are of the text form sealed whole, as it was at `3bd4d92`; the snapshot has since changed form under E54-T03 and T04, whose tickets give the later figures. As said below, the peak's breakdown into buffers is arithmetic from one reading.

**Built, not closed (2026-12-24).** The index measure's line now counts the bytes of the index's text form by part, the size of the sealed file, and on Linux what a finished load still holds, so the peak less that is what a load held only while it ran ([synth contract](../../../../docs/contracts/synth.md), section 10.2). [Finding 01](../findings/01-snapshot-parts.md) gives the figures from the scale job of run [51333875059](https://github.com/Berigny/pneuma/actions/runs/51333875059) at `3bd4d92`. At 50,000 records the snapshot is 199,853,717 bytes: 75.5% is record ids written again in every row, 23.8% each row's scope and term id, and under 1% the records. A load adds 440.0 MB at its peak and still holds 102.8 MB when it has finished. The peak matches the sealed bytes and the opened copy held together, 399.7 MB, with the open vault.

The scale job passed. The run is marked failed because its macOS job was cancelled for want of a runner, so this record is not pinned to it. The breakdown of a load's peak into buffers is by arithmetic from one peak reading, not a reading of each buffer. Checked by hand on a Mac: the measure's tests, `cargo clippy` with warnings refused, and the scans.

**What would reverse it.** A part of the text form's bytes counted twice or not at all, or a figure quoted from a run smaller than 50,000 records.
