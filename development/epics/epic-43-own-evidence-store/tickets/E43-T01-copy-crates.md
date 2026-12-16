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

- [ ] RULE-43-01. The four crates are in the workspace under the app's names with their own tests and the vectors those tests read, changed only as RULE-43-01 allows, and their own tests pass.
- [ ] RULE-43-02. `NOTICE` carries CER's notice and lists what came from where; each crate takes the workspace's licence and names its source; `evidence/SHA256SUMS` lists every kept file with CER's bytes, and a test checks it.
- [ ] RULE-43-03. Every test of the workspace and of `spikes/mcp-thin` passes unchanged in debug and release with `--locked`, the vector generators and the Python reference pass, and no vector or scenario differs from main.
- [ ] RULE-43-04. The scans, cargo-deny and the build at Rust 1.89 pass, and each place the copied code breaks a rule is fixed with its bytes kept or recorded in finding 01.
- [ ] RULE-43-05. No manifest, lock file or `deny.toml` names CER's repository, and the Node cross-check and its CI job run on the kept reference without fetching CER.
- [ ] RULE-43-06. The four crates have no unexplained mutant: each mutant cargo-mutants makes in them is caught by their own tests or is unviable, or is excluded in `.cargo/mutants.toml` with its reason because it cannot change behaviour, or, if it changes only what the store does for root, is caught by their tests run as root in the `mutants` workflow; and the pull request's `mutants` run passes.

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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:copy-crates"
context = "epic-43"
goal = "CER's four evidence store crates are the workspace's own, copied from CER at 015d60cd with their tests, vectors and notice, every crate uses them, no manifest names CER's repository, and every record format keeps its bytes."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-43-01-copied"
says = "The four crates are in the workspace under the app's names with their own tests and the vectors those tests read, changed only as RULE-43-01 allows, and their own tests pass."
artifacts = [{ path = "crates/pneuma-evidence/Cargo.toml" },
             { path = "crates/pneuma-coordinate/Cargo.toml" },
             { path = "crates/pneuma-log/Cargo.toml" },
             { path = "crates/pneuma-store/Cargo.toml" },
             { path = "development/epics/epic-43-own-evidence-store/findings/01-copy-and-rules.md" }]
checks = [{ command = "cargo test -p pneuma-evidence -p pneuma-coordinate -p pneuma-log -p pneuma-store --locked", by = "local" }]
captured = []

[[claim]]
id = "rule-43-02-notice"
says = "NOTICE carries CER's notice and lists what came from where, each crate takes the workspace's licence and names its source, and SHA256SUMS lists every kept file with CER's bytes, checked by a test."
artifacts = [{ path = "NOTICE" },
             { path = "evidence/README.md" },
             { path = "evidence/SHA256SUMS" },
             { path = "crates/pneuma-evidence/tests/provenance.rs" }]
checks = [{ command = "cargo test -p pneuma-evidence --test provenance --locked", by = "local" }]
captured = []

[[claim]]
id = "rule-43-03-bytes-kept"
says = "Every test of the workspace and of the thin MCP spike passes unchanged in debug and release, the vector generators and the Python reference pass, and no vector or scenario differs from main."
artifacts = [{ path = "Cargo.lock" },
             { path = "spikes/mcp-thin/Cargo.lock" },
             { path = "development/epics/epic-43-own-evidence-store/tickets/E43-T01-copy-crates.md", section = "Result" }]
checks = [{ command = "cargo test --workspace --locked", by = "local" },
          { command = "cargo test --workspace --locked --release", by = "local" },
          { command = "python3 -B tools/check_vectors.py", by = "local" }]
captured = []

