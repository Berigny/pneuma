# E54-T03 · Write the index's snapshot in a compact form

## Record

```record
trace = "ticket-walk/0"
subject = "task:compact-body"
context = "epic-54"
goal = "Third audit section 4.1 and E48-T01's handles. Write the snapshot with each record id once."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-54-03"
says = "Under a new format id the snapshot holds each record id once and each posting row as packed handles. The Python reference writes the same bytes, a snapshot in the old format is rebuilt and never misread, and recall's hits, order, explanations and abstentions are byte-equal to the present index on the same vault."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs" },
  { path = "crates/pneuma-recall/src/index/snapshot.rs" },
  { path = "crates/pneuma-recall/tests/vectors.rs" },
  { path = "crates/pneuma-recall/tests/erasure.rs" },
  { path = "tools/ref/recall.py" },
  { path = "tools/make_recall_vectors.py" },
  { path = "spikes/vectors/recall/index.json" },
  { path = "docs/contracts/recall.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E54-T02](E54-T02-snapshot-format-decision.md).

**Origin** Third audit section 4.1 and E48-T01's handles. Read the [contract](../epic-54.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Specify `pneuma-exact-index/1` in the recall contract: the records once, in id order, and each posting row as the handles of its records, each written as its difference from the one before. Keep every identity field of the present header. E48-T02's packed layout in memory stays its own question.
2. Write it in the Python reference first, then in Rust, with vectors both produce.
3. Refuse the old format id as stale, so the index rebuilds from the log. Test a cut-off file, a row out of order and a handle past the last record.
4. Run the recall vectors and the handle property test unchanged.

## Acceptance criteria

- [ ] RULE-54-03. Under a new format id the snapshot holds each record id once and each posting row as packed handles. The Python reference writes the same bytes, a snapshot in the old format is rebuilt and never misread, and recall's hits, order, explanations and abstentions are byte-equal to the present index on the same vault.

## Verification

```sh
hence query explain ready-compact-body development/epics/epic-54-snapshot-in-pieces/epic-54-snapshot-in-pieces.spl
cargo test --locked -p pneuma-recall
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Built, not closed (2026-12-24).** The snapshot now holds the index's saved form, `pneuma-exact-index/1` ([recall contract](../../../../docs/contracts/recall.md), section 2.3a): the record lines as before, then each scope once and its rows, where a row names its records by their places among the record lines, the first place and then each step to the next. The text form, `pneuma-exact-index/0`, stays what equality compares, so recall's results are checked against the same bytes as before. The Python reference writes the saved form, and the eight index vectors carry both forms for Rust to match.

It is text, not packed bytes. Each number has one decimal form, which the decoder enforces, and a row cannot name a record twice, out of order, of another scope or past the last record line. A snapshot holding the text form, or the rows of one form under the other's id, is not read: the index is rebuilt from the log. `erasure.rs` shows that through the vault, and the scale tool's test seals six kinds of wrong bytes under a good binding and gets a rebuild each time.

Measured by the scale job, before at `3bd4d92` in run [51333875059](https://github.com/Berigny/pneuma/actions/runs/51333875059) and after at `b89cecb` in run [51338185804](https://github.com/Berigny/pneuma/actions/runs/51338185804), each at 50,000 records with 5 loads:

| | Before | After | Limit |
|---|---|---|---|
| Snapshot's bytes | 199,853,717 | 31,339,595 | none |
| Most a load added | 440.0 MB | 183.8 MB | 512 MB |
| Load, p95 | 1.284 s | 0.864 s | 2 s |
| Recall, p95 | not compared | 38.9 ms | 50 ms |

The snapshot is 6.4 times smaller and a load's peak 2.4 times lower. Both scale jobs passed. Both runs are marked failed because the macOS job was cancelled for want of a runner, so this record is not pinned. The ticket's words 'packed handles' are met by places and steps in decimal text. Writing a term id as 16 bytes and not 32 hex digits would save about 9 MB more and was left out to keep the form readable. E48-T02's layout in memory is untouched.

Checked by hand on a Mac: the recall and synth crates' tests, `cargo clippy` with warnings refused, `tools/check_vectors.py` with all 16 generators, and the scans.

**What would reverse it.** A hit, order, explanation or abstention that differs between an index loaded from the saved form and one rebuilt from the log, or a snapshot in another form read as good.
