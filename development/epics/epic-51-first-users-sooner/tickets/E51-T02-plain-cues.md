# E51-T02 · Define plain provenance wording

## Record

```record
trace = "ticket-walk/0"
subject = "task:plain-cues"
context = "epic-51"
goal = "Second audit section 3.3. Define plain provenance wording."
commit = "b3e821648e1bfea512a7bb3fb98c8bfd7a999c38"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-51-02"
says = "A contract lists what is shown first, the quote, the source client and date, the standing and any taint warning, each mapped to the design's grades and labels, with codes, rule hashes, proofs and overturn conditions behind a detail view, and every word passes the leak scan."
artifacts = [
  { path = "docs/contracts/plain-cues.md", sha256 = "f8706122202389970a2c55721432765f9abe3278bea532a043973e8057ceac84" },
  { path = "tools/tests/test_plain_cues.py", sha256 = "14fa65cd063ceb17ab17f7e3c7472bf09f33fa7c10c0722c2a3d11e0fffbc4ab" },
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" },
  { path = "docs/design.md", section = "5. The grade", sha256 = "56d0537857fa287620bdb646fd7be00a791018a61249a6ebc779aaff9a18cb43" },
  { path = "docs/design.md", section = "6. Capture, writing and shown", sha256 = "211968afc66b14ee3e197851f7a236b06a1bfda9285cda07cade9c3228c99bd0" },
  { path = "docs/design.md", section = "7. Recall", sha256 = "d18c3ea6aac306e082b5250387df423d4b3594fa51262519eb3246151f711a56" }
]
captured = [
  { run = "51693363985", job = "scan" },
  { run = "51693363985", job = "vectors", test = "tests.test_plain_cues.PlainCues.test_grade_provenance_and_refusal_tables_cover_the_source_codes", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "tests.test_plain_cues.PlainCues.test_no_grade_bypasses_suppression_or_the_taint_warning", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "tests.test_plain_cues.PlainCues.test_record_and_recall_vectors_preserve_warning_order_and_suppression", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "tests.test_plain_cues.PlainCues.test_required_labels_survive_and_detail_fields_stay_out_of_first_view", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" }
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

- [x] RULE-51-02. A contract lists what is shown first, the quote, the source client and date, the standing and any taint warning, each mapped to the design's grades and labels, with codes, rule hashes, proofs and overturn conditions behind a detail view, and every word passes the leak scan.

## Verification

```sh
hence query explain ready-plain-cues development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_plain_cues.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

[CI run 51693363985](https://github.com/Berigny/pneuma/actions/runs/51693363985) passed on main at b3e8216. The four wording contract tests and scan passed. This checks synthetic record and recall vectors only.
