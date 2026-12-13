# E40-T07 · Make the kind profiles versioned data

## Summary

**Role** engineer. **Target** the three kind profiles as versioned data files that the spike's run reads, in place of the Markdown of [finding 03](../findings/03-kind-profiles.md). **Depends on** [E40-T06](E40-T06-linked-replay.md).

## Tasks

1. Write each kind's profile (scope, eight node questions, O requirements, X defaults and exceptions, and the external terms it uses) as a versioned data file under the epic's `fixtures/`, with its version and hash.
2. Make `tools/spike_epic40_query.py` read the profiles from those files, and record each profile's id and hash in every snapshot it writes.
3. Pin any external term a profile uses, or state that none affects a conclusion, as the mapping register does.
4. Run the spike in CI's `vectors` job, so that this epic's claims can cite a CI capture.
5. Show that a changed profile is a new version: a snapshot replayed under the old profile gives its old result, and under the new one says which profile it used.

## Acceptance criteria

- [ ] RULE-40-02. Each kind's profile is versioned data that a run reads, and every snapshot names the profile id and hash it used.
- [ ] RULE-40-06. A snapshot replays under the profile version it recorded.
- [ ] RULE-40-06. CI's `vectors` job runs the spike, and it passes.

## Verification

From the repository root:

```sh
python3 -B tools/spike_epic40_query.py
python3 -I development/tools/plan_walk.py --strict development/epics/epic-40-*/*.spl
```

Then, after a CI run on GitHub passes, pin at its commit and cite it. `HENCE_AGENT=engineer hence task complete profile-data development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl --agent engineer`.

## Notes

[finding 06](../findings/06-handoff-readiness.md), "To close Epic 40", step 2: RULE-40-02 holds only in part while the profiles are Markdown. This does not wait for Epic 34; the spike's reference engine reads the data. The spike runs its checks and prints its results; it has no CI step yet, so this ticket adds one, and E40-T08 and E40-T09 cite it.

## Result

In progress, on 2026-12-13.

**Profiles as data.** Each kind's profile is a TOML file under [`fixtures/profiles/`](../fixtures/profiles/): `obligation-0.1.0.toml`, `software-0.1.0.toml` and `design-system-0.1.0.toml`. Each holds its id, version, symbolic kind address, scope, eight nodes with their question and O and X passes, its O requirements, X defaults and exceptions, its evidence, the statuses a run reads its result by, and the external terms it uses. `profiles.toml` beside them pins each file by the sha256 of its bytes and names the version each kind's new snapshots use.

**The run reads them.** `tools/spike_epic40_query.py` loads the index, refuses a file whose bytes differ from its pin (`profile-changed`), and checks each profile against the rule set: eight nodes 0 to 7, each with both passes; every rule an entry names is in `spikes/epic40-query.toml`; every status reads an atom the set derives, with the right arguments; every external term affects no conclusion, or is pinned to a module. It reads each kind's result through its profile's statuses. Every snapshot names the kind, id and sha256 of each of the three profiles, and the id and sha256 of the rule set. The eight snapshots give the same results as before.

**Replay under the recorded version.** Replay reads the snapshot's recorded profiles from the library of versions, and refuses a version whose bytes differ from the recorded sha256 (`altered-profile`), a version it lacks (`unavailable-profile`), a snapshot that names no profiles (`no-profile`) and a rule set with another hash (`altered-rules`). For task 5, the run makes a synthetic 0.2.0 of the design-system profile that reads stale guidance as `contradicts`. Snapshot B replays under the 0.1.0 it recorded to its old result, `review-needed`, and under 0.2.0 to `contradicts`, naming 0.2.0 and its hash. The same change made in place, under the old id, is refused. A test also writes 0.2.0 to disk in a temporary copy, makes it current, and shows a new snapshot naming 0.2.0 while B still replays to its old result.

**External terms.** No external term affects a conclusion, and the run checks it: no external id, or predicate named for its label, appears in the rule set's text, and no snapshot's facts name one. Each term keeps finding 03's register values and `source_checked = "no"`, since its ids and versions are still not checked against the sources.

