# E06-T03 · F3.5b pneuma-state fold

## Summary

**Role** engineer. **Target** `crates/pneuma-state`: `State::new`, `apply`, `as_of`, `record` and `due_events`, and section 11 of the state crate contract. **Depends on** [E06-T02](E06-T02-state-reference-fold.md) and [E06-T01](E06-T01-decide-crate.md).

## Tasks

1. Build the fold over the shipped sets, through `pneuma-decide` and `pneuma-grade`.
2. Compare per-seq counts, levels, grades, histories, standing, places and due events with Python for every scripted session and random log.
3. Add hand-list entries for the crate's tables, readings and stamps, and run cargo-mutants over the crate.

## Acceptance criteria

- [ ] RULE-06-03. Per-seq counts, grades, places, standing and due events equal Python's for every vector log.
- [ ] RULE-06-01. The hand mutants fail, zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_state_vectors.py --check
cargo test --locked -p pneuma-state
cargo test --locked --release -p pneuma-state
python3 -B tools/hand_mutants.py state:
cargo mutants -p pneuma-state
```

## Notes

Step F3.5b in [foundation-steps.json](../../../../docs/foundation-steps.json). The [state crate contract](../../../../docs/contracts/state.md#11-the-crate), section 11, gives the crate.

This worktree's head, `665f331`, is this step's last commit.

## Result

Open. Committed in this worktree at `e296117`, `5c8630b`, `db8dbc1` and `665f331`; not pushed. CI on GitHub and the F3 milestone review pending.

state.md records the F3.5b run of 2026-12-08: `cargo test -p pneuma-state`, debug and release, passes T13 to T16 and the vectors' 45 sessions and 10 random logs at every seq; the ten hand entries each fail their case; the scans find nothing in the crate. cargo-mutants over `pneuma-state`: 394 mutants, 4 excluded, 338 caught, 52 unviable, none missed or timed out. The first run missed 61; H37 to H45 were added for it.
