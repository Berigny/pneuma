# E09-T09 · Load the thin exact index from its sealed snapshot

## Record

```record
trace = "ticket-walk/0"
subject = "task:snapshot-load"
context = "epic-09"
goal = "Foundation §5.11 and the owner's decision of 2026-12-21. Load and measure the thin exact index snapshot before Gate C."
commit = "d13246f8ac9dcf0c5d58ea8c613171069d1a85bf"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-12a"
says = "The thin exact index loads from an authenticated snapshot only when its applied seq, index identity, rule-set hashes and checkpoint binding match the checked vault. Loaded bytes and recall results match a rebuild. A missing or invalid snapshot gives a rebuild when the vault's open-time checks pass. Damage reported by those checks refuses both load and rebuild."
artifacts = [
  { path = "crates/pneuma-recall/src/index.rs", sha256 = "89ebc15ba6e8cdafe9eaf9a63b616e24647c1842d2dce882ed2a6b77c5f05d6b" },
  { path = "crates/pneuma-recall/src/index/snapshot.rs", sha256 = "2a6049b6624bd53714787b82358679451ad022af8bc1620a51c9002332693195" },
  { path = "crates/pneuma-recall/src/terms.rs", sha256 = "9322248ea3af584db6b39f6b209a2341bfc010ecf3454ccf271e5c189e301252" },
  { path = "crates/pneuma-recall/tests/erasure.rs", sha256 = "f4888e38604eeb8a49eaf36827d45543195abf327b24cf097ef9d5bf1f616a8b" },
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "c066f68923aee1339f0d277bfaf5a0a68b8f6a6195db06d05d26f34e57649284" },
  { path = "crates/pneuma-vault/src/reads.rs", sha256 = "6a651ff610a27e13b10173d16a44730ce2119f20f58383e666ad59ff81378a2d" },
  { path = "crates/pneuma-vault/src/hits.rs", sha256 = "1800d9aa7d623255647aecaeebf5e3ebd9fe6b90a3ae8dde75bdd9e2df0c54e6" },
  { path = "crates/pneuma-vault/src/idem.rs", sha256 = "96a225cef9eb721c7467339dd3877dac09fbaf50450309e37c1ea9d2aa5143f1" },
  { path = "crates/pneuma-vault/src/erasure.rs", sha256 = "80820cd933308ff281041cc038786f24a2a9071d156522550146c56185b5a0ab" },
  { path = "crates/pneuma-vault/src/error.rs", sha256 = "2e809b51dda1a06a358bcae1762a88a64f564ef6bc90b30f6a72da17ba2e9f71" },
  { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "0f56091a63c922f7e5aa02c12e9e39111d94db9007e4c68320ef846965bea8fb" },
  { path = "crates/pneuma-vault/tests/erasure.rs", sha256 = "84d2a7239c239eb9300166be3d5f86c926a568b73d960ae28734b2efea1ad12e" },
  { path = "tools/ref/vault.py", sha256 = "5f3b21506987c5ae1f574880a513a2ebd684ab129e52376c1fbc7430165d8033" },
  { path = "docs/contracts/recall.md", section = "2.3 Bytes", sha256 = "7628302473045d4e51a2f7f5fedc75bbcf5c16c512ee592e9d2a4d72a0518459" },
  { path = "docs/contracts/vault.md", section = "11. Hit verification", sha256 = "13c4d29e01498782eec1c8b7bd7b0a7cec1061bfb1d1399536e574819454d429" }
]
checks = [
  { command = "cargo test --locked -j 1 -p pneuma-vault --test reads", by = "local" },
  { command = "cargo test --locked -j 1 -p pneuma-vault --test erasure an_erasure_is_refused_before_its_first_step", by = "local" },
  { command = "cargo test --locked -j 1 -p pneuma-recall --test erasure", by = "local" },
  { command = "cargo test --locked -j 1 -p pneuma-recall --lib snapshot", by = "local" },
  { command = "cargo test --locked -j 1 -p pneuma-recall --test vectors", by = "local" },
  { command = "cargo test --locked -j 1 -p pneuma-vault --test vectors the_error_codes_are_the_contracts_in_order", by = "local" },
  { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" }
]
captured = [
  { run = "50761977960", job = "rust", test = "pneuma-recall::erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-recall::erasure::snapshot_rebuilds_after_a_cut_at_data_key_deleted_on_both_reopens", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-recall::lib::index::snapshot::tests::snapshot_decoder_requires_canonical_document_and_posting_rows", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_matches_rebuild_and_thin_recall_on_a_checked_vault", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::erasure::an_erasure_is_refused_before_its_first_step", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::reads::an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::reads::the_index_check_refuses_entries_with_the_wrong_seq_or_log_id", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-vault::vectors::the_error_codes_are_the_contracts_in_order", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" }
]

[[claim]]
id = "rule-09-12b"
says = "The release timing path reports snapshot load with the actual open-time checkpoint and tail check, separately from index rebuild. A fallback or refusal cannot supply a successful load sample."
artifacts = [
  { path = "crates/pneuma-synth/Cargo.toml", sha256 = "99145dd7ba2322b918f5035bb29738e43b3561efd2ad96870a679db7bc56d1b2" },
  { path = "crates/pneuma-synth/src/runner.rs", sha256 = "624d93ce1188cfc3d45022c94207ecbc66688f692383c2eef7c7746f21d038b8" },
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "c066f68923aee1339f0d277bfaf5a0a68b8f6a6195db06d05d26f34e57649284" },
  { path = "crates/pneuma-synth/src/timing/scale.rs", sha256 = "1fdb9340f997e6af69eb6d3ed7f01b768da691c4c15fb6a4487ce24b079eed84" },
  { path = "crates/pneuma-synth/src/timing/vault.rs", sha256 = "cfe6133fc43180170809d7cea08810e2c5e540351ecdcf665bc5098585ad5d22" },
  { path = "crates/pneuma-synth/tests/timing.rs", sha256 = "50d83bb4031b04b678730bbf149551eff5e1683691afe4673733f08d05910e1e" },
  { path = "docs/contracts/synth.md", section = "10.2 The measures over a vault", sha256 = "9dec636a45ef2cb9eb1f0fc86f494e63280e9ff71d6aff6812d4a2371bc2b886" }
]
checks = [
  { command = "cargo test --locked -j 1 -p pneuma-synth --lib snapshot_load", by = "local" },
  { command = "cargo test --locked --release -j 1 -p pneuma-synth --lib snapshot_load", by = "local" },
  { command = "cargo test --locked --release -j 1 -p pneuma-synth --test timing the_limits_hold_only_when_each_is_shown_within_at_the_largest_size", by = "local" }
]
captured = [
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_matches_rebuild_and_thin_recall_on_a_checked_vault", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_prepares_the_index_with_one_requested_run", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_reports_rebuilds_and_refusals_without_counting_them_as_loads", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::scale::snapshot_tests::snapshot_load_requires_all_requested_samples_and_uses_its_own_limit", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::lib::timing::scale::snapshot_tests::snapshot_load_table_shows_times_only_when_there_are_load_samples", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::timing::the_driver_runs_every_measure_at_each_size", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" },
  { run = "50761977960", job = "rust", test = "pneuma-synth::timing::the_limits_hold_only_when_each_is_shown_within_at_the_largest_size", report = "5c7adbfb01ae7fb756c294da0b33800096abde805442847600007886498363a4" }
]
```

