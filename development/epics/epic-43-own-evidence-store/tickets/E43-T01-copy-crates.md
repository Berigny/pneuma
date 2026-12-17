# E43-T01 · Copy CER's evidence store into the workspace

## Summary

**Role** engineer. **Target** `crates/pneuma-evidence`, `crates/pneuma-coordinate`, `crates/pneuma-log` and `crates/pneuma-store`, copied from CER's `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store` at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`; `evidence/`, the CER files their tests read; `NOTICE`; and every crate and the thin MCP spike switched to them. **Depends on** nothing: a root task (`no-deps-copy-crates`).

## Tasks

1. Copy each crate's sources, its own tests and the vectors and files those tests read, from Cargo's checkout of CER at the commit, under the app's names. Rename the crates in `use` paths and the paths to the vectors; change no logic.
2. Keep CER's licence: a root `NOTICE` with CER's notice and what came from where, `license.workspace = true` in each crate, and a first line in each file, or a README in each crate, naming the source and the commit.
3. Switch every crate and `spikes/mcp-thin` to the new crates, and take the git dependency out of `Cargo.toml`, both lock files and `deny.toml`.
4. Hold the copied crates to the app's scans, deny and Rust 1.89. Where the code breaks a rule, make the smallest change that keeps every byte, or record it in finding 01.
5. Move what breaks with the git dependency: the lattice test's dictionary vectors, the Node cross-check and its test, and the `node` job's fetch of CER.
6. Check that every format keeps its bytes: the tests, the vectors and the Python reference.
7. Hold the four crates to the workspace's mutants bar, as the owner decided on 2026-12-17: run cargo-mutants on each, kill every mutant their tests miss with a new test in the crate's own tests, exclude in `.cargo/mutants.toml` only a mutant that cannot change behaviour, with its reason, bound each test binary so a mutant that hangs fails rather than times out, and make the pull request's `mutants` run pass.

## Acceptance criteria

- [x] RULE-43-01. The four crates are in the workspace under the app's names with their own tests and the vectors those tests read, changed only as RULE-43-01 allows, and their own tests pass.
- [x] RULE-43-02. `NOTICE` carries CER's notice and lists what came from where; each crate takes the workspace's licence and names its source; `evidence/SHA256SUMS` lists every kept file with CER's bytes, and a test checks it.
- [x] RULE-43-03. Every test of the workspace and of `spikes/mcp-thin` passes unchanged in debug and release with `--locked`, the vector generators and the Python reference pass, and no vector or scenario differs from main.
- [x] RULE-43-04. The scans, cargo-deny and the build at Rust 1.89 pass, and each place the copied code breaks a rule is fixed with its bytes kept or recorded in finding 01.
- [x] RULE-43-05. No manifest, lock file or `deny.toml` names CER's repository, and the Node cross-check and its CI job run on the kept reference without fetching CER.
- [x] RULE-43-06. The four crates have no unexplained mutant: each mutant cargo-mutants makes in them is caught by their own tests or is unviable, or is excluded in `.cargo/mutants.toml` with its reason because it cannot change behaviour, or, if it changes only what the store does for root, is caught by their tests run as root in the `mutants` workflow; and the pull request's `mutants` run passes.

## Verification

