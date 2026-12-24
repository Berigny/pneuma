# E58-T04 · Reconcile the later examples and name the pair conflict

## Record

```record
trace = "ticket-walk/0"
subject = "task:audit-and-conflict"
context = "epic-58"
goal = "E55, E56 and E57-T04. Reconcile the later examples and name the pair conflict."
commit = "1261cacb0d354d25944f57916d1583dabcbf5326"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-04"
says = "All 17 later examples have a unique disposition with a reproducible check or a stated limit. A named pair conflict tests simultaneous held and undecided outcomes and checked admission in both rule versions."
artifacts = [
  { path = "tools/tests/test_audit_cases.py", sha256 = "ec358e058cfb0dbae5d95928bd681695095bf8fe305dca45b7359ad84b38cc1a" },
  { path = "crates/pneuma-rules/tests/pair_admission.rs", sha256 = "52225ab7aa989d8bd1eae2a41a48ac8b4ea28eb6ee31d5a8d93a9779fe3e3d40" },
  { path = "crates/pneuma-rules/tests/fixtures/pair-admission.toml", sha256 = "1c05f71b72266da2753f77547a9cf483a8aafeb964901046db16f6181966b801" },
  { path = "spikes/vectors/shared-depth.json", sha256 = "00c27b153bf3d418a6551396d78665e7bd5f5f983a4d455515402d4e70a31c16" },
  { path = "development/epics/epic-58-memory-checks/findings/04-audit.md", sha256 = "5582ac8b48b70e2c036b30c98001bdcb99b288c73c5b0cba87a3f5b597228ed1" },
  { path = ".github/workflows/ci.yml", sha256 = "0307b1a1bec51e1b2f3713a85482815c090564c5e428a5fa0456e602db76116d" }
]
captured = [
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_distances_only", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_later_table_has_exactly_one_disposition_per_example", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_needs", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_pair_admission", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_ranges", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_steps", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_weighted_counts", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "tests.test_audit_cases.LaterAudit.test_window", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "rust", test = "pneuma-depth::all_pairs::t16_number_and_range_vectors", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" },
  { run = "51511999141", job = "rust", test = "pneuma-depth::depth::t17_steps_vectors", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" },
  { run = "51511999141", job = "rust", test = "pneuma-rules::pair_admission::one_pair_key_holds_a_winner_and_an_undecided_sibling", report = "605c01189271aa97b00c57d684603d9302875b0db018fd3820b6d229cffc8bd6" }
]
checks = [
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test pair_admission", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** no other ticket. **Origin** The audit review of 2026-12-24, E55, E56 and E57-T04. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Keep the third report's 17 examples separate from E44-T06. Check path, distance, level, ordering, fingerprint and grade examples against their own inputs. Record each point of disagreement.
2. Give the pair conflict a minimal named case, controls and guarded use. Exercise the reference and Rust versions with known outcomes. The wider solver experiment stays a separate decision.

## Acceptance criteria

- [x] RULE-58-04. All 17 later examples have a unique disposition with a reproducible check or a stated limit. A named pair conflict tests simultaneous held and undecided outcomes and checked admission in both rule versions.

## Verification

```sh
hence query explain ready-audit-and-conflict development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py -v
cargo test --locked -p pneuma-rules --test pair_admission
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from vectors and rust.

## Result

On 2026-12-24, on Windows over `8d2e896`, Hence 0.7.0 concluded `ready-audit-and-conflict`. The eight later-table checks and Rust's `one_pair_key_holds_a_winner_and_an_undecided_sibling` passed locally with Python 3.13 and Rust 1.100.1. The [finding](../findings/04-audit.md) names what was measurable for each case. The missing word sets and refinement maps prevent full reproduction of two examples. The weighted counts use the displayed denominators as group sizes.

Each version admitted exactly the requested winner. A tied sibling gaining use, the record disappearing, a changed numeric result or a duplicate or missing id would reverse this finding. This check exercises a synthetic rule set. E57-T04 retains the separate decision on the hand-run solver. Named CI reports are still required.

At `1261cac`, [CI run 51511999141](https://github.com/Berigny/pneuma/actions/runs/51511999141) passed. The `vectors` report confirms all eight later-table checks. The `rust` report confirms the range and step vectors and the pair conflict. Neither report supplies the missing inputs for the two limited examples.
