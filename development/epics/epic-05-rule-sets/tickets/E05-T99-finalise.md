# E05-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E05-T06](E05-T06-decay-and-six-sets.md).

## Tasks

1. Check that F3 is pushed and CI is green on GitHub Actions at a revision that holds `73b4978` to `6efd922`.
2. Check each RULE-05 condition against the decide crate contract and the ticket Results.
3. Check the F3 milestone review of the rule sets, and that its findings are fixed or recorded.
4. Review CLAIM-05-01 against the findings and record its disposition.
5. On the owner's Mac, run this epic's part of [backfill.md](../../../backfill.md) once, then validate the plan.

## Acceptance criteria

- [x] RULE-05-01 to RULE-05-03. The six final rule sets decide every named case (P1-P9, V1-V9, W1-W8, L1-L8, N1-N7) the same in Python and Rust, removal and shuffle pass on each set, and every part of every set changes some case.
- [x] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [x] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root, once the F3 milestone review's fixes are pushed with CI green on GitHub and E04-T99 is accepted:

```sh
P=development/epics/epic-05-rule-sets/epic-05-rule-sets.spl
hence --version
hence query why-not epic-05-closure-ready "$P"
hence plan validate "$P" --strict
hence query explain epic-05-closure-ready "$P"
```

Run `why-not` before [backfill.md](../../../backfill.md) and the rest after it. Its block for Epics 04 to 06 runs this epic's commands once: it completes the six engineer tasks, asserts `contract-rules-hold`, `review-evidence-recorded` and `claim-05-01-reviewed`, and completes `finalise`. Do not run them again here. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epic 06 asserts `epic-05-handoff-accepted` once this ticket is accepted.

## Result

Open. The F3 milestone review is recorded and its findings are fixed, but the fixes are not yet pushed. The ticket is not done until they are pushed with CI green, E04-T99 is accepted and the owner's Mac step has run.

1. CI on GitHub Actions is green at two revisions that hold `73b4978` to `6efd922` and `f8e8d4c`: run 48066842546 at `64bdc67` and run 48070689145 at `65e6eb7`, 10 of 10 jobs each. The milestone review's fixes came after them.
2. Each RULE-05 condition against the evidence:
   - RULE-05-01. CI is green (task 1). `make_decide_vectors.py --check` matches its 6 files. F3.3a to F3.3f add no crate code, only rule text, tools and tests over `pneuma-rules`; the hand list covers the rule text, and the review's fixes change no crate source but the evidence set's hash string, so cargo-mutants over them found no mutant. The defaults the sets take, among them questions 15 and 17, are in `docs/decisions.md`; their other readings are in decide.md and reason.md.
   - RULE-05-02. `pneuma-rules`' `decide.rs` and `pneuma-decide`'s D26 decide every named case as the Python reference does: 204 decided and 152 refused since the fixes. D28's near misses go through the reference too since `b1c44a5`. `shipped.rs` removes each part, and every list of every case is tried in every order (decide.md 1.4); since `b5a9dc0` a test also checks that the at-once shuffle moves every list.
   - RULE-05-03. Removing each of the 71 parts changes some case. The hand list holds 108 `rules/` entries: the review killed all 102 of F3.3f at `e8cc170`, and the six its fixes add are killed.
3. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). It found two "should" findings, G06 and G09, and five nits, G10 to G14, and all are fixed in `ce73d2f` to `6ba3d04`; G08, across the epics, is fixed in `02bdead` and recorded by `f980f79`. G06 changes a shipped set: a tainted or pasted reply's own citation is now refused, so the evidence set has a new hash. The fixes are committed on main but not yet pushed, and CI on GitHub is pending for them.
4. CLAIM-05-01 is supported by findings 01, 02 and 04, and no overturn condition is shown. It stays open until this ticket is accepted.
5. The Hence step on the owner's Mac is pending: `why-not`, then [backfill.md](../../../backfill.md)'s block for Epics 04 to 06, then `plan validate` and `explain`, as Verification says.

Checked revision: `e8cc170fc6251e6d71dbeeee6ea98d42b04f28a6` for the review; the fixes are on main past it.