From the repository root:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked --release
cargo test -p pneuma-evidence -p pneuma-coordinate -p pneuma-log -p pneuma-store --locked
cargo +1.89.0 check --workspace --all-targets --locked
cargo +1.89.0 deny --locked check
M=spikes/mcp-thin/Cargo.toml
cargo test --manifest-path "$M" --locked && cargo build --manifest-path "$M" --locked --release
cargo +1.89.0 deny --manifest-path "$M" --locked --config deny.toml check
python3 -B tools/check_vectors.py
python3 -B -m unittest discover -s tools/ref/tests -t tools
node tests/js/roundtrip.mjs && node tests/js/profile.mjs
for c in leak primes deps purity deletes rules; do cargo run --locked -p pneuma-scan -- "$c"; done
git diff --stat "$(git merge-base origin/main HEAD)" -- spikes/vectors 'crates/*/scenarios'
for c in evidence coordinate log store; do cargo mutants -p "pneuma-$c"; done
grep -rn "CER_CENTR\|evidence-core\|evidence_core" --include=*.toml --include=*.rs --include=*.lock .
```

The last command finds only provenance notes. Then `HENCE_AGENT=engineer hence task complete copy-crates development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --agent engineer`, once CI has passed.

## Notes

[Design section 1](../../../../docs/design.md#1-what-this-is) records the decision: the store's code came from CER at `015d60cd` and changes now only through this app's tickets, and its formats keep their ids and bytes.

The [finding](../findings/01-copy-and-rules.md) lists what was copied, what was left out, and each place the code meets the app's rules. The Node cross-check moved here from E43-T02, since its test found CER through Cargo's checkout.

## Result

Built on 2026-12-16 on the owner's Mac, from `72335f9`. No CI run has passed yet.

**The crates.** `pneuma-evidence` (from `evidence-core`), `pneuma-coordinate` (`evidence-coordinate`), `pneuma-log` (`evidence-log`) and `pneuma-store` (`evidence-store`, without its bench example): 27,998 lines of Rust copied, 28,147 now, the difference being the first line of each file, the float deny in each root, `cargo fmt` after the renames and the provenance test. `evidence/` holds the 324 files of CER the tests read, byte for byte, with `SHA256SUMS`. `NOTICE` carries CER's notice. Every crate that named `evidence-*` and `spikes/mcp-thin` now names the copy; the git source is gone from `Cargo.toml`, both lock files and `deny.toml`, and the lock files changed only in those entries.

**The rules.** The four crates stay off the pure list, since they use `f64` for JSON numbers and `pneuma-evidence` reads the clock; their roots deny float arithmetic, which they meet. Their manifests take the workspace lints but `unwrap_used`, and `pneuma-store` also leaves out `unsafe_code` for `libc::geteuid`, each with its reason. Nine removals in `pneuma-store` carry `DELETE-OK`; one moved into a `let` to keep its mark on its line. The dependency rules name the four crates and allow `pneuma-store`'s `rusqlite` at `=0.43` with `bundled`. Twenty-three allow entries cover the store's `epoch` field, CER's `kernel/2` profile and its milestone ids, and a new list, `scan/kept.toml`, pins the 20 vectors that are not UTF-8, not JSON or named for `epoch`. The scan contract records the kept list (section 4.4, readings 52 and 53) with tests S60 and S61.

**Moved from E43-T02.** `tests/js/profile.mjs` runs the reference under `evidence/` after checking its four files against `SHA256SUMS`; `tests/node.rs` plants a changed or missing file in a copy of it; the `node` job runs the script with no fetch. The lattice test reads the dictionary vectors from `evidence/`.

**Mutants (task 7, 2026-12-17).** The pull request's first two `mutants` runs (49794719867, 49832528928) lost four shards each to a runner shut down by mutants that fill memory, and timed out five that cannot finish; the next (49908019824) had no shard stopped. Each shard now limits its processes to 8 GiB, every test binary of the three pure crates and the store's unit tests start a 120-second bound, and the dev profile builds the two Ed25519 crates and SQLite optimised (ci contract, readings 53 and 54). Every mutant those runs missed is killed by a new test (three in `pneuma-evidence`, four in `pneuma-coordinate`, six in `pneuma-log`, 25 and the timeout in `pneuma-store`, one in `pneuma-scan`), excluded as equivalent with its reason (two more in `pneuma-log`, 22 in `pneuma-store`, after 18 in the three pure crates in the first round), or, for three of the store's that change only what it does for root, run as root by a step of the workflow (reading 55). The store gains three test hook points, and `import`'s fold names both its options, since cargo-mutants 27.1.0 cannot exclude the struct-field mutant it made; no byte the crates write changed. [Finding 01](../findings/01-copy-and-rules.md) gives the counts and every exclusion.

| Check | Outcome |
|---|---|
| `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo test --workspace --locked --no-fail-fast`, debug | 1,238 passed, 2 ignored, 1 failed: `pneuma-scan`'s S30 found an internal term in finding 01, which was reworded; S30 then passed |
| `cargo test --workspace --locked --release --no-fail-fast` | 1,241 passed, 1 ignored, 0 failed, in 163 test binaries |
| The four crates' own tests, debug and release | pass: `pneuma-evidence` 21 (the provenance test among them), `pneuma-coordinate` 33, `pneuma-log` 89, `pneuma-store` 150 |
| `cargo +1.89.0 check --workspace --all-targets --locked` | failed first in `pneuma-evidence`'s step 1 property test (finding 01); pass after the four calls named their type |
| `cargo +1.89.0 deny --locked check` | pass: advisories, bans, licences and sources ok |
| `spikes/mcp-thin`: `cargo test --locked` (28 tests), `cargo build --release --locked`, deny with `deny.toml` | pass |
| `python3 -B tools/check_vectors.py` | pass: `tools/vectors.toml` claims every folder, and its 16 generators pass `--check` |
| `python3 -B -m unittest discover -s tools/ref/tests -t tools` | pass: 600 tests |
| `node tests/js/roundtrip.mjs`; `node tests/js/profile.mjs` | pass: 31 checks; 48 objects, 25 schema hashes, 75 refused objects, 11 ats, 14 times, 28 lanes, 19 keys |
| `pneuma-scan` leak, primes, deps, purity, deletes and rules; commits over `72335f9..HEAD` | no findings |
| `git diff --stat 72335f9 -- spikes/vectors 'crates/*/scenarios'` | empty |
| The committed `evidence/`, from `git archive`, against `SHA256SUMS` | 324 of 324 match |
| The provenance grep | only provenance notes |
| `spl_lint.py`; `plan_walk.py --no-hence --offline --strict` on every plan; `hence plan validate --strict` on this plan (Hence 0.7.0) | pass |

## Closed

**Closed on 2026-12-17.** Pull request 38 passed 29 of 29 checks at `4f595b7`. Merged to main as `3166247`, whose CI run 49935615425 passed 10 of 10 jobs; the record is pinned at that commit. The `mutants` run 49927101990 at `4f595b7` passed: the four crates had no missed mutant and no timeout (evidence 538 caught and 27 unviable, coordinate 247 and 23, log 474 and 61, store 552 and 152, with 6 more caught in the root step). The Result above gives the earlier run 49908019824's counts. Between `4f595b7` and `3166247` only Epic 08's handoff files changed, so the mutants run's capture holds at the pin. The claim cites the `mutants` job, not `hand-mutants`, because it does not pin `tools/hand_mutants.toml`. The plan's task `copy-crates` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:copy-crates"
context = "epic-43"
goal = "CER's four evidence store crates are the workspace's own, copied from CER at 015d60cd with their tests, vectors and notice, every crate uses them, no manifest names CER's repository, and every record format keeps its bytes."
commit = "31662475b9626d20e2d1fe4232e4b9718b3f4d9c"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-43-01-copied"
says = "The four crates are in the workspace under the app's names with their own tests and the vectors those tests read, changed only as RULE-43-01 allows, and their own tests pass."
artifacts = [{ path = "crates/pneuma-evidence/Cargo.toml", sha256 = "41a7c9870f03d9e98a58e56c542979250ab45afb8083c4ed66dbfe5b95abe3d1" },
             { path = "crates/pneuma-coordinate/Cargo.toml", sha256 = "e58b02d7b5f96766b2f19813d10c81fbb9f6d8604b83c9844e2083aa3cf901c7" },
             { path = "crates/pneuma-log/Cargo.toml", sha256 = "66ab983a416ed22356651272cdd42dd570b75b91721288a1ae6c9eefae3e2086" },
             { path = "crates/pneuma-store/Cargo.toml", sha256 = "d42d8533134269285ea85ce00b9875dd9e23e504a3f4601c9ca948383713a572" },
             { path = "development/epics/epic-43-own-evidence-store/findings/01-copy-and-rules.md", sha256 = "f66b55d30c4156a6250e7894617fcef3cb14f0db608ee1fe2108fe3c9033699e" }]
checks = [{ command = "cargo test -p pneuma-evidence -p pneuma-coordinate -p pneuma-log -p pneuma-store --locked", by = "local" }]
captured = [{ run = "49935615425", job = "rust" }, { run = "49935615425", job = "macos" }]

[[claim]]
id = "rule-43-02-notice"
says = "NOTICE carries CER's notice and lists what came from where, each crate takes the workspace's licence and names its source, and SHA256SUMS lists every kept file with CER's bytes, checked by a test."
artifacts = [{ path = "NOTICE", sha256 = "04d43b3a39628501d151d275446c627665c7ae82833138c17f40d2b2918dfefc" },
             { path = "evidence/README.md", sha256 = "e21ddf019d54c28af147d91e5456da08dc758e9d6ed7f00353e7a1a415f3b7dc" },
             { path = "evidence/SHA256SUMS", sha256 = "4eed0e65c76af6156205e2824c609ebb40d9d667b4bccbe2d09f427ac6f8d638" },
             { path = "crates/pneuma-evidence/tests/provenance.rs", sha256 = "ec2cb0224fe82db9598e2a96b9f172fbbf6dd95097a8f6f90e8850922c7a1946" }]
checks = [{ command = "cargo test -p pneuma-evidence --test provenance --locked", by = "local" }]
captured = [{ run = "49935615425", job = "rust" }]

[[claim]]
id = "rule-43-03-bytes-kept"
says = "Every test of the workspace and of the thin MCP spike passes unchanged in debug and release, the vector generators and the Python reference pass, and no vector or scenario differs from main."
artifacts = [{ path = "Cargo.lock", sha256 = "b3133bf36897a7dd5fe8f2329d0f5558132168004790f8c55fc70f1454a688dc" },
             { path = "spikes/mcp-thin/Cargo.lock", sha256 = "476476efe094efe7b21be572e4f0e382259b731c0219e27a26ecd495955b8225" },
             { path = "development/epics/epic-43-own-evidence-store/tickets/E43-T01-copy-crates.md", section = "Result", sha256 = "08e3c7a4bb43047d89461cdce6b59613873a189f4eedce65132dbd20a1dbf813" }]
checks = [{ command = "cargo test --workspace --locked", by = "local" },
          { command = "cargo test --workspace --locked --release", by = "local" },
          { command = "python3 -B tools/check_vectors.py", by = "local" }]
captured = [{ run = "49935615425", job = "rust" }, { run = "49935615425", job = "macos" }, { run = "49935615425", job = "vectors" }, { run = "49935615425", job = "no-network" }, { run = "49935615425", job = "node" }]

[[claim]]
id = "rule-43-04-app-rules"
says = "The scans, cargo-deny and the build at Rust 1.89 pass, and each place the copied code breaks a rule is fixed with its bytes kept or recorded in finding 01."
artifacts = [{ path = "crates/pneuma-scan/src/deps.rs", sha256 = "217ed070b7c3b9f2b0d70b95156585721228a248ebed1b94d2c39547fc37a27f" },
             { path = "scan/allow.toml", sha256 = "05073ab1262157cbb1a4e54ec509a7c762756c33c23aa3118d9c2fde1e4de457" },
             { path = "scan/kept.toml", sha256 = "13eb2439e982254a94b0736f366bdbb7ec55e068cb294fa97a2eb96572a5448b" },
             { path = "docs/contracts/scan.md", section = "4.4 `scan/kept.toml`", sha256 = "7038dd40fd1b94eef4aea0636458d20e377a59e1999a28320149e849ea729524" },
             { path = "deny.toml", sha256 = "6ea9d6b3652565249c0f48b12f9b3f2f8d9d7a17987f9ed92477d5c3c4e323ba" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- deps", by = "local" },
          { command = "cargo run --locked -p pneuma-scan -- purity", by = "local" },
          { command = "cargo +1.89.0 deny --locked check", by = "local" }]
captured = [{ run = "49935615425", job = "scan" }, { run = "49935615425", job = "purity" }, { run = "49935615425", job = "deny" }, { run = "49935615425", job = "msrv" }]

[[claim]]
id = "rule-43-05-no-cer-source"
says = "No manifest, lock file or deny.toml names CER's repository, and the Node cross-check and its CI job run on the kept reference without fetching CER."
artifacts = [{ path = "Cargo.toml", sha256 = "7499b1d8521b0f3cc0889655e9696332dc8a99d9108b00e94da4bc04c66855f2" },
             { path = "tests/js/profile.mjs", sha256 = "31808196c779ee2ac48509f62d1ecc69259a9b89d26079ea2756a4546a81509a" },
             { path = "crates/pneuma-profile/tests/node.rs", sha256 = "106f4130cde8bcd9404a75376c4e912f22e0d85126474c216ccbd0cb8f16a620" },
             { path = ".github/workflows/ci.yml", sha256 = "cc92ba77d9c22c13f5083325d66d7270b2032828d80bda630c40ad607949cf73" }]
checks = [{ command = "node tests/js/profile.mjs", by = "local" }]
captured = [{ run = "49935615425", job = "node" }, { run = "49935615425", job = "deny" }]

[[claim]]
id = "rule-43-06-mutants"
says = "No mutant in the four crates is missed or timed out: each is caught by their own tests or is unviable, or is excluded in .cargo/mutants.toml with its reason because it cannot change behaviour, or changes only what the store does for root and is caught by their tests run as root in the mutants workflow."
artifacts = [{ path = "crates/pneuma-coordinate/src/big.rs", sha256 = "e8fb87eed01a7039f27070c157beb413d5335177da5d71624a3238fe7528aad0" },
             { path = "crates/pneuma-coordinate/src/dictionary.rs", sha256 = "a64f1a16cb6a4922d91c3932e7830cb2671bcd4162d96da71108e3636c623e4b" },
             { path = "crates/pneuma-coordinate/src/error.rs", sha256 = "6fdabbb5c2cfc6ed26c240767a53c2e55a07468aa84cd27ef245522d1521bff6" },
             { path = "crates/pneuma-coordinate/src/lib.rs", sha256 = "459d24f9b8882db92399135ccbec1d552100a838e77e224e591d3572e2c64ae5" },
             { path = "crates/pneuma-coordinate/src/operations.rs", sha256 = "3bb4b285c8266e94670a026143675fa36d73cb3ad49438d0a5994258f6594229" },
             { path = "crates/pneuma-evidence/src/api.rs", sha256 = "528bb6d30ecf5b055ae6cd888f54a9de37610c53f4a8abdac6090dcb79106a59" },
             { path = "crates/pneuma-evidence/src/attest.rs", sha256 = "bffc7ab7f045441cf6a051a081e0622aaf10f56dc88cea90eb4edd209a19a2dc" },
             { path = "crates/pneuma-evidence/src/canon.rs", sha256 = "897a4a6ee1697fd56f02028e5f180ce0a4eaaaeda86df7c78227103d116e29cb" },
             { path = "crates/pneuma-evidence/src/error.rs", sha256 = "1c6771cb22bed85c37ed745eb499085b0a264fab0623c51ba719b385941e096e" },
             { path = "crates/pneuma-evidence/src/json.rs", sha256 = "be3092a53f4209378d864ecf0182ab7e40cdf9fd3cf6e01a483f58b4cb9017f4" },
             { path = "crates/pneuma-evidence/src/lib.rs", sha256 = "96f7373d6cc99887c0f46b19a11eaaee61c152314142bc370e5983885b1f430f" },
             { path = "crates/pneuma-evidence/src/object.rs", sha256 = "fb9b22d2651f9decdc43c59e1b99dadc951f37895d6f6c7c7127666f6fa87881" },
             { path = "crates/pneuma-evidence/src/time.rs", sha256 = "d74c124e18656835c0a90f6353401c16ab75da7630ddd25768f44cb1e8d1ad38" },
             { path = "crates/pneuma-evidence/src/verify.rs", sha256 = "54179e9083de7c958ad4f593cf31adfe6b852ebe053e65231b8388539c6bf36b" },
             { path = "crates/pneuma-log/src/checkpoint.rs", sha256 = "7ab3211f26b1c168215bc2630a5920cb9d10521856c796dd709b4f2ae0e51c34" },
             { path = "crates/pneuma-log/src/clock.rs", sha256 = "6f93ef429620b6a6e1d2b0847bf3d95f7bf0366fe2dd4bf440fdcaab7ae91a1d" },
             { path = "crates/pneuma-log/src/entry.rs", sha256 = "334322086fdda7cf05cd1ba5d810e1b827bfb75c4c95bcb7416c6297233d5484" },
             { path = "crates/pneuma-log/src/genesis.rs", sha256 = "a5f4b0ee5bfe7e4b663ab2bdffd53cceedf10b6bab5152af4842abf87289d2b5" },
             { path = "crates/pneuma-log/src/lane.rs", sha256 = "53ecd177f01591c3de8faeacc1b1123f2b98e813514fcec6f269c4be738084cd" },
             { path = "crates/pneuma-log/src/lib.rs", sha256 = "10270ee03e9d6c6016aa6777c90cd5a8fe11ac8fc767d66c9c962dd18d7b4538" },
             { path = "crates/pneuma-log/src/line.rs", sha256 = "7a2021ab9ba76dc7e0dae6439a133b303fae0879763c2c3951bddefcb0f3d440" },
             { path = "crates/pneuma-log/src/manifest.rs", sha256 = "40cf2a626a2e2699e5be9219ddb1e70b3f6ee59ce28daf35946cc147d3d8110b" },
             { path = "crates/pneuma-log/src/merkle.rs", sha256 = "a4d0b97487bf19c4edab7db8064a85609cb49da47248bacf27ff2f9f89dd09f0" },
             { path = "crates/pneuma-log/src/report.rs", sha256 = "920150bec57eef2ccd6957b690ffdf8c8717b969117d4a05fd0c51171df9d023" },
             { path = "crates/pneuma-log/src/schemas.rs", sha256 = "f4f79f3ae1ad37d8e8ad663c2e41e26ae74b2f4a762ec45dc8af953bcfdd3daa" },
             { path = "crates/pneuma-log/src/verify.rs", sha256 = "484eb6bf52c8a0ea80e60f93ae5935c7856436a5535d5d94760c11166654427a" },
             { path = "crates/pneuma-store/src/api.rs", sha256 = "9bc449a76b5df058ac10c8e2d0e29da6b354f83d637b924c1a315386cd139aa7" },
             { path = "crates/pneuma-store/src/clock.rs", sha256 = "4bc04556fcf368a3135f28fefd985d5c09b3f203c2fc99a2c9f7028cca0c794a" },
             { path = "crates/pneuma-store/src/export.rs", sha256 = "32bc67508c8d9fd2a2f2808c8bf1e88a0cb213e552665d4186389a912df0a76a" },
             { path = "crates/pneuma-store/src/files.rs", sha256 = "2a47d9a9f9a5a08cdead18160ee30a61d6c571d85e520e8442de777c46b5c3ae" },
             { path = "crates/pneuma-store/src/hook.rs", sha256 = "0e85072861e6a551968dda992eb75db811ab115db143d587b5679edf00fa3050" },
             { path = "crates/pneuma-store/src/import.rs", sha256 = "d41cde5ed5191c225982b5138bae8aa4ac0785df8dfdb215dbca87777539fe06" },
             { path = "crates/pneuma-store/src/intake.rs", sha256 = "3406b245f3452cf5db5eecf8c7c50c508a3534b6aadd6fe6256936edf87eb057" },
             { path = "crates/pneuma-store/src/lib.rs", sha256 = "72bac9879bf87e49d51132c681fbbf17556ce0a008e07d434bb063770a00f344" },
             { path = "crates/pneuma-store/src/mem.rs", sha256 = "415149d8cc11b05a790e5f84d3cebf0a3ac4c6a8711250465409ba9e4eb4d5f5" },
             { path = "crates/pneuma-store/src/prove.rs", sha256 = "da35e837fb6dda15702ee302fdfc2c9dcf77a49868eae0a8ebee078701885cce" },
             { path = "crates/pneuma-store/src/signer.rs", sha256 = "76b0ff6aba93415021a860416e1313ae6e3552bc553092e78a18cbc00b4faedb" },
             { path = "crates/pneuma-store/src/sqlite/db.rs", sha256 = "3d15a0994e390e22417aa02be04e13abd4c964b266abc8fd7213a35b86d58090" },
             { path = "crates/pneuma-store/src/sqlite/lease.rs", sha256 = "642acc2f14910ef9b29b92f232be3673a3baa8bb41e32077ffdee85cd492498e" },
             { path = "crates/pneuma-store/src/sqlite/mod.rs", sha256 = "ee9bbfcf5928c93f7fffbbe49e4ed474fb6e12543f6b923d49c0ef678bbd064c" },
             { path = "crates/pneuma-store/src/verify.rs", sha256 = "d970ef18bc1ca7434081cdd041d428f9188be235478b98d906829f94baac3d9a" },
             { path = "crates/pneuma-evidence/tests/surface.rs", sha256 = "37421e2abeea8de6df26ac17397cac15e06da1b942f1c65653170054cd62da0a" },
             { path = "crates/pneuma-coordinate/tests/surface.rs", sha256 = "a6baa4e965c5daae018710c44f7eca22d461e0cee004ed9169e530094c156080" },
             { path = "crates/pneuma-log/tests/surface.rs", sha256 = "9e870152b2ea0c8fd7bc4c7349c6e5eafbb2bfea57bf6a5bee0b0013181163ba" },
             { path = "crates/pneuma-store/tests/surface.rs", sha256 = "2a9176348694393aca2d32e99abbc664c771de8fe9cfc2277ffabe74c0d62809" },
             { path = ".cargo/mutants.toml", sha256 = "71b3c00a882ee88a05e7d694e7910ce342b450bf87db9d9f5b1589b021a12cd3" },
             { path = ".github/workflows/mutants.yml", sha256 = "71277c3b07711322e3b38a105ee4cf267776e67fbc506298251de09d20b040db" }]
checks = [{ command = "cargo mutants -p pneuma-evidence", by = "local" },
          { command = "cargo mutants -p pneuma-coordinate", by = "local" },
          { command = "cargo mutants -p pneuma-log", by = "local" },
          { command = "cargo mutants -p pneuma-store", by = "local" }]
captured = [{ run = "49927101990", workflow = "mutants", job = "mutants" }]
```
