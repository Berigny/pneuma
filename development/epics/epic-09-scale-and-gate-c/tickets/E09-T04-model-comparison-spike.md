# E09-T04 · F6.4 Similarity model comparison spike

## Summary

**Role** engineer. **Target** `spikes/similarity/`, outside the workspace, with its manual `similarity-models` job, a spike note under `docs/spikes/` and an entry in `docs/decisions.md`. **Depends on** [E09-T01](E09-T01-similar-test-model.md).

## Tasks

1. Set up `spikes/similarity/` outside the workspace, with its own manual `similarity-models` job that never blocks.
2. Run the two candidate models of design 12 item 3 on synthetic text only.
3. For each model, measure build time, query time at 50,000 entries and added size, and check that two runs on one machine give identical lists.
4. Write the spike note and an entry in `docs/decisions.md`. Leave the floor and the 0.01 step open.
5. If the models' files cannot be fetched, say so in the note; foundation 11's row then stands.

## Acceptance criteria

- [ ] RULE-09-07. For each model, build time, query time at 50,000 entries, added size and identical lists across two runs on one machine are recorded in the spike note and docs/decisions.md.
- [ ] RULE-09-07. If the models' files cannot be fetched, the note says so, and foundation 11's row stands.
- [ ] RULE-09-07. The spike stays outside CI and the workspace, and the floor and the 0.01 step stay open.
- [ ] RULE-09-01. CI stays green, and the spike touches no workspace crate.

## Verification

From the repository root, at the revision under check:

```sh
cargo run --locked -p pneuma-scan -- leak
git diff --stat "$BASE" -- crates Cargo.toml Cargo.lock
```

`BASE` is the revision before the spike, and the diff is empty. The leak scan reads the spike note too; AGENTS.md allows no model names in docs, so the note names the models only as design 12 item 3 does. The `similarity-models` job runs by hand on GitHub Actions.

## Notes

Step F6.4 in [foundation-steps.json](../../../../docs/foundation-steps.json). Design 12 item 3 ([design](../../../../docs/design.md#still-to-decide)), and the row on the real similarity model in [foundation 11](../../../../docs/foundation.md#11-deferred).

F6.4 needs only F6.1, so it waits for [E09-T01](E09-T01-similar-test-model.md) inside this plan.

The choice on real text, with Mac timings, is [E21-T01](../../epic-21-model-and-quote-limits/tickets/E21-T01-model-comparison.md)'s, and needs the owner's approval of the test text.

## Result

Pending. Ticket verification not run.
