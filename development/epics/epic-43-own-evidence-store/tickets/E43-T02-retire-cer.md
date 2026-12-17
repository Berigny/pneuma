# E43-T02 · Retire CER from CI, tools and docs

## Summary

**Role** engineer. **Target** the workflows, the Python reference's CER modes, the remaining tests and comments that name CER, and the docs that name CER as a live dependency. **Depends on** [E43-T01](E43-T01-copy-crates.md).

## Tasks

1. Remove the git URL rewrite that carries the `PAT11` secret from `.github/workflows/ci.yml` and `.github/workflows/mutants.yml`, with `CARGO_NET_GIT_FETCH_WITH_CLI`, and remove `.github/workflows/cer-access.yml`.
2. Run the Python reference's `--cer` modes (`tools/ref/run.py`, `tools/ref/cerlog.py`, `tools/make_profile_vectors.py`) on the kept copy under `evidence/`, or remove them with their docs. `evidence-cli` was not copied, so a mode that builds it goes.
3. Rewrite [the CI contract](../../../../docs/contracts/ci.md), section 11, as the history it now is, and update the other contracts' mentions of CER as a live dependency: the profile contract's generator and readings, verify, synth, decide and state, and foundation sections 2 to 4 and the step table, each saying the store is the app's own and CER is where it came from.
4. Replace AGENTS.md's "CER" section with one that says the store is the app's own, copied from CER at `015d60cd`, and changes only through this app's tickets, and update `INITIATION.md` and Epic 18's entry, which ask for read access to CER's repository.
5. Update the tests' and `clippy.toml` comments that name CER's checkout or the pin, and any scan or test that still expects CER.
6. Run CI with the secret absent, and record whether the owner deletes it.

## Acceptance criteria

- [x] RULE-43-05. No workflow sets the git rewrite or names `PAT11`, `cer-access.yml` is gone, and a CI run passes every job with the secret absent.
- [x] RULE-43-05. The Python reference's CER modes run on the kept copy or are removed with their docs, and the reference's tests pass.
- [x] RULE-43-05. No document names CER as a live dependency: the CI contract's section 11, the other contracts, the foundation, AGENTS.md, `INITIATION.md` and Epic 18 name CER only as where the store came from.
- [x] RULE-43-05. No test, scan or comment expects CER's checkout, its repository or the pin.

## Verification

From the repository root:

```sh
! grep -rn "PAT11\|CER_CENTR\|GIT_CONFIG_KEY_0" .github
test ! -e .github/workflows/cer-access.yml
python3 -B -m unittest discover -s tools/ref/tests -t tools
python3 -B tools/check_vectors.py
cargo test --workspace --locked
cargo run --locked -p pneuma-scan -- leak
python3 -I development/tools/plan_walk.py --no-hence --offline --strict development/epics/*/*.spl
```

Then a push whose CI run passes with the secret removed from the run's environment, cited under `captured`, and `HENCE_AGENT=engineer hence task complete retire-cer development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --agent engineer`.

## Notes

Past Results and readings that record how a check was run against CER stay as they were (AGENTS.md, "Tickets"); this ticket changes what describes the build as it is now.

The owner may delete the secret once the run passes. The Result records the decision, with no value of the secret.

## Result

Built on 2026-12-17 on the owner's Mac, from `3166247`, in pull request 39. No CI run has passed yet; the close cites one.

**Workflows (task 1).** `ci.yml` and `mutants.yml` drop `CARGO_NET_GIT_FETCH_WITH_CLI` and the three `GIT_CONFIG_*` variables that put the `PAT11` secret into CER's address, and `cer-access.yml` is removed. No workflow names the secret, so every job of the pull request's runs ran with it absent from its environment. `Cargo.lock` names no git source since E43-T01, so nothing needed the rewrite.

**The Python reference (task 2).** The modes are removed, not moved. `tools/ref/run.py`, `tools/ref/manifest.py` and `tools/check_vectors.py` take only write and `--check` (and `--claims-only`), and refuse `--cer` as an unknown argument; their tests drop the two cases that passed `--cer` on and check the refusal. `tools/make_profile_vectors.py` loses its CER checks: they built CER's `evidence` command, whose crate was not copied, and ran CER's JavaScript from a checkout. What they checked runs elsewhere already: `pneuma-profile`'s `tests/vectors.rs` (the store's object check and id for every sealed and refused object, and each schema file's hash) and `tests/js/profile.mjs` on the reference under `evidence/` (ids, every `at`, every time). `tools/make_codes_walks_vectors.py` keeps its checks and runs them on the kept copy: in both modes it reproduces the ids of the store's ten valid coordinate/0 dictionaries and checks `kernel/2`'s 70 primes, from `evidence/test-vectors/coordinate/`. The generators' docstrings no longer speak of checks against CER; `tools/ref/cerlog.py` keeps its name and cites the app's crates. The docs of the mode go too: the contracts' README (reading 13 records why), the template, the profile contract (reading 40), the codes spike note and foundation 2.2.

