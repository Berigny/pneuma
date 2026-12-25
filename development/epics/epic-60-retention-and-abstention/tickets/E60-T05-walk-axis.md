# E60-T05 · Compare the scoped walk with direct inspection

## Record

```record
trace = "ticket-walk/0"
subject = "task:walk-axis"
context = "epic-60"
goal = "Owner request of 2026-12-25. Test the native four-node walk as another retrieval axis."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-05"
says = "A model-independent reader indexes scoped visits to nodes 0 through 3 of lawful record walks, distinguishes the constraint and adaptation passes and compares lookup with a direct scan. Missing support, wrong scope and repeated visits cannot create evidence. The reader preserves ordinary results and changes no grade."
artifacts = [
  { path = "spikes/subject-walk.toml", sha256 = "a74bcb18736be81dbaab567ae09e58bddb3d0a78a5225323cbc1e2deb06c58bd" },
  { path = "spikes/lasting-facts/src/valid_time.rs", sha256 = "24a7684a2c01ab3c0066e459e2c8c1f318af2487ac95811ef3aca298a3904bb0" },
  { path = "spikes/lasting-facts/rules/valid-time.toml", sha256 = "6b47a0f1fc1b2a9f594c061ad7dee9d8c84484bae80cd1fc126febec9bd628bb" },
  { path = "spikes/lasting-facts/Cargo.toml", sha256 = "655ee2ef230feed355c8f4c56b072bb3fbdf09855460c46a1a43751297cd0b5c" },
  { path = "spikes/lasting-facts/Cargo.lock", sha256 = "0e3dcd60e9b7144b3b1237f030a6ef7a02bde64a5741f18b746955e3224b7ab7" },
  { path = "spikes/assistant-eval/Cargo.lock", sha256 = "6b4b49dfa593e97077a5c8caee9eb32f8876969c4a2a71f8a9661fdb7a648d05" },
  { path = "spikes/term-fingerprint/Cargo.lock", sha256 = "3db5407aef61631a6102a6d20ccedaf53e76fac66b1f08cf226e66d081feea57" },
  { path = "spikes/lasting-facts/src/walk_axis.rs", sha256 = "f2d955aad5b039cb48967b1e49d83cc9e72d64b2cbd2c4d628de6d6e52157137" },
  { path = "spikes/lasting-facts/tests/walk_axis.rs", sha256 = "8d5842e123c2741858569caeed76501ed2a583c2b893d5cd44c6173afbd3a4fa" },
  { path = "spikes/lasting-facts/src/lib.rs", sha256 = "2033eb1529b1860dc9e2e1e5f63032b86dae2c781ac8736dcce42d6f4c1ec2fd" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/05-walk-axis.md", sha256 = "9fd5e2095a2ef544c43013bcdb369ed12a35583219cccd85ec8540b816f022d0" },
  { path = ".github/workflows/ci.yml", sha256 = "56943f746ef75da68bbb14b44f3cbc7ec6eb03f82532956e87b5a4cb524ccf25" }
]
captured = [
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::stops_have_only_earned_halves_and_grade_bands_are_independent", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::repeated_citation_passes_and_category_hops_remain_distinct", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::exact_scope_is_required_and_repeated_queries_preserve_the_original_replies_and_grades", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::missing_or_disqualified_evidence_never_produces_a_posting", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::scoped_lookup_matches_direct_inspection_on_every_visit_and_empty_control", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::only_fully_overturned_groups_skip_deeper_checks_and_unresolved_stays_unresolved", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::exclusions_cannot_cross_a_scope_head_or_day_and_rebuild_after_withdrawal_or_erasure", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::walk_axis::a_checked_overturn_only_covers_its_target_and_never_a_fixed_or_unknown_alternative", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test walk_axis", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Owner request of 2026-12-25. Test the native four-node walk as another retrieval axis. Use the [subject walk](../../../../docs/contracts/subject-walk.md), record movement rules and [grade bands](../../../../docs/contracts/grades.md). The experiment is separate from the time, subject, place and predicate axes.

## Tasks

1. Distinguish the four node roles, the two centre passes, and the three independent grade bands. State which scope belongs to each occurrence.
2. Exercise actual movement rules on synthetic candidates. Include missing halves, repeated citations, disjoint scopes and ineligible evidence.
3. Compare a direct walk scan with a scoped lookup on the same eligible set. State what the comparison proves about the recent window and what still needs a longitudinal experiment.

4. Compare a complete inspection with a walk that skips groups. Require a checked exclusion covering every candidate before skipping. A negative on one member cannot exclude its neighbours. Check fresh and changed source standing. Report skipped groups and actual remaining checks separately from build and lookup costs.

## Acceptance criteria

- [x] RULE-60-05. A model-independent reader indexes scoped visits to nodes 0 through 3 of lawful record walks, distinguishes the constraint and adaptation passes and compares lookup with a direct scan. Missing support, wrong scope and repeated visits cannot create evidence. The reader preserves ordinary results and changes no grade.

## Verification

```sh
hence query explain ready-walk-axis development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test walk_axis
```

## Result

On 2026-12-25, [the comparison](../findings/05-walk-axis.md) matched a direct scan on 324 visits to a pool of 20 checked synthetic hits. Only seven keys had results. In a separate comparison two of five groups were fully overturned. Repeat inspection took 17 verifier calls against 30 with complete inspection, after 58 calls in preparation. No improvement in recall, time or standing follows from the operation counts. Reopen for differences in scope, eligible hits, replay, centre passes or grade bands.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The vectors report confirmed the walk cases, scope and evidence exclusions, mixed groups and agreement with full inspection. The operation counts are specific to the scripted comparison.
