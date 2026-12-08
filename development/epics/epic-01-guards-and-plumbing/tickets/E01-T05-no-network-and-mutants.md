# E01-T05 · F0.5 No-network job with its canary step, mutants job and hand-mutant runner

## Summary

**Role** engineer. **Target** the `no-network` job (`tools/offline.sh`, `tools/canary.py`), the workflow test (`tools/check_workflow.py`), `.github/workflows/mutants.yml` and the hand-mutant runner (`tools/hand_mutants.py`, `tools/hand_mutants.toml`). **Depends on** [E01-T01](E01-T01-workspace-manifest.md).

## Tasks

1. `cargo fetch --locked`, then open one network namespace and run the named `canary` step inside it: a TCP connect to a public address and a DNS lookup must both fail with a network error.
2. Run the release tests with `--offline` in the same namespace, after the canary. Fail the job if `unshare` is missing or the canary connects.
3. Write the workflow test over `.github/workflows/ci.yml`, which fails when the step is removed or moved after the tests.
4. Add the nightly and manual mutants workflow, with `--in-diff` on pull requests.
5. Write the hand-mutant runner and its list (name, file, old text, new text and the test that must fail), with a sample entry against `pneuma-walks`.

## Acceptance criteria

- [ ] RULE-01-07. The release tests pass with no network.
- [ ] RULE-01-07. On every run the canary step fails to connect before the tests run, and the job fails if it connects or unshare is missing.
- [ ] RULE-01-07. The workflow test fails when the step is removed or moved after the tests.
- [ ] RULE-01-01. The runner reports the sample mutant killed and fails if a listed test survives.
- [ ] RULE-01-01. The rest of question 22's default is recorded in `docs/decisions.md`, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B -m unittest discover -s tools/tests -t tools
python3 -B tools/check_workflow.py
python3 -B tools/hand_mutants.py --check
python3 -B tools/hand_mutants.py
```

The job's own steps, `offline.sh open`, the canary and the release tests through `offline.sh enter`, need Linux namespaces and run on CI ([ci.md 1.1](../../../../docs/contracts/ci.md#11-its-steps)). They do not run on macOS.

## Notes

Step F0.5 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [CI contract](../../../../docs/contracts/ci.md), sections 1 to 5, gives the job, the canary, the workflow test, the mutants workflow and the runner.

The rest of question 22's default was taken here ([decisions](../../../../docs/decisions.md#defaults-taken-1), 2026-12-06).

## Result

**Done** on 2026-12-06 and pushed.

- Commits `cfc6fa8`, `a36304c`, `bb7dd18` and `0154387`.
- ci.md records the checks: the tests as root and as an unprivileged user; the canary failing to connect and to look up inside the namespace, and the 156 release tests passing there; `check_workflow.py` on the repository; `hand_mutants.py` killing the sample.
- On GitHub Actions, run 47652809240 at `09fab93`: the canary failed to connect inside the namespace and the release tests passed there. Run 47816222469 at `7da99aa` passed 10 of 10 jobs.
- The F0 review added J42 (the canary's verdict needs both attempts), J46 (`offline.sh close`) and J25 (the runner's timeout).

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
