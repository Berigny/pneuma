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

`665f331` is this step's last commit.

## Result

Open. Committed at `e296117`, `5c8630b`, `db8dbc1` and `665f331`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The state review's fixes, `024c855` to `6c87ed4` in three rounds, changed the fold; each round was rechecked, and the last recheck found nothing. The first eleven, to `c98010e`, came in with `7af4f68`, and the rest, `8272ec4` to `6c87ed4`, were pushed to main at `64bdc67`, where CI run 48066842546 passed 10 of 10 jobs. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md). Its fixes to the fold refuse a `received_at` before 1970 or past 9999 (`a57a79a`, `f9ced23`, `69f50ca`), compare each item's seq with the reference (`51e97de`), and add H50 to H53 with hand entries for the seqs, moves and erasures no case told apart (`25fb61c`). They are committed on main but not yet pushed.

state.md records the F3.5b run of 2026-12-08: `cargo test -p pneuma-state`, debug and release, passes T13 to T16 and the vectors' 45 sessions and 10 random logs at every seq; the ten hand entries each fail their case; the scans find nothing in the crate. cargo-mutants over `pneuma-state`: 394 mutants, 4 excluded, 338 caught, 52 unviable, none missed or timed out. The first run missed 61; H37 to H45 were added for it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:state-fold"
context = "epic-06"
goal = "pneuma-state's fold equals the Python reference at every seq of every vector log."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-06-03-per-seq"
says = "Per-seq counts, grades, places, standing and due events equal Python's for every vector log."
artifacts = [{ path = "crates/pneuma-state/src/fold.rs", sha256 = "ee4724d4faf04a1be479d6255b75e65b5849c043a915af66125b558c91d04b88" }, { path = "crates/pneuma-state/tests/vectors.rs", sha256 = "d25d67015f3d16d0dceb190308152ed3aeec28fb371953b58aa7974d384ff5ac" }, { path = "docs/contracts/state.md", section = "2. The fold", sha256 = "d06ddee8d2516e97046265cc154c546dfe36ef8e6ba4c2dcd07e0fd108480ef0" }]
checks = [{ command = "python3 -B tools/make_state_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-state", by = "local" }, { command = "cargo test --locked --release -p pneuma-state", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "no-network" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-06-01-mutants"
says = "The hand mutants fail, zero unexplained mutants, and CI is green."
artifacts = [{ path = "tools/hand_mutants.toml", sha256 = "839a6e0ee78eea593cd6fb0527cddc99f72512515007ef99a04335ed849d1eb4" }, { path = "docs/contracts/state.md", section = "cargo-mutants", sha256 = "9bf2258456e2360724f718050460e2280c8632d0a6aecfb6da162030b7147df3" }]
checks = [{ command = "python3 -B tools/hand_mutants.py state:", by = "local" }, { command = "cargo mutants -p pneuma-state", by = "local" }]
captured = []
```
