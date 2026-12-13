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

Done on 2026-12-13. Merged in `07f1352` from pull request #1; CI run 48991871242 passed 10 of 10 jobs there, and the record is pinned at that commit.

1. **First build.** An engineer agent built the contract, reference, vectors and crate on branch `E07-T04` (`6b8d4fb` to `cdb22c1`), merged into main in `8da79ee` without a pull request. CI failed there: the crate was not formatted and failed clippy, and the manifest test lacked the screen folder. `31e7adc` fixed those.
2. **Review findings, all fixed.**
   - Hits were chosen against the last kept hit, not every kept hit (section 1.7), so separate secrets in decreasing length were found one per pass, and a fourth stayed in plain text after `redact`'s 3 passes. Fixed in Python and Rust; pinned by S22 and S23.
   - `redact` zeroized a fresh copy of the caller's input instead of its own working buffer. Each pass now builds the next buffer and clears the one it replaces.
   - Private-key headers were a fixed list, so `ENCRYPTED PRIVATE KEY` was missed; any `-----BEGIN … PRIVATE KEY-----` line now opens a block (S24). The footer must name the same kind, and Rust now strips every line-ending byte as Python does (S25).
   - `scan` capped `secret-assign` values at 2048 bytes in both, and Python capped JWTs at 2048, though the contract sets no maximum (S48, S49). Rust took empty JWT parts as hits (S43, S44). Rust's `leftovers` had no JWT cap; it now has the contract's 2048.
   - S13 to S15 passed only because their values were too short to hit; they now hold placeholders long enough to hit otherwise, and the generator asserts that. The contract says where each placeholder can stand, and that the first colon splits a URL's userinfo (S52).
   - Dead code removed: `provider-key`'s placeholder check, which nothing can reach.
3. **Mutants.** The first build excluded about 40 mutants, several of them test gaps. They are replaced by exclusions that hold, and the contract's "cargo-mutants" section records both runs: none missed and no timeouts with the exclusions. That run is local, so it supports nothing by itself. On [pull request #1](https://github.com/Berigny/pneuma/pull/1), the `mutants` workflow's run 48988262609 tested the 79 mutants in the changed lines, 70 caught and 9 unviable, none missed, and killed all 204 hand mutants. The checker captures only `ci.yml` jobs, so that run is cited here, not in the record.
4. Question 14's default is recorded in `docs/decisions.md`, from the first build.

The engineer's verification steps are those above; their hand checks are not repeated in the record.

**Re-pinned on 2026-12-13** at `accdef1`, where CI run 49051907812 passed 10 of 10 jobs, after the design took the growth proposal and changed a section this record pins. The claims and their tests are unchanged.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:secret-screen"
context = "epic-07"
goal = "Screen every sealed stream for the six secret classes, keeping hashes and citations and leaving zero leftovers."
commit = "accdef1356b989d55ae10010d12e0edaca497c6e"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-07-05-classes"
says = "The six classes' vectors and properties pass."
artifacts = [{ path = "docs/contracts/screen.md", section = "1. The six classes", sha256 = "1a54c45b382d34296802cf1bcc23bac175d67b868a86d2f0478c961290a27e1c" }, { path = "tools/ref/screen.py", sha256 = "31a614538c59f1c6cdf8a033983cfbc7dfa05daaf80a5d8225a6edb7363f2214" }, { path = "tools/make_screen_vectors.py", sha256 = "62249b584d1d1d8a9a4fa59991894ba5bb30ff55a5ff603f288e4c2439c7b00c" }, { path = "spikes/vectors/screen/cases.json", sha256 = "acc0b7803de042fa1628ee0f0de1c5761f3684f99014a859acffda9c7aa2b2fb" }, { path = "crates/pneuma-screen/src/lib.rs", sha256 = "396067b51dc2c76c9af4c32c2406166c5fa4317383600b4e8d553d429a8c0d5a" }, { path = "crates/pneuma-screen/tests/vectors.rs", sha256 = "cb9af22ed9ae787b1d6c85846e9bc4b700364fc9fd71797ad9ea86a761feafdf" }, { path = "crates/pneuma-screen/tests/props.rs", sha256 = "d8f0505c0b85510031742f13bf447f29c418512cdf87d010cb1106a8f602fbfc" }]
checks = []
captured = [{ run = "49051907812", job = "vectors" }, { run = "49051907812", job = "rust" }]

[[claim]]
id = "rule-07-05-hashes"
says = "A 40-hex commit hash, a 64-hex SHA-256 and a record://sha256 citation are kept with zero leftovers."
artifacts = [{ path = "docs/contracts/screen.md", section = "2. Placeholders, hashes and citations", sha256 = "f87ac9c895161cdb6ac22199e57f46443b3e5080778c64e363f59995bb3c9b6d" }, { path = "spikes/vectors/screen/cases.json", sha256 = "acc0b7803de042fa1628ee0f0de1c5761f3684f99014a859acffda9c7aa2b2fb" }, { path = "crates/pneuma-screen/tests/vectors.rs", sha256 = "cb9af22ed9ae787b1d6c85846e9bc4b700364fc9fd71797ad9ea86a761feafdf" }]
checks = []
captured = [{ run = "49051907812", job = "vectors" }, { run = "49051907812", job = "rust" }]

[[claim]]
id = "rule-07-05-no-secrets"
says = "Nothing secret is kept, with zero leftovers."
artifacts = [{ path = "docs/design.md", section = "Writing", sha256 = "21744afc4db7dbad89b234ccc78ce718616352052ef111a10c54964a4927958e" }, { path = "docs/design.md", section = "11. Risks", sha256 = "d7826fe06d50e3669a00b410b986bb27d191f37d9d55a5d391cb20496777991a" }, { path = "docs/contracts/screen.md", section = "3. Redaction, leftovers and canary", sha256 = "ee82fd4c9be0546326cd8c557a77c5fccee94e92dda807aaf4e89235b5316677" }, { path = "crates/pneuma-screen/src/lib.rs", sha256 = "396067b51dc2c76c9af4c32c2406166c5fa4317383600b4e8d553d429a8c0d5a" }, { path = "crates/pneuma-screen/tests/props.rs", sha256 = "d8f0505c0b85510031742f13bf447f29c418512cdf87d010cb1106a8f602fbfc" }]
checks = []
captured = [{ run = "49051907812", job = "rust" }]

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, CI is green, and question 14's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/screen.md", section = "Mutants", sha256 = "e51681d11d2f0c87356feea9df8c4fbe0e3577f95afcfbff4a01b753c762f5c3" }, { path = "docs/contracts/screen.md", section = "Readings", sha256 = "acd5f2543f8d17fc0163ab8ed3ed4ed204f4731be0948c68de002288fb1614f9" }, { path = "docs/decisions.md", sha256 = "7747876cff7690e46d13bea8e2f0a7e8eeae71f24f1b65530ab9183e68d10427" }]
checks = []
captured = [{ run = "49051907812", job = "rust" }, { run = "49051907812", job = "vectors" }]
```
