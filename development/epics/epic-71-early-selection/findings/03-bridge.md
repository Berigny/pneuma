# E71-T03 · Selected prompt body opens

The `trial-read` feature adds `POST /trial/read` to the local experimental bridge. The capture actor validates the entire chronological receipt list against its checked vault facts before opening bodies. It requires linked prompt and reply records from the same capture session and rejects incomplete, stale, duplicated or reordered cuts. The requested IDs must form an ordered subset of the prompts. The actor handles validation and all selected reads as one operation.

The temporary-vault controls check 0, 2 and 3 body opens on the same three-pair cut. The counters report actual calls to open and authenticate a selected blob and the number of prompt rows in the complete cut. Replies and skipped prompt bodies are outside that calling loop. The damage control corrupts the second pair's blobs. Selecting the first prompt still succeeds with one open and two prompt rows. Selecting the damaged prompt refuses the entire response. A malformed selection containing that prompt is refused during selection validation.

The HTTP control covers the empty cut, a recorded prompt selected by its receipt, and refusal of a stale cut. Ordinary recall still returns both prompt and reply records. The experiment measures the selected-body operation on a disposable vault for one append-only synthetic session. It checks in-memory vault metadata at the actor's current cut. Vault startup, OS disk I/O, subsequent authority checks and recovery after external edits fall outside this measure. Error replies carry no records or counters.

## Local checks

The Windows release run with `trial-read` passed all seven new cases and the four existing bridge cases.

```powershell
$env:CARGO_TARGET_DIR=Join-Path $PWD 'target'
$env:CARGO_INCREMENTAL='0'
$env:CARGO_PROFILE_DEV_DEBUG='0'
cargo test --release --locked --offline --manifest-path spikes/local-http-api/Cargo.toml --features trial-read --test trial_read -- --nocapture
```

- `empty_and_cold_cuts_check_the_vault`
- `ordered_subset_reports_open_attempts_and_keeps_ordinary_recall`
- `cut_rejects_stale_incomplete_reordered_duplicate_and_mispaired_receipts`
- `selection_rejects_reply_foreign_duplicate_and_reordered_ids`
- `complete_cut_across_two_capture_sessions_is_refused`
- `skipped_body_damage_does_not_trigger_an_open_or_allow_a_partial_response`
- `trial_route_delivers_selected_payload_and_refuses_mismatch_without_fallback`
