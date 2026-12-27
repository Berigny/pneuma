# E65-T02 · Resolve naturally phrased questions across domains

## Record

```record
trace = "ticket-walk/0"
subject = "task:natural"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Resolve naturally phrased questions across domains."
commit = "8d5af616c785d5e189c3a3eb8a5dde4045424ee1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-02"
says = "Measure words alone and at most one neutral clarification across both frames and new domains. Report wrong identities, lost and recovered answers, unresolved cases, disclosures and context costs on a separate held-out panel."
artifacts = [
  { path = "development/epics/epic-65-retrieval-continuity/findings/02-independent.md", sha256 = "a355e3b2b1601f542122354d586b381d04c999b83ff9294d8a4c2b427c58ca69" },
  { path = "spikes/assistant-eval/tests/same_name/independent.rs", sha256 = "0c6271a02e9a38d57a24d1c761f7c881be36d955101b0eadbf990abc3d0e1b90" },
  { path = "spikes/assistant-eval/tests/same_name.rs", sha256 = "fcc4a4a175bc89bceb4bbf7e0a79de0222e78f1b8bcf4113277895acaa190940" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "spikes/assistant-eval/tests/same_name/natural.rs", sha256 = "3ebfaee4e388c7f12c96699a885531ec18e2491af524f03ba637a1fa6c778cc7" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/02-natural.md", sha256 = "9a81db9328237940b7a1d8dac5eb129bad95464672e9a4ca97240ece0cc89e1a" }
]
captured = [
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::independent::unseen_language_never_resolves_from_a_shared_name_alone", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::natural::controlled_phrasing_shares_the_sources_and_adds_answers", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::natural::extended_cue_is_single_use_and_still_needs_a_live_opening_entry", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::natural::extended_foundational_discourse_and_replies_require_one_checked_subject", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::natural::extended_transformative_discourse_keeps_time_and_competing_cues_explicit", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::natural::difficult_holdout_uses_new_combinations_and_keeps_unsafe_requests_quiet", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::natural::identity_stays_fixed_when_the_only_answer_changes", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::same_name::natural::prior_exact_answers_and_neutral_replies_keep_their_sources", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Include natural variants, distractors and identical names in several domains. Test unknown, partial and misleading cues, roles changing with time, ambiguity after one exchange and loss of a source. Preserve lineage. The requested answer, fixture key and hidden role cannot choose a subject.

## Acceptance criteria

- [x] RULE-65-02. Measure words alone and at most one neutral clarification across both frames and new domains. Report wrong identities, lost and recovered answers, unresolved cases, disclosures and context costs on a separate held-out panel.

## Verification

```sh
hence query explain ready-natural development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test same_name
```

## Result

See [controlled and holdout panels](../findings/02-natural.md) and [the additional author](../findings/02-independent.md). One exchange gave 9/11 on the first holdout. On the independent panel the extension raised 4/16 to 7/16 after clarification. No control identified a person or gave an answer. More open wording remains unresolved.

[CI run 52036532417](https://github.com/Berigny/pneuma/actions/runs/52036532417) passed on main at 8d5af61. The tests cover both panels, controls and changes in available evidence. On the independent questions, 4/16 refers to E64. The first E65 parser reached 6/16 before the extension reached 7/16.
