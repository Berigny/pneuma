# Finding 01 · The copy, and where CER's code meets the app's rules

- **Kind** Fact from the copy, its tests and the app's scans.
- **Checked** 2026-12-16, pneuma at `72335f9` with E43-T01 on top; CER at `015d60cd31265d56bf155ece4e653e0afcad8ed5`, read from Cargo's checkout of that commit.
- **Bears on** E43-T01 and E43-T02, RULE-43-01 to RULE-43-05, CLAIM-43-01 and CLAIM-43-02.

## What was copied

| CER | The app's crate | Rust lines in CER | Rust lines now |
|---|---|---|---|
| `crates/evidence-core` | `crates/pneuma-evidence` | 2,774 | 2,877, with the provenance test |
| `crates/evidence-coordinate` | `crates/pneuma-coordinate` | 3,963 | 3,972 |
| `crates/evidence-log` | `crates/pneuma-log` | 7,282 | 7,297 |
| `crates/evidence-store` | `crates/pneuma-store` | 13,979, without the bench example | 14,001 |

Each file's sources and tests were copied, then only changed by: the crate names in `use` paths (`evidence_core` to `pneuma_evidence`, and so on); the paths to the vectors and schemas, which moved to `evidence/`; a first line naming the source file and commit; `#![deny(clippy::float_arithmetic)]` in each crate root; `cargo fmt`, which reorders imports after the renames; and the delete marks below. A diff of each file against CER's with the names renamed shows nothing else. Hyphenated names inside data, such as `service:evidence-store/...` and `evidence-store/genesis@0`, are bytes of records and were not renamed.

`evidence/` holds CER's files that the crates' tests and the Node cross-check read, at the same paths as in CER: `test-vectors/` whole (320 files), the two schemas `spec/schema/store-genesis-0.schema.json` and `checkpoint-0.schema.json`, and `tools/reference/evidence.mjs` and `log.mjs`. `evidence/SHA256SUMS` lists all 324 with the SHA-256 of CER's bytes, and `pneuma-evidence`'s `provenance` test fails if one differs, is missing or is not listed. `.gitattributes` marks the folder `-text`, so Git never rewrites a line ending in it.

**Left out**: the store's bench example (`examples/bench_append.rs`, 275 lines, which no test runs); CER's `evidence-cli`, `evidence-wasm` and `evidence-py` crates (5,562 lines), which the app does not use; and CER's specifications, docs and other tools (14,737 lines across `spec/`, `docs/` and `tools/`, less the four files kept). The crates' doc comments still cite CER's specs by path; those paths name where the text came from.

## Where the code meets the app's rules

