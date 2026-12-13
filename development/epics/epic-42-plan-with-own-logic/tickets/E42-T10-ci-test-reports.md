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

- [ ] RULE-42-05. A capture that names a test is established only when that job's report at the pinned commit shows the test passed.
- [ ] RULE-42-05. A missing, expired or mismatched report never establishes a claim, and says why.
- [ ] RULE-42-02. The checker's tests pass, and `plan_walk.py --strict` reports no problem on every plan.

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

In progress, on 2026-12-13.

- `tools/test_report.py` runs each test command in CI behind a prefix, `python3 -I tools/test_report.py run`, that passes its output through, keeps a copy and exits with the command's own status, and then writes `target/test-report.json`: the job key, `rustc -V`, the sha256 of every file under `spikes/vectors/` in the jobs whose tests read them, each command with its exit status, and each test with its result, read from libtest's plain output and unittest's verbose output. Its tests are J47 to J51 of the [CI contract](../../../../docs/contracts/ci.md), section 12.
- The `rust`, `macos`, `vectors`, `purity` and `no-network` jobs write the report with `if: always()` and keep it as the artifact `test-report-<job>`, through `actions/upload-artifact` pinned by its full commit, for 90 days, the most this public repository allows. `scan`, `msrv`, `deny` and `node` run no libtest or unittest tests, and `stable` keeps none. The workflow test lets the upload, and only it, run outside the namespace after the tests (J52); the tool rules, J43 to J45, and their Rust test take the prefixed commands.
- `development/tools/plan_walk.py` takes `captured = [{ run, job, test }]`, with an optional `report` sha256. It reads the job's artifact through `gh`, checks its bytes against the sha256 GitHub's record gives it, then the report's format, job key and run, and finds the test with result `ok`. A missing artifact, mismatched bytes or report, another job's or run's report, or a test missing, failed or never run is refused with a note. An expired report is noted as not verified, not refused. A capture without `test` is checked as before, and `--offline` verifies nothing. [Ticket records](../../../ticket-records.md), section 3, "Cited tests", documents it.
- Tests in `development/tools/test_plan_walk.py`, over a recorded synthetic report (`development/tools/fixtures/test-report-rust.json`): the test found, missing, failed or never run; a report expired, from another job or run, in another format or with no report file; no artifact; bytes unlike GitHub's sha256; the report pinned by its sha256; a failed job; offline.

Not yet closed: no CI run has passed on it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:ci-test-reports"
context = "epic-42"
goal = "A captured claim can name a test, and it is established only when the job's report shows that test passed."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-42-05"
says = "A named test must pass in the cited job's report at the pinned commit."
artifacts = [{ path = "development/tools/plan_walk.py" }, { path = "development/ticket-records.md" },
             { path = "tools/test_report.py" }, { path = ".github/workflows/ci.yml" },
             { path = "docs/contracts/ci.md", section = "12. Test reports" }]
checks = []
captured = []

[[claim]]
id = "report-refusals"
says = "A missing, expired or mismatched report never establishes a claim."
artifacts = [{ path = "development/tools/test_plan_walk.py" }, { path = "development/tools/fixtures/test-report-rust.json" },
             { path = "tools/tests/test_test_report.py" }]
checks = []
captured = []
```
