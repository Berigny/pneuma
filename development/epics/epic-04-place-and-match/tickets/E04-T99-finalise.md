# E04-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E04-T02](E04-T02-overlap-bands.md) and [E04-T03](E04-T03-match-part-one.md).

## Tasks

1. Check that F3 is pushed and CI is green on GitHub Actions at a revision that holds `596bbad` to `8069dc8`.
2. Check each RULE-04 condition against the place and match crate contracts and the ticket Results.
3. Check the F3 milestone review of place and match, and that its findings are fixed or recorded.
4. Review CLAIM-04-01 and CLAIM-04-02 against the findings and record each disposition.
5. On the owner's Mac, run this epic's part of [backfill.md](../../../backfill.md) once, then validate the plan.

## Acceptance criteria

- [x] RULE-04-01 to RULE-04-03. pneuma-place gives every type a default place and its overlap bands pass in Python and Rust whatever the sibling order, and pneuma-match part 1 passes every WordBreakTest case at the pinned Unicode version.
- [x] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [x] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root, once the F3 milestone review's fixes are pushed and CI is green on GitHub at a revision that holds them:

```sh
P=development/epics/epic-04-place-and-match/epic-04-place-and-match.spl
hence --version
hence query why-not epic-04-closure-ready "$P"
hence plan validate "$P" --strict
hence query explain epic-04-closure-ready "$P"
```

Run `why-not` before [backfill.md](../../../backfill.md) and the rest after it. Its block for Epics 04 to 06 runs this epic's commands once: it completes the three engineer tasks, asserts `contract-rules-hold`, `review-evidence-recorded`, `claim-04-01-reviewed` and `claim-04-02-reviewed`, and completes `finalise`. Do not run them again here. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epics 05, 07, 09 and 13 assert `epic-04-handoff-accepted` once this ticket is accepted, though some of their steps need only F3.1 or F3.2.

## Result

Open. The F3 milestone review is recorded and its findings are fixed, but the fixes are not yet pushed. The ticket is not done until they are pushed with CI green and the owner's Mac step has run.

1. CI on GitHub Actions is green at two revisions that hold `596bbad` to `8069dc8`: run 48066842546 at `64bdc67` and run 48070689145 at `65e6eb7`, 10 of 10 jobs each. The milestone review's fixes came after them.
2. Each RULE-04 condition against the evidence:
   - RULE-04-01. CI is green (task 1). `make_place_vectors.py --check` matches 4 files and 426 cases, and `make_match_vectors.py --check` 6 files and 2,147 cases since `b7570b6`. cargo-mutants missed none of `pneuma-place`'s 152 mutants or `pneuma-match`'s 180, and the review's fixes change neither crate's source; the nightly run 48072946402 at `65e6eb7` missed none in either crate in the seven of its eight shards that finished. Question 21's default (place.md, reading 1) and question 8's (match.md, reading 1, taken at F1.5) are in `docs/decisions.md`; the crates' other readings are not questions of foundation section 12, so they stay in place.md and match.md.
   - RULE-04-02. Shipped code passes only `Open::none()`: `tests/shipped.rs` and the clippy lists hold. Every type has a default place, "also" modes opposite the place never count as unmet, and no sibling order changes a band, in the vectors, `tests/props.rs` and the review's cross-checks of Python against Rust.
   - RULE-04-03. `tests/contract.rs` asserts the crate's Unicode version, 17.0.0, equal to the segmenter's. `tests/lint.rs` refuses std's Unicode predicates, passed as values too. All 1,944 WordBreakTest cases pass, and the file's SHA-256 matches Unicode's own copy.
3. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). It found five nits, G01 to G05, and all are fixed: `6975414` to `10b6869`, then the recheck's `65e8831` and `315b2f5`. The fixes are committed on main but not yet pushed, and CI on GitHub is pending for them.
4. CLAIM-04-01 and CLAIM-04-02 are supported by findings 01 to 04, and no overturn condition is shown. Both stay open until this ticket is accepted.
5. The Hence step on the owner's Mac is pending: `why-not`, then [backfill.md](../../../backfill.md)'s block for Epics 04 to 06, then `plan validate` and `explain`, as Verification says.

Checked revision: `e8cc170fc6251e6d71dbeeee6ea98d42b04f28a6` for the review; the fixes are on main past it.

**Closed on 2026-12-12.** The milestone review's fixes, `6975414` to `ddd7fcc`, are on main, and CI run 48942257594 at `006cf90`, 10 of 10 jobs, holds them and everything since. backfill.md's block for Epics 04 to 06 ran on the owner's Mac at `006cf90` with Hence 0.7.0; every task was ready when completed, and `hence query explain epic-04-closure-ready` derives the closure. The reviewer facts asserted rest on this Result and the findings it cites. The run is recorded in [E18-T03](../../epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-04"
goal = "Epic 04 closes on its milestone review, with place and match holding their contracts."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-04-01-to-03"
says = "pneuma-place gives every type a default place and its overlap bands pass in Python and Rust whatever the sibling order, and pneuma-match part 1 passes every WordBreakTest case at the pinned Unicode version."
artifacts = [{ path = "crates/pneuma-place/tests/props.rs", sha256 = "7b933acfffdc23fe2447ba932cb568b1d578ee1b8dd3beb618c106c55302619e" }, { path = "crates/pneuma-match/tests/contract.rs", sha256 = "405b003cb85252e02ffe17aad5879a76a297c7d4027f17573718718c6d91f198" }, { path = "development/epics/epic-04-place-and-match/epic-04.contract.yaml", sha256 = "daca5a1cae778f6644f31e4173e0ec792ac0c698449ea3b898e878edc712e4cf" }]
checks = [{ command = "cargo test --locked -p pneuma-place -p pneuma-match", by = "local" }, { command = "python3 -B tools/check_vectors.py", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "review-evidence"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-04-place-and-match/findings/04-milestone-review.md", sha256 = "28a91d40e927176caf7cf36772cf6b6fcb190a6cc83ada21956aff73bd9b8797" }, { path = "development/epics/epic-04-place-and-match/claim-register.yaml", sha256 = "1ba6c616d3580aa0850dc95319fccbc45e3639f598476f594e06d3b6c2142969" }]
checks = [{ command = "hence --version", by = "local" }, { command = "hence query why-not epic-04-closure-ready \"development/epics/epic-04-place-and-match/epic-04-place-and-match.spl\"", by = "local" }, { command = "hence plan validate \"development/epics/epic-04-place-and-match/epic-04-place-and-match.spl\" --strict", by = "local" }, { command = "hence query explain epic-04-closure-ready \"development/epics/epic-04-place-and-match/epic-04-place-and-match.spl\"", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-04-place-and-match/epic-04-place-and-match.spl", sha256 = "d05b5a49c5ea1f3ab4f9a562e3b405b859de517d90f97887c74fc97d2e54efb0" }, { path = "development/backfill.md", sha256 = "7b71a1c7dd66ee8b55df409ff36d7eb3fba5ff034ce9ef39f9ad453a0a66d2f2" }]
checks = [{ command = "hence --version", by = "local" }, { command = "hence query why-not epic-04-closure-ready \"development/epics/epic-04-place-and-match/epic-04-place-and-match.spl\"", by = "local" }, { command = "hence plan validate \"development/epics/epic-04-place-and-match/epic-04-place-and-match.spl\" --strict", by = "local" }, { command = "hence query explain epic-04-closure-ready \"development/epics/epic-04-place-and-match/epic-04-place-and-match.spl\"", by = "local" }]
captured = []
```
