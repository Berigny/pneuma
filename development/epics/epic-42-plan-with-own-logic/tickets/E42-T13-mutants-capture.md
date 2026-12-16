# E42-T13 · Cite the mutants workflow

## Summary

**Role** engineer. **Target** captures from `.github/workflows/mutants.yml` in `development/tools/plan_walk.py`, their rules in [ticket records](../../../ticket-records.md), and the first use in [E07-T04](../../epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md)'s record. **Depends on** [E42-T10](E42-T10-ci-test-reports.md), whose report fetch and expiry rules this ticket reuses.

## Tasks

1. Let a capture name the workflow: `captured = [{ run, workflow = "mutants", job }]`, with `job` either `mutants` or `hand-mutants`. A capture without `workflow` means `ci.yml`, as now. Any other workflow is refused with a note.
2. Confirm `mutants` only when all eight shards, `cargo-mutants, shard <k> of 8`, concluded `success`. Confirm `hand-mutants` when that job did. A shard skipped, cancelled or missing refuses the capture.
3. Accept the run's commit when it is the pinned commit, or an ancestor of it whose bytes for every artifact of the claim equal their pins. A pull request's run is at its branch head, not at the merge commit where the record is pinned, so only content can tie the two. Any other commit refuses the capture and says which artifact differs.
4. Read the scope from the run's event. A `pull_request` run supports only "no mutant missed in the lines the pull request changed", and a `workflow_dispatch` run supports the whole workspace. Print the scope beside the claim, so a reader never takes one for the other.
5. Refuse a run that tested nothing in the claim's files. Fetch the shards' `mutants.out` reports through E42-T10's report fetch and count the mutants caught, unviable, missed and timed out in each artifact the claim names. Zero tested there supports nothing. A report missing or expired leaves the claim defeasibly warranted at best, with a note, never established.
6. Require `.cargo/mutants.toml` among the artifacts of a claim that cites `mutants`, and `tools/hand_mutants.toml` among those of a claim that cites `hand-mutants`. A changed exclusion or hand list then overturns the claim through its pin.
7. Add tests with recorded run and report fixtures:
   - every shard passed;
   - one shard failed, and one was skipped;
   - the run at an ancestor whose artifacts match, and at one whose artifact differs;
   - a run at an unrelated commit;
   - a pull request run and a dispatched run, each with its scope;
   - a run that tested nothing in the claim's files;
   - a report expired;
   - a workflow that is neither file;
   - a claim missing `.cargo/mutants.toml`.
8. Cite run 48988262609 in E07-T04's record, before its reports expire on 2027-03-12. That run is the `mutants` workflow on [pull request #1](https://github.com/Berigny/pneuma/pull/1), at `be0b13d`, an ancestor of the pinned `07f1352` with the same tree. Add one claim:
   - it says no mutant was missed in the screen's changed lines;
   - its artifacts are `crates/pneuma-screen/src/lib.rs`, the five files under `crates/pneuma-screen/tests/` and `.cargo/mutants.toml`;
   - it captures both jobs.
   
   Re-pin at `07f1352`, so the existing captures from run 48991871242 still hold, and check that the new claim is strictly established.

## Acceptance criteria

- [x] RULE-42-08. A mutants capture is established only when every shard, or the hand list, passed at the pinned commit or at an ancestor whose bytes match every pin of the claim.
- [x] RULE-42-08. A run that tested no mutant in the claim's files, or whose report is missing or expired, never establishes a claim, and says why.
- [x] RULE-42-08. The walker prints each mutants capture's scope, either the pull request's changed lines or the whole workspace.
- [x] RULE-42-02. E07-T04's new claim is strictly established from run 48988262609. The checker's tests pass, and `plan_walk.py --strict` reports no problem on every plan.

## Verification

From the repository root:

```sh
python3 -I -m unittest discover -s development/tools -p 'test_*.py'
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete mutants-capture development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer`.

## Notes

Design 10, "Built with its own logic"; [decisions](../../../../docs/decisions.md), 2026-12-13.

**Origin.** At E07-T04's close, its claim of zero unexplained mutants rested on mutants run 48988262609. The run was named only in its Result, because the checker admits only `ci.yml` jobs. Today a record cannot hold the strongest check pneuma runs on its own code.

**Two rejected alternatives:**
- Starting the mutants workflow by hand on main at each pinned commit. That costs 400 to 1,200 runner minutes a run, which the owner's decision of 2026-12-09 ruled out as a routine step.
- Pinning records at the pull request's head instead of the merge. That breaks the captures from `ci.yml`'s push run at the merge commit.

**Two lessons from E07-T04:**
- A green shard can be vacuous, since a shard with no mutants passes. Task 5 is why.
- An exclusion can hide a test gap, which E07-T04's review found in the first `.cargo/mutants.toml`. Task 6 is why.

## Result

Built on 2026-12-16. No CI run had passed when it was built.

**Closed on 2026-12-16.** Pull request 33's CI and mutants runs passed 29 of 29 checks. Merged to main as `ade9801`, whose CI run 49750877874 passed 10 of 10 jobs; the record is pinned at that commit. The walker's claims cite `TestMutants` by name in the `vectors` job's `test-report-vectors`, where the plan tools' tests run; `first-use` cites the `vectors` job whole, beside E07-T04's own record, which the online `plan_walk --strict` over Epic 07 shows strictly established. E07-T04's record is pinned at `07f1352`, not `accdef1`: the hand list changed between them, and a claim that cites the hand list must pin it. The plan's task `mutants-capture` is complete.

