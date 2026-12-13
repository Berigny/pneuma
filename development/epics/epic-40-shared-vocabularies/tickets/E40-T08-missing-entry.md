# E40-T08 · Record snapshot D's missing entry

## Summary

**Role** engineer. **Target** a scoped missing entry for the design-system result of snapshot D in the spike and its expected output. **Depends on** [E40-T06](E40-T06-linked-replay.md).

## Tasks

1. Where snapshot D gives no design-system conclusion, record a missing entry naming the declared inventory and the read sequence it was checked at, as RULE-40-04 asks.
2. Keep the conclusion's status unknown: the missing entry is scoped to that inventory and sequence and never becomes a negative fact.
3. Add the case to the spike's checks: the entry is present, scoped, and gone once a later snapshot supplies the pattern's checked state.

## Acceptance criteria

- [x] RULE-40-04. Snapshot D records a missing entry naming the declared inventory and read sequence, and its status stays unknown.
- [x] RULE-40-04. A later snapshot with the pattern's checked state drops the entry and gives the result.

## Verification

From the repository root:

```sh
python3 -B tools/spike_epic40_query.py
python3 -I development/tools/plan_walk.py --strict development/epics/epic-40-*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete missing-entry development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl --agent engineer`.

## Notes

[finding 06](../findings/06-handoff-readiness.md), "To close Epic 40", step 3. Absence is never falsity (design 4 and the subject walk contract's statuses): the entry says what was looked at, not that the pattern lacks a state.

Cite CI's `vectors` job, which runs the spike once [E40-T07](E40-T07-profile-data.md) adds it.

## Result

Done on 2026-12-14.

**The declared inventory.** Each snapshot of `tools/spike_epic40_query.py` now carries a declaration beside its inventory facts: the inventory's id (`inventory:epic40/<snapshot>`), the inventory facts it covers, in the fixture's read order, and the read seq it was read at. The bundle pins the declaration by its digest (`declared_sha256`), as it pins the inventory, so a declaration changed in place is `altered-input` before any run.

**The missing entry.** A declared inventory fact that the read did not find for the snapshot gives a scoped missing entry, in the shape of the ontology contract, section 4.2: the focus, the path, the kind whose result rests on it, the declared inventory, by id and by the sha256 of its facts, and the read seq. Snapshot D declares the design-system pattern and its read found none, so it records one entry: focus `D`, path `snapshot_pattern`, kind `design-system`, inventory `inventory:epic40/D`, read seq `4`. No other snapshot records one.

**Its status stays unknown.** The entries are read from the bundle beside the run and never given to it. D's design-system result stays null, no design-system atom holds for D, and the same snapshot with nothing declared gives the same derivation and statuses. The rule set has no predicate through which an entry could be read.

**A later snapshot.** `D-later` is a new snapshot of D's case, read at seq `9`, that names D as its prior by name, read seq and the digest of D's bundle. It carries the checked state of the pattern the fixture names for D, `ui:upload-field/4.1.0` with its optional guidance. It records no missing entry and gives the design-system result `review-needed`, the same finding as B. Replayed afterwards, D still gives its entry and its unknown result. The fixture has a matching section and row.

**Checks.** The spike checks each case when it runs and prints them under `revisit`. Four new tests in `tools/tests/test_spike_epic40_query.py`, class `MissingEntries`, cover the two criteria. CI's `vectors` job already runs them. No profile file changed, so the profile pins are as they were.

**Readings.** Where the sources are silent:

1. **The read sequence is a read seq**, the log sequence at which the inventory was read, as in the ontology contract's missing entry. It is not the fixture's read order (requirement, API release, pattern version, then evidence), which orders what the inventory declares. The spike's seqs are synthetic decimal strings, 1 to 9 in snapshot order.
2. **A missing entry needs a declaration.** An entry is recorded only for an inventory fact that the snapshot's inventory declares and its read did not find. The four software controls have no pattern and declare none, so they record no entry. A null result alone is not a missing entry: snapshot A has its pattern, and its null design-system result comes from the baseline revision, so it records none.
3. **Unknown is the null result** (subject walk contract, section 3, item 5: insufficient support on either side). The design-system profile's own status named `unknown` reads `design_system_unknown`, a default that holds when a pattern is present without its guidance. It does not hold for D either, since D's facts are unchanged and hold no pattern. The fixture's pattern for D is the one the later read finds.
4. **The later snapshot is a new snapshot with a new name**, since the subject walk contract revisits an earlier claim by deriving a new snapshot and keeps the prior's statuses as of its sequence. The rule set's snapshot enum gains `D-later`. No rule changes, so no hand mutant is added. The set's id stays `pneuma-rules-epic40-query/0` and its sha256 changes; every snapshot records the sha256 at run time, and no saved bundle is committed, so nothing replays to `altered-rules`.
5. **An entry also names its kind and the inventory's sha256.** The kind ties the entry to the result it leaves unknown. The sha256 scopes it to the exact facts read. Neither changes what the ontology contract says an entry is, so no contract changes.

**Closed on 2026-12-14.** Merged in `28d1e30` from [pull request #9](https://github.com/Berigny/pneuma/pull/9); CI run 49167723518 passed 10 of 10 jobs there. The record is pinned at that commit, and each claim cites the `MissingEntries` tests and the spike's run test from the `vectors` job's report, with the report's sha256 pinned; `plan_walk.py --strict` found each passed. The pull request's `mutants` workflow, run 49162557735 at `8befbd0`, passed.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:missing-entry"
context = "epic-40"
goal = "Snapshot D's missing design-system result is a scoped missing entry, and its status stays unknown."
commit = "28d1e3051dfeac8a323099a8cfb43d072e4de595"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-04"
says = "Snapshot D records a scoped missing entry and its status stays unknown."
artifacts = [{ path = "docs/contracts/subject-walk.md", sha256 = "254375c0f7a7b17d689aa2ffe5ae5acb389d0dc8c74202c7a4196cd2cbb43a8e" }, { path = "tools/spike_epic40_query.py", sha256 = "dfad15688c045d409363fa56b7dde6461735b57f0ba3784c4d5bf0cbf1ebc04f" }, { path = "tools/tests/test_spike_epic40_query.py", sha256 = "2642deade22fe1f1f6a7e4041b8f993bd5c2bad4387cc4785b4c75dc86bbfb26" }]
checks = [{ command = "python3 -B tools/spike_epic40_query.py", by = "local" }, { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py -k MissingEntries -v", by = "local" }]
captured = [{ run = "49167723518", job = "vectors", test = "tests.test_spike_epic40_query.MissingEntries.test_snapshot_d_records_a_scoped_missing_entry_and_its_status_stays_unknown", report = "99734fe1dce2bca4e98895e11666b1323e2454da2981d665b236b5c9d4d6dc29" },
            { run = "49167723518", job = "vectors", test = "tests.test_spike_epic40_query.MissingEntries.test_a_missing_entry_is_scoped_to_its_declared_inventory", report = "99734fe1dce2bca4e98895e11666b1323e2454da2981d665b236b5c9d4d6dc29" },
            { run = "49167723518", job = "vectors", test = "tests.test_spike_epic40_query.MissingEntries.test_a_missing_entry_never_becomes_a_fact", report = "99734fe1dce2bca4e98895e11666b1323e2454da2981d665b236b5c9d4d6dc29" }]

[[claim]]
id = "rule-40-04-later"
says = "A later snapshot with the pattern's checked state drops the entry and gives the result."
artifacts = [{ path = "tools/spike_epic40_query.py", sha256 = "dfad15688c045d409363fa56b7dde6461735b57f0ba3784c4d5bf0cbf1ebc04f" }, { path = "tools/tests/test_spike_epic40_query.py", sha256 = "2642deade22fe1f1f6a7e4041b8f993bd5c2bad4387cc4785b4c75dc86bbfb26" }, { path = "spikes/epic40-query.toml", sha256 = "0ab3d4757bc9ba20956daa0bbfbb071b1df77694643dc52fb65c0c33ebc37ee8" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py -k later -v", by = "local" }]
captured = [{ run = "49167723518", job = "vectors", test = "tests.test_spike_epic40_query.MissingEntries.test_a_later_snapshot_with_the_pattern_s_checked_state_drops_the_entry_and_gives_the_result", report = "99734fe1dce2bca4e98895e11666b1323e2454da2981d665b236b5c9d4d6dc29" },
            { run = "49167723518", job = "vectors", test = "tests.test_spike_epic40_query.Run.test_the_spike_runs_and_passes", report = "99734fe1dce2bca4e98895e11666b1323e2454da2981d665b236b5c9d4d6dc29" }]
```
