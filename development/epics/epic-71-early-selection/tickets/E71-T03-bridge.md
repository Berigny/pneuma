# E71-T03 · Measure selected body opens in the experimental bridge

## Record

```record
trace = "ticket-walk/0"
subject = "task:bridge"
context = "epic-71"
goal = "Owner request of 2026-12-28. Measure selected body opens in the experimental bridge."
commit = "b8029f7aec6d5d36ddaab3227d6531b7109bb4ae"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-03"
says = "Check the complete ordered capture cut and select prompt bodies before opening them. Measure actual opens, reject mismatches and keep ordinary recall and storage unchanged."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/03-bridge.md", sha256 = "063dfb074f175e8f7b820e4bfc3f572e70aba2beb429e35f621f94cea79930a7" },
  { path = "spikes/blind-recall/early-selection.md", sha256 = "1394f41c92716b17342c599acf2f0082aac433fa2b2c558c2604789d626a7377" },
  { path = ".github/workflows/ci.yml", sha256 = "d120a1043a05290f92bcfed1ccd8f0afacb714ae5a45a176a2add78b0a4acf6f" },
  { path = "spikes/local-http-api/Cargo.toml", sha256 = "c3cdcefd21cf88b1246fd99f7ebd61af39efee933311cca12ee5231f023cf758" },
  { path = "spikes/local-http-api/src/main.rs", sha256 = "d7dac3b51cc96b7a330278ccab358225e4f2dc1d0ccede264c26ebb4d43a47a6" },
  { path = "spikes/local-http-api/src/lib.rs", sha256 = "e17b7ec7c849294b75c20d90e93db81f168e62bcfa25f19083120b5c8f0806b3" },
  { path = "spikes/local-http-api/tests/trial_read.rs", sha256 = "f72849e74dddeca8386f104ba9f64103a525dc51d1b8d90440cf1c60526feb5e" }
]
checks = [
  { command = "cargo test --locked --release --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --test trial_read", by = "local" }
]
captured = [
  { run = "52245157654", job = "vectors", test = "pneuma-local-http-api::trial_read::complete_cut_across_two_capture_sessions_is_refused", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "pneuma-local-http-api::trial_read::cut_rejects_stale_incomplete_reordered_duplicate_and_mispaired_receipts", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "pneuma-local-http-api::trial_read::empty_and_cold_cuts_check_the_vault", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "pneuma-local-http-api::trial_read::ordered_subset_reports_open_attempts_and_keeps_ordinary_recall", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "pneuma-local-http-api::trial_read::selection_rejects_reply_foreign_duplicate_and_reordered_ids", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "pneuma-local-http-api::trial_read::skipped_body_damage_does_not_trigger_an_open_or_allow_a_partial_response", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "pneuma-local-http-api::trial_read::trial_route_delivers_selected_payload_and_refuses_mismatch_without_fallback", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/03-bridge.md).

## Acceptance criteria

- [x] RULE-71-03. Check the complete ordered capture cut and select prompt bodies before opening them. Measure actual opens, reject mismatches and keep ordinary recall and storage unchanged.

## Verification

~~~sh
hence query explain ready-bridge development/epics/epic-71-early-selection/epic-71-early-selection.spl
cargo test --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --test trial_read
~~~

## Result

[CI 52245157654](https://github.com/Berigny/pneuma/actions/runs/52245157654) passed at [b8029f7](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae). The vectors report confirms the 7 named tests cited above. See [the finding](../findings/03-bridge.md) for methods and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.
