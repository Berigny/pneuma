# E69-T01 · Rebuild current authority after a loss

## Record

```record
trace = "ticket-walk/0"
subject = "task:boundaries"
context = "epic-69"
goal = "Owner request of 2026-12-27. Rebuild current authority after a loss."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-69-01"
says = "Compare broad refusal with independently established read boundaries and new witnessed confirmation. Check missing halves, unknown boundaries, erasure, withdrawal, taint, consent and replay. Count stale releases and unrelated losses."
artifacts = [
  { path = "development/epics/epic-69-selective-continuity/findings/01-boundaries.md", sha256 = "380b6d22a09d27c41f396e733bd75f7a856b55632fa2921588f0228c8d5dcf97" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/read_boundary.py", sha256 = "28aa9d4dc63191cedc4a00fb7d0f5750b24034b6521f1d11a6fb4444d46061e2" },
  { path = "spikes/blind-recall/test_read_boundary.py", sha256 = "8bce06995c322a577c469ca6e356bdb625652c73c0fee349835b67f137e637ac" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_boundary.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_read_boundary.ReadBoundaryTest.test_assistance_needs_a_matching_fresh_witnessed_complete_declaration", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_read_boundary.ReadBoundaryTest.test_broad_and_selective_stale_releases_and_unrelated_losses", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_read_boundary.ReadBoundaryTest.test_fresh_confirmation_authorizes_only_its_own_source", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_read_boundary.ReadBoundaryTest.test_invalid_input_cannot_admit_an_earlier_source", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_read_boundary.ReadBoundaryTest.test_loss_of_either_half_projects_one_unavailable_event", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_read_boundary.ReadBoundaryTest.test_no_consent_or_refusal_yields_no_assisted_confirmation", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_read_boundary.ReadBoundaryTest.test_only_applicable_losses_set_the_boundary", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-69.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/01-boundaries.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-69-01. Compare broad refusal with independently established read boundaries and new witnessed confirmation. Check missing halves, unknown boundaries, erasure, withdrawal, taint, consent and replay. Count stale releases and unrelated losses.

## Verification

```sh
hence query explain ready-boundaries development/epics/epic-69-selective-continuity/epic-69-selective-continuity.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_boundary.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 7 named tests cited above. See [the finding](../findings/01-boundaries.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