[[claim]]
id = "rule-43-04-app-rules"
says = "The scans, cargo-deny and the build at Rust 1.89 pass, and each place the copied code breaks a rule is fixed with its bytes kept or recorded in finding 01."
artifacts = [{ path = "crates/pneuma-scan/src/deps.rs" },
             { path = "scan/allow.toml" },
             { path = "scan/kept.toml" },
             { path = "docs/contracts/scan.md", section = "4.4 `scan/kept.toml`" },
             { path = "deny.toml" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- deps", by = "local" },
          { command = "cargo run --locked -p pneuma-scan -- purity", by = "local" },
          { command = "cargo +1.89.0 deny --locked check", by = "local" }]
captured = []

[[claim]]
id = "rule-43-05-no-cer-source"
says = "No manifest, lock file or deny.toml names CER's repository, and the Node cross-check and its CI job run on the kept reference without fetching CER."
artifacts = [{ path = "Cargo.toml" },
             { path = "tests/js/profile.mjs" },
             { path = "crates/pneuma-profile/tests/node.rs" },
             { path = ".github/workflows/ci.yml" }]
checks = [{ command = "node tests/js/profile.mjs", by = "local" }]
captured = []

[[claim]]
id = "rule-43-06-mutants"
says = "No mutant in the four crates is missed or timed out: each is caught by their own tests or is unviable, or is excluded in .cargo/mutants.toml with its reason because it cannot change behaviour, or changes only what the store does for root and is caught by their tests run as root in the mutants workflow."
artifacts = [{ path = "crates/pneuma-coordinate/src/big.rs" },
             { path = "crates/pneuma-coordinate/src/dictionary.rs" },
             { path = "crates/pneuma-coordinate/src/error.rs" },
             { path = "crates/pneuma-coordinate/src/lib.rs" },
             { path = "crates/pneuma-coordinate/src/operations.rs" },
             { path = "crates/pneuma-evidence/src/api.rs" },
             { path = "crates/pneuma-evidence/src/attest.rs" },
             { path = "crates/pneuma-evidence/src/canon.rs" },
             { path = "crates/pneuma-evidence/src/error.rs" },
             { path = "crates/pneuma-evidence/src/json.rs" },
             { path = "crates/pneuma-evidence/src/lib.rs" },
             { path = "crates/pneuma-evidence/src/object.rs" },
             { path = "crates/pneuma-evidence/src/time.rs" },
             { path = "crates/pneuma-evidence/src/verify.rs" },
             { path = "crates/pneuma-log/src/checkpoint.rs" },
             { path = "crates/pneuma-log/src/clock.rs" },
             { path = "crates/pneuma-log/src/entry.rs" },
             { path = "crates/pneuma-log/src/genesis.rs" },
             { path = "crates/pneuma-log/src/lane.rs" },
             { path = "crates/pneuma-log/src/lib.rs" },
             { path = "crates/pneuma-log/src/line.rs" },
             { path = "crates/pneuma-log/src/manifest.rs" },
             { path = "crates/pneuma-log/src/merkle.rs" },
             { path = "crates/pneuma-log/src/report.rs" },
             { path = "crates/pneuma-log/src/schemas.rs" },
             { path = "crates/pneuma-log/src/verify.rs" },
             { path = "crates/pneuma-store/src/api.rs" },
             { path = "crates/pneuma-store/src/clock.rs" },
             { path = "crates/pneuma-store/src/export.rs" },
             { path = "crates/pneuma-store/src/files.rs" },
             { path = "crates/pneuma-store/src/hook.rs" },
             { path = "crates/pneuma-store/src/import.rs" },
             { path = "crates/pneuma-store/src/intake.rs" },
             { path = "crates/pneuma-store/src/lib.rs" },
             { path = "crates/pneuma-store/src/mem.rs" },
             { path = "crates/pneuma-store/src/prove.rs" },
             { path = "crates/pneuma-store/src/signer.rs" },
             { path = "crates/pneuma-store/src/sqlite/db.rs" },
             { path = "crates/pneuma-store/src/sqlite/lease.rs" },
             { path = "crates/pneuma-store/src/sqlite/mod.rs" },
             { path = "crates/pneuma-store/src/verify.rs" },
             { path = "crates/pneuma-evidence/tests/surface.rs" },
             { path = "crates/pneuma-coordinate/tests/surface.rs" },
             { path = "crates/pneuma-log/tests/surface.rs" },
             { path = "crates/pneuma-store/tests/surface.rs" },
             { path = ".cargo/mutants.toml" },
             { path = ".github/workflows/mutants.yml" }]
checks = [{ command = "cargo mutants -p pneuma-evidence", by = "local" },
          { command = "cargo mutants -p pneuma-coordinate", by = "local" },
          { command = "cargo mutants -p pneuma-log", by = "local" },
          { command = "cargo mutants -p pneuma-store", by = "local" }]
captured = []
```
