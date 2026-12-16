# E34-T07 · Settle what constraint and adaptation mean in the logic

## Summary

**Role** reviewer, for the owner's decision. **Target** one stated relation between the grade's centre halves and the logic's fixed and default rules, carried into the decision, the proposal, the design and the subject walk contract. **Depends on** nothing. It can run now.

[Finding 03](../findings/03-ontology-integration.md), I08 and I09.

## Tasks

1. Put the choice to the owner, with the evidence in finding 03, I08. The choices are:
   - **A. Two roles, one name.** Constraint is what a pass requires before anything follows: checked premises, fixed rules and admissibility checks. Adaptation is what can bend within it: default rules, exceptions, outranking and the person's acts. The grade's constraint item is the checked evidence a centre pass requires; it is admitted by default rules because admission has exceptions (taint, model-written, already counted). Nothing in the code changes. *Recommended*: it matches the code and the shipped rule sets, and keeps every hash.
   - **B. Constraint means fixed.** Constraint items must be concluded by fixed rules, and the evidence set's exceptions move into admissibility checks in plain code before the rule run. This changes `rules/evidence.toml`, its hash and every grade event's id, and moves decisions out of the rule engine that design section 9 put there.
   - **C. Separate words.** Keep constraint and adaptation for the grade's halves only, and use fixed and default (the existing words) for the logic, dropping proposal section 8's table.
2. Record the owner's choice in `docs/decisions.md` as a new dated entry. Correct the 2026-12-11 entry where it says ids, codes and hashes remain valid ([Epic 06 finding 05](../../epic-06-decide-and-state/findings/05-rename-review.md), N01), if the owner has not already.
3. Carry the choice into `docs/proposed.md` sections 1, 8 and 12, design section 2 (the Constraint and Adaptation row, and the centre pass row), design section 4 ("Subject walks") and the subject walk contract's opening and section 2.
4. Add a line to design section 2 for S1 and S2 as the foundational and transformative frames, beside the existing write path and read path line, or rename the frames in the proposal and the contract so the two uses do not share a term.
5. Fence the proposal's formulas in sections 2 to 5. ("Lawful, stopped" in design section 4 stays: "lawful" is the movement rules' verdict, not the old name.)

## Acceptance criteria

- [x] The decision log states which of A, B or C holds, and why, dated.
- [x] The proposal, the design and the contract give the same meaning to constraint and adaptation, and none says that a grade constraint item cannot be defeated unless choice B is implemented.
- [x] S1 and S2 have one meaning per document, or the two meanings are each defined in design section 2.
- [x] `cargo run -p pneuma-scan -- leak` reports nothing on the changed files.

## Verification

Record the owner's words, the changed files and the leak scan's output in the Result.

```sh
HENCE_AGENT=reviewer hence task complete constraint-adaptation-meaning development/epics/epic-34-kinds/epic-34-kinds.spl --agent reviewer
```

## Notes

If the owner picks B, open a ticket in Epic 05 for the evidence set's new version and its vectors before any change to `rules/evidence.toml`. E34-T07 then records the decision and the documents only.

## Result

Completed on 2026-12-12, on `0f87cbc` with the changes below uncommitted.

The owner chose **A**, in the owner's words: "A: two roles, one name".

- `docs/decisions.md` has a 2026-12-12 entry stating both uses, the reason for A over B and C, and the correction to the 2026-12-11 entry about hashes and ids (Epic 06 finding 05, N01). The 2026-12-11 entry points to it.
- `docs/proposed.md` section 1 says the words name two roles in the logic, with the grade's halves as one instance. Section 8's table now says constraint sets what a pass requires and adaptation gives way within it; only a fixed rule's conclusion over checked premises is beyond defeat, and a paragraph places the grade's halves. Sections 2 to 5 have their eight formulas fenced. Section 12 needed no change.
- `docs/design.md` section 2: the Constraint and Adaptation row states both roles; the S1/S2 row defines the foundational and transformative frames beside the write and read paths. Section 4's subject walks paragraph refers to those roles. The centre pass row needed no change.
- `docs/contracts/subject-walk.md`: the opening states the roles and that a default-admitted requirement can be defeated. Section 2 needed no change.
- No code, rule set, vector or hash changed.
- `cargo run -p pneuma-scan -- leak`: no findings.

