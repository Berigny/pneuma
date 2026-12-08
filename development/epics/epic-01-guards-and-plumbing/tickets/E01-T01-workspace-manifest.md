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
