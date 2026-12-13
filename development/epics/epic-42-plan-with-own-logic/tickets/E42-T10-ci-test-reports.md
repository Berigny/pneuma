# E42-T10 · Cite a test, not only a job

## Summary

**Role** engineer. **Target** a test report each CI job writes, and its check in `development/tools/plan_walk.py`. **Depends on** [E42-T03](E42-T03-ci-capture.md) and [E42-T04](E42-T04-rust-and-ci.md).

## Tasks

1. In each pinned CI job, write `target/test-report.json`: the job key, the toolchain's `rustc -V`, the sha256 of each vector file the job read, and each test that ran with its result, parsed from libtest's plain output and unittest's verbose output, since libtest's JSON format is unstable on the pinned release.
2. Upload it as a run artifact, kept as long as the repository allows.
3. Let a capture name a test: `captured = [{ run, job, test }]`. Plain code fetches the job's report, checks its sha256 and job key, and finds that test with result `ok`.
4. A capture without `test` stays as now. A report missing, expired or without the test leaves the claim defeasibly warranted at best, with a note, never established.
5. Add tests with recorded reports: the test found, the test missing, the test failed, the report expired, a report from another job.

## Acceptance criteria

- [x] RULE-42-05. A capture that names a test is established only when that job's report at the pinned commit shows the test passed.
- [x] RULE-42-05. A missing, expired or mismatched report never establishes a claim, and says why.
- [x] RULE-42-02. The checker's tests pass, and `plan_walk.py --strict` reports no problem on every plan.

## Verification

From the repository root:

```sh
python3 -I -m unittest discover -s development/tools -p 'test_*.py'
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete ci-test-reports development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer`.

## Notes

Design 10, "Built with its own logic"; [decisions](../../../../docs/decisions.md), 2026-12-12. From the review of the BCP-2026 draft (section 1.2 and test T07: a captured run names the tool, its version, pinned inputs and an output digest). Today a captured claim shows only that a job passed at the commit; a pinned test file and a passing job do not show that the test ran.

## Result

Done on 2026-12-13.

- `tools/test_report.py` runs each test command in CI behind a prefix, `python3 -I tools/test_report.py run`, that passes its output through, keeps a copy and exits with the command's own status, and then writes `target/test-report.json`: the job key, `rustc -V`, the sha256 of every file under `spikes/vectors/` in the jobs whose tests read them, each command with its exit status, and each test with its result, read from libtest's plain output and unittest's verbose output. Its tests are J47 to J51 of the [CI contract](../../../../docs/contracts/ci.md), section 12.
- The `rust`, `macos`, `vectors`, `purity` and `no-network` jobs write the report with `if: always()` and keep it as the artifact `test-report-<job>`, through `actions/upload-artifact` pinned by its full commit, for 90 days, the most this public repository allows. `scan`, `msrv`, `deny` and `node` run no libtest or unittest tests, and `stable` keeps none. The workflow test lets the upload, and only it, run outside the namespace after the tests (J52); the tool rules, J43 to J45, and their Rust test take the prefixed commands.
- `development/tools/plan_walk.py` takes `captured = [{ run, job, test }]`, with an optional `report` sha256. It reads the job's artifact through `gh`, checks its bytes against the sha256 GitHub's record gives it, then the report's format, job key and run, and finds the test with result `ok`. A missing artifact, mismatched bytes or report, another job's or run's report, or a test missing, failed or never run is refused with a note. An expired report is noted as not verified, not refused. A capture without `test` is checked as before, and `--offline` verifies nothing. [Ticket records](../../../ticket-records.md), section 3, "Cited tests", documents it.
- Tests in `development/tools/test_plan_walk.py`, over a recorded synthetic report (`development/tools/fixtures/test-report-rust.json`): the test found, missing, failed or never run; a report expired, from another job or run, in another format or with no report file; no artifact; bytes unlike GitHub's sha256; the report pinned by its sha256; a failed job; offline.