**Docs (tasks 3 and 4).** The CI contract's section 11 keeps its heading, which past records link to, and is now the history of the private fetch; its file table loses the two rows. AGENTS.md's "CER" section is now "The evidence store": the app's own, copied from CER at `015d60cd`, changed only through this app's tickets. The foundation's sources line maps CER's paths to the app's crates; section 2.3 is the cross-checks against the store's own copy, with the app's paths and lines; 2.4, 3.3's vault and 4.1 to 4.5 drop the live dependency; the step table's F2.1, F2.3 and F3.4 and `foundation-steps.json`'s F2.1 and F2.3 say what changed at Epic 43, as do questions 20 and 25. The profile, verify, synth, decide, state, capture and vault contracts say in their sources that the store is the app's own and map CER's crate names, and scan's no longer says no CER file is copied. The root README, `docs/spikes/mcp-thin.md`, INITIATION.md's "Set up a Mac", the epics index, `phases.md`, and Epic 18's README entry, contract entry and E18-T01's Notes no longer ask for access to CER. Past Results, readings and "How this was checked" lines stay as they were.

**Comments (task 5).** The thirteen pure crates' `clippy.toml` cite `crates/pneuma-coordinate/clippy.toml` instead of CER's at the pin; the manifests of `pneuma-capture`, `pneuma-vault`, `pneuma-verify` and `pneuma-synth`, `pneuma-rules`'s hash module and the profile tests' JSON helper no longer name CER's pin or a dependency on it. No test or scan expected CER: E43-T01 had already removed the Cargo checkout lookups.

**The secret (task 6).** Not deleted: that is the owner's decision, open in the contract. Nothing in the repository reads it now.

| Check | Outcome |
|---|---|
| `! grep -rn "PAT11\|CER_CENTR\|GIT_CONFIG_KEY_0" .github`; `test ! -e .github/workflows/cer-access.yml` | pass |
| `python3 -B tools/toolchain.py jobs`; `python3 -I tools/check_workflow.py` | pass |
| `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo test --workspace --locked`, debug | 1,307 passed, 2 ignored, 0 failed |
| `python3 -B -m unittest discover -s tools/ref/tests -t tools` | 600 tests, OK, in 24 minutes |
| `python3 -B tools/make_codes_walks_vectors.py --check`; `make_profile_vectors.py --check` | pass, with the store checks on `evidence/`; `--cer x` gives the usage line and exit 2 |
| `python3 -B tools/check_vectors.py` | pass: `tools/vectors.toml` claims every folder, and its 16 generators pass `--check` |
| `node tests/js/profile.mjs` | pass: 48 objects, 25 schema hashes, 75 refused, 11 ats, 14 times, 28 lanes, 19 keys |
| `pneuma-scan` leak; commits over `origin/main..HEAD` | no findings |
| `spl_lint.py`; `plan_walk.py --no-hence --offline --strict` on every plan; `hence plan validate --strict` on Epics 18 and 43 (Hence 0.7.0) | pass |

Not run here: the release tests, the `msrv` and `deny` commands and the mutants run, which the pull request's CI runs.

Left as it was, outside this ticket's list: Epic 20's E20-T01 Notes still link `AGENTS.md#cer` and speak of a CER change and a new pin, and Epic 18's rules, plan, claim register, finding and Results record CER as it was when they ran; `docs/decisions.md` keeps its past entries.

## Closed

**Closed on 2026-12-17.** Pull request 39 passed 29 of 29 checks at `eee481f`, with no workflow naming the `PAT11` secret. Merged to main as `33f4d28`, whose CI run 49955859371 passed 10 of 10 jobs, again with no workflow naming the secret; the record is pinned at that commit. The secret itself is still set on the repository, for the owner to delete. Epic 20's E20-T01 Notes still link AGENTS.md's old CER anchor; they were outside this ticket's list. The plan's task `retire-cer` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:retire-cer"
context = "epic-43"
goal = "No CI job, test, tool, scan or document reads CER's repository or needs its token, and CER is named only as where the store came from."
commit = "33f4d28390783cb866cb6460580ade629770c51c"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-43-05-workflows"
says = "No workflow sets the git rewrite or names PAT11, cer-access.yml is gone, and a CI run passes every job with the secret absent."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "41157379ff3f2d88f86fb71be0f0a081d836251c60005c9803017c3e27037d4a" },
             { path = ".github/workflows/mutants.yml", sha256 = "60f3c7217ba921b3ee9d295a9d745a5da6725482ccf905d709ebc9c5e335fcd3" }]
