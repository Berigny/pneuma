# E01-T01 · F0.1 Workspace manifest, lint floor, supply chain and mutants baseline

## Summary

**Role** engineer. **Target** the workspace root (`Cargo.toml`, `clippy.toml`, `deny.toml`), the four spike crates and `.cargo/mutants.toml`. **Depends on** the codes-and-walks spike; it is the root task (`no-deps-workspace-manifest`).

## Tasks

1. Set resolver "3" and the workspace lint floor in the root `Cargo.toml`: `print_stdout`, `dbg_macro`, `todo` and `unwrap_used` denied, with `allow-unwrap-in-tests` in the root `clippy.toml`.
2. Give each spike crate a `clippy.toml`, copied from CER's `crates/evidence-coordinate/clippy.toml` with `HashMap` and `HashSet` added, and crate-root denies for `float_arithmetic`, `disallowed_methods` and `disallowed_types`.
3. Write `deny.toml` as foundation 4.4 gives it, and add the `msrv` and `deny` CI jobs.
4. Run `cargo mutants -p` for each spike crate. Kill each survivor, or exclude it with a reason in `.cargo/mutants.toml`, and add a `Display` test in `pneuma-walks`.
5. Leave the licence field until the owner answers question 1.

## Acceptance criteria

- [ ] RULE-01-01. The MSRV check passes. cargo deny reports advisories, bans, licences and sources ok, with one syn duplicate warning allowed.
- [ ] RULE-01-01. The three `pneuma-walks` survivors (`Open::none`, `Display` for `Rule` and `Reason`) are killed or excluded with a reason in `.cargo/mutants.toml`.
- [ ] RULE-01-03. The 55 release tests pass and the spike generator still reports 11 vector files matching.
- [ ] RULE-01-03. Any `HashMap` in the spike crates is replaced by `BTreeMap`.
- [ ] RULE-01-01. CI is green, and question 22's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo +1.89.0 check --workspace --all-targets --locked
cargo +1.89.0 deny --locked check
cargo test --workspace --locked --release
python3 -B tools/make_codes_walks_vectors.py --check
for c in pneuma-lattice pneuma-walks pneuma-codes pneuma-depth; do cargo mutants -p "$c"; done
```

The `msrv` and `deny` jobs run the first two commands. Record the cargo-mutants table of each crate.

## Notes

Step F0.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). Foundation [4.1 to 4.4](../../../../docs/foundation.md#41-cargo) give the manifest, lints, dependencies and `deny.toml`. The spike note's [section 9](../../../../docs/spikes/codes-and-walks.md#9-lints-and-mutants) records the lints and mutants.

Question 22, the mutation policy, took its per-crate default here ([decisions](../../../../docs/decisions.md#defaults-taken-1), 2026-12-06).

The licence field waited for question 1. The owner chose Apache-2.0 on 2026-12-07 in `493f83c`, which has been in main since that day. The merge `7af4f68` brought it into the F3 work and gave the four F3 crates `license.workspace = true` ([finding 05](../findings/05-defaults-and-licence.md)).

## Result

**Done** on 2026-12-06 and pushed.

- Commits `a195d3b` to `0ea3f19`, with `c5266fc` for question 22's default.
- The spike note's section 9.2 records each crate's last cargo-mutants run: 230, 88, 132 and 53 mutants for lattice, walks, codes and depth, none missed and none timed out, with 10 excluded with a reason. A planted float, hash map, named std item, `println!`, `unwrap`, `dbg!` and `todo!` each failed clippy.
- CI on GitHub Actions: run 47652809240 at `09fab93` passed all ten jobs, and run 47816222469 at `7da99aa`, on origin/main, passed 10 of 10. Both runs include the `msrv` and `deny` jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:workspace-manifest"
context = "epic-01"
goal = "The workspace builds on its MSRV, passes cargo deny and keeps the spike's crates, tests and vectors as they were."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-01-01-msrv-and-deny"
says = "The MSRV check passes. cargo deny reports advisories, bans, licences and sources ok, with one syn duplicate warning allowed."
artifacts = [{ path = "Cargo.toml", sha256 = "e60e5c8e00c8360e3e756e7ef92e6b3d047e37052e7c5e379a25e9313ee43db5" }, { path = "deny.toml", sha256 = "80a1dd966ea8b9b4688f79c4a50d056700364e2febe09cb70cfd2efb78fa3958" }]
checks = [{ command = "cargo +1.89.0 check --workspace --all-targets --locked", by = "local" }, { command = "cargo +1.89.0 deny --locked check", by = "local" }]
captured = [{ run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }]

[[claim]]
id = "rule-01-01-walks-survivors"
says = "The three pneuma-walks survivors (Open::none, Display for Rule and Reason) are killed or excluded with a reason in .cargo/mutants.toml."
artifacts = [{ path = ".cargo/mutants.toml", sha256 = "feeecad2ff035e91ad651befeccef6eb7ee952bb1ae47afdfe9dee7a6c38aaaf" }, { path = "docs/spikes/codes-and-walks.md", section = "9.2 Mutants", sha256 = "1afb269cb17d72bf0d93e955a4eba993837325b7d667ddbb6dc499a0daf98198" }]
checks = [{ command = "for c in pneuma-lattice pneuma-walks pneuma-codes pneuma-depth; do cargo mutants -p \"$c\"; done", by = "local" }]
captured = []

[[claim]]
id = "rule-01-03-release-tests"
says = "The 55 release tests pass and the spike generator still reports 11 vector files matching."
artifacts = [{ path = "tools/make_codes_walks_vectors.py", sha256 = "b47fa0e30150a1d318ccf1cc32cea6f72164ae1bf1de88d01877ba2ee569767b" }]
checks = [{ command = "cargo test --workspace --locked --release", by = "local" }, { command = "python3 -B tools/make_codes_walks_vectors.py --check", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-01-03-no-hash-map"
says = "Any HashMap in the spike crates is replaced by BTreeMap."
artifacts = [{ path = "clippy.toml", sha256 = "de9ee20b66b7c8a8b55b982d6132df15fdd1ef8f3a0d5dfec8f901636746ef6d" }, { path = "crates/pneuma-lattice/src/lib.rs", sha256 = "d7c4d59a3d0841213cc3627731ad00ad9b785dbf4953e0c94c0edd59fcdbec3f" }, { path = "crates/pneuma-walks/src/lib.rs", sha256 = "854828ec31330af42b0bf4253aea7b52f1a5aae323dce8db35b3a73f08a2cdc0" }, { path = "crates/pneuma-codes/src/lib.rs", sha256 = "1122246dece1631dc3bfb50113899616414bd6bb2c21796bddce67eb3f8e6578" }, { path = "crates/pneuma-depth/src/lib.rs", sha256 = "bd0a9cd015d7211fa6cdf3cb2b933f981cd98e683b2acdaadcd5e182edc0bd2d" }]
checks = [{ command = "cargo test --workspace --locked --release", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-01-01-ci-green"
says = "CI is green, and question 22's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", sha256 = "a6efc0a22361ffd7d0e0ed6467f35333f0f22f3bb8e40067fe5562469713670d" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
