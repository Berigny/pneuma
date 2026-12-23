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
  { path = "tools/ref/recall.py" },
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
