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

In progress, on 2026-12-14. Built `spikes/similarity/`, outside the workspace: `compare.py`, a harness that fetches each candidate's files and records their size, sha256 and repository commit (design 12, item 3 pins no hash), builds an index of 50,000 synthetic entries through the model with ONNX Runtime, times the build and 200 queries, lists each query's first 5 at a floor of 0 in whole hundredths rounded down from the 32-bit cosine, ties by entry id, and compares two runs made in two processes; `models.toml`, naming multilingual-e5-small and paraphrase-multilingual-MiniLM-L12-v2 as the design does; `requirements.txt`, the runtime pinned by version; and `test_compare.py`, 16 tests with a stub model and local files, two of which need numpy and run only on the runner. The manual `similarity-models` workflow, `.github/workflows/similarity-models.yml`, runs only when started by hand, installs the runtime from downloaded wheels whose sha256 it prints, runs the harness's tests, fetches, runs each model twice and keeps the results as an artefact; `ci.yml` is unchanged, and `tools/check_workflow.py`'s reader reads the new workflow (J18). The spike note is `docs/spikes/similarity-models.md` and the entry in `docs/decisions.md` is "The similarity model comparison", both with the measurements pending the job's first run and the floor and the 0.01 step open. No model file was fetched and no package installed on a developer's machine; the workflow has not run yet. No crate, `Cargo.toml` or `Cargo.lock` changed.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:model-comparison-spike"
context = "epic-09"
goal = "Compare the two candidate similarity models of design 12, item 3, on synthetic text outside CI and the workspace: build time, query time at 50,000 entries, added size and identical lists across two runs on one machine, recorded with the floor and the 0.01 step left open."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-07-measured"
says = "For each model, build time, query time at 50,000 entries, added size and identical lists across two runs on one machine are recorded in the spike note and docs/decisions.md."
artifacts = [{ path = "docs/spikes/similarity-models.md", section = "Results" }, { path = "docs/decisions.md", section = "The similarity model comparison" }, { path = "spikes/similarity/compare.py" }, { path = ".github/workflows/similarity-models.yml" }]
checks = [{ command = "python3 -I -m unittest discover -s spikes/similarity -p 'test_*.py' -v", by = "local" }]
captured = []

[[claim]]
id = "rule-09-07-unfetched"
says = "If the models' files cannot be fetched, the note says so, and foundation 11's row stands."
artifacts = [{ path = "docs/spikes/similarity-models.md", section = "If the files cannot be fetched" }, { path = "spikes/similarity/compare.py" }]
checks = [{ command = "python3 -I -m unittest discover -s spikes/similarity -p 'test_*.py' -v", by = "local" }]
captured = []

[[claim]]
id = "rule-09-07-outside"
says = "The spike stays outside CI and the workspace, and the floor and the 0.01 step stay open."
artifacts = [{ path = ".github/workflows/similarity-models.yml" }, { path = "docs/spikes/similarity-models.md", section = "What stays open" }, { path = "docs/decisions.md", section = "The similarity model comparison" }]
checks = [{ command = "git diff --stat c6277dd -- crates Cargo.toml Cargo.lock", by = "local" }, { command = "python3 -I tools/check_workflow.py", by = "local" }]
captured = []

[[claim]]
id = "rule-09-01-green"
says = "CI stays green, and the spike touches no workspace crate."
artifacts = []
checks = [{ command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }, { command = "git diff --stat c6277dd -- crates Cargo.toml Cargo.lock", by = "local" }]
captured = []
```
