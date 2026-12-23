# E01-T07 · The macOS job cannot fail a CI run

## Summary

**Role** engineer. **Target** the `macos` job of `.github/workflows/ci.yml`, `rule_macos` and `rule_pinned` of `tools/toolchain.py`, and section 9 of the [CI contract](../../../../docs/contracts/ci.md). **Depends on** [E01-T06](E01-T06-toolchain-pin.md).

**Origin** On 2026-12-23 and 24 GitHub had no macOS runner to give on pull requests 62 to 66 and 68: the `macos` job was cancelled with no step run, and each run was marked failed though every other job had passed. Told that pull request 68 waited on that job alone, the owner said: "with this issue with mac lack of runner, happy we leverage windows or linux for now". Asked whether to record that and make the macOS job unable to fail a run, the owner said: "Yes, do both" ([decisions](../../../../docs/decisions.md), 2026-12-24).

This is added after the epic closed. It changes nothing of the epic's closure or its handoff.

## Tasks

1. Give the `macos` job `continue-on-error: true`, as the `stable` job has.
2. Make `rule_macos` require it, and require that no job needs `macos`. Let `rule_pinned` allow it on `macos` alone.
3. Keep the job pinned, and keep every step of it hard: no `if` and no `continue-on-error` on a step.
4. Say so in the CI contract, `AGENTS.md` and the decisions log, with what it gives up.

## Acceptance criteria

- [ ] The `macos` job has `continue-on-error: true` and no job needs it, and `tools/toolchain.py jobs` fails if either changes.
- [ ] The `macos` job is still a pinned job whose steps cannot be skipped or fail softly, and no other pinned job may have `continue-on-error`.
- [ ] The CI contract, `AGENTS.md` and the decisions log say that the job cannot fail a run, what that gives up, and that a record citing the job still needs it to have passed.

## Verification

```sh
python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py -v
python3 -B tools/toolchain.py jobs
cargo test --locked -p pneuma-scan --test workflows
```

## Result

**Built, not closed (2026-12-24).** It waits for a CI run that passed; no box is ticked and the record is not pinned.

- `.github/workflows/ci.yml`: `continue-on-error: true` on the `macos` job, with the reason beside it.
- `tools/toolchain.py`: `rule_macos` requires that line, refuses `if` on the job and refuses any job that needs `macos`; `rule_pinned` allows the line on `macos` alone; `needed` is shared with the `stable` job's rule.
- `tools/tests/test_toolchain.py`: J53, the fault "macos may fail the run" in J40's list, and J38 without the case that refused the line.
- The CI contract's sections 7.1 and 9, its rule table, cases J38 and J53, the ablation row, reading 61 and "Done when"; `AGENTS.md`; `docs/decisions.md`.

Run by hand on one Mac, which supports nothing as a capture: the toolchain tests, 28 of them, and `tools/toolchain.py jobs` pass; so do the scans and the plan checks.

**Shown on 2026-12-24: it does not work for a missing runner.** This branch's own pull-request run, [51449755858](https://github.com/Berigny/pneuma/actions/runs/51449755858) at `bde09fa`, met the case. No macOS runner took the `macos` job: it waited 15 minutes and was cancelled with no step run ("The job was not acquired by Runner of type hosted even after multiple attempts"). Every other job passed, the job had `continue-on-error: true`, and the run's conclusion was still `failure`. So the line covers a job that runs and fails, and not a job GitHub cancels for want of a runner. As built, this ticket gives up a run's failure on a real macOS test failure and does not gain what it was for. It is not merged, and the first claim below does not hold for the case the owner asked about. What to do instead is the owner's to choose.

**Not shown before that run.** GitHub's documentation says the line keeps a run from failing "when a job fails". Whether it also covers a job that GitHub cancels because no runner took it is what this ticket is for, and nothing here shows it. The first run after the change in which no runner comes shows it; until then the claim below about such a run rests on the documentation's wording alone.

**What it gives up.** A test that fails only on macOS no longer fails a run. It fails the job, which shows on the pull request. A record that cites the `macos` job is still supported only by a run in which that job passed.

**Reverses if** a run with no macOS runner is still marked failed, or the owner says runners are to be had again and takes the line out.

## Record

```record
trace = "ticket-walk/0"
subject = "task:mac-job-soft"
context = "epic-01"
goal = "A CI run is concluded by its Linux and Windows jobs when no macOS runner takes the macos job, as the owner asked on 2026-12-24."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "mac-soft-rule"
says = "The `macos` job has `continue-on-error: true` and no job needs it, and `tools/toolchain.py jobs` fails if either changes."
artifacts = [{ path = ".github/workflows/ci.yml" }, { path = "tools/toolchain.py" }, { path = "tools/tests/test_toolchain.py" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py", by = "local" }, { command = "python3 -B tools/toolchain.py jobs", by = "local" }]

[[claim]]
id = "mac-soft-still-pinned"
says = "The `macos` job is still a pinned job whose steps cannot be skipped or fail softly, and no other pinned job may have `continue-on-error`."
artifacts = [{ path = "tools/toolchain.py" }, { path = "tools/tests/test_toolchain.py" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py", by = "local" }, { command = "python3 -B tools/toolchain.py jobs", by = "local" }]

[[claim]]
id = "mac-soft-said"
says = "The CI contract, `AGENTS.md` and the decisions log say that the job cannot fail a run, what that gives up, and that a record citing the job still needs it to have passed."
artifacts = [{ path = "docs/contracts/ci.md", section = "9.2 It cannot fail the run" }, { path = "AGENTS.md" }, { path = "docs/decisions.md", section = "The macOS job cannot fail a CI run, for now" }]
```