## Summary

**Role** engineer. **Depends on** [E09-T02](E09-T02-record-generator.md) and the accepted E07 and E08 handoffs.

The [owner's decision](../../../../docs/decisions.md#exact-index-snapshot-load-before-gate-c) brings forward the snapshot path for the thin exact index so [E09-T03](E09-T03-timings-and-gate-c.md) can measure it. [E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md) reuses the path for full recall after its existing handoffs.

## Tasks

1. Reuse the exact index's canonical bytes and the vault's `pneuma-snapshot/0` seal under the current snapshot key. The vault supplies authenticated checkpoint and tail information for the applied seq. Bind the snapshot to that checked state, the index identity and rule-set hashes. Keep the existing index bytes and store formats.
2. Decode and check the index under the normal vault open path. Compare the loaded index's bytes and thin recall results with a rebuild. Exercise a missing file, invalid bytes or authentication, stale seq or identity, changed rules, a changed vault root, and a previous snapshot key after erasure. Rebuild an unusable snapshot only when the vault's open-time checks pass. Refuse both paths on damage reported by those checks.
3. In the existing release timing path, prepare the signed checkpoint and sealed snapshot before starting the timer. Start each load sample before the vault's open-time check. Include disk read, authentication and decode, and keep the fallback or refusal visible. Report load and rebuild separately with median and p95. E09-T03 owns the 50,000-record Linux run and the foundation limits of 2 s for load and 60 s for rebuild.

## Acceptance criteria

- [ ] RULE-09-12A. The thin exact index loads from an authenticated snapshot only when its applied seq, index identity, rule-set hashes and checkpoint binding match the checked vault. Loaded bytes and recall results match a rebuild. A missing or invalid snapshot gives a rebuild when the vault's open-time checks pass. Damage reported by those checks refuses both load and rebuild.
- [ ] RULE-09-12B. The release timing path reports snapshot load with the actual open-time checkpoint and tail check, separately from index rebuild. A fallback or refusal cannot supply a successful load sample.

## Verification

```sh
hence query explain ready-snapshot-load development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
cargo test --locked -p pneuma-recall -p pneuma-vault
cargo test --locked --release -p pneuma-synth --test timing
```

Use the existing `rust` report for the round trip, rebuild and refusal cases and the timing-driver checks. Record their exact IDs and pin after passing CI. Keep implementation evidence with this ticket and the official timing artifact with E09-T03.

## Result

The thin exact index uses the canonical bytes and the vault's existing snapshot codec. Its authenticated binding includes the checked checkpoint and head, shipped rule hashes and a digest of current data-key ids. A changed key inventory invalidates it even at the same generation and log head. An unusable snapshot falls back to rebuild when the vault's open-time checks pass. Those checks refuse both paths if they report damage. The scale artifact carries separate load and rebuild summaries and verdicts.

Independent local review of `763e2ef` confirmed the two-reopen erasure result with the E44-T02 repair. A separate synthetic probe altered only an older checkpoint witness body. The newest checkpoint and checked tail still passed on open, and the snapshot loaded. Full log verification reported both findings. E09-T03 measures that full verification separately.

The synthetic cut test stops immediately after `DataKeyDeleted` and reopens twice. It checks that the generation, head, checkpoint verdicts and old sealed file still match. The test failed before the inventory binding was added because the old snapshot loaded. With the binding, both opens rebuild without the old postings. The review of the same cut over the E44-T02 repair at `7e888e4` belongs with the independent vault review.

Named cases for the `rust` report:

| Case | What it checks |
|---|---|
| `pneuma-vault::reads::an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key` | The binding, missing and corrupt cache, a stale applied seq or checkpoint, the prior key, and refusal of a damaged prefix, tail or missing object on both log kinds |
| `pneuma-vault::erasure::an_erasure_is_refused_before_its_first_step` | A caller-supplied derived role cannot take the vault's `exact-index` file. |
| `pneuma-vault::vectors::the_error_codes_are_the_contracts_in_order` | The Rust error list matches the vault contract. The vault vector generator checks the Python list against the same contract. |
| `pneuma-recall::erasure::snapshot_rebuilds_after_a_cut_at_data_key_deleted_on_both_reopens` | The same-generation cut and two reopens with no old postings |
| `pneuma-recall::erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record` | A valid pre-erasure snapshot, followed by a rebuild and the surviving paste's recall after erasure |
| `pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_matches_rebuild_and_thin_recall_on_a_checked_vault` | Real timed opens, identical index bytes and thin recall, intact original fixture and fallback for authenticated malformed or stale index bytes and rule hashes |
| `pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_reports_rebuilds_and_refusals_without_counting_them_as_loads` | Fallback and refused opens leave the load sample count at zero |
| `pneuma-synth::lib::timing::scale::snapshot_tests::snapshot_load_requires_all_requested_samples_and_uses_its_own_limit` | The load verdict and 2 s limit require the full successful series |
| `pneuma-synth::timing::the_limits_hold_only_when_each_is_shown_within_at_the_largest_size` | Gate C needs separate load and rebuild verdicts |
| `pneuma-synth::timing::the_driver_runs_every_measure_at_each_size` | The nested load summary and its table row on two small synthetic vaults |

Local Windows release runs of the write and index binaries at 40 and 80 records returned three rebuild and three genuine load samples at each size. Both carried median and p95, with the source head unchanged. The full timing driver remains a Linux CI case.

E09-T03 owns the Linux 50,000-record result and its 2 s load and 60 s rebuild limits. The load verdict includes actual vault open, so its largest-size cost needs measurement.

### Mutation follow-up

Draft PR #46 at `e60621d` passed ordinary CI. The mutation run reported 14 survivors. Local tests caught each of the 13 behavior-changing patches when reapplied individually from the shard artifacts. The baseline tests passed with the original source restored. [Mutation run 50746199580](https://github.com/Berigny/pneuma/actions/runs/50746199580)

| Shard | Artifact row | Local result |
|---|---|---|
| 1 | `crates/pneuma-recall/src/index/snapshot.rs:127:13: replace \|\| with && in ExactIndex::decode_posting` | Caught |
| 1 | `crates/pneuma-vault/src/reads.rs:249:9: replace Vault<L>::check_index_log -> Result<(), VaultError> with Ok(())` | Caught |
| 2 | `crates/pneuma-recall/src/index/snapshot.rs:92:13: replace \|\| with && in ExactIndex::decode_doc` | Caught |
| 3 | `crates/pneuma-recall/src/index/snapshot.rs:91:13: replace \|\| with && in ExactIndex::decode_doc` | Caught |
| 3 | `crates/pneuma-recall/src/index/snapshot.rs:139:5: replace rule_hashes -> [&str; 6] with [""; 6]` | Caught |
| 4 | `crates/pneuma-recall/src/index/snapshot.rs:113:43: replace > with < in ExactIndex::decode_posting` | Caught |
| 4 | `crates/pneuma-recall/src/index/snapshot.rs:139:5: replace rule_hashes -> [&str; 6] with ["xyzzy"; 6]` | Caught |
| 5 | `crates/pneuma-recall/src/terms.rs:84:44: replace \| with ^ in TermId::from_hex` | Equivalent |
| 6 | `crates/pneuma-recall/src/index/snapshot.rs:70:36: replace match guard ix.postings.is_empty() with true in ExactIndex::decode` | Caught |
| 6 | `crates/pneuma-recall/src/index/snapshot.rs:120:51: replace \|\| with && in ExactIndex::decode_posting` | Caught |
| 6 | `crates/pneuma-synth/src/timing/measures.rs:86:16: replace == with != in index` | Caught |
| 6 | `crates/pneuma-vault/src/reads.rs:172:38: replace && with \|\| in Vault<L>::read_line` | Caught |
| 7 | `crates/pneuma-synth/src/timing/scale.rs:125:50: replace > with >= in judge_index_load` | Caught |
| 7 | `crates/pneuma-synth/src/timing/scale.rs:539:36: replace == with != in table` | Caught |

The equivalent patch changes OR to XOR in `TermId::from_hex`. Each successful nibble decode yields a value in 0 through 15. The shift puts the high nibble in bits 4 through 7, and the low nibble occupies bits 0 through 3. Their bitwise intersection is always zero, so OR and XOR produce identical bytes on all 256 nibble pairs. Both expressions preserve the same rejection behavior for invalid hex. The integration revision adds the two disjoint nibble values after the shift, preserving the decoded bytes and the rejection checks.

#### Rust report cases

- `pneuma-recall::lib::index::snapshot::tests::snapshot_decoder_requires_canonical_document_and_posting_rows` checks document metadata and order, document rows after a posting, scope order, posting membership and order, empty postings, and duplicate terms.
- `pneuma-recall::erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record` checks that the vault and recall entry points agree on the actual shipped hashes.
- `pneuma-vault::reads::the_index_check_refuses_entries_with_the_wrong_seq_or_log_id` checks fact admission and the index log verdict after each distinct tail entry edit.
- `pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_prepares_the_index_with_one_requested_run` checks that one rebuild supplies a real load.
- `pneuma-synth::lib::timing::scale::snapshot_tests::snapshot_load_requires_all_requested_samples_and_uses_its_own_limit` refuses a zero-sample load verdict even when the requested count is zero.
- `pneuma-synth::lib::timing::scale::snapshot_tests::snapshot_load_table_shows_times_only_when_there_are_load_samples` checks the timed and empty rows.

CI for the follow-up and the official E09-T03 scale run remain pending.

### Captured snapshot integration

At `d13246f`, the Rust report confirms the decoder, vault refusals, two-open erasure case, snapshot and rebuild equivalence, and full-series timing verdicts. The pull request mutation workflow passed all eight shards and the hand list. E09-T03 owns the official 50,000-record Linux measurements. [CI run 50761977960](https://github.com/Berigny/pneuma/actions/runs/50761977960) · [Mutation run 50761985413](https://github.com/Berigny/pneuma/actions/runs/50761985413)