**Closed on 2026-12-13.** Merged in `9f0cdef` from [pull request #4](https://github.com/Berigny/pneuma/pull/4), together with E07-T02's; CI run 49110570853 passed 10 of 10 jobs there, and all five jobs that run tests kept their reports. The record is pinned at that commit and is the first whose claims cite tests: each names tests from the `vectors` and `rust` reports, with each report's sha256 pinned, and `plan_walk.py --strict` read both reports and found each test passed. A third claim, for the checker's own criterion, was added before the pin; it cites the `vectors` job, which runs the checker's tests and `plan_walk.py --strict`. The pull request's first run failed in `no-network`, whose report step lost the run's values when `sudo` entered the namespace; `e4e7899` carries them in the step's text (CI contract, reading 47).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:ci-test-reports"
context = "epic-42"
goal = "A captured claim can name a test, and it is established only when the job's report shows that test passed."
commit = "9f0cdef4235fcd5484e40732305a7707448ff5d3"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-05"
says = "A named test must pass in the cited job's report at the pinned commit."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "19c551dda505bf9399ca9188db62f8bf98fce64e69047a145bb0ed57213e29fe" }, { path = "development/ticket-records.md", sha256 = "1084ed419187982e3044138df0feed036a04c0efddc698f2d808f4faee3c5414" },
             { path = "tools/test_report.py", sha256 = "a36e493094a348c4684a96a45cea03e7a345801ab476da55bbdab19b7980753e" }, { path = ".github/workflows/ci.yml", sha256 = "185d9cd5ee80a4a79c93c285b82b12a61656c0a2fff3c98bf075a4a6f70e9845" },
             { path = "docs/contracts/ci.md", section = "12. Test reports", sha256 = "7bdb9226f938ccf94c345de77b0bdd9ecf97505746a0366f988b170b9b1cc898" }]
checks = []
captured = [{ run = "49110570853", job = "vectors", test = "test_plan_walk.TestCaptures.test_the_test_found_passed_strictly_establishes", report = "cb43a90c3ed9bf0b76ae5598a2e82070c3aed5e902743c7afc36a73d2694e0e2" },
            { run = "49110570853", job = "rust", test = "tests.test_test_report.Writing.test_j50_write_gives_the_job_rustc_vectors_commands_and_tests", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" },
            { run = "49110570853", job = "rust", test = "tests.test_test_report.Workflow.test_j51_each_job_that_runs_tests_writes_and_keeps_its_report", report = "c48853b864e6c78bbc5b7ecd160862968949f1ad8e44c8ac80baf74d75b46ecd" }]

[[claim]]
id = "report-refusals"
says = "A missing, expired or mismatched report never establishes a claim."
artifacts = [{ path = "development/tools/test_plan_walk.py", sha256 = "e3b51f65b8d9f4460a4d54c6eda7705cab1f04b09799245fa660a26d90e75898" }, { path = "development/tools/fixtures/test-report-rust.json", sha256 = "7ce7e1cb6614bd162361b288046b4a4efd94ed2f9c187ed7b4f8e8ff5d4dd22f" },
             { path = "tools/tests/test_test_report.py", sha256 = "9fe3b16c5c02fa9904ffbc246015a18f2dcc1d0224759af9a55a20e146b2dac7" }]
checks = []
captured = [{ run = "49110570853", job = "vectors", test = "test_plan_walk.TestCaptures.test_refused_reports_and_tests_never_establish", report = "cb43a90c3ed9bf0b76ae5598a2e82070c3aed5e902743c7afc36a73d2694e0e2" },
            { run = "49110570853", job = "vectors", test = "test_plan_walk.TestCaptures.test_a_test_that_never_ran_is_refused", report = "cb43a90c3ed9bf0b76ae5598a2e82070c3aed5e902743c7afc36a73d2694e0e2" },
            { run = "49110570853", job = "vectors", test = "test_plan_walk.TestCaptures.test_an_expired_report_is_unverified_not_refused", report = "cb43a90c3ed9bf0b76ae5598a2e82070c3aed5e902743c7afc36a73d2694e0e2" }]

[[claim]]
id = "rule-42-02-checker"
says = "The checker's tests pass, and plan_walk.py --strict reports no problem on every plan."
artifacts = [{ path = "development/tools/plan_walk.py", sha256 = "19c551dda505bf9399ca9188db62f8bf98fce64e69047a145bb0ed57213e29fe" }, { path = "development/tools/test_plan_walk.py", sha256 = "e3b51f65b8d9f4460a4d54c6eda7705cab1f04b09799245fa660a26d90e75898" }]
checks = []
captured = [{ run = "49110570853", job = "vectors" }]
```