- `development/tools/plan_walk.py` takes `captured = [{ run, workflow = "mutants", job }]`, with `job` either `mutants` or `hand-mutants`. A capture without `workflow`, or with `workflow = "ci"`, is checked as before; any other workflow is refused with a note.
- A `mutants` capture holds only when the run is `mutants.yml`, each of `cargo-mutants, shard <k> of 8` concluded `success`, the name read from the workflow at the run's commit, and the shards' `mutants.out` reports, the artifacts `mutants-shard-<k>` read through E42-T10's fetch, show a mutant caught or unviable in the claim's files and none missed or timed out there. A `hand-mutants` capture holds when `the hand list` concluded `success`. A shard failed, skipped, cancelled or missing, a missing or unreadable report, or a report with nothing tested in the claim's files is refused with a note; an expired report leaves the claim defeasibly warranted, with a note.
- The run's commit must be the record's commit, or an ancestor whose bytes for every artifact of the claim equal their pins; otherwise the note names the artifact that differs, or says the commit is neither.
- The scope comes from the run's event: a pull request's changed lines, the whole workspace for a run started by hand, or every hand mutant for the hand list. Each mutants capture prints a `scope:` line beside its claim with the counts in the claim's files; any other event is refused.
- A claim citing `mutants` must pin `.cargo/mutants.toml`, and one citing `hand-mutants` `tools/hand_mutants.toml`.
- Tests in `development/tools/test_plan_walk.py`, class `TestMutants`, over run 48988262609 as GitHub's record gives it and shard 0's `outcomes.json`, both recorded from this repository's public CI (`development/tools/fixtures/mutants-run.json`, `mutants-outcomes.json`), cover every case of task 7.
- [Ticket records](../../../ticket-records.md), section 3, "Mutants captures", documents the form and its rules.
- [E07-T04](../../epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md)'s record gains `rule-07-01-mutants`, citing both jobs of run 48988262609, and is pinned at `07f1352` again with its captures from run 48991871242. It holds `tools/hand_mutants.toml` as well as the artifacts task 8 lists, since task 6 requires it of a claim that cites the hand list; that file changed after `07f1352`, which is why the record cannot stay at `accdef1`.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:mutants-capture"
context = "epic-42"
goal = "A record can cite the mutants workflow, and such a capture is established only when every shard passed on the claim's own content and mutated something there."
commit = "ade9801033a972cea677d61d1b8a39b57a233644"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-08"
says = "A mutants capture needs every shard or the hand list passed at a commit whose bytes match the claim's pins."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "899b839f30d61e77a2f02af19f6b5e027bca48bd5a1eb9ec383817cfe609241a" }, { path = "development/ticket-records.md", sha256 = "eec4ab8c7e6b295b29b5ed26b39688a79f12d7e0a9c75c88d6f201371c75ad2a" }]
checks = [{ command = "python3 -I -m unittest discover -s development/tools -p test_plan_walk.py -v", by = "local" }]
captured = [
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_every_shard_passed_at_an_ancestor_whose_artifacts_match", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_run_at_the_pinned_commit_itself", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_shard_failed_skipped_or_missing_refuses", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_the_hand_list", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_an_ancestor_whose_artifact_differs_refuses_and_names_it", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_run_at_an_unrelated_commit_refuses", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_claim_must_pin_the_exclusions_or_the_hand_list", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_workflow_that_is_neither_file_refuses", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
]

[[claim]]
id = "mutants-refusals"
says = "A run that tested nothing in the claim's files, or whose report is missing or expired, never establishes a claim."
artifacts = [{ path = "development/tools/test_plan_walk.py", sha256 = "41f444b210afaea0a456e67e773eaa39f59e4bce37f53baecc60dfb55af5e13d" }, { path = "development/tools/fixtures/mutants-run.json", sha256 = "53cb395a35f2df4c3f3b66b9e2c84a1d603f3cfb6f8fb522eb2024eb652e1dd1" }, { path = "development/tools/fixtures/mutants-outcomes.json", sha256 = "e6896cfe23f7111a042b6014ff023592070f23f53f730ba185414e3e9ea2cf26" }]
checks = [{ command = "python3 -I -m unittest discover -s development/tools -p test_plan_walk.py -v", by = "local" }]
captured = [
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_run_that_tested_nothing_in_the_claims_files_refuses", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_report_missing_or_unreadable_refuses", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_report_expired_is_unverified_and_never_establishes", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_a_missed_or_timed_out_mutant_refuses", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
]

[[claim]]
id = "mutants-scope"
says = "The walker prints each mutants capture's scope, either the pull request's changed lines or the whole workspace."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "899b839f30d61e77a2f02af19f6b5e027bca48bd5a1eb9ec383817cfe609241a" }, { path = "development/tools/test_plan_walk.py", sha256 = "41f444b210afaea0a456e67e773eaa39f59e4bce37f53baecc60dfb55af5e13d" }]
checks = [{ command = "python3 -I -m unittest discover -s development/tools -p test_plan_walk.py -v", by = "local" }]
captured = [
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_the_scope_comes_from_the_event", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
  { run = "49750877874", job = "vectors", test = "test_plan_walk.TestMutants.test_offline_reads_no_scope", report = "25353226d2fb529f4c7b66d8847db3485b6fb0fe542275ef01cbc97637223b3e" },
]

[[claim]]
id = "first-use"
says = "E07-T04's claim of no missed mutant in its changed lines is strictly established from run 48988262609."
artifacts = [{ path = "development/epics/epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md", sha256 = "ce1e5f4e50a3f507c5bb0a92a579bd44a9e088e189e1bcd0fb63ba2164fee56b" }]
checks = [{ command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl", by = "local" }]
captured = [
  { run = "49750877874", job = "vectors" },
]
```
