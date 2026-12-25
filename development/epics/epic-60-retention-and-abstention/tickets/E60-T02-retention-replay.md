# E60-T02 · Replay retention without repeated use

## Record

```record
trace = "ticket-walk/0"
subject = "task:retention-replay"
context = "epic-60"
goal = "E60-T01 and E52-T04. Identify which sources remain eligible to recover after the ordinary index forgets a turn."
commit = "b3e821648e1bfea512a7bb3fb98c8bfd7a999c38"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-02"
says = "An isolated reader replays a rare fact with and without subsequent use and reports whether its evidence remains eligible before and after fade and roll-off. Lookup never increases a grade or serves tainted, withdrawn, erased, replaced or unsupported evidence."
artifacts = [
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" },
  { path = "spikes/lasting-facts/tests/retention.rs", sha256 = "147004ded0ac40aeab1187f8bcae7345919218383915a92711c219d89c254cfa" },
  { path = "spikes/lasting-facts/tests/harness/mod.rs", sha256 = "6f8aa13263b583283b879c6f6e292cd2a23eb279ff196f189e67ede83ee6809b" },
  { path = "spikes/lasting-facts/src/derived.rs", sha256 = "8195fe8e1f56c6c17c46ae3dcb66a4797c5dfbadd6a3649ddb55899cca6520c3" },
  { path = "spikes/lasting-facts/src/valid_time.rs", sha256 = "24a7684a2c01ab3c0066e459e2c8c1f318af2487ac95811ef3aca298a3904bb0" },
  { path = "spikes/lasting-facts/rules/valid-time.toml", sha256 = "6b47a0f1fc1b2a9f594c061ad7dee9d8c84484bae80cd1fc126febec9bd628bb" },
  { path = "spikes/lasting-facts/src/lasting.rs", sha256 = "0dbd35dc75c1b1b64f8b5cdefb67e82110aec3fb64e30e0611b869f5748d5bc4" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/02-replay.md", sha256 = "bb778100bad82da555c11dbe5a66fc86b90d3669e7317e9d2b328f44fa15a272" }
]
captured = [
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::retention::fade_and_roll_off_are_separate_from_window_loss_with_or_without_later_use", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::retention::the_replacement_period_comes_from_the_log_even_when_no_new_value_is_displayed", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::retention::a_missing_posting_differs_from_a_failed_witness_and_an_unresolved_conflict", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::retention::withdrawal_taint_and_erasure_block_old_candidates_on_rebuild", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::retention::an_independent_current_source_survives_but_cannot_reinstate_a_blocked_citation", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test retention", by = "local" },
  { command = "cargo clippy --locked --manifest-path spikes/lasting-facts/Cargo.toml --test retention -- -D warnings", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T01](E60-T01-retrieval-diagnosis.md).

**Origin** E60-T01 and E52-T04. Identify which sources remain eligible to recover after the ordinary index forgets a turn. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Build paired synthetic histories with the same clock and calls. Vary only the source, later use and whether an independently supported current fact survives. Include a Thin source and a record missing from the ordinary index.
2. Compare the plain window, ordinary recall, the E52 lasting policy and a derived lookup rebuilt from eligible current sources. Record the exact loss event and distinguish missing evidence from an index miss. No reads write use events in the comparison.
3. Replay at each lifecycle cut and after a restore. Show erasure and withdrawal dominate any old copy. Check identical output on rebuild and fail on a single blocked source.
4. Supply the actual period of supersession to the lasting policy. Show the last state where evidence holds and the first where it does not, independently of whether a newer value appears in the displayed set.

## Acceptance criteria

- [x] RULE-60-02. An isolated reader replays a rare fact with and without subsequent use and reports whether its evidence remains eligible before and after fade and roll-off. Lookup never increases a grade or serves tainted, withdrawn, erased, replaced or unsupported evidence.

## Verification

```sh
hence query explain ready-retention-replay development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test retention
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

Hence confirmed readiness after E60-T01. Five [synthetic replay checks](../findings/02-replay.md) passed locally. The Established source survived in both fact readers at all three ages. The Thin source rolled off after one period. Supersession took effect at age 30 even when the displayed set omitted the new value. Reopen on a change to the decay windows, standing, admissibility, dated resolution or window accounting. These scripts give no population recovery rate.

[CI run 51693363985](https://github.com/Berigny/pneuma/actions/runs/51693363985) passed on main at b3e8216. Five lifecycle tests confirmed the controlled source and age comparisons, including the original period of supersession. The counts do not estimate recovery on the original population.