**Closed on 2026-12-12.** The milestone review's fixes, `6975414` to `ddd7fcc`, are on main, and CI run 48942257594 at `006cf90`, 10 of 10 jobs, holds them and everything since. backfill.md's block for Epics 04 to 06 ran on the owner's Mac at `006cf90` with Hence 0.7.0; every task was ready when completed, and `hence query explain epic-05-closure-ready` derives the closure. The reviewer facts asserted rest on this Result and the findings it cites. The run is recorded in [E18-T03](../../epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-05"
goal = "Epic 05 closes on its milestone review, with the six final rule sets deciding every named case alike in Python and Rust."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-05-01-to-03"
says = "The six final rule sets decide every named case (P1-P9, V1-V9, W1-W8, L1-L8, N1-N7) the same in Python and Rust, removal and shuffle pass on each set, and every part of every set changes some case."
artifacts = [{ path = "rules/place.toml", sha256 = "f3cf4d3d40cdf8450f0ab7ecb81572d43eb04fd61ad87a6bca78de3738f44f82" }, { path = "rules/evidence.toml", sha256 = "a0969fe7efd6168749b1ac152250eeafa49cc5c6d1a868571cc9aa98829e9ab3" }, { path = "rules/standing.toml", sha256 = "b030383737d7936defe79d8e7b15ff2e44c5b2ae388d6c6f96064aae08a93dc6" }, { path = "rules/recall.toml", sha256 = "bd1617a6b64d2f3f398281f205ed6563a3f4421bdf66dc3c8dfb2efdc39b0324" }, { path = "rules/links.toml", sha256 = "ef229a5987f7fa85b56189463d0edd0cb72a5e610fb3b4eeb60ac228cd786610" }, { path = "rules/decay.toml", sha256 = "17920885244d031ba2b80a9774c576625897e4874392013a9482cb670d73c268" }, { path = "docs/contracts/decide.md", section = "8.2 The six sets (U1)", sha256 = "00f476a57feca4a11709eafcd0ef865d4d1367f9a28ab949a1459991e6f75a5d" }, { path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "bc5c9a01531fbab71e1d21d15e692bec792b3486749b554cf12a8bdded6e5b39" }]
checks = [{ command = "python3 -B tools/make_decide_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-rules --test decide --test shipped", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "review-evidence"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-05-rule-sets/findings/04-milestone-review.md", sha256 = "65de87484bc2170e24a4c40c73ee134158791586eb076f601b7812ef0d803942" }, { path = "development/epics/epic-05-rule-sets/claim-register.yaml", sha256 = "e0f106c1e861b132b06ed924a7f34c726a3af841ed895384fcc1767b996403ea" }]
checks = [{ command = "hence --version", by = "local" }, { command = "hence query why-not epic-05-closure-ready \"development/epics/epic-05-rule-sets/epic-05-rule-sets.spl\"", by = "local" }, { command = "hence plan validate \"development/epics/epic-05-rule-sets/epic-05-rule-sets.spl\" --strict", by = "local" }, { command = "hence query explain epic-05-closure-ready \"development/epics/epic-05-rule-sets/epic-05-rule-sets.spl\"", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-05-rule-sets/epic-05-rule-sets.spl", sha256 = "5f6d21744c178f3aa03ea9c84b6a3136217cb08ad65b00a64bb5e04f80ae5116" }, { path = "development/backfill.md", sha256 = "7b71a1c7dd66ee8b55df409ff36d7eb3fba5ff034ce9ef39f9ad453a0a66d2f2" }]
checks = [{ command = "hence --version", by = "local" }, { command = "hence query why-not epic-05-closure-ready \"development/epics/epic-05-rule-sets/epic-05-rule-sets.spl\"", by = "local" }, { command = "hence plan validate \"development/epics/epic-05-rule-sets/epic-05-rule-sets.spl\" --strict", by = "local" }, { command = "hence query explain epic-05-closure-ready \"development/epics/epic-05-rule-sets/epic-05-rule-sets.spl\"", by = "local" }]
captured = []
```
