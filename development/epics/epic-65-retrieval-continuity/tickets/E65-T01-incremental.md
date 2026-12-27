# E65-T01 · Refresh lookup indexes as evidence changes

## Record

```record
trace = "ticket-walk/0"
subject = "task:incremental"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Refresh lookup indexes as evidence changes."
commit = "8d5af616c785d5e189c3a3eb8a5dde4045424ee1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-01"
says = "Compare a scan, full rebuild and incremental selection across real log changes. Require identical ordered evidence after fresh source checks. Report invalidation, rebuilds, extra space and timed costs under the measured reuse distribution."
artifacts = [
  { path = "development/epics/epic-65-retrieval-continuity/findings/01-parsing.md", sha256 = "6be478881265f78863e7347165a08a9cbf5d6218ae5629f41bb2ec7040783f12" },
  { path = "spikes/lasting-facts/tests/selective_layouts/reuse.rs", sha256 = "0a0686f7873f7bb8d7ac9c346fbe4424e98c38557a5836942c51ea1a4265ac8e" },
  { path = "spikes/lasting-facts/tests/selective_layouts.rs", sha256 = "2467d08142b07a9ec951662fb58bba621bf64e5add5b7585e542c21902c8d06f" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "spikes/lasting-facts/tests/selective_layouts/incremental.rs", sha256 = "551be3868721f80a4fcec92e9f2e7c03851c60a834c01aa526ef0f8eb520e151" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/01-incremental.md", sha256 = "35a9dfe2ee8b51c00dd7edddacbb561f1f15df3bc808cae1ffb89829cb7de984" }
]
captured = [
  { run = "52036532417", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::incremental::reuse::missing_source_at_the_same_head_revokes_reuse_and_can_return", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::incremental::reuse::reused_parsing_preserves_every_claim_objection_and_verdict", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::incremental::incremental_cuts_match_fresh_ordered_evidence_and_replay", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" }
]
checks = [
  { command = "cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts incremental::reuse:: -- --include-ignored --nocapture --test-threads=1", by = "local" },
  { command = "cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts measure_incremental_cuts -- --ignored --nocapture --test-threads=1", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Use append, repeated use, place and support changes, correction, erasure, withdrawal, taint and replay. Distinguish a duplicate receipt from a new head. Revalidate eligibility and scope at the current cut. Include broad, selective and overlapping queries, fresh and repeated histories, and any losses. Charge maintenance to the reader.

## Acceptance criteria

- [x] RULE-65-01. Compare a scan, full rebuild and incremental selection across real log changes. Require identical ordered evidence after fresh source checks. Report invalidation, rebuilds, extra space and timed costs under the measured reuse distribution.

## Verification

```sh
hence query explain ready-incremental development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts
```

## Result

The [posting trial](../findings/01-incremental.md) maintained ordered parity over 18 cuts. Discovery and maintenance outweighed the faster lookup. The [separate parsing trial](../findings/01-parsing.md) found a larger saving from avoiding repeated work on the same verified source. Test immutable reads and cache disposal separately before considering adoption.

[CI run 52036532417](https://github.com/Berigny/pneuma/actions/runs/52036532417) passed on main at 8d5af61. The named replay, missing-source and parity tests check the results at each cut. The release timings are local observations.
