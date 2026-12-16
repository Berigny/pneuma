# E06-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E06-T04](E06-T04-state-replay.md).

## Tasks

1. Check that F3 is pushed and CI is green on GitHub Actions at a revision that holds `943d46c` to `665f331`, F3.6 (`42a5e35` to `cce1f56`) and the state review's fixes (`024c855` to `6c87ed4`).
2. Check each RULE-06 condition against the decide and state crate contracts and the ticket Results.
3. Check the F3 milestone review of `pneuma-decide` and `pneuma-state`, and that its findings are fixed or recorded.
4. Review CLAIM-06-01 and CLAIM-06-02 against the findings, and record their dispositions. Reading 40 is settled: a second `due_events` lists nothing ([finding 02](../findings/02-replay-risk.md)).
5. On the owner's Mac, run this epic's part of [backfill.md](../../../backfill.md) once, then validate the plan.

## Acceptance criteria

- [x] RULE-06-01 to RULE-06-03. pneuma-decide loads only shipped sets whose hashes equal CER's canon::digest, and the state fold replays: incremental equals scratch at every seq and a re-run writes nothing new.
- [x] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [x] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root, once the F3 milestone review's fixes are pushed with CI green on GitHub and E05-T99 is accepted:

```sh
P=development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl
hence --version
hence query why-not epic-06-closure-ready "$P"
hence plan validate "$P" --strict
hence query explain epic-06-closure-ready "$P"
```

Run `why-not` before [backfill.md](../../../backfill.md) and the rest after it. Its block for Epics 04 to 06 runs this epic's commands once: it completes the four engineer tasks, asserts `contract-rules-hold`, `review-evidence-recorded`, `claim-06-01-reviewed` and `claim-06-02-reviewed`, and completes `finalise`. Do not run them again here. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epic 07 asserts `epic-06-handoff-accepted` once this ticket is accepted.

## Result

Open. The F3 milestone review is recorded and its findings are fixed, but the fixes are not yet pushed. The ticket is not done until they are pushed with CI green, E05-T99 is accepted and the owner's Mac step has run.

1. CI on GitHub Actions is green at two revisions that hold `943d46c` to `665f331`, F3.6 (`42a5e35` to `cce1f56`) and the state review's fixes (`024c855` to `6c87ed4`): run 48066842546 at `64bdc67` and run 48070689145 at `65e6eb7`, 10 of 10 jobs each. The milestone review's fixes came after them.
2. Each RULE-06 condition against the evidence:
   - RULE-06-01. CI is green (task 1). `make_decide_vectors.py --check` matches its 6 files and `make_state_vectors.py --check` its 3. cargo-mutants missed none of `pneuma-decide`'s 634 mutants (7 excluded, each with its reason) or `pneuma-state`'s 394 (4 excluded), none over F3.6's diff, and none over the milestone review's fixes (10 tested, 7 caught, 3 unviable). Question 4's fold part and question 28's default are in `docs/decisions.md`, the second under 2026-12-08's "Defaults taken" since `fdad773`; the other readings are in decide.md and state.md.
   - RULE-06-02. D32 checks each shipped set's hash against CER's `canon::digest`, the evidence set's new hash included, and D33 refuses a set with a limit moved, its id changed or its text broken, while a change to a comment loads. The review did the same by hand: one value moved in a rule file made `pneuma-decide` refuse it with `OtherHash` and `pneuma-scan rules` exit 1. CI's `scan` job runs `pneuma-scan rules`. Since `5c1e5cc`, D34 also refuses an evidence set whose day is not the profile's.
   - RULE-06-03. T17: the fold one item at a time equals the scratch fold at every seq of the 53 scripted sessions and 10 random logs. T18: a second `due_events` lists nothing at the 1,394 seqs with events due. T24: three processes write the same 1,653 events, byte for byte. T21 and T22: `verify_written` finds exactly the planted errors.
3. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md); it is the first review of F3.4. It found three "should" findings, G07, G17 and G18, and six nits, G15, G16 and G19 to G22, and all are fixed in `02e860f` to `6f8a333`. G08 and G23, across the epics, are fixed in `fdad773` and `02bdead` and recorded by `f980f79`. The recheck found G15's fix incomplete: fixed in `d4b041b` and recorded by `ddd7fcc`. The fixes are committed on main but not yet pushed, and CI on GitHub is pending for them.
4. CLAIM-06-01 is supported by findings 01, 02 and 04, and CLAIM-06-02 by findings 01 and 04; no overturn condition is shown. Both stay open until this ticket is accepted, and risk 2 retires then.
5. The Hence step on the owner's Mac is pending: `why-not`, then [backfill.md](../../../backfill.md)'s block for Epics 04 to 06, then `plan validate` and `explain`, as Verification says.

Checked revision: `e8cc170fc6251e6d71dbeeee6ea98d42b04f28a6` for the review; the fixes are on main past it.

**Closed on 2026-12-12.** The milestone review's fixes, `6975414` to `ddd7fcc`, are on main, and CI run 48942257594 at `006cf90`, 10 of 10 jobs, holds them and everything since. backfill.md's block for Epics 04 to 06 ran on the owner's Mac at `006cf90` with Hence 0.7.0; every task was ready when completed, and `hence query explain epic-06-closure-ready` derives the closure. The reviewer facts asserted rest on this Result and the findings it cites. The run is recorded in [E18-T03](../../epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-06"
goal = "Epic 06 closes on its milestone review, with decide loading only CER-hashed sets and the state fold replaying."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-06-01-to-03"
says = "pneuma-decide loads only shipped sets whose hashes equal CER's canon::digest, and the state fold replays: incremental equals scratch at every seq and a re-run writes nothing new."
artifacts = [{ path = "crates/pneuma-decide/tests/shipped.rs", sha256 = "0f28e93cad5319ec895d3ac422bd2d002dcd1037ac3081edbd2b602515af0b42" }, { path = "crates/pneuma-state/tests/props.rs", sha256 = "4a197bb256da4ff297052e2454274bb5c60f9cb30afef374305b5dbe10d74de9" }, { path = "docs/contracts/state.md", section = "12. Replay and properties", sha256 = "5dc3c936d1ece113a6093f4f0220dc2fb34af0b3c4e7d867df781fd63b09e3a4" }]
checks = [{ command = "cargo test --locked -p pneuma-decide -p pneuma-state", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "review-evidence"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-06-decide-and-state/findings/04-milestone-review.md", sha256 = "d5394c5e4a675aba794ec526eed4e9e43f75dd95535cbfe7f8336e4237980c2f" }, { path = "development/epics/epic-06-decide-and-state/claim-register.yaml", sha256 = "d355d8502aea349c0c1dc63557cc4147a3daa0ca5f121c64d1d3cb9ef113b1cf" }]
checks = [{ command = "hence --version", by = "local" }, { command = "hence query why-not epic-06-closure-ready \"development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl\"", by = "local" }, { command = "hence plan validate \"development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl\" --strict", by = "local" }, { command = "hence query explain epic-06-closure-ready \"development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl\"", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl", sha256 = "6673c5a953384b4283af77358dc64848a1c1b85fffcdbd9e10080ca1685a4a99" }, { path = "development/backfill.md", sha256 = "7b71a1c7dd66ee8b55df409ff36d7eb3fba5ff034ce9ef39f9ad453a0a66d2f2" }]
checks = [{ command = "hence --version", by = "local" }, { command = "hence query why-not epic-06-closure-ready \"development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl\"", by = "local" }, { command = "hence plan validate \"development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl\" --strict", by = "local" }, { command = "hence query explain epic-06-closure-ready \"development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl\"", by = "local" }]
captured = []
```
