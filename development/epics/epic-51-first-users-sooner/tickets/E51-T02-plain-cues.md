# E51-T02 · Define plain provenance wording

## Record

```record
trace = "ticket-walk/0"
subject = "task:plain-cues"
context = "epic-51"
goal = "Second audit section 3.3. Define plain provenance wording."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-51-02"
says = "A contract lists what is shown first, the quote, the source client and date, the standing and any taint warning, each mapped to the design's grades and labels, with codes, rule hashes, proofs and overturn conditions behind a detail view, and every word passes the leak scan."
artifacts = [
  { path = "docs/contracts/plain-cues.md" },
  { path = "tools/tests/test_plain_cues.py" },
  { path = ".github/workflows/ci.yml" },
  { path = "docs/design.md", section = "5. The grade" },
  { path = "docs/design.md", section = "6. Capture, writing and shown" },
  { path = "docs/design.md", section = "7. Recall" }
]
checks = [
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_plain_cues.py -v", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E51-T01](E51-T01-trial-decision.md).

**Origin** Second audit section 3.3. Read the [contract](../epic-51.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Map each grade, label and refusal of design sections 5 to 7 to one plain cue.
2. Write the mapping as a contract with test vectors for recall results and the record view.
3. Run the leak scan over it.

## Acceptance criteria

- [ ] RULE-51-02. A contract lists what is shown first, the quote, the source client and date, the standing and any taint warning, each mapped to the design's grades and labels, with codes, rule hashes, proofs and overturn conditions behind a detail view, and every word passes the leak scan.

## Verification

```sh
hence query explain ready-plain-cues development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_plain_cues.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
