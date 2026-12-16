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

**Re-pinned on 2026-12-16** at `07f1352` again, with its captures from CI run 48991871242, so the record can cite the `mutants` workflow ([E42-T13](../../epic-42-plan-with-own-logic/tickets/E42-T13-mutants-capture.md)). A new claim, `rule-07-01-mutants`, cites run 48988262609, both its eight shards and the hand list, at `be0b13d`, the pull request's head: an ancestor of `07f1352` with the same bytes for the screen's code and tests, `.cargo/mutants.toml` and `tools/hand_mutants.toml`. Its scope is the lines the pull request changed. `accdef1` cannot hold the claim, since the hand list changed after `07f1352`; the sections the design's growth edit changed show as changed since the snapshot, a notice only.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:secret-screen"
context = "epic-07"
goal = "Screen every sealed stream for the six secret classes, keeping hashes and citations and leaving zero leftovers."
commit = "07f13521469defa47a3805ef3db4f7287d29b146"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-07-05-classes"
says = "The six classes' vectors and properties pass."
artifacts = [{ path = "docs/contracts/screen.md", section = "1. The six classes", sha256 = "1a54c45b382d34296802cf1bcc23bac175d67b868a86d2f0478c961290a27e1c" }, { path = "tools/ref/screen.py", sha256 = "31a614538c59f1c6cdf8a033983cfbc7dfa05daaf80a5d8225a6edb7363f2214" }, { path = "tools/make_screen_vectors.py", sha256 = "62249b584d1d1d8a9a4fa59991894ba5bb30ff55a5ff603f288e4c2439c7b00c" }, { path = "spikes/vectors/screen/cases.json", sha256 = "acc0b7803de042fa1628ee0f0de1c5761f3684f99014a859acffda9c7aa2b2fb" }, { path = "crates/pneuma-screen/src/lib.rs", sha256 = "396067b51dc2c76c9af4c32c2406166c5fa4317383600b4e8d553d429a8c0d5a" }, { path = "crates/pneuma-screen/tests/vectors.rs", sha256 = "cb9af22ed9ae787b1d6c85846e9bc4b700364fc9fd71797ad9ea86a761feafdf" }, { path = "crates/pneuma-screen/tests/props.rs", sha256 = "d8f0505c0b85510031742f13bf447f29c418512cdf87d010cb1106a8f602fbfc" }]
checks = []
captured = [{ run = "48991871242", job = "vectors" }, { run = "48991871242", job = "rust" }]

[[claim]]
id = "rule-07-05-hashes"
says = "A 40-hex commit hash, a 64-hex SHA-256 and a record://sha256 citation are kept with zero leftovers."
artifacts = [{ path = "docs/contracts/screen.md", section = "2. Placeholders, hashes and citations", sha256 = "f87ac9c895161cdb6ac22199e57f46443b3e5080778c64e363f59995bb3c9b6d" }, { path = "spikes/vectors/screen/cases.json", sha256 = "acc0b7803de042fa1628ee0f0de1c5761f3684f99014a859acffda9c7aa2b2fb" }, { path = "crates/pneuma-screen/tests/vectors.rs", sha256 = "cb9af22ed9ae787b1d6c85846e9bc4b700364fc9fd71797ad9ea86a761feafdf" }]
checks = []
captured = [{ run = "48991871242", job = "vectors" }, { run = "48991871242", job = "rust" }]

[[claim]]
id = "rule-07-05-no-secrets"
says = "Nothing secret is kept, with zero leftovers."
artifacts = [{ path = "docs/design.md", section = "Writing", sha256 = "21744afc4db7dbad89b234ccc78ce718616352052ef111a10c54964a4927958e" }, { path = "docs/design.md", section = "11. Risks", sha256 = "36e04d6004dd34585df2ca998ec5859194ede572c126ca35fd85bd7250fb42b5" }, { path = "docs/contracts/screen.md", section = "3. Redaction, leftovers and canary", sha256 = "ee82fd4c9be0546326cd8c557a77c5fccee94e92dda807aaf4e89235b5316677" }, { path = "crates/pneuma-screen/src/lib.rs", sha256 = "396067b51dc2c76c9af4c32c2406166c5fa4317383600b4e8d553d429a8c0d5a" }, { path = "crates/pneuma-screen/tests/props.rs", sha256 = "d8f0505c0b85510031742f13bf447f29c418512cdf87d010cb1106a8f602fbfc" }]
checks = []
captured = [{ run = "48991871242", job = "rust" }]

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, CI is green, and question 14's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/screen.md", section = "Mutants", sha256 = "e51681d11d2f0c87356feea9df8c4fbe0e3577f95afcfbff4a01b753c762f5c3" }, { path = "docs/contracts/screen.md", section = "Readings", sha256 = "acd5f2543f8d17fc0163ab8ed3ed4ed204f4731be0948c68de002288fb1614f9" }, { path = "docs/decisions.md", sha256 = "c8176e0c23222d32888ad600d39f5f7f689488d2bd59e62b56f1b8ea686cc49d" }]
checks = []
captured = [{ run = "48991871242", job = "rust" }, { run = "48991871242", job = "vectors" }]

[[claim]]
id = "rule-07-01-mutants"
says = "No mutant was missed in the lines the screen's pull request changed, and every hand mutant failed its test."
artifacts = [{ path = "crates/pneuma-screen/src/lib.rs", sha256 = "396067b51dc2c76c9af4c32c2406166c5fa4317383600b4e8d553d429a8c0d5a" }, { path = "crates/pneuma-screen/tests/boundaries.rs", sha256 = "40036931fc1c7f30afb40db460fc330a05bbea8d45e0e7179cf5fc58ae538702" }, { path = "crates/pneuma-screen/tests/canary.rs", sha256 = "e9929df6735ccfb3a18d5fef86ba1f7d8b088f116cc2670c4a2c07331e574cc3" }, { path = "crates/pneuma-screen/tests/common/mod.rs", sha256 = "2f4d89812ba0c57c2ece3ec0b18d763ac37970455362716e1db28f4984b818d8" }, { path = "crates/pneuma-screen/tests/props.rs", sha256 = "d8f0505c0b85510031742f13bf447f29c418512cdf87d010cb1106a8f602fbfc" }, { path = "crates/pneuma-screen/tests/vectors.rs", sha256 = "cb9af22ed9ae787b1d6c85846e9bc4b700364fc9fd71797ad9ea86a761feafdf" }, { path = ".cargo/mutants.toml", sha256 = "4427fcc5ac5e0b3bc511a1458e2ae66fa6a595f2cefeeab1c1a3ba895104674c" }, { path = "tools/hand_mutants.toml", sha256 = "b0c663a0dd44ca5acbf0f4d65f29ddec278a24624890bc5ffff855d9ec62df09" }]
checks = []
captured = [{ run = "48988262609", workflow = "mutants", job = "mutants" }, { run = "48988262609", workflow = "mutants", job = "hand-mutants" }]
```
