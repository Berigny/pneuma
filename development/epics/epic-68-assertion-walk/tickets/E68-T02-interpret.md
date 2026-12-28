# E68-T02 · Propose scoped assertions from ordinary wording

## Record

```record
trace = "ticket-walk/0"
subject = "task:interpret"
context = "epic-68"
goal = "Owner request of 2026-12-27. Propose scoped assertions from ordinary wording."
commit = "8fae4d53b2e3c17b87e6b61973f85055d249631b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-68-02"
says = "Read the question and source text without task hints. Propose nested scope, field, polarity and exact source spans. Test paraphrases, dates, denied and reported speech, ambiguity, similar names and Unicode."
artifacts = [
  { path = "development/epics/epic-68-assertion-walk/findings/02-interpret.md", sha256 = "af09be9bda28d2cfca791021aee6c8d13caf59bbba7ac3d69dcc946a2779a824" },
  { path = "spikes/blind-recall/subject-trials.md", sha256 = "b86d57f3195c4b1e7d19baa71d8dab68aae6edbafac39d1a285403d17a335c73" },
  { path = "spikes/blind-recall/phrasing.py", sha256 = "fb646d629441fc436e13642a77719864708e2e7b4f23fe7ddc16d4f9a3191427" },
  { path = "spikes/blind-recall/test_phrasing.py", sha256 = "91f87cbaafe4386c2ff834394951264d5c7fb4ce79e81c7d88b3d1bc4344cb84" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_phrasing.py' -v", by = "local" }
]
captured = [
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_ambiguity_unstated_parents_and_unrecognized_utterances", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_denial_is_distinct_from_denying_speech", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_doubt_with_a_value_and_doubt_without_one", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_explicit_correction_preserves_old_and_new_literal_bytes", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_explicit_fresh_confirmations", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_paraphrases_agree_on_explicit_scope_and_field", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_prefix_and_postfix_nesting_and_depth_limit", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_published_example_and_unscoped_fields", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_reported_quoted_and_other_speaker_statements_declined", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_similar_names_keep_distinct_normalized_paths", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_time_qualifiers_cannot_become_current_scope_or_value", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" },
  { run = "52099795674", job = "vectors", test = "test_phrasing.PhrasingTests.test_unicode_and_spaces_preserve_the_exact_original_value_span", report = "14c1a5255f017dd38ef7e7b1c66c868394b17de8cea37bf70ac9c4afc3fbcf73" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-68.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#subject-interpretation-and-selective-continuity).

## Tasks

Use the [trial interfaces](../../../../spikes/blind-recall/subject-trials.md). Test the assigned component against the published inputs and independent controls. Record scope, failures, local commands and exclusions in [the finding](../findings/02-interpret.md). Leave the shipped reader and prior evaluation frozen.

## Acceptance criteria

- [x] RULE-68-02. Read the question and source text without task hints. Propose nested scope, field, polarity and exact source spans. Test paraphrases, dates, denied and reported speech, ambiguity, similar names and Unicode.

## Verification

```sh
hence query explain ready-interpret development/epics/epic-68-assertion-walk/epic-68-assertion-walk.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_phrasing.py' -v
```

## Result

[CI 52099795674](https://github.com/Berigny/pneuma/actions/runs/52099795674) passed at [8fae4d5](https://github.com/Berigny/pneuma/commit/8fae4d53b2e3c17b87e6b61973f85055d249631b). The vectors report confirms the 12 named tests cited above. See [the finding](../findings/02-interpret.md) for measured results and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
