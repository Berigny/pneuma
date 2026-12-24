# Rules for changing pneuma

These rules apply to people and agents alike. The design is [docs/design.md](docs/design.md); when this file and the design disagree, the design wins and this file is wrong.

## Meaning

- A prime stands for a meaning, never a word. Never map words to primes. Words get term ids in their own keyspace (design section 3).
- Codes are coordinate/0 decimal strings in every layer: Rust, indexes, MCP, the viewer's JavaScript and exports. Never JSON numbers or fixed-width integers.
- Similarity is never evidence. It proposes; plain code and the rule engine confirm (design section 9).
- Every change to a grade, place or link is an event that can be reproduced from the log seq, the rule version and the model version.
- No output waits for approval. Care is inferred from the setting and the person's later acts.
- A record code answers divisibility and verification, and nothing else. The difference of two codes is never a distance, an exact product is compared only as a fraction, and a path's number orders places and says nothing more ([codes and walks](docs/spikes/codes-and-walks.md), section 4.3).

## Words

- Internal terms appear only in section 2 of the design. Code, docs, UI text and commit messages use the plain aliases: the rule engine, default rule, fixed rule, overturn condition, outranks, stages. Code spans that name DSS or CER files and ids are exempt.

## The evidence store

- The evidence store, `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, is this app's own. It was copied from CER at commit `015d60cd` (design section 1; [NOTICE](NOTICE)) and changes only through this app's tickets. Keep CER's notice and each file's note of where it came from.
- Every record format keeps its id and its bytes: `evidence/0`, `store/0` and `coordinate/0`. A change to the store that would alter what it writes needs an owner's decision first.
- Nothing in the build, the tests, CI or the docs reads CER's repository or needs a token for it. CER is named only as where the store came from.
- The lattice, its positions and its rules are this app's own and are tested here against the store's own vectors under `evidence/`.

## Data

- Spikes and tests use synthetic data only: scripted chats in throwaway projects.
- Never commit secrets, tokens, real conversations or personal details.

## Accounts, when they arrive

The first build has no account. The plan is [docs/auth.md](docs/auth.md). When the hosted parts arrive, these hold from the first line of code, each with a test:

- A caller never names their own identity. No identity is taken from a cookie, header, form field or query parameter.
- A key is never bound to an existing identity on first use. Adding a method to an identity takes that identity's own session.
- A credential id is not a bearer token, and no session is minted from an email address alone.
- No service token is forwarded on a caller's behalf without a check of the caller and an allowlisted role.
- Roles never come from a record that the person or an open service can write.
- No fallback maps an unknown account to a privileged identity.
- When a check cannot run, refuse (503) rather than allow.
- Every reflected value is escaped.

## Tickets

- Every new ticket opens with a record block ([development/ticket-records.md](development/ticket-records.md)): its origin, goal and one claim per acceptance criterion, unpinned until it closes. No status is written by hand; the rule engine derives it.
- A ticket closes on a CI run that passed. Pin its record at that commit (`plan_walk.py --at <commit> --pin`), cite the run's jobs under `captured`, and run `plan_walk.py --strict`. A check run by hand or by an agent goes under `checks` and supports nothing.
- Only listed product or experiment paths may share a [milestone batch](development/INITIATION.md#milestone-batches). Each ticket keeps its claims, pins, named evidence and Result. Any trust-core, mixed or unlisted change uses the full process. CI checks the batch against Git history and keeps every existing check.
- Code with no record gets one when a ticket next changes it. Past Results are not rewritten.

## Commits

- Plain subjects that say what changed. No model names in code or docs, and none in commit text beyond an attribution trailer.
- Before a commit, `cargo run -p pneuma-scan -- leak` checks every file for internal terms and model names. CI's `scan` job runs it and checks the commit messages of the push or pull request too ([docs/contracts/scan.md](docs/contracts/scan.md)).
- CI's `scan` job also refuses a JSON, TOML or CSV file that maps words to lattice primes (`pneuma-scan primes`), and, outside tests and outside the vault's erasure module and orphan sweep, a Rust removal call (`remove_file`, `remove_dir` or `remove_dir_all`) unless its line carries `DELETE-OK(<reason>)` (`pneuma-scan deletes`). Its `purity` job checks the dependency rules of foundation section 3.2, and that pure crates touch no files, clocks, threads, processes or network, read no environment or standard input, write no standard output or error, use no floats, and loosen none of the lints their roots deny (`pneuma-scan deps` and `purity`).
- CI's `no-network` job runs the release tests inside one network namespace with no network, after its `canary` step shows that nothing there can connect; a test over `.github/workflows/ci.yml` fails if that order breaks. The `mutants` workflow runs cargo-mutants over the workspace when started by hand, at the end of each milestone, and over a pull request's changes, and the hand list in `tools/hand_mutants.toml`, where a change to rule text adds the mutant its tests must kill ([docs/contracts/ci.md](docs/contracts/ci.md)).
- CI's pinned jobs run the exact Rust release in `rust-toolchain.toml`, and each checks `rustc -V` and `char::UNICODE_VERSION` against it before anything else (`tools/toolchain.py check`). A new release is a commit of its own that changes the pin and the Unicode version recorded beside it. The `stable` job runs the `rust` job's checks on the newest release as an early warning that cannot fail the run; never make it a required check. The `macos` job checks the workspace and runs the spike's tests on `macos-latest` ([docs/contracts/ci.md](docs/contracts/ci.md), sections 6 to 10).
