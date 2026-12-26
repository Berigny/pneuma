# E64-T01 · Find where a four-axis lookup pays for itself

## Record

```record
trace = "ticket-walk/0"
subject = "task:selective-layouts"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Find where a four-axis lookup pays for itself."
commit = "4d5f2e6b3371f1f05e5b488d651d453c55fea5d6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-01"
says = "Compare the original axes, a smallest-slice reader, sorted columns and a scan over identical rows. Report lookup, build, payload and amortised costs across sizes, question mixes and reuse counts. Preserve ordered parity, including unions and missing positions."
artifacts = [
  { path = "development/epics/epic-64-checked-retrieval/findings/01-checked-cost.md", sha256 = "589776e908bf3ab8aca117f36bfbf6d95784cc78bca45501156ad24640113f67" },
  { path = "development/epics/epic-64-checked-retrieval/findings/01-two-keys.md", sha256 = "987a4bfae775e4a9c1f84b594f610c246155624a728c9048d87a73292166e52c" },
  { path = "spikes/lasting-facts/tests/selective_layouts/two_keys.rs", sha256 = "7e15c2fd23d2ce715187c1c17fa83872d6e8b72bb03fa63e7b21ca6974bdacee" },
  { path = "spikes/lasting-facts/tests/selective_layouts.rs", sha256 = "25d9c1ed181a5c1ee02bdbdde62b5ea3a91e9f99ad1533ab7cf0113d89b49682" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "spikes/lasting-facts/src/axes.rs", sha256 = "db742f0a6022a0de8faa12c73f20fea0904f688a73ae741f46655573a0957d97" },
  { path = "development/epics/epic-64-checked-retrieval/findings/01-selective-layouts.md", sha256 = "f3cab05c91e7818866287f935d1c7155c2af59cf6576a0b2729a5c1b99caaa94" }
]
captured = [
  { run = "52020635047", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::missing_place_and_day_do_not_match_bounds", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::checked_projections_return_identical_values_and_citations", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::checked_rows_match_on_every_axis_and_overlapping_regions", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-lasting-facts::selective_layouts::two_keys::two_key_order_matches_scan_in_checked_and_repeated_panels", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" }
]
checks = [
  { command = "cargo test --locked --release --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts measure_ -- --ignored --nocapture --test-threads=1", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Use the E59 layouts and the same row eligibility. Include selective, skewed, empty and broad probes, repeated places, overlapping regions and dates. Time a fair, strong sorted alternative and separate verification from selection. Report when an index loses. Require a representative end-to-end win and an acceptable space trade-off before recommending adoption.

## Acceptance criteria

- [x] RULE-64-01. Compare the original axes, a smallest-slice reader, sorted columns and a scan over identical rows. Report lookup, build, payload and amortised costs across sizes, question mixes and reuse counts. Preserve ordered parity, including unions and missing positions.

## Verification

```sh
hence query explain ready-selective-layouts development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test selective_layouts
```

## Result

See [lookup costs](../findings/01-selective-layouts.md), [two sorted keys](../findings/01-two-keys.md) and [the checked projection](../findings/01-checked-cost.md). Scans led every one-read layout cell. Two keys led the heavily reused selective mix. The smallest slice led when place-only lookups were frequent. Keep the current reader pending a representative advantage after verification.

[CI run 52020635047](https://github.com/Berigny/pneuma/actions/runs/52020635047) passed on main at 4d5f2e6. The four named cases verify ordered parity, gaps, regions, projections and two sorted keys. Timing is opt-in and local.
