# E02-T02 · F1.1b Random and hash vectors for the rule engine

## Summary

**Role** engineer. **Target** `spikes/vectors/reason/random.json` and `hash.json`, written by `tools/make_reason_vectors.py`. **Depends on** [E02-T01](E02-T01-reason-contract.md).

## Tasks

1. Write 2,000 seeded small rule sets (up to 6 predicates, 8 rules, 3 overturn conditions, acyclic outranking, 10 facts) with their held atoms, undecided records and traces.
2. Write the hash cases: shuffled TOML and parameter changes, in all three parameter forms.
3. Compare two generator runs, in two processes, byte for byte.

## Acceptance criteria

- [ ] RULE-02-03. 2,000 seeded random cases written, identical across two runs.
- [ ] RULE-02-05. One hash for shuffled TOML and another for any parameter change.
- [ ] RULE-02-01. `--check` passes and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_reason_vectors.py --check
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_reason.py
```

## Notes

Step F1.1b in [foundation-steps.json](../../../../docs/foundation-steps.json). The [reason crate contract](../../../../docs/contracts/reason.md), "Random sets" and "The hash", holds R1 and H1-H14.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `831ed6b` to `b7d0386`.
- reason.md records that `test_reason.py` runs the generator twice, in two processes with other `PYTHONHASHSEED` values, and compares every file byte for byte with the other run and with the committed file. `random.json` is about 15 MB.
- CI on GitHub Actions: run 47816222469 at `7da99aa` on origin/main, which holds F1, passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:random-and-hash-vectors"
context = "epic-02"
goal = "Seeded random rule sets and hash vectors are written reproducibly by the Python reference."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-02-03-random"
says = "2,000 seeded random cases written, identical across two runs."
artifacts = [{ path = "tools/make_reason_vectors.py", sha256 = "8bedd10e7019062a1533c2e78454a08911d1d26e0db7d78d0f5b8e32d7fb438e" }, { path = "tools/ref/tests/test_reason.py", sha256 = "53127dbb12f427f22ffc739432a6780b897246166b40a6902190c478a22f08a7" }]
checks = [{ command = "python3 -B tools/make_reason_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_reason.py", by = "local" }]
captured = [{ run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-02-05-hash"
says = "One hash for shuffled TOML and another for any parameter change."
artifacts = [{ path = "tools/ref/reason.py", sha256 = "4d267b99616dfb28fcc598da22aef2be4eb223bcb36b67542d89487f98f151db" }, { path = "docs/contracts/reason.md", section = "6. The hash", sha256 = "3b049b19b9863cb033eddb31c2dd4b821034e3a4887fa3a719ba7d45a9e59454" }]
checks = [{ command = "python3 -B tools/make_reason_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_reason.py", by = "local" }]
captured = [{ run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-02-01-ci-green"
says = "--check passes and CI is green."
artifacts = [{ path = "tools/make_reason_vectors.py", sha256 = "8bedd10e7019062a1533c2e78454a08911d1d26e0db7d78d0f5b8e32d7fb438e" }]
checks = [{ command = "python3 -B tools/make_reason_vectors.py --check", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "stable" }, { run = "47816222469", job = "macos" }, { run = "47816222469", job = "node" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "msrv" }, { run = "47816222469", job = "deny" }, { run = "47816222469", job = "purity" }, { run = "47816222469", job = "no-network" }, { run = "47816222469", job = "scan" }]
```
