# E07-T04 · F4.3 pneuma-screen with contract and vectors

## Summary

**Role** engineer. **Target** `docs/contracts/screen.md`, `tools/ref/screen.py`, `spikes/vectors/screen/cases.json` and `crates/pneuma-screen`. **Depends on** [E01-T99](../../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md).

## Tasks

1. Write the screen crate contract and its Python reference, with the six classes in a declared grammar, not regular expressions.
2. Build the six classes (`private-key`, `provider-key`, `url-userinfo`, `bearer`, `jwt`, `secret-assign`) and the placeholder exclusions.
3. Build `scan`, `redact` (to a fixed point, at most 3 passes), `leftovers` with looser lengths, `scan_without` (`Pattern::ALL`) and `VERSION`.
4. Write the vectors with every secret-shaped input as hex: a hit and a near miss per class, placeholders, nested secrets and four nested layers pinned.
5. Add the properties, and a canary that a planted secret appears in no error, event or report. Record question 14's default.

## Acceptance criteria

- [ ] RULE-07-05. The six classes' vectors and properties pass.
- [ ] RULE-07-05. A 40-hex commit hash, a 64-hex SHA-256 and a `record://sha256` citation are kept with zero leftovers.
- [ ] RULE-07-05. Nothing secret is kept, with zero leftovers.
- [ ] RULE-07-01. Zero unexplained mutants, CI is green, and question 14's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_screen_vectors.py --check
python3 -B tools/check_vectors.py
cargo test --locked -p pneuma-screen
cargo mutants -p pneuma-screen
```

## Notes

Step F4.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-screen`](../../../../docs/foundation.md#pneuma-screen-f4) gives the classes and [5.7](../../../../docs/foundation.md#57-pneuma-screen) the tests.

F4.3 needs only F0.4 and F0.2 ([E01-T04](../../epic-01-guards-and-plumbing/tickets/E01-T04-scan-guards.md), [E01-T02](../../epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md)), and foundation 7.1 says it needs only F0. The plan waits for E01-T99, which is done, so the task is ready once the epic-01 handoff is asserted here.

Vectors carry every secret-shaped input as hex, so the repository holds nothing a secret scanner would flag ([foundation 2.2](../../../../docs/foundation.md#22-vectors-and-reference-generators)). Test data is synthetic only ([AGENTS.md](../../../../AGENTS.md)).

Design 11 notes that the screen can miss a secret in an unfamiliar format ([design 11](../../../../docs/design.md#11-risks)). CLAIM-07-03 covers the six classes only.

## Result

Pending. Ticket verification not run.