| Rule | What the copy does | How it is handled |
|---|---|---|
| Pure crates (foundation 1.2 and 3.1): no floats, clocks or files in `src/` | `pneuma-evidence` reads JSON numbers as `f64` and the system clock (`SystemTime` in `time.rs`); `pneuma-coordinate` and `pneuma-log` use `f64` for JSON numbers | The four crates are not on the pure list, so `pneuma-scan purity` holds them to the rule for every other crate: the root denies `clippy::float_arithmetic`, which they already meet. No float arithmetic was found. Changing the number model would change code, not bytes, so it is left as CER wrote it, for the owner. |
| The workspace lints | `pneuma-evidence` unwraps outside tests (21 places), test helpers of `pneuma-coordinate` and `pneuma-log` unwrap outside `#[test]` functions, and `pneuma-store` calls `libc::geteuid` in two `unsafe` blocks and makes FIFOs through `libc` in tests | Each manifest lists the workspace lints it takes and names the ones it leaves out, with the reason: `unwrap_used` in all four, and `unsafe_code` in `pneuma-store`. `print_stdout`, `dbg_macro` and `todo` are denied in all four, and `unsafe_code` is forbidden in the other three. Clippy passes with `-D warnings`. |
| The delete guard | Nine removals in `pneuma-store/src` (export, files, import and the SQLite log's lock and leftovers) | Each carries `DELETE-OK(<reason>)` on its line. One removal was moved into a `let` so the mark stays on its line under `rustfmt` (`sqlite/mod.rs`, the empty folders an init made); it removes the same folder in the same order. |
| The dependency rules | `pneuma-store` names `rusqlite` as a normal dependency, which the rules gave only to `pneuma-synth`'s dev-dependency | `pneuma-store` is the second allowed use, at the same exact `=0.43` with `bundled`; CER's `0.43` became `=0.43`, which resolves to the same lock entry. `pneuma-store` replaces `evidence-store` among the impure crates, and the rule engine's rule names the four crates instead of the prefix `evidence-` (scan contract, reading 53). |
| The leak scan | CER's store/0 field `epoch` in item names, CER's certificate profile name `kernel/2` and the number of an event in its worked example, CER's milestone ids in comments, and one test name | Twenty-three allow entries, each with its reason. None changes a byte of code. |
| The scan's file rules | Two vectors are not UTF-8, fifteen are not JSON, all on purpose, and one case folder is named for `epoch` | A new list, `scan/kept.toml`, pins each of the 20 files by its SHA-256 and passes only the findings about the file as a whole while its bytes are unchanged (scan contract, section 4.4 and reading 52). Changing the files would change what CER's tests prove. |
| The open-set guard (place contract, section 7) | `pneuma-place`'s tests read every crate's sources for an `Open` built other than by `Open::none()`, and every crate's `clippy.toml` for the refusal of `Open::new`; `pneuma-log` has an enum variant of its own named `Open`, and the copied `clippy.toml` files of `pneuma-coordinate` and `pneuma-log` do not list `pneuma_walks` | The guards read the app's crates and leave out the store's four, which sit below `pneuma-walks`; a new test checks that each of the four is there and names no app crate in its manifest, so no open set is in reach of its code. |
| cargo-deny and Rust 1.89 | No new crate from a registry; the git source is gone. `evidence-core` named no Rust version, and at 1.89 one property test (`tests/step1_props.rs`) did not infer the element type at four calls of its `pick` helper | `deny.toml`'s `allow-git` is empty. The four calls name the type, `pick::<&[u8]>`, which changes no value the test draws, and `pneuma-evidence` takes the workspace's `rust-version`. Deny and the 1.89 build pass. |

## What else moved with the copy

- **The Node cross-check** (profile contract, section 12) ran CER's JavaScript from a CER checkout found through Cargo's git source, which no longer exists. It now runs the copy under `evidence/` and checks the four files it reads against `SHA256SUMS` first; `tests/node.rs` plants a changed or missing file in a copy of the reference, where it planted a changed file and another commit in a CER clone. The `node` job no longer fetches CER. This was planned for E43-T02 and moved into E43-T01, since the tests fail without it.
- **The lattice test** read the dictionary vectors from Cargo's CER checkout; it reads `evidence/test-vectors/coordinate` now. Test names are unchanged.
- **The hand list** names one mutant whose text calls `evidence_core::canon`; it calls `pneuma_evidence::canon` now, and the mutant is still killed.

## Mutants

The `mutants` workflow runs cargo-mutants over the lines a pull request changes, so E43-T01's pull request mutates all of the copied code, which CER's own tests were never held to. The owner decided on 2026-12-17 that the four crates meet the workspace's bar ([docs/decisions.md](../../../../docs/decisions.md)): every mutant their tests miss is killed by a new test, or excluded in `.cargo/mutants.toml` with its reason only if it cannot change behaviour.

The pull request's first two runs (49794719867 and 49832528928) lost four shards each to a runner shut down by mutants whose loops fill memory, and timed out five mutants that cannot finish. The workflow now limits each process to 8 GiB, and every test binary of the three pure crates, and the store's unit tests, start a 120-second bound, so both show as caught ([ci contract](../../../../docs/contracts/ci.md), readings 53 and 54). The next run, 49908019824, at `bdbbd8d`, after a first round of tests, had no shard stopped, and found in the four crates:

| Crate | Mutants | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|
| `pneuma-evidence` | 565 | 535 | 27 | 3 | 0 |
| `pneuma-coordinate` | 270 | 243 | 23 | 4 | 0 |
| `pneuma-log` | 537 | 468 | 61 | 8 | 0 |
| `pneuma-store` | 730 | 526 | 152 | 51 | 1 |

It also missed one mutant of `pneuma-scan` in a line this pull request changed. Every one is now accounted for:

- **Killed by a new test.** In each crate's `tests/surface.rs` (new in `pneuma-store`) and, where only a unit test can reach the code, as a new case in the module's own tests: `pneuma-evidence`'s media type check, all three; `pneuma-coordinate`'s error texts and its grouping of primes, all four; six of `pneuma-log`'s (the verifier's genesis, the line counter twice and its step, a checkpoint as large as its own seq, a tree root asked past its leaves); 25 of `pneuma-store`'s, and its timeout through the unit tests' bound; and `pneuma-scan`'s, by a kept list that cannot be read (S61).
- **Excluded as equivalent**, each with its reason in `.cargo/mutants.toml`: 18 from the first round in the three pure crates (listed in their READMEs), two more in `pneuma-log` (`Verifier::add_finding`'s count, which only breaks ties a stable sort already keeps, and `Verifier::record`'s prune, which keeps the same findings sooner), and 22 in `pneuma-store`: `|` made `^` among open flags, which are distinct bits (15); `|` made `&` where `&` binds first and drops only flags that change nothing here, in `frozen` (the bundled SQLite reads URIs without the flag) and `open_lock` (a FIFO opened read and write never waits); the versions of two functions for systems other than Unix; the `NotFound` guard of `claim_dir`, whose other errors `create_dir_all` meets alike; `import`'s `report.ok()` guard made false, after which the removal finds nothing; and a `rows_match` arm whose rows `derived` counts as strays anyway.
- **Run as root.** Three mutants of `pneuma-store` change only what the store does for root: `give_to_store_owner` emptied or made to skip only for root, and `owns` made always true. Their tests show those cases only as root, so the workflow runs these three as root in a step of their own (ci contract, reading 55).
- **Changed code.** Three hook points, `lease:exists`, `place:checked` and `import:built`, let a unit test change the store's directory between two steps, as the crate's tests already do at six others; outside the crate's tests each is a call that does nothing. `import`'s fold named one option and took the other from the default; cargo-mutants 27.1.0 cannot exclude the struct-field mutant that drops the named one, which is equivalent, so the fold names both, with the same values. No byte the crates write changed, and their tests pass unchanged.

## Consequence

The copy is the app's own and changes only through tickets. Two choices are the owner's: whether the four crates stay off the pure list with the lints they do not meet named in their manifests, or a later ticket changes their code to meet them; and whether `scan/kept.toml` is how the scan passes CER's deliberately broken vectors. The mutants are settled by the decision of 2026-12-17, with one point for the owner to see: the workflow now runs three mutants under `sudo` (reading 55). E43-T02 retires what is left of CER: the git rewrite and the `PAT11` secret in both workflows, the access workflow, the Python reference's `--cer` modes, and the docs that still name CER as a live dependency.
