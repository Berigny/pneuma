# Ticket records: planning pneuma with pneuma's own logic

The epics are planned in Hence SPL ([INITIATION.md](INITIATION.md)). This file defines a second reading of the same plans, done by pneuma's own rule engine and subject walk. The goal is that the project plans itself with the logic it ships. If pneuma's engine and Hence disagree on a plan, or a ticket's evidence no longer supports its closure, the check says so.

The tool is [`development/tools/plan_walk.py`](tools/plan_walk.py). It runs on the Python reference engine (`tools/ref/reason.py`, [reason contract](../docs/contracts/reason.md)). Hence remains the plan's authority: this is a second engine, not a replacement.

```sh
python3 -I development/tools/plan_walk.py development/epics/*/*.spl
python3 -I development/tools/plan_walk.py --at HEAD --pin development/epics/epic-41-external-ontologies/tickets/E41-T03-*.md
python3 -I development/tools/plan_walk.py --offline --strict development/epics/*/*.spl   # no GitHub lookups
```

## 1. Plans as rule sets

Each plan is translated into a `pneuma-reason/0` rule set and run.

A sibling repository can keep plans under `spikes/spike-NN-*/` and name its
tickets `SNN-TNN`. Run the checker from that repository with `--root .`.
The checker reads artifacts, Git history and the CI remote from the selected
repository, while using the rule engine in the Pneuma checkout. Spike
records use context `spike-NN` and handoff facts `spike-NN-handoff-accepted`.

| SPL | pneuma |
|---|---|
| `(given x)`, also inside a `(claims ...)` block | a checked fact |
| `(normally r body x)` | a default rule |
| `(always r body x)` | a fixed rule |
| `(normally r body (not x))`, `(except r body (not x))` | an overturn condition on each default rule concluding `x` that does not outrank it |
| `(prefer a b)` | `b` is not overturned by `a` when `b` outranks it, and `a` overturns `b` when `a` is the negative rule |

A negative default that nothing positive answers, such as a plan's `r-pending-FACT`, needs no counterpart. pneuma never takes absence as falsity, so the fact does not hold until it is recorded. Labels longer than pneuma's 64-character limit, which Hence writes for its propagation rules, get a stable id from their hash.

**Agreement.** The positive literals Hence concludes (`+d` in `hence query trace`) must be exactly the facts and held atoms of the pneuma run. Hence's negative conclusions are the closed-world defaults pneuma does without, and they are not compared. On 2026-12-12 all 38 plans agreed.

## 2. Tickets as subject walks

A ticket may end with one record block: a fenced code block tagged `record` that holds TOML. The block is the ticket's record, a trace in the sense of the [subject walk contract](../docs/contracts/subject-walk.md). Its subject is the plan task, and its claims are what the ticket says it delivered.

```record
trace = "ticket-walk/0"
subject = "task:mapping-traversal"
context = "epic-41"
goal = "Mapping traversal gives support only where direction and review allow."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-41-02"
says = "No vector gives a claim more support than its mapping allows."
artifacts = [{ path = "tools/ref/ontology.py", sha256 = "..." },
             { path = "docs/contracts/ontology.md", section = "3.2 Traversal", sha256 = "..." }]
checks = [{ command = "python3 tools/check_vectors.py", by = "local" }]
captured = [{ run = "48923717666", job = "vectors" }]
```

- **`commit`** makes the record a snapshot: its pins are read from that commit. Without one, they are read from the working tree.
- **`section`** pins one Markdown section: from the heading with that exact text to the next heading of the same or a higher level, outside fenced code. The heading must occur once in the file. An edit elsewhere in the file does not touch the pin.
- **`checks`** are what was run by hand. They are recorded and support nothing.
- **`captured`** cites CI runs by id and by job key from `.github/workflows/ci.yml`. A citation may also name a test the job ran, `{ run = "...", job = "rust", test = "pneuma-scan::workflows::j45_each_tool_s_tests_run_in_their_job" }`, and may pin the job's report by its sha256, `report = "..."` (section 3, "Cited tests").
  A citation of the mutants workflow names it, `{ run = "48988262609", workflow = "mutants", job = "mutants" }`, with `job` either `mutants` or `hand-mutants` (section 3, "Mutants captures"). A citation without `workflow` means `ci.yml`.