checks = [{ command = "! grep -rn \"PAT11\\|CER_CENTR\\|GIT_CONFIG_KEY_0\" .github", by = "local" },
          { command = "test ! -e .github/workflows/cer-access.yml", by = "local" },
          { command = "python3 -B tools/toolchain.py jobs", by = "local" },
          { command = "python3 -I tools/check_workflow.py", by = "local" },
          { command = "cargo test -p pneuma-scan --test workflows --locked", by = "local" }]
captured = [{ run = "49955859371", job = "rust" }, { run = "49955859371", job = "scan" }]

[[claim]]
id = "rule-43-05-python-reference"
says = "The Python reference's CER modes run on the kept copy or are removed with their docs, and the reference's tests pass."
artifacts = [{ path = "tools/ref/run.py", sha256 = "3fe4805e959b3a56649dfef364fc8d6270cbd88f1b1ac6a23d21b807fdac9fe6" },
             { path = "tools/ref/manifest.py", sha256 = "6b7761a6832fc81369a8737d311e5575b0186be5bbb4c7f3a10c56877aa8fdf2" },
             { path = "tools/make_profile_vectors.py", sha256 = "3ad14686303f4902ca7d3248cd520f687f3218d6cef56a33c29e620cd309a327" },
             { path = "tools/make_codes_walks_vectors.py", sha256 = "1c2bad975d8e799febbd2885ac929360439c8782d43de0d400552b5aa7803e78" },
             { path = "tools/ref/tests/test_run.py", sha256 = "0c2cc519abfcddea5aad2c44bf4267c491ffe3ee6fc783b4544c7215e93cd385" },
             { path = "tools/ref/tests/test_manifest.py", sha256 = "fb0a344f27c01c26272bcd495a0b628218cb37247d82f94ce953809e494c3bd3" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" },
          { command = "python3 -B tools/check_vectors.py", by = "local" }]
captured = [{ run = "49955859371", job = "vectors" }]

[[claim]]
id = "rule-43-05-docs"
says = "No document names CER as a live dependency: the CI contract's section 11, the other contracts, the foundation, AGENTS.md, INITIATION.md and Epic 18 name CER only as where the store came from."
artifacts = [{ path = "docs/contracts/ci.md", section = "11. CER, a private repository", sha256 = "84fbebb470e3665987ccdf55b4f3571b732e97fea9f0e283ec7bf890f574e81a" },
             { path = "AGENTS.md", section = "The evidence store", sha256 = "05f40a2d76b4df8dd929d360852914941071ed02851f8868f18fa778dbbb5180" },
             { path = "docs/foundation.md", sha256 = "fe9c8b8d9a82a74aa871f82fc758a04d6bfe1b2574f5d60631af68fe8edef879" },
             { path = "docs/contracts/profile.md", sha256 = "c9db798aef7bfa4225281c6841bf6efc74d9f3d7d7ab9ce70797f235c2b8826b" },
             { path = "development/INITIATION.md", section = "Set up a Mac", sha256 = "38cc6ddabf993c69689550f543bd68efddf511a895a52a9e809967e6f791b5ab" },
             { path = "development/epics/epic-18-mac-workspace/README.md", sha256 = "3350895708baa3889195585ea311cce63adf462d972f00ba28c82746f4ec0e1f" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = [{ run = "49955859371", job = "scan" }]

[[claim]]
id = "rule-43-05-tests"
says = "No test, scan or comment expects CER's checkout, its repository or the pin."
artifacts = [{ path = "crates/pneuma-profile/clippy.toml", sha256 = "e2b478a7772d281016e8e6f40ad6562911b12b9802995225f8d2fc04400b86c2" },
             { path = "crates/pneuma-capture/Cargo.toml", sha256 = "cfbda58291dc60868adb356e58307c7e0d19478fcdf3533e9990ae3783ed6ca1" },
             { path = "crates/pneuma-vault/Cargo.toml", sha256 = "52c470312706477c48a6c6053255f7d9ad984934e906d85c83c8a4543b9ca0cc" },
             { path = "crates/pneuma-verify/Cargo.toml", sha256 = "d0e0d3dade1ad8b8aabba969f58f81aa034a1d2a364ae3a27e86600c6da6a18b" },
             { path = "crates/pneuma-synth/Cargo.toml", sha256 = "042abeccd5a1b1e84b439b54eed36d0e95aa41a34ceda88ecb26c386cac17076" },
             { path = "tools/ref/cerlog.py", sha256 = "535ba4b8037acf15ec38e7c854a0ffb003ac6ba5b324c0063616729ef7a2bcaa" }]
checks = [{ command = "cargo test --workspace --locked", by = "local" },
          { command = "cargo clippy --workspace --all-targets --locked -- -D warnings", by = "local" }]
captured = [{ run = "49955859371", job = "rust" }, { run = "49955859371", job = "macos" }, { run = "49955859371", job = "no-network" }, { run = "49955859371", job = "vectors" }]
```
