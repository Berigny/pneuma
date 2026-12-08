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
