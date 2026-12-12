# E42-T04 · Run plans on the Rust engine in CI

## Summary

**Role** engineer. **Target** plan rule sets run by `pneuma-rules`, and `plan_walk --no-hence --strict` in CI. **Depends on** [E42-T01](E42-T01-plans-on-engine.md).

[Finding 01](../findings/01-self-application.md) and [finding 02](../findings/02-forward-plan.md).

## Tasks

1. `plan_walk --emit DIR` writes each plan's translated rule set, facts and expected held atoms. pneuma's rule crate stays pure, with no binary and no files, so an integration test reads them. `crates/pneuma-rules/tests/plans.rs` is ignored by default and run on request, so it never runs over a stale set.
2. In CI's `vectors` job, run the plan tests, emit the sets into `target/plan-sets`, run the ignored test, and run `plan_walk --no-hence --strict --offline`. CI cannot run Hence, so agreement with Hence stays on the owner's Mac with the plan validation (E18-T02).

## Acceptance criteria

- [x] CLAIM-42-01's overturn condition is checked in CI for every plan.
- [x] The Rust engine and the reference hold the same atoms on every plan.

## Verification

```sh
cargo test -p pneuma-rules --release
python3 -I development/tools/plan_walk.py --no-hence --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete rust-and-ci development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Completed on 2026-12-12 at `ca3765e`, CI run 48930349112. `plan_walk --emit target/plan-sets` writes each plan's and each record's rule set, and `crates/pneuma-rules/tests/plans.rs` (ignored by default) holds the same atoms in Rust for all 39 plans and 6 records, locally. The `vectors` job in `ci.yml` now runs the tool's tests, `plan_walk --no-hence --offline --strict --emit` and the Rust test. `tools/check_workflow.py`, `toolchain.py jobs` and the workflow test pass. Closure waits for that job to pass on GitHub, under E42-T09's rule.

CI run 48929438774 at `708e894` failed this step. The `vectors` job's checkout was shallow, so the nine records pinned at `7da99aa` and `0808b92` reported their commits missing; the other nine jobs passed. The job now fetches full history. A shallow clone reproduces the nine errors locally, and a full clone gives none.

CI run 48930349112 at `ca3765e` passed 10 of 10 jobs. In `vectors`, `plan_walk --no-hence --offline --strict` reported 39 plans and 0 problems, and `every_plan_and_record_holds_the_same_in_rust` passed. CLAIM-42-01's overturn condition is now checked in CI on every push. Agreement with Hence itself is still checked only where Hence runs, on the owner's Mac.


## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:rust-and-ci"
context = "epic-42"
goal = "Every plan and record holds the same on the Rust engine, checked in CI."
commit = "ca3765ea16ccbf1be4510662c0031ac48f06a2bc"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rust-agrees"
says = "The Rust engine holds what the reference holds on every plan and record."
artifacts = [{ path = "crates/pneuma-rules/tests/plans.rs", sha256 = "fb9407a7e3b9f1fd571a2fe65f3e1602d8169b20d23b7349f5c62e47d4b4c3c4" }, { path = "development/tools/plan_walk.py", sha256 = "60af4105ce4dfa47d0b41af2d7d3631edb241d39cc30dd6d47d5b4cf7461755a" }]
captured = [{ run = "48930349112", job = "vectors" }]

[[claim]]
id = "in-ci"
says = "CI's vectors job runs the records, the plans and the Rust test."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "e2f45d7811975b4521fcf054bef460ad07c9a306dba1f3eedbeceaefb7da129d" }]
captured = [{ run = "48930349112", job = "vectors" }]
```
