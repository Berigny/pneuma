# E60-T07 · Look up related subjects without query-time inference

## Record

```record
trace = "ticket-walk/0"
subject = "task:related-reader"
context = "epic-60"
goal = "Owner follow-up to the class walk. Measure a small precomputed subject lookup and keep related material separate from answer support."
commit = "821d0fdd097cea524d1d033eaddc5b00b5d9a65d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-07"
says = "A standalone synthetic reader separates a checked answer from related material and no match. Use more than 29 subjects and all eight roles. Check scope, freshness and eligibility before display, compare with exhaustive lookup and report executable size, index size and measured lookup costs."
artifacts = [
  { path = "spikes/related-reader/Cargo.toml", sha256 = "41738ce190c6e13eafa7494419f0b43bca48be8fdbb853c4f1f00ebe88dd0c06" },
  { path = "spikes/related-reader/Cargo.lock", sha256 = "a2731a80b89b05b12f75a680d09a29e46be9a82f81285dfefb0559582b532e09" },
  { path = "spikes/related-reader/src/main.rs", sha256 = "189fad30d4d147889943b317c85e398c52719c63588b431ec6ddf5ef4444a013" },
  { path = "spikes/related-reader/src/index.rs", sha256 = "37ffadf9bc88a73f45e61f2dc45644d80247afb4c152473f609213d1ae0050af" },
  { path = "spikes/related-reader/src/tests.rs", sha256 = "a702cbe5556625206b89961fc64550a3e210a2ee7c0fba87e63407387bc3118b" },
  { path = ".github/workflows/ci.yml", sha256 = "655901c5d7a333b7376cb26145ca61cddba9549d637de1a689492db83aea45e7" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/07-related-reader.md", sha256 = "7619bcf59476b7e002d6b8ada45f9d994fe318c7cf53e18cd0950305ec8335a7" }
]
captured = [
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::reader_checks::demo_distinguishes_all_three_outcomes", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::reader_checks::a_revoked_target_disappears_from_navigation_on_rebuild", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::reader_checks::closed_and_disputed_claims_cannot_fall_back_to_old_or_related_support", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::reader_checks::cap_follows_filtering_and_does_not_cross_roles_or_projects", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::tests::one_visual_foundation_covers_64_siblings_and_keeps_shared_citations", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::tests::splitting_a_sibling_replaces_its_parent_without_reclassifying_other_properties", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::tests::alias_refinement_cross_cut_and_gap_cannot_enter_as_siblings", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" },
  { run = "51749899820", job = "vectors", test = "pneuma-related-reader::pneuma_related_reader::reader_checks::every_role_on_sixty_four_subjects_matches_direct_inspection", report = "afc360f3911949a2d00d6e3e354c70ec8060734d549d131bf4c39d2cc672b092" }
]
checks = [
  { command = "cargo test --manifest-path spikes/related-reader/Cargo.toml --locked", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T06](E60-T06-class-affinity.md). See the [review](../findings/SYNTHESIS.md) and [subject walk](../../../../docs/contracts/subject-walk.md).

## Tasks

1. Use a synthetic design system. Keep subject identity independent of storage slots. Exercise a sibling partition, duplicate, refinement, overlap and gap. No external taxonomy, copied implementation, real memory or new store format.
2. Build a disposable lookup for checked inputs. At read time use exact keys and bounded precomputed links. No model, network, fresh inference or text generation. Show the source and route separately. Withhold on conflicting evidence or stale scope.
3. Check a direct reference, rebuilds and blocked sources. Measure the release program with a 50,000-row fixture. Separate build, lookup and retained data. Keep E09 and E60-T04 measurements separate.

## Acceptance criteria

- [x] RULE-60-07. A standalone synthetic reader separates a checked answer from related material and no match. Use more than 29 subjects and all eight roles. Check scope, freshness and eligibility before display, compare with exhaustive lookup and report executable size, index size and measured lookup costs.

## Verification

```sh
hence query explain ready-related-reader development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/related-reader/Cargo.toml --locked
```

## Result

The [directory experiment](../findings/07-related-reader.md) distinguishes three outcomes and compares every key on 64 subjects. A separate finite inventory checks an exact partition before and after a split. Reopen if a related source can answer, the reference disagrees or the caller can reuse a stale cut. The timings cover in-memory lookup only.

[CI run 51749899820](https://github.com/Berigny/pneuma/actions/runs/51749899820) passed on main at 821d0fd. The vectors report verified all eight cases, including the separate outcomes, rebuild, direct comparison, and visual partition before and after a split. The local measurements are illustrative.
