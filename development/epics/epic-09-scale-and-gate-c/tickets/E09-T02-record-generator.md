# E09-T02 · F6.2 50,000-record generator with the stated shape and per-push determinism

## Summary

**Role** engineer. **Target** the seeded 50,000-record vault generator in `pneuma-synth`, and the 2,000-record determinism check in the `rust` job. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and [E09-T01](E09-T01-similar-test-model.md).

## Tasks

1. Generate the vault from seed 193 through the real write path.
2. Give it foundation 3.3's shape: about one prompt per reply; sessions mostly of 2 to 10 turns, with a few of several hundred; log-normal reply lengths with a tail to about 150,000 characters; bursty periods; a share of empty replies; tool turns with JSON payloads.
3. Add a 2,000-record version to the `rust` job: two processes build it and answer a fixed query set, and the outputs are compared byte for byte.
4. Compare the generated vault's length, session and period statistics with the stated shape.

## Acceptance criteria

- [ ] RULE-09-04. Two runs in two processes give identical outputs.
- [ ] RULE-09-04. The generated vault's length, session and period statistics match the stated shape.
- [ ] RULE-09-04. Each push runs only the 2,000-record check.
- [ ] RULE-09-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth
cargo test --workspace --locked --release
cargo mutants -p pneuma-synth
```

The `rust` job runs the 2,000-record determinism scenario on every push ([foundation 4.5](../../../../docs/foundation.md#45-ci)). It never times.

## Notes

Step F6.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). "Synthetic vault shape" in [foundation 3.3, `pneuma-synth`](../../../../docs/foundation.md#pneuma-synth-tests-only-f4-onward), and the paragraph after the table in [5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c).

The shape follows aggregate counts, never text, and every word is a seeded pseudo-word. Test data is synthetic only ([AGENTS.md](../../../../AGENTS.md)).

## Result

Pending. Ticket verification not run.