The walk's positions, read for a ticket:

| Position | For a ticket |
|---|---|
| 0 Origin | The plan task and the request it came from: `subject`, `context` and `goal` |
| O (constraint) | The plan's requirement that the task be ready: its dependencies completed, read from the pneuma run of the plan (`ready-TASK` or `completed-TASK`) |
| X (adaptation) | The default that work proceeds, overturned when the plan propagates `upstream-blocked-TASK` |
| 1 Distinction | The claims: what the ticket asserts, one `[[claim]]` each |
| 2 Relation | Each claim's artifacts and checks |
| O (constraint) | Checked premises: plain code reads each pinned artifact and compares its hash |
| X (adaptation) | Each claim's default, with its overturn conditions evaluated |
| 3 Manifestation | The claim statuses and the ticket's status |

A ticket that changes how pneuma itself works, such as a decision, may continue on the transformative path: 4 to 7, each pair separated by O and X.

## 3. Rules and statuses

For each record, plain code asserts the following checked facts:

- `artifacts_pinned(c)` when every artifact of claim `c` has a hash;
- `artifacts_match(c)`, `artifact_changed(c)` or `artifact_missing(c)`, at the record's commit or from the working tree;
- `check_captured(c)` when the artifacts match and GitHub's record confirms every cited run (below);
- `claim_disputed(c)` when the claim has a `disputed` field.

It also asserts `plan_ready` and `upstream_blocked` from the plan run. The engine runs one fixed and one default rule:

- **fixed** `established(c)` ← `artifacts_match(c)`, `check_captured(c)`, `plan_ready`
- **default** `warranted(c)` ← `artifacts_pinned(c)`, `plan_ready`, overturned by `artifact-changed`, `artifact-missing`, `claim-disputed` and `upstream-blocked`

Each claim takes the subject walk's statuses:

| Status | When |
|---|---|
| strictly established | `established(c)` holds |
| defeasibly warranted | `warranted(c)` holds |
| defeated | the default was overturned; the condition is named |
| unknown | no pinned support |

**Each claim says what would change it.** Its line names, from the record's rule set, the missing conditions of the rule that would raise it and the overturn conditions that would lower it: an unknown claim, the default rule's body atoms that do not hold, with any unpinned artifacts; a warranted claim, the fixed rule's missing atoms and the overturn conditions that target the default rule; a defeated claim, the condition that holds and what would lift it; an established claim, the fixed rule's atoms whose loss would reopen it. A new atom or overturn condition shows without a change to the checker, and `--emit` carries the same text.

The ticket takes the weakest of its claims' statuses. It agrees with the plan when Hence's `completed-TASK` holds exactly when the ticket is strictly established or defeasibly warranted. Otherwise:

- `revisit` means the plan says completed but the record no longer supports it;
- `unrecorded` means the record holds but the plan has not recorded completion.

Both are notices. With `--strict`, they are failures.

**Checks are inferred.** A `checks` entry run by an agent or typed into the ticket is a report a model can write. Under the [decision of 2026-12-12](../docs/decisions.md), "Outside tools' reports: captured runs only", it supports nothing.

**Captured runs.** A run counts only through GitHub's own record of it, which no model can write. For each `captured` entry, plain code reads the run and its jobs through the `gh` client and checks four things:
- the run's head commit is the record's commit;
- it is the `ci.yml` workflow;
- the job key exists in that workflow at that commit;
- the job with that key's name concluded `success`.

Only when every citation holds, and the artifacts match, is `check_captured(c)` asserted. A typed report, a run on another commit, a failed or missing job, or an unknown key is refused and reported, and under `--strict` the refusal fails the check. With `--offline`, or without network, nothing is verified, captured claims stay defeasibly warranted, and the output says so. A citation without a test keeps the job as its unit: citing a job claims it runs the claim's checks, which a reviewer confirms.

**Cited tests.** A passing job does not show that a given test ran in it. Each CI job that runs tests keeps a report of them as a run artifact, `test-report-<job>` ([CI contract](../docs/contracts/ci.md), section 12): the job key, `rustc -V`, the sha256 of the vector files, and each test with its result, read from libtest's and unittest's own output. A Rust test's id is `package::target::name`, the target `lib` for a library's unit tests, `doc` for its doc tests, else the test binary's name; a Python test's id is its full dotted name, such as `test_plan_walk.TestCaptures.test_offline_verifies_no_test`. When a citation names a test, plain code goes on, after the four checks above, to:

- find the run's one artifact named for the job, through `gh`, as it reads the run;
- download it and compare its bytes with the sha256 GitHub's record gives the artifact;
- read `test-report.json` from it, and, when the citation pins `report`, compare the file's sha256 with that pin;
- check that the report is `pneuma-test-report/0`, of the cited job and of the cited run;
- find the test by its id, and require that every run of it that was not skipped passed, and that one did: a test the debug build ignores and the release build passes holds.

A citation that holds strictly establishes the claim, as a job's citation does. A missing artifact, bytes unlike GitHub's sha256, a report of another job or run, a report pin that differs, a missing test, a test that failed, errored or never ran: each is refused, with a note saying which, and the claim is defeasibly warranted at best. A report that has expired is not refused, since every report expires when the repository's retention ends, 90 days for this repository: its claim is defeasibly warranted, with a note that nothing was verified, and `--strict` does not fail on it. With `--offline`, nothing is fetched and the note says the capture was not verified. The report's `commit` is not compared with the record's, since a pull request's run records its merge commit; the run's head commit is, as above.

**Mutants captures.** A citation with `workflow = "mutants"` cites `.github/workflows/mutants.yml` ([CI contract](../docs/contracts/ci.md), section 4), which runs on a pull request and when started by hand, never on main's push. Any other `workflow` than `ci` or `mutants` is refused with a note. Its `job` is `mutants`, the eight shards of cargo-mutants, or `hand-mutants`, the hand list; it names no test and no report. Plain code checks, through `gh`:

- the claim pins `.cargo/mutants.toml` among its artifacts when it cites `mutants`, and `tools/hand_mutants.toml` when it cites `hand-mutants`, so a changed exclusion or hand list overturns the claim through its pin;
- the run is the `mutants.yml` workflow, and its event gives its scope: a `pull_request` run covers only the lines the pull request changed, a `workflow_dispatch` run the whole workspace, and the hand list every hand mutant; any other event is refused;
- the run's head commit is the record's commit, or an ancestor of it whose bytes for every artifact of the claim equal their pins. A pull request's run is at its branch head, not at the merge commit where the record is pinned, so only content ties the two. Any other commit is refused, and the note names the artifact that differs;
- for `mutants`, each of the jobs `cargo-mutants, shard <k> of 8`, k from 0 to 7, concluded `success`, the name read from the workflow at the run's commit; for `hand-mutants`, the job `the hand list` did. A shard that failed, was skipped or cancelled, or is missing is refused;
- for `mutants`, each shard's report, the artifact `mutants-shard-<k>`, is read as a test report is above, and the mutants its `outcomes.json` gives as caught, unviable, missed and timed out are counted in each file of the claim. A green shard can be vacuous, since a shard with no mutants passes, so a run whose reports show no mutant tested in the claim's files is refused, as is one that shows a mutant missed or timed out there. A missing report is refused; an expired one leaves the claim defeasibly warranted, with a note, as above.

Each mutants citation prints a `scope:` line beside its claim, with the run's scope and the counts in the claim's files, so a reader never takes a pull request's changed lines for the whole workspace. With `--offline`, the line says the scope was not read.

**Snapshots.** `--at REV --pin` takes a snapshot when a ticket closes. It writes REV's commit into the record and the hashes of the artifacts as they were there. The record's **as-of** status is read at that commit and compared with the plan. Its status **now** is read from the working tree; when it differs, it is a notice naming the claim and the changed artifact or section, never a failure. The snapshot keeps its statuses. To revisit a claim, re-run its checks, cite the new CI run and pin again at the new commit, which derives a new snapshot.

## 4. Grades

Each recorded ticket is also graded toward the full score, as [INITIATION.md](INITIATION.md), "Aim for the full score", describes. `plan_walk.py` counts the items of each factor from the record, git, the plans and GitHub's record, and derives the levels, the grade and the score with the reference grade functions (`tools/ref/grades.py`), so the bands and the lowest-level rule are design section 5's own. Intact is read as of the record's commit; links and uptake are read from the plans and tickets now. A grade is printed under the ticket's status and written by `--emit` under `grades`. It is never written in a ticket and never fails `--strict`.
