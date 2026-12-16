# E02-T06 · F1.5 Draft six rule sets and gate A

## Summary

**Role** engineer. **Target** `rules/place.toml`, `evidence.toml`, `standing.toml`, `recall.toml`, `links.toml` and `decay.toml`, their hand-written fact fixtures, `pneuma-scan rules` and the gate A note in `docs/decisions.md`. **Depends on** [E02-T05](E02-T05-random-cross-check.md).

## Tasks

1. Draft the six sets, ids `pneuma-rules-<name>/0`, with hand-written fact fixtures for the P, V, W, L and N cases.
2. Take each set through the checker, the removal of every rule, overturn condition, outranking pair and conflict, and a shuffle of its cases.
3. Add the `rules` check to `pneuma-scan`.
4. Record gate A in `docs/decisions.md`. If a decision needs recursion inside a run or a status set by plain code, write the amendment to design 9 for the owner instead.

## Acceptance criteria

- [ ] RULE-02-08. Each set passes the checker, removal and shuffle.
- [ ] RULE-02-08. Gate A recorded: no first-slice decision needs recursion inside a run or a status set by plain code, or the amendment to design 9 is written for the owner.
- [ ] RULE-02-01. Zero unexplained mutants in `pneuma-scan`'s new check, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-rules --test shipped
cargo run --locked -p pneuma-scan -- rules
python3 -B tools/hand_mutants.py
```

## Notes

Step F1.5 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [reason crate contract](../../../../docs/contracts/reason.md#9-the-rule-sets), section 9, describes the sets, and [foundation 7.2](../../../../docs/foundation.md#72-gates) gives gate A.

Questions 3, 15 and 19, and readings 1 and 6 of question 5, took their defaults at this step ([decisions](../../../../docs/decisions.md#defaults-taken-1)).

## Result

**Done** on 2026-12-06 and pushed; gate A rechecked through 2026-12-07.

- Commits `380fc21`, `db67c08` and `0b5ac5d`, with the defaults in `3ac7c90` to `00ec525`.
- reason.md records `shipped.rs` taking the six sets through the checker, 140 hand-written cases, the removal of each of their 71 parts and every order; the reference engine agreed on every case and removal.
- Gate A was recorded in `0b5ac5d` and rechecked after five audits: `8d08b5b`, `17acde2`, `9d91b6d`, `a797927` and `2eb0ba7`. At the fifth, 52 hand mutants of the sets' text are killed ([finding 01](../findings/01-gate-a-holds.md)).
- scan.md records cargo-mutants over the lines F1.5 changes in `pneuma-scan`: 20 mutants, none missed.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F1, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:draft-rule-sets-and-gate-a"
context = "epic-02"
goal = "The six draft rule sets pass the checker, removal and shuffle, and gate A is recorded."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-02-08-sets"
says = "Each set passes the checker, removal and shuffle."
artifacts = [{ path = "rules/place.toml", sha256 = "e25326d77c5ddb9da9d84e0563ff90370e59320b84763f45e1a67af7a22a52ba" }, { path = "rules/evidence.toml", sha256 = "33f13bd10c4476fe5e7a550bf7d77b46558d3e00abf5a1f0f4b85cba0e6d73bf" }, { path = "rules/standing.toml", sha256 = "007f3791b1f7a4b7573c3e7cfe83fbb4b200968264689c79e0f598ba1861b108" }, { path = "rules/recall.toml", sha256 = "e0b07605589ed71403df3cb83d10b9b17c85e67a997b06ea0c238aeb997e641f" }, { path = "rules/links.toml", sha256 = "761136e4914a994760efed9b21a98568ca2ff33baebce87832058afc51593426" }, { path = "rules/decay.toml", sha256 = "bff2be9090f441cdef6cc24fe20309d1df70406bfc344a22717930e09a2cbe16" }, { path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "4f81e46959e0bbc637a191094f89ae66c9bea165e166293f52eb50276a28172e" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test shipped", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- rules", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-08-gate-a"
says = "Gate A recorded: no first-slice decision needs recursion inside a run or a status set by plain code, or the amendment to design 9 is written for the owner."
artifacts = [{ path = "docs/decisions.md", section = "Gate A", sha256 = "c154cdcb3ccdecddfe0ef7a7a1417679de7739434280f6f8193de219493a4395" }, { path = "docs/contracts/reason.md", section = "9.4 Gate A", sha256 = "57a9bed9f039a3913964330adabce5b7838cb92964256e865df61ed1b8a76163" }]
checks = [{ command = "cargo test --locked -p pneuma-rules --test shipped", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-01-mutants"
says = "Zero unexplained mutants in pneuma-scan's new check, and CI is green."
artifacts = [{ path = "docs/contracts/scan.md", section = "cargo-mutants", sha256 = "3d297fbde9c54f6b3b8c4eb114a87d22359fc95ce6dccc73315f39c6f349c08a" }]
checks = [{ command = "python3 -B tools/hand_mutants.py", by = "local" }]
captured = []
```
