# E44-T06 · Reconcile all seventeen audit examples

## Record

```record
trace = "ticket-walk/0"
subject = "task:vector-crosswalk"
context = "epic-44"
goal = "Audit §§2–4 and 8.2. Reconcile all seventeen audit examples."
commit = "1261cacb0d354d25944f57916d1583dabcbf5326"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-06"
says = "CI checks all 17 dispositions and the applicable reference and Rust vectors. Each divergence is explained or blocks handoff. Experimental examples are separated from current guarantees."
artifacts = [
  { path = "tools/tests/test_audit_cases.py", sha256 = "ec358e058cfb0dbae5d95928bd681695095bf8fe305dca45b7359ad84b38cc1a" },
  { path = "crates/pneuma-walks/tests/walks.rs", sha256 = "a087407e7bd03f383dc0a47bce9c1935d1aca761c4d82ea69c5004013addd5c8" },
  { path = "crates/pneuma-grade/tests/counting_replay.rs", sha256 = "8fa0084427cc2a5669d3a883d10fbec0d25fd9cc8d7f6d6ff59b11a34381113c" },
  { path = "spikes/vectors/walks.json", sha256 = "37a8a7b4127e7fe6487900ff604f0b549f61c8e4cf76386c3917437e35fc236a" },
  { path = "spikes/vectors/reason/conformance.json", sha256 = "cb61f5e2063eac8d526154f7259dca0844be1eead182f977de203f92134ce049" },
  { path = "spikes/vectors/round-trip.json", sha256 = "1e7bcc03aa94489f1a529824a57bd7e2d689f3bd704be2af716faa3912093a38" },
  { path = "crates/pneuma-synth/tests/shared_depth.rs", sha256 = "3e800364726e35d4ea03123bc60f7b8ccd16bf81aee83ab5ba551a7f6d9a8298" },
  { path = "development/epics/epic-44-replay-and-admission/findings/03-cases.md", sha256 = "b1181a4048faf245f4d110cee150a4b3f8bee83edeb34d2853fc2032cb3a29f0" },
  { path = ".github/workflows/ci.yml", sha256 = "0307b1a1bec51e1b2f3713a85482815c090564c5e428a5fa0456e602db76116d" }
]
captured = [
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.FirstAudit.test_citation_limit_and_order", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.FirstAudit.test_counting", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.FirstAudit.test_empty_votes", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.FirstAudit.test_experimental_overlap", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.FirstAudit.test_first_table_has_exactly_one_disposition_per_example", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.FirstAudit.test_guarded_trust", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.FirstAudit.test_walks", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "rust", test = "pneuma-codes::round_trip::t15_serde_json_keeps_the_code_a_string", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" },
  { run = "51511999141", job = "rust", test = "pneuma-grade::counting_replay::three_outbound_quotes_can_promote_at_write_and_the_candidate_preserves_counts", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" },
  { run = "51511999141", job = "rust", test = "pneuma-rules::runs::every_case_gives_its_run_why_and_why_not", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" },
  { run = "51511999141", job = "rust", test = "pneuma-synth::shared_depth::both_shared_depths_agree_on_every_ordered_pair_of_paths", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" },
  { run = "51511999141", job = "rust", test = "pneuma-walks::walks::audit_walks_with_different_prefixes", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" },
  { run = "51511999141", job = "rust", test = "pneuma-walks::walks::t9_every_vector_gives_its_verdict", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" }
]
checks = [
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-walks --test walks -p pneuma-grade --test counting_replay", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** E44-T01, E44-T04, E44-T05.

**Origin** Audit §§2–4 and 8.2. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Map W-T1 through W-T13 to actual R1–R11 fixtures, accepted paths or specific refusals. Check stopped walks, closed blocks, citation limits, 194-bit string round trips and equal products from differently ordered full walks. Preserve the sequence.
2. Use the existing exhaustive shared-depth test. Map G-T1 and R-T1 to measured results. Give D-T1 and P-T1 explicit experimental expectations for E46, outside shipped vectors.
3. Record input, version, expected and observed outputs, test id and discrepancy per row. Reject a missing or duplicate id. Document where the audit omits equations or proposes new behaviour.

## Acceptance criteria

- [x] RULE-44-06. CI checks all 17 dispositions and the applicable reference and Rust vectors. Each divergence is explained or blocks handoff. Experimental examples are separated from current guarantees.

## Verification

```sh
hence query explain ready-vector-crosswalk development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py
cargo test --release --locked -p pneuma-synth --test shared_depth
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

On 2026-12-24, Hence 0.7.0 concluded `ready-vector-crosswalk` after the grade replay at `ad61852` entered the integration branch. On Windows with Rust 1.100.1 and Python 3.13, the working tree over `8d2e896` passed all seven first-table checks, the twelve walk tests and the four counting cases. [The case table](../findings/03-cases.md) names the fixtures and the experimental expectations. The full depth sweep runs on release CI.

The three distinct walk inputs now have exact Rust cases. The report's grade requires a cap, and admission depended on the guard in both tested rule versions. E46 owns the empty vote and mode comparison. Reopen the comparison for any changed verdict, lost history or missing example. Named `rust` and `vectors` reports are required for closure.

At `1261cac`, [CI run 51511999141](https://github.com/Berigny/pneuma/actions/runs/51511999141) passed. The `vectors` report confirms the seven first-table checks. The `rust` report confirms both walk tests, the string round trip, the grade comparison, the rule cases and the exhaustive release comparison of both shared depths. The debug build skipped that sweep.
