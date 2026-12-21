# Format inventory

[E44-T01](../tickets/E44-T01-format-inventory.md) · [Design §§6, 9 and 12](../../../../docs/design.md#versioned-readers-and-bounds) · [Audit §§1.1–1.2 and 7.3](../../../../docs/audit.md)

| Area | Readers and writers | Compatibility and refusal cases |
| --- | --- | --- |
| Rule engine | Rust `Engine::parse` and `parse_toml`, Python `reason.parse_toml`. A rule-set writer selects an id in the TOML `engine` member. The six shipped sets specify `pneuma-reason/0` and keep their ids and hashes. | X32 runs equivalent texts on both engines with different hashes. P6 refuses an unknown engine. P9-request, P9-reported and P11-status refuse the newer features under the first engine. L15–L17 keep the newer statuses within requests for a check. [Reason contract](../../../../docs/contracts/reason.md) |
| Key file | Rust `KeyFile::open` and `KeyFile::seal`, Python `vault.open_keys` and `vault.seal_keys`. Creation uses `/1` with the store seed. Rotation retains the existing layout, including `/0` for a vault without a sealed store seed. | V22 and V23 read and reproduce legacy bytes. V40 and V41 read and reproduce the newer bytes. V26 refuses an unknown id and V44 refuses a newer body labelled with the earlier id. [Vault contract §4](../../../../docs/contracts/vault.md#4-the-key-file-pneuma-keys1-and-0) |
| Anchor | Rust `AnchorFile::parse` and `write_anchor_file`, Python `vault.parse_anchor` and `vault.anchor_of`. New anchors use `/2` with both lists. | A25 reads `/0`, A43 reads `/1`, and A44 emits `/2`. A17 refuses an unknown id and both malformed version types. A53 refuses acts added to a `/1` file. The proof and log checks are separate from the reader's layout checks. [Vault contract §§14 and 17](../../../../docs/contracts/vault.md#14-checkpoints-and-the-anchor-file) |
| Similarity test model | Rust `TestModel`, `SimilarIndex`, and the index folder's reader and writer. Python `similar` builds entries, scores, searches, and reads and writes the index. | L1 pins the version, L4 and L5 check the inclusive word limit, L6 pins exact rounding, and L9–L12 cover ordering, floors and result limits. L15 checks that a changed model version gives no neighbours. The 64 bucket counts have a total at most 2^24, so each squared norm and dot product is at most 2^48, including the single-bucket boundary. [Similarity contract §§1–5](../../../../docs/contracts/similar.md) |
| Secret screen | Rust and Python `screen` scan and redact before capture seals the bytes. Capture writes the screen version and redacted and leftover counts as profile data. Six classes have per-class hit and near-miss vectors. | S13–S15 cover the applicable placeholder exclusions. S18–S20 keep commit hashes, SHA-256 hashes and citations with zero leftovers. S57–S78 exercise screen version 2 forms. [Screen contract](../../../../docs/contracts/screen.md) |

## Anchor reader disagreement

An isolated local probe passed the synthetic JSON objects `{"v":[]}` and `{"v":{}}` to `AnchorFile::parse` and received `bad-format` for both. At the baseline the Python reference attempted a dictionary lookup with the version value and raised `TypeError`. An unrecognised string gives `bad-format` in both implementations. The contract for ill-typed versions is already `bad-format`. The reference now checks the version's type before the lookup. The shared `A17-version-array` and `A17-version-object` cases carry the full anchor layout and substitute just the version value. Both public readers return `bad-format` for both cases. Regeneration preserves all 53 earlier anchor cases and the five other vault vector files. [Rust reader](../../../../crates/pneuma-vault/src/anchor_file.rs) · [Reference reader](../../../../tools/ref/vault.py)

## Proposed CI citations

The existing `vectors` job discovers six named tests in `ref.tests.test_profile_inventory.Inventory`. The existing `rust` job exercises their corresponding readers and writers.

| Area | Test method in `Inventory` | Supporting Rust tests |
| --- | --- | --- |
| Rules | `test_engine_versions_and_unknown_id` | `pneuma-rules::vectors::every_conformance_set_gives_its_id_hash_and_lints`, `pneuma-rules::vectors::every_load_case_gives_its_codes` |
| Keys | `test_key_versions_and_unknown_id` | `pneuma-vault::vectors::new_key_files_reproduce_from_their_seed`, `pneuma-vault::vectors::v23_and_v41_are_the_next_generation_and_what_rotate_writes`, `pneuma-vault::vectors::key_file_refusals_give_their_codes` |
| Anchors | `test_anchor_versions_and_unknown_id`, `test_malformed_anchor_versions_are_bad_format` | `pneuma-vault::vectors::anchor_files_reproduce_from_their_scripted_logs`, `pneuma-vault::vectors::anchor_file_checks_give_each_vector_s_verdict`, `pneuma-vault::vectors::anchor_file_refusals_give_their_codes` |
| Similarity | `test_similarity_identity_bounds_and_order` | `pneuma-similar::vectors::the_default_limit_and_model`, `pneuma-similar::vectors::every_model_case`, `pneuma-similar::vectors::every_ties_case` |
| Screen | `test_screen_version_classes_and_exclusions` | `pneuma-screen::vectors::every_case`, `pneuma-capture::vectors::screened_streams` |

The malformed cases are checked by `ref.tests.test_profile_inventory.Inventory.test_malformed_anchor_versions_are_bad_format` in `test-report-vectors` and `pneuma-vault::vectors::anchor_file_refusals_give_their_codes` in `test-report-rust`.
