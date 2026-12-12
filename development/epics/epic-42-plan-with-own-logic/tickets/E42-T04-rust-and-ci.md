# E42-T04 · Run plans on the Rust engine in CI

## Summary

**Role** engineer. **Target** plan rule sets run by `pneuma-rules`, and `plan_walk --no-hence --strict` in CI. **Depends on** [E42-T01](E42-T01-plans-on-engine.md).

[Finding 01](../findings/01-self-application.md).

## Tasks

1. Write each plan's translated rule set and expected held atoms as vectors, and test in `pneuma-rules` that Rust holds the same.
2. Add `plan_walk --no-hence --strict` and its tests to CI. CI cannot run Hence, so agreement with Hence stays on the owner's Mac with the plan validation (E18-T02).

## Acceptance criteria

- [ ] CLAIM-42-01's overturn condition is checked in CI for every plan.
- [ ] The Rust engine and the reference hold the same atoms on every plan.

## Verification

```sh
cargo test -p pneuma-rules --release
python3 -I development/tools/plan_walk.py --no-hence --strict development/epics/*/*.spl
HENCE_AGENT=engineer hence task complete rust-and-ci development/epics/epic-42-plan-with-own-logic/epic-42-plan-with-own-logic.spl --agent engineer
```

## Result

Not started.