**CI.** The `vectors` job has a new step, "The Epic 40 spike and its tests". It runs `tools/tests/test_spike_epic40_query.py` through the test report's prefix. One of the step's tests runs the spike's script, so E40-T08 and E40-T09 can cite the test's id from `test-report-vectors`. No CI run has been seen yet.

**Readings.** Where the sources are silent, the readings taken (also in [docs/decisions.md](../../../../docs/decisions.md), 2026-12-13, "Readings of the kind profiles as data"):

1. **The hash is of the file's bytes**, written `sha256:<hex>` and pinned in an index beside the files, as a module's `sha256` is of its bytes (ontology contract, section 2). A file cannot hold its own hash. `.gitattributes` keeps Git from converting the files' line endings.
2. **O requirements are finding 03's "Fixed" lines; X is its defaults and exceptions.** Each entry names the rules that realise it, and the run checks only that they exist. The rule set's kinds are unchanged, so `draft-satisfies` stays a default rule although finding 03 calls the draft case fixed. The design-system exception names no rule, since none realises it yet.
3. **A kind's result is read through its profile.** The first status whose atom holds for the snapshot names the result. If no status holds, the profile's `why_not` rule is explained. The output now gives each kind's status name, or null, in place of the software kind's true or false.
4. **Every snapshot names all three profiles**, even one with no input for a kind, as wrong-version has no pattern, since the run reads every kind for every snapshot. It also names the rule set's id and hash, which RULE-40-06 lists among the recorded versions.
5. **Which profile uses which term.** A term belongs to the profile whose nodes name its local predicate. `document-entity` belongs to both obligation and software. The register's `swo:0000002` (software entity) has no local predicate in the mapping table, so no profile uses it. The mapping table's `swo:is-version-of` has no register row, so its version and licence are recorded as `unrecorded`, reference only.
6. **The new version is made in the run and in tests, not committed.** The committed index holds only the versions in use. Committing a version is a new file and a new entry; the old file and entry stay so that old snapshots replay.
7. **The spike runs in CI as a test**, so that a claim can cite it by id: the report reads unittest's output, not the script's JSON (CI contract, reading 48).
8. **One wording fix.** The design-system node 5 question reads "What fixed requirement must the pattern communicate?". Finding 03 had a grammatical slip there, fixed in both places.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:profile-data"
context = "epic-40"
goal = "Each kind's profile is versioned data a run reads, named by id and hash in every snapshot, replayed under the version it recorded, and run in CI's vectors job."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-40-02"
says = "Each kind's profile is versioned data that a run reads, and every snapshot names the profile id and hash it used."
artifacts = [{ path = "development/epics/epic-40-shared-vocabularies/fixtures/profiles/profiles.toml" }, { path = "development/epics/epic-40-shared-vocabularies/fixtures/profiles/obligation-0.1.0.toml" }, { path = "development/epics/epic-40-shared-vocabularies/fixtures/profiles/software-0.1.0.toml" }, { path = "development/epics/epic-40-shared-vocabularies/fixtures/profiles/design-system-0.1.0.toml" }, { path = "tools/spike_epic40_query.py" }, { path = "tools/tests/test_spike_epic40_query.py" }]
checks = [{ command = "python3 -B tools/spike_epic40_query.py", by = "local" }, { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py -v", by = "local" }]
captured = []

[[claim]]
id = "rule-40-06-replay"
says = "A snapshot replays under the profile version it recorded, and under a new version says which profile it used."
artifacts = [{ path = "development/epics/epic-40-shared-vocabularies/fixtures/profiles/profiles.toml" }, { path = "development/epics/epic-40-shared-vocabularies/fixtures/profiles/design-system-0.1.0.toml" }, { path = "tools/spike_epic40_query.py" }, { path = "tools/tests/test_spike_epic40_query.py" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py -k replay -v", by = "local" }]
captured = []

[[claim]]
id = "rule-40-06-ci"
says = "CI's vectors job runs the spike, and it passes."
artifacts = [{ path = ".github/workflows/ci.yml" }, { path = "docs/contracts/ci.md", section = "12.2 Keeping a command's output" }, { path = "tools/tests/test_spike_epic40_query.py" }]
checks = [{ command = "python3 -I tools/check_workflow.py", by = "local" }, { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py -k test_ci_s_vectors_job -v", by = "local" }]
captured = []
```
