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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:no-network-and-mutants"
context = "epic-01"
goal = "The release tests run with no network after a canary that fails to connect, and the hand mutants runner kills its sample."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-01-07-offline-tests"
says = "The release tests pass with no network."
artifacts = [{ path = "tools/offline.sh", sha256 = "08e9878de7ad988c08b22e6d6cf617959d5fdfe7c9ab6d93c18623e5b5060224" }, { path = "docs/contracts/ci.md", section = "1. The no-network job", sha256 = "7e0dc22387299d4990c6dd75cba11db7b684b79606bd13d2554075d3a189447d" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools", by = "local" }]
captured = [{ run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-01-07-canary"
says = "On every run the canary step fails to connect before the tests run, and the job fails if it connects or unshare is missing."
artifacts = [{ path = "tools/canary.py", sha256 = "75e6c2c7a0b317205f005eb2985997ace1531ac3c01005a27fdc820cb3ac72ec" }, { path = "docs/contracts/ci.md", section = "2. The canary", sha256 = "b66bad3b805b6d045b155edf272ca6b53c8ec8692b029d58fbfe64f24b9beb0e" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools", by = "local" }]
captured = [{ run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-01-07-workflow-test"
says = "The workflow test fails when the step is removed or moved after the tests."
artifacts = [{ path = "tools/check_workflow.py", sha256 = "8c59f791cbd69f80eceaf4a6114821ab9c83b414aee89dfbfe9a711503ffa2d4" }, { path = "docs/contracts/ci.md", section = "3. The workflow test", sha256 = "d411d4b0f528b1799a893632eea4ba5836604f611741f0a250e5c54dca688f2e" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools", by = "local" }, { command = "python3 -B tools/check_workflow.py", by = "local" }]
captured = [{ run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-01-01-hand-runner"
says = "The runner reports the sample mutant killed and fails if a listed test survives."
artifacts = [{ path = "tools/hand_mutants.py", sha256 = "e88b298ed67cfc1c5bdf2938d098af674019938858c23c0aceb6ba1d63609410" }, { path = "tools/hand_mutants.toml", sha256 = "64a74c548edea5476b6862483f74d3f37b754ffbbf58d8749717d94329cc2744" }, { path = "docs/contracts/ci.md", section = "5. The hand list and its runner", sha256 = "6e986ee58ef46663d552a5aa028001702d5d9686a5210c2c9ba22c0a34aa7c39" }]
checks = [{ command = "python3 -B tools/hand_mutants.py --check", by = "local" }, { command = "python3 -B tools/hand_mutants.py", by = "local" }]
captured = []

[[claim]]
id = "rule-01-01-ci-green"
says = "The rest of question 22's default is recorded in docs/decisions.md, and CI is green."
artifacts = [{ path = "docs/decisions.md", sha256 = "a6efc0a22361ffd7d0e0ed6467f35333f0f22f3bb8e40067fe5562469713670d" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
