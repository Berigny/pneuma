# E44-T01 · Reconcile the design and versioned readers

## Record

```record
trace = "ticket-walk/0"
subject = "task:format-inventory"
context = "epic-44"
goal = "Audit §§1.1–1.2, 7.3 and design §§6, 7, 9, 12. Reconcile the design and versioned readers."
commit = "d13246f8ac9dcf0c5d58ea8c613171069d1a85bf"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-01"
says = "The published inventory agrees with readers and writers, including legacy vectors, unknown versions, similarity bounds and redaction exceptions. No format bytes or frozen identifiers change."
artifacts = [
  { path = "docs/design.md", section = "6. Capture, writing and shown", sha256 = "211968afc66b14ee3e197851f7a236b06a1bfda9285cda07cade9c3228c99bd0" },
  { path = "docs/design.md", section = "How a decision is recorded and replayed", sha256 = "0162d52b67910c980749ef44b8bf0e39a594b9ef54406432c838678e9547c4f5" },
  { path = "docs/design.md", section = "Versioned readers and bounds", sha256 = "d25a9ba1b83faef26a036f6ed354e918bcf3edc8f06d967253cc6c3986de1130" },
  { path = "docs/contracts/reason.md", section = "1. Loading", sha256 = "c2e24bf9b41cf58b0caf4b29a9c4af1069b645d6d9d73a287173742f10c6499f" },
  { path = "docs/contracts/vault.md", section = "Cases", sha256 = "f6573c566d76f9e368c65091a8eb79e3a4c6c32d7a9fea02eb268df1080fcd4b" },
  { path = "docs/contracts/similar.md", section = "1. The model", sha256 = "0d4fc87e5c94818aad4ec2f8159ae0f36b8d8a69ff3673e5aaab9b5d694ea149" },
  { path = "docs/contracts/screen.md", section = "2. Placeholders, hashes and citations", sha256 = "f87ac9c895161cdb6ac22199e57f46443b3e5080778c64e363f59995bb3c9b6d" },
  { path = "tools/ref/tests/test_profile_inventory.py", sha256 = "039a57a83f1c3c6454bc3f4567317ca3b7a28462ec1f2be246a14e2ed60d816f" },
  { path = "tools/ref/vault.py", sha256 = "5f3b21506987c5ae1f574880a513a2ebd684ab129e52376c1fbc7430165d8033" },
  { path = "tools/make_vault_vectors.py", sha256 = "61adde8981984b13df964c82b80632533d28cb905c36a08b247605ed6f1ece89" },
  { path = "spikes/vectors/vault/anchor-file.json", sha256 = "e3fcd0d56310ecf21cf98bc74da033adda038bb54c652a119eb2adcec8bc22d7" },
  { path = "crates/pneuma-vault/tests/vectors.rs", sha256 = "1ffd22afe077ba5b3da3269d8c24dd0474c75a9d2b60ab313b18a2d683ec53db" },
  { path = "development/epics/epic-44-replay-and-admission/findings/04-formats.md", sha256 = "749243c098e22e3f591de11b27b2d8545ffc929bc7a51bdae7207abd72a345f3" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --no-hence --strict --offline development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_profile_inventory.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-vault -p pneuma-similar -p pneuma-screen --test vectors", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test e44_anchor_probe (temporary test described in the findings)", by = "local" },
  { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_anchor_file.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test vectors --test anchor_file", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
]
captured = [
  { run = "50761977960", job = "rust", test = "pneuma-capture::vectors::screened_streams", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-rules::vectors::every_conformance_set_gives_its_id_hash_and_lints", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-rules::vectors::every_load_case_gives_its_codes", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-screen::vectors::every_case", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-similar::vectors::every_model_case", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-similar::vectors::every_ties_case", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-similar::vectors::the_default_limit_and_model", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::vectors::anchor_file_checks_give_each_vector_s_verdict", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::vectors::anchor_file_refusals_give_their_codes", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::vectors::anchor_files_reproduce_from_their_scripted_logs", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::vectors::key_file_refusals_give_their_codes", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::vectors::new_key_files_reproduce_from_their_seed", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::vectors::v23_and_v41_are_the_next_generation_and_what_rotate_writes", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "vectors", test = "ref.tests.test_profile_inventory.Inventory.test_anchor_versions_and_unknown_id", report = "eb789a389bdcd0716a2987614a0ebfdff05829c73750698e30b289ce693e4444" },
  { run = "50761977960", job = "vectors", test = "ref.tests.test_profile_inventory.Inventory.test_engine_versions_and_unknown_id", report = "eb789a389bdcd0716a2987614a0ebfdff05829c73750698e30b289ce693e4444" },
  { run = "50761977960", job = "vectors", test = "ref.tests.test_profile_inventory.Inventory.test_key_versions_and_unknown_id", report = "eb789a389bdcd0716a2987614a0ebfdff05829c73750698e30b289ce693e4444" },
  { run = "50761977960", job = "vectors", test = "ref.tests.test_profile_inventory.Inventory.test_malformed_anchor_versions_are_bad_format", report = "eb789a389bdcd0716a2987614a0ebfdff05829c73750698e30b289ce693e4444" },
  { run = "50761977960", job = "vectors", test = "ref.tests.test_profile_inventory.Inventory.test_screen_version_classes_and_exclusions", report = "eb789a389bdcd0716a2987614a0ebfdff05829c73750698e30b289ce693e4444" },
  { run = "50761977960", job = "vectors", test = "ref.tests.test_profile_inventory.Inventory.test_similarity_identity_bounds_and_order", report = "eb789a389bdcd0716a2987614a0ebfdff05829c73750698e30b289ce693e4444" }
]
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** Audit §§1.1–1.2, 7.3 and design §§6, 7, 9, 12. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Compare the design, decisions, contracts, constants and vectors. List reason/0 and /1, keys/0 and /1, anchor/0 through /2, the similarity word bound and bucket order, and the screen classes and exclusions.
2. For each identify reader, writer, compatibility and refusal cases. Resolve documentation drift against the design. Escalate semantic disagreement. Add a CI comparison that fails on a changed identifier or bound.

## Acceptance criteria

- [ ] RULE-44-01. The published inventory agrees with readers and writers, including legacy vectors, unknown versions, similarity bounds and redaction exceptions. No format bytes or frozen identifiers change.

## Verification

```sh
hence query explain ready-format-inventory development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_profile_inventory.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

[Format inventory findings](../findings/04-formats.md) map the checked versions to readers, writers, fixtures and existing CI reports.

## Result

At `b09ef17`, the `rust` and `vectors` reports confirm the recorded reader, writer and refusal cases. Both readers refuse array and object anchor versions as `bad-format`. Regeneration preserves the earlier anchor cases and key formats. The run covers the listed synthetic cases and versions. [CI run 50742556064](https://github.com/Berigny/pneuma/actions/runs/50742556064)

### Recheck with snapshot load

The snapshot branch adds a vault error code to the reference reader. At `d13246f`, all 19 named format inventory cases passed in the Rust and vectors reports. [CI run 50761977960](https://github.com/Berigny/pneuma/actions/runs/50761977960)
