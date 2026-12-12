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

- [x] RULE-07-05. The six classes' vectors and properties pass.
- [x] RULE-07-05. A 40-hex commit hash, a 64-hex SHA-256 and a `record://sha256` citation are kept with zero leftovers.
- [x] RULE-07-05. Nothing secret is kept, with zero leftovers.
- [x] RULE-07-01. Zero unexplained mutants, CI is green, and question 14's default is recorded in `docs/decisions.md`.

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

Done on 2026-12-13; see the record for the commit and CI run it closed on.

1. **First build.** An engineer agent built the contract, reference, vectors and crate on branch `E07-T04` (`6b8d4fb` to `cdb22c1`), merged into main in `8da79ee` without a pull request. CI failed there: the crate was not formatted and failed clippy, and the manifest test lacked the screen folder. `31e7adc` fixed those.
2. **Review findings, all fixed.**
   - Hits were chosen against the last kept hit, not every kept hit (section 1.7), so separate secrets in decreasing length were found one per pass, and a fourth stayed in plain text after `redact`'s 3 passes. Fixed in Python and Rust; pinned by S22 and S23.
   - `redact` zeroized a fresh copy of the caller's input instead of its own working buffer. Each pass now builds the next buffer and clears the one it replaces.
   - Private-key headers were a fixed list, so `ENCRYPTED PRIVATE KEY` was missed; any `-----BEGIN … PRIVATE KEY-----` line now opens a block (S24). The footer must name the same kind, and Rust now strips every line-ending byte as Python does (S25).
   - `scan` capped `secret-assign` values at 2048 bytes in both, and Python capped JWTs at 2048, though the contract sets no maximum (S48, S49). Rust took empty JWT parts as hits (S43, S44). Rust's `leftovers` had no JWT cap; it now has the contract's 2048.
   - S13 to S15 passed only because their values were too short to hit; they now hold placeholders long enough to hit otherwise, and the generator asserts that. The contract says where each placeholder can stand, and that the first colon splits a URL's userinfo (S52).
   - Dead code removed: `provider-key`'s placeholder check, which nothing can reach.
3. **Mutants.** The first build excluded about 40 mutants, several of them test gaps. They are replaced by exclusions that hold, and the contract's "cargo-mutants" section records both runs: none missed and no timeouts with the exclusions. That run is local, so it supports nothing by itself; the pull request's `mutants` workflow ran over the changed lines and the hand list (named in the closing commit).
4. Question 14's default is recorded in `docs/decisions.md`, from the first build.

The engineer's verification steps are those above; their hand checks are not repeated in the record.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:secret-screen"
context = "epic-07"
goal = "Screen every sealed stream for the six secret classes, keeping hashes and citations and leaving zero leftovers."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-07-05-classes"
says = "The six classes' vectors and properties pass."
artifacts = [{ path = "docs/contracts/screen.md", section = "1. The six classes" }, { path = "tools/ref/screen.py" }, { path = "tools/make_screen_vectors.py" }, { path = "spikes/vectors/screen/cases.json" }, { path = "crates/pneuma-screen/src/lib.rs" }, { path = "crates/pneuma-screen/tests/vectors.rs" }, { path = "crates/pneuma-screen/tests/props.rs" }]
checks = []
captured = []

[[claim]]
id = "rule-07-05-hashes"
says = "A 40-hex commit hash, a 64-hex SHA-256 and a record://sha256 citation are kept with zero leftovers."
artifacts = [{ path = "docs/contracts/screen.md", section = "2. Placeholders, hashes and citations" }, { path = "spikes/vectors/screen/cases.json" }, { path = "crates/pneuma-screen/tests/vectors.rs" }]
checks = []
captured = []

[[claim]]
id = "rule-07-05-no-secrets"
says = "Nothing secret is kept, with zero leftovers."
artifacts = [{ path = "docs/design.md", section = "Writing" }, { path = "docs/design.md", section = "11. Risks" }, { path = "docs/contracts/screen.md", section = "3. Redaction, leftovers and canary" }, { path = "crates/pneuma-screen/src/lib.rs" }, { path = "crates/pneuma-screen/tests/props.rs" }]
checks = []
captured = []

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, CI is green, and question 14's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/screen.md", section = "Mutants" }, { path = "docs/contracts/screen.md", section = "Readings" }, { path = "docs/decisions.md" }]
checks = []
captured = []
```