Task 5's second half was withdrawn: "Lawful, stopped" is the movement rules' verdict, not the old name.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `0808b92`, the commit that holds its changes, and citing the `scan` job of CI run 48923717666 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:constraint-adaptation-meaning"
context = "epic-34"
goal = "Constraint and adaptation have one stated meaning across the proposal, the design and the subject walk contract."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "decision-recorded"
says = "The decision log states which of A, B or C holds, and why, dated."
artifacts = [{ path = "docs/decisions.md", section = "2026-12-12", sha256 = "93397ed8441055b5bec5539eb61f6aaf4341481bb9c630b5cff8bdd6737c77df" }]
checks = [{ command = "HENCE_AGENT=reviewer hence task complete constraint-adaptation-meaning development/epics/epic-34-kinds/epic-34-kinds.spl --agent reviewer", by = "local" }]
captured = []

[[claim]]
id = "one-meaning"
says = "The proposal, the design and the contract give the same meaning to constraint and adaptation, and none says that a grade constraint item cannot be defeated unless choice B is implemented."
artifacts = [{ path = "docs/proposed.md", section = "8. Constraint and adaptation", sha256 = "4482a780a480351d064c5c11479de016f1e8175c158af34d33d3c22fecf9e24c" }, { path = "docs/design.md", section = "2. Words we use", sha256 = "1dcf665ccdcdeae9d51837c1d1cfc36c2352dd40f64033563a68514b3e14c12f" }, { path = "docs/contracts/subject-walk.md", sha256 = "cdab68c1603d65513b2288aa643928b03468e4410c6df70961e9d69e01d1416b" }]
checks = [{ command = "HENCE_AGENT=reviewer hence task complete constraint-adaptation-meaning development/epics/epic-34-kinds/epic-34-kinds.spl --agent reviewer", by = "local" }]
captured = []

[[claim]]
id = "s1-s2-defined"
says = "S1 and S2 have one meaning per document, or the two meanings are each defined in design section 2."
artifacts = [{ path = "docs/design.md", section = "2. Words we use", sha256 = "1dcf665ccdcdeae9d51837c1d1cfc36c2352dd40f64033563a68514b3e14c12f" }, { path = "docs/proposed.md", section = "3. S1: Foundational Constitution", sha256 = "f8f1044f872b50ffd798aec03e102480ee3c2be57f95b43c097175506c3695bb" }, { path = "docs/proposed.md", section = "4. S2: Transformative Organisation", sha256 = "47dbe1b18547f474a65ee0447a8d98aaa3b1373bac8042d11724684916e36e95" }]
checks = [{ command = "HENCE_AGENT=reviewer hence task complete constraint-adaptation-meaning development/epics/epic-34-kinds/epic-34-kinds.spl --agent reviewer", by = "local" }]
captured = []

[[claim]]
id = "leak-clean"
says = "cargo run -p pneuma-scan -- leak reports nothing on the changed files."
artifacts = [{ path = "docs/decisions.md", sha256 = "82bc3a712031886b85f4ef4a4707c23376ea6e0c3947fceb194f6561e5c8f2e8" }, { path = "docs/proposed.md", sha256 = "8d7382ae43e879e31ff345538dff5395631b763fe5dde5684a4d962311ba9f41" }, { path = "docs/design.md", sha256 = "09bb62655bc577d3d492ffa6028ebda2b831f4d0744562d0e7eba00a61f1dace" }, { path = "docs/contracts/subject-walk.md", sha256 = "cdab68c1603d65513b2288aa643928b03468e4410c6df70961e9d69e01d1416b" }]
checks = [{ command = "cargo run -p pneuma-scan -- leak", by = "local" }]
captured = [{ run = "48923717666", job = "scan" }]
```
