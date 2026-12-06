# CI: contract

This contract fixes the CI checks that foundation step F0.5 adds and that belong to no crate: the `no-network` job, which runs the release tests inside one network namespace with no network after a step named `canary` shows that nothing can connect; the workflow test, which keeps that order in `.github/workflows/ci.yml`; the `mutants` workflow, which runs cargo-mutants every night, on demand and over a pull request's changes; and the hand-mutant runner with its list. It implements the Linux half of design section 10's MVP check (f), "No network connections", and foundation sections 2.5 and 4.5 as planned there and in section 7.1's F0.5 row. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 1 ("no network use") and 10 (MVP check (f)); foundation sections 2.5 (cargo-mutants and the hand list), 4.5 (the `no-network` and `mutants` jobs), 4.6 (`tools/hand_mutants.py` and its list), 7.1 (F0.5) and 12 (question 22, the mutation policy); `docs/decisions.md`, "Defaults taken" (the mutation policy); `docs/spikes/codes-and-walks.md`, section 9.2 and reading 8, which leaves to this step how the nightly job counts a timeout; [scan.md](scan.md), reading 40, on Cargo run by a test in a job with no network. Ayva `deploy/ubuntu/appdeploy/tests/mutate_sealed_drop.py:26-40` for the hand list's shape: each entry names one change, the exact text to replace, which must occur once, its replacement, and the test that must then fail, and a surviving mutant fails the run. No Ayva code is copied. CER is not used here.

**Files.**

| Path | What it holds |
|---|---|
| `.github/workflows/ci.yml`, job `no-network` | The job (section 1). |
| `tools/offline.sh` | The namespace: `open`, `enter` and `close` (section 1.2). |
| `tools/canary.py` | The canary (section 2). |
| `tools/check_workflow.py` | The workflow test's rules, and a reader of the YAML this repository writes (section 3). |
| `.github/workflows/mutants.yml` | The `mutants` and `hand-mutants` jobs (section 4). |
| `tools/hand_mutants.py` | The hand-mutant runner (section 5). |
| `tools/hand_mutants.toml` | The hand list (section 5.1). |
| `tools/tests/test_no_network.py` | The tests of sections 1 to 3. |
| `tools/tests/test_hand_mutants.py` | The tests of section 5. |

There is no generator, Python reference or vector folder: every case is a test of a tool, on the repository and on planted faults. Each case id names the Python tests whose names begin with `test_` and the id in lower case: J9 is `test_j9_the_canary_step_removed_fails`, and J26 checks that every id below has a test and every test an id. Run them as CI does, from the repository's root: `python3 -B -m unittest discover -s tools/tests -t tools`. Standard library only, Python 3.13 in CI.

## 1. The no-network job

### 1.1 Its steps

The job runs on every push and pull request, on `ubuntu-latest`:

1. checkout, the Rust toolchain, Python 3.13 and Node 22, which the codes round trip runs when it is there, as in the `rust` job;
2. `python3 -B -m unittest discover -s tools/tests -t tools -p test_no_network.py -v`: the workflow test and the tests of sections 1 and 2, so the job checks its own shape before it runs;
3. `cargo fetch --locked`, the one step that uses the network;
4. `bash tools/offline.sh open`, which makes one namespace with no network;
5. `canary`: `python3 -B tools/canary.py`, inside the namespace;
6. `cargo test --workspace --locked --offline --release`, inside the same namespace, with `CARGO_NET_OFFLINE=true`, so that Cargo run by a test, as `pneuma-scan`'s tests run it, stays offline too.

Steps 5 and 6 name `bash tools/offline.sh enter {0}` as their shell. GitHub writes each step's script to a file and runs that line with the file's path for `{0}`, so `offline.sh` runs the script inside the namespace that step 4 opened. A step that fails ends the job, so a canary that connects stops it before the tests run. The tests build inside the namespace as well, so nothing they compile can reach the network either.

### 1.2 The namespace

- **`open`** fails, exit 1, when `unshare` or `nsenter` is missing. It then makes a user namespace holding a network namespace, `unshare --user --map-current-user --net`, and where user namespaces are off, a network namespace through sudo, `sudo -n unshare --net`; when neither works it fails. A holder process, which only sleeps, keeps the namespace alive from step to step. The record, in `$RUNNER_TEMP/pneuma-offline`, holds the holder's process id, the way the namespace was made and the namespace's id as `/proc` names it (`net:[<inode>]`). `open` fails if the holder does not start within ten seconds, if its namespace cannot be read, or if it is the caller's own, and then leaves no record; it fails too if a namespace is already open.
- **`enter SCRIPT`** fails unless the holder still holds the recorded namespace, which is not the caller's own, so a holder that has gone cannot leave its process id to an unrelated process. It runs `bash --noprofile --norc -eo pipefail SCRIPT`, as GitHub runs a bash step, in the namespace, as the caller's own user: in a user namespace through `nsenter --preserve-credentials`; through sudo with `nsenter --setuid --setgid` of the caller, the environment kept and `PATH` and `HOME` passed. The script holds no capability the caller lacks, so file permissions hold inside as they do outside.
- **`close`** ends the holder and removes the record. The job does not call it: the runner ends a job's processes when the job ends.
- A new network namespace holds only its loopback interface, which stays down, so nothing sent inside it can leave, not even to the machine's own services.

### 1.3 Tests

- **J1.** `open` fails with `offline: unshare is missing` when `unshare` is not on the path, and with `offline: nsenter is missing` when only `nsenter` is not, leaving no record. `enter` with no namespace open fails, and an unknown command exits 2.
- **J2.** Where a namespace can be made: a step entered twice sees the same network namespace, not the caller's, as the caller's own user, with no capability for a caller that is not root; the canary passes there; a failing command and a failing pipeline fail the step; a second `open` fails; after `close`, `enter` fails.
- **J3.** Where a namespace can be made: `enter` fails when the holder has gone.

J2 and J3 are skipped, saying so, where no namespace can be made; the job's steps 4 to 6 run the same path on every push in any case.

## 2. The canary

### 2.1 What it tries

`tools/canary.py` makes a TCP connect to `1.1.1.1:443`, with a timeout of ten seconds, and a lookup of `example.com` through the system's resolver. It passes, exit 0, only when both fail with a network error:

- the connect with "network is unreachable" (`ENETUNREACH`) or "network is down" (`ENETDOWN`), which the kernel gives when no route leaves the machine;
- the lookup with "temporary failure in name resolution" (`EAI_AGAIN`), which the resolver gives when no name server answers.

It fails, exit 1, when either succeeds, and when either fails another way, since that would not show that the network is missing: a refused connection, where something answered; no route to the host, where a router answered; a timeout; a permission error; a lookup that says the name is unknown, where a name server answered. It prints a line for each attempt and a verdict line, naming the error's class and code. `--connect HOST:PORT` and `--lookup NAME` replace the defaults for tests; bad arguments exit 2. The job runs it with neither, which the workflow test checks.

### 2.2 Tests

- **J4.** A connect that fails with `ENETUNREACH` or `ENETDOWN` passes; one refused, with no route to the host, not permitted, timed out or with no error number fails, and so does one that connects.
- **J5.** A lookup that fails with `EAI_AGAIN` passes; one that fails with `EAI_NONAME`, `EAI_FAIL` or another error fails, and so does one that finds an address.
- **J6.** Run outside any namespace against a listening socket on `127.0.0.1` and the name `localhost`, the canary exits 1 and says that it connected and found the name: the job fails if the canary connects.
- **J7.** Bad arguments exit 2; the defaults are the public address and name above.

## 3. The workflow test

### 3.1 Its rules

`python3 tools/check_workflow.py [WORKFLOW]` reads `.github/workflows/ci.yml` by default and fails, exit 1, listing every problem with the file's path, unless each rule holds. A step is **in the namespace** when its `shell` is exactly `bash tools/offline.sh enter {0}`, which enters the one namespace the open step recorded, so "the same namespace" is a fact the test reads from the file.

| Rule | It requires |
|---|---|
| `rule_triggers` | The workflow runs on `push` and `pull_request`. |
| `rule_job` | A job `no-network` with a list of steps, on an `ubuntu-` runner, with no `if` and no `continue-on-error`. |
| `rule_fetch` | A step outside the namespace runs exactly `cargo fetch --locked`, before the namespace opens. |
| `rule_open` | Exactly one step runs exactly `bash tools/offline.sh open`, outside the namespace; no `env` of the workflow, the job or a step sets `PNEUMA_OFFLINE_DIR` or `PNEUMA_OFFLINE_MODE`. |
| `rule_canary` | Exactly one step is named `canary`. It runs exactly `python3 -B tools/canary.py`, in the namespace, after the namespace opens and before the first step that runs `cargo test`. |
| `rule_tests` | A step runs exactly `cargo test --workspace --locked --offline --release`, and every step that runs `cargo test` is in the namespace. |
| `rule_inside` | Every step after the namespace opens is in it. |
| `rule_before` | Before the namespace opens, no step runs Cargo but the fetch. |
| `rule_unconditional` | The fetch, the open, the canary and every step that runs `cargo test` carry no `if` and no `continue-on-error`, so none can be skipped or fail softly. |

`check(text, rules)` runs any subset of `RULES`, so the test can remove each rule (Ablation). Exit 2 is a usage error.

### 3.2 The reader

Python's standard library has no YAML reader, and a third-party one would be the tools' first dependency. `check_workflow.load` reads the YAML this repository writes: block mappings and sequences, including those that start on a dash's line; plain, single-quoted and double-quoted scalars on one line; literal block scalars, `|` and `|-`; and comments. Every scalar is a string. It refuses, with the line: a tab in indentation; a document marker or directive; flow collections, anchors, aliases, tags and folded scalars; a block scalar that keeps its trailing lines; a plain scalar that runs over lines or holds a colon and a space; an unclosed quote; an escape other than `\\`, `\"`, `\/`, `\n` and `\t`; a key given twice; a sequence on a key's line; and indentation it cannot place. A workflow it reads therefore means what it reads, and one it cannot read fails the test rather than passing it. Its results on both workflow files were compared with a full YAML library when they were written (How this was checked).

### 3.3 Tests

- **J8.** The repository's `ci.yml` passes, and the script says so.
- **J9.** The `canary` step removed fails.
- **J10.** The `canary` step moved after the test step fails, naming both steps.
- **J11.** The `canary` step moved before the namespace opens, taken out of the namespace, run with other arguments, renamed, or given twice fails.
- **J12.** The test step without `--offline`, `--release`, `--locked` or `--workspace`, outside the namespace, or with `|| true` fails.
- **J13.** The fetch removed, or moved after the namespace opens, fails.
- **J14.** No open step, two, one inside a namespace, or a step that sets `PNEUMA_OFFLINE_DIR` fails.
- **J15.** A step outside the namespace after it opens, and a Cargo build before it opens, each fail.
- **J16.** `if` or `continue-on-error` on the fetch, the open, the canary or the test step, `if` on the job, a macOS runner, a workflow without `pull_request`, and a job renamed each fail.
- **J17.** Each rule in `RULES` alone catches one planted fault: with it removed, that fault passes.
- **J18.** The reader reads a sample of every form it takes into the values shown in the test, refuses each form listed in 3.2 with its message, and reads both workflow files.
- **J19.** The script names the file and each problem, reports a file it cannot read with its line, and exits 2 on bad arguments.

## 4. The mutants workflow

`.github/workflows/mutants.yml` is a workflow of its own, so a night's run starts only its jobs. It runs every night at 02:41 UTC, on demand, and on every pull request, not on a push (foundation 4.5).

- **`mutants`** runs in eight shards. Each installs cargo-mutants 27.1.0 with `cargo install --locked` and runs `cargo mutants --workspace --shard <k>/8 --sharding round-robin`; on a pull request it adds `--in-diff` with `git diff <base> HEAD`, so only mutants in the lines the pull request changes run. `.cargo/mutants.toml` keeps each crate's mutants to that crate's own tests and lists every exclusion with its reason. A missed mutant fails the shard (cargo-mutants exits 2), and so does a timeout (exit 3); a shard with no mutants, or a diff with no Rust, passes. Each shard keeps its `mutants.out` report as an artefact. Its toolchain has clippy, which `pneuma-scan`'s tests run, and Node, which the codes round trip runs.
- **`hand-mutants`** runs the runner's own tests (section 5.3), then `python3 -B tools/hand_mutants.py` over the whole list.

Each crate is still run by hand with `cargo mutants -p <crate>` before it lands, and its result goes in its contract's Mutants section (the mutation policy, `docs/decisions.md`).

## 5. The hand list and its runner

### 5.1 The list

`tools/hand_mutants.toml` holds only `[[mutant]]` entries, at least one, each with exactly these fields:

| Field | What it holds |
|---|---|
| `name` | What the change does to a rule, as a reader would say it; unique in the list. |
| `file` | The file, as a plain path from the repository's root: not absolute, no `..`. |
| `old` | The text to replace. It occurs in the file exactly once. |
| `new` | Its replacement, not equal to `old`. |
| `test` | The test that must fail: `{ package, target, name }`, where `package` is a Cargo package, `target` is an integration test's name or `lib` for the library's unit tests, and `name` is the test's full path within that target. |

The list starts with one entry, the runner's sample against `pneuma-walks` (Mutants). The rule sets, erasure and grades add theirs as their steps land: a default rule made fixed, an outranking pair reversed, a conflict key widened, a parameter moved by one, an erasure step dropped (foundation 2.5).

### 5.2 A run

`python3 tools/hand_mutants.py [--list FILE] [--check] [--timeout SECONDS] [NAME ...]` reads the list and checks every entry against the files, reporting every problem, not only the first; a problem, or a `NAME` that selects no entry, exits 2 before anything runs. `--check` stops there and exits 0. `NAME` keeps the entries whose names contain it.

Then it brings a copy of the repository up to date in `target/hand-mutants/src`: the files Git would keep, tracked or new and not ignored, as they are in the working tree. A file whose bytes differ from the copy's is written afresh, one the same is left alone, and one the repository no longer holds is removed. Cargo builds the copy into `target/hand-mutants/target`. The checkout never changes, so a run stopped halfway leaves nothing to undo. For each entry, in the copy:

1. `cargo test --locked -p <package> <--lib or --test target> -- --exact <name>` on the unchanged files must pass as the only test run;
2. the replacement goes in, and the same selection with `--no-run` must build;
3. the test runs again;
4. the file's bytes are put back, whatever happened.

| Outcome | When | The run |
|---|---|---|
| `killed` | The mutant builds, and the test, run as the only one, fails, or its process dies before its summary | passes |
| `SURVIVED` | The test passes with the mutant in | fails |
| `UNVIABLE` | The mutant does not build | fails |
| `TIMEOUT` | A build or the test outlasts the timeout, 900 seconds by default; its processes are killed | fails |
| `UNCLEAR` | Cargo fails without the test failing | fails |
| `BAD` | The test does not pass unchanged, or its name selects no test or more than one | fails |

Output goes to standard output: one line per entry, the last 20 lines of Cargo's output for every outcome but `killed` and `SURVIVED`, and `<k> of <n> hand mutants killed`. The run exits 0 when every entry is killed and 1 otherwise.

### 5.3 Tests

J22 to J25 run the runner in a throwaway Git repository with a stand-in for Cargo, which logs its calls and reads markers in the copied file; J20 and J21 run Cargo itself on this repository.

- **J20.** The repository's list reads with `--check`, and its sample entry against `pneuma-walks` is reported killed.
- **J21.** An entry whose named test does not notice its mutant, `Verdict::is_refused` turned round under `t9_every_vector_gives_its_verdict`, is reported `SURVIVED`, and the run exits 1; the checkout is unchanged.
- **J22.** Each outcome is reported as the table says, and only a run of killed mutants passes; a test that fails unchanged, or whose name selects no test, is `BAD`; Cargo is called with the package, the target, `--exact` and the name, in the copy, building into `target/hand-mutants/target`, in the order of 5.2.
- **J23.** Every problem in a list is reported, with its entry, and nothing runs: a name given twice, a replacement equal to its text, a text that occurs three times or not at all, a path outside the repository, a missing file, a test name or target that Cargo would not take, an unknown field, a missing field, a field that is not text, a test that is not a table, an unknown test field; and a file that is not TOML, is empty or holds no entries.
- **J24.** The checkout never changes, the copy is put back after each entry so the next entry's baseline sees the original, the copy holds new files Git would keep but not ignored ones or `.git`, and a file left in the copy by an earlier run is removed.
- **J25.** A `NAME` selects entries; one that selects nothing exits 2; `--check` runs nothing; bad options exit 2.

## Cases

Every named case, one row each. Each id names the Python tests whose names begin with `test_` and the id in lower case; there are no vector cases.

| Case | Input | Expected |
|---|---|---|
| J1 | `open` without `unshare`, then without `nsenter`; `enter` with nothing open; an unknown command | Exit 1 with the missing tool's name and no record; exit 1; exit 2 |
| J2 | A namespace, two steps entered, a failing command and pipeline, a second `open`, `close` | One namespace, not the caller's, the caller's user, no capability; the canary passes; the failures fail; the second `open` and a later `enter` fail |
| J3 | A namespace whose holder is killed | `enter` fails: the holder is gone |
| J4 | Connects that fail with each error, and one that connects | Only no route passes |
| J5 | Lookups that fail with each error, and one that finds an address | Only `EAI_AGAIN` passes |
| J6 | The canary against a listening local socket and `localhost` | Exit 1: connected, found |
| J7 | Bad arguments; the defaults | Exit 2; `1.1.1.1:443` and `example.com` |
| J8 | The repository's `ci.yml` | No problem; exit 0 |
| J9 | The `canary` step removed | Fails |
| J10 | The `canary` step after the test step | Fails, naming both |
| J11 | The `canary` step before the open, outside the namespace, with arguments, renamed, twice | Each fails |
| J12 | The test step without each flag, outside the namespace, with `\|\| true` | Each fails |
| J13 | The fetch removed or after the open | Each fails |
| J14 | No open, two, one inside, a moved record | Each fails |
| J15 | A step outside after the open; a build before it | Each fails |
| J16 | `if` or `continue-on-error` on each step and the job; macOS; no pull requests; no job | Each fails |
| J17 | Each rule removed in turn, against its planted fault | The fault passes only without its rule |
| J18 | Every form the reader takes; every form it refuses; both workflow files | The values shown; the line and message; both read |
| J19 | A file with problems, one that cannot be read, bad arguments | The path and each problem, exit 1; the line, exit 1; exit 2 |
| J20 | The repository's list; its sample entry | Reads; killed |
| J21 | A mutant the named test does not notice | `SURVIVED`, exit 1, the checkout unchanged |
| J22 | Mutants killed, surviving, unviable, dying, timing out; bad baselines; Cargo's arguments | The outcome table; exit 0 only when all are killed |
| J23 | Lists with each problem, and files that are not lists | Every problem with its entry, exit 2, nothing run |
| J24 | Two entries on one file; new, ignored and stale files | The checkout unchanged; the copy put back; only the files Git keeps |
| J25 | Names that select some entries and none; `--check`; bad options | The selection; exit 2; nothing run; exit 2 |
| J26 | This table and the two test files | Every id has a test, and every test an id |

## Claims

None: the design quotes no number for these checks.

## Conformance

- **Files and envelope.** None: these tools write no vector files, and no second implementation is planned.
- **Error codes.** None: the tools report in plain lines and exit 0 (passed), 1 (failed) or 2 (could not run, or usage).
- **Decimal members.** None.
- **Byte for byte.** The workflow test's commands: the fetch, the open, the canary and the test step are compared exactly, and so is the step's `shell`.
- **Carried as text or hex.** None.

## Ablation

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| Each rule of the workflow test | `check_workflow.RULES` | `check(text, rules)` with the rule left out | J17: the canary removed (`rule_canary`), the tests without `--offline` (`rule_tests`), the fetch removed (`rule_fetch`), the open removed (`rule_open`), a step outside after the open (`rule_inside`), a build before it (`rule_before`), a soft canary (`rule_unconditional`), a macOS runner (`rule_job`), no pull requests (`rule_triggers`) |

## Mutants

### Hand list

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-walks/src/check.rs` | `if on(Check::InwardBeforeFullRound) && inward && !s.full_round() {` | `if on(Check::InwardBeforeFullRound) && inward && false {` | `pneuma-walks`, `walks`, `t9_every_vector_gives_its_verdict` (J20) |

The sample lets an inward hop through before a full round, against movement rule R7; the walk vectors refuse such a hop, so T9 fails.

### cargo-mutants

None: this step changes no Rust. The `mutants` workflow runs the whole workspace from now on.

## How this was checked

- `python3 -B -m unittest discover -s tools/tests -t tools`: every case above, as root, and the namespace and canary cases again as an unprivileged user, where `open` made a user namespace and the steps inside held no capability. Both ways of making the namespace, through a user namespace and through sudo, ran the canary inside and passed.
- The job's steps 3 to 6, run locally as the job runs them: `cargo fetch --locked`, then `offline.sh open`, then the canary and `cargo test --workspace --locked --offline --release` through `offline.sh enter`. The canary failed to connect with "network is unreachable" and to look up with "temporary failure in name resolution", and the 156 release tests passed; again from an empty Cargo home and an empty target folder, so that the fetch brought every crate, CER's included, and the build ran with no network. Outside the namespace, the canary connected and failed.
- `python3 tools/check_workflow.py` on the repository; the reader's values for both workflow files were compared with a full YAML library's (read with `on` as a string and every scalar as text), and agreed.
- `python3 tools/hand_mutants.py`: the sample was killed. cargo-mutants 27.1.0: `--in-diff` with `--shard` and `--sharding round-robin` lists the mutants of the diff's lines, a diff with no Rust exits 0, and a shard with no mutants exits 0.
- Not run: the two workflows on GitHub's runners. Whether `ubuntu-latest` makes the namespace through a user namespace or through sudo, and that its resolver answers with `EAI_AGAIN` inside it, are first seen in the job's first run; the canary fails the job if either is otherwise.

## Readings

Where the design or the plan is unclear or silent, and the reading taken. Question 22 of foundation section 12, the mutation policy, is taken as a default (`docs/decisions.md`, "Defaults taken"); the rest are this step's own readings.

1. **One namespace across named steps.** The plan wants a step named `canary` and the tests after it in the same namespace, but each step of a job is its own process. Reading: a holder process keeps one namespace open from step to step, and each step after it names `offline.sh enter {0}` as its shell, so the canary and the tests are separate, named steps that enter the very namespace the open step made, which the workflow test reads.
2. **The caller's own user inside, not root.** The plan names `unshare -rn`, which maps the caller to root in the new user namespace and hands it every capability there, including reading and writing files whatever their permissions. Reading: `unshare --user --map-current-user --net`, and through sudo, `nsenter` back to the caller's user and group, so the tests run as the caller with no capability and a later test of file permissions means the same inside as outside.
3. **Which way first.** Reading: a user namespace where they are on, else sudo, else the job fails; `PNEUMA_OFFLINE_MODE` picks one for tests.
4. **Loopback.** Reading: it stays down, so a test cannot reach even a local service; a later test that needs a local socket brings it up in its own namespace.
5. **The canary's targets.** The plan says "a public address" and "a DNS lookup". Reading: `1.1.1.1:443`, a public resolver's address that has not changed in years, and `example.com`, a name reserved for examples; neither says anything about the project or a person.
6. **A network error.** The plan says the canary "must fail with a network error". Reading: an error that shows nothing leaves the machine, no route for the connect and no name server for the lookup; any other error fails the canary, since a refused connection, a host's or router's answer or a name server's "unknown" each show that something answered, and a timeout or a permission error does not show which.
7. **The canary's timeout.** Reading: ten seconds; inside a namespace with no route the connect fails at once.
8. **Cargo run by a test.** Reading: the test step sets `CARGO_NET_OFFLINE=true` as well as `--offline`, which reaches only the top Cargo, so a nested Cargo fails at once rather than retrying (scan.md, reading 40).
9. **Building with no network.** Reading: only the fetch runs with the network; the tests build inside the namespace, and no step before it runs any other Cargo command (`rule_before`), so a build script that reaches out fails the job too.
10. **Exact commands.** Reading: the workflow test compares the fetch, the open, the canary and the test commands exactly, so extra arguments, a second command or `|| true` fail it; a change to a command changes the test with it.
11. **The workflow test's place.** Reading: Python with its own reader of the YAML this repository writes, run as the job's first step, so the job checks its own shape every time it runs; the reader refuses whatever it does not take, so it cannot misread a workflow into passing.
12. **Skipped or soft steps.** The plan says the job fails if the canary connects. Reading: the fetch, the open, the canary and the tests may carry no `if` and no `continue-on-error`, and the job neither, since either would let the job pass without them.
13. **A workflow of its own for mutants.** A schedule in `ci.yml` would start every job in it each night. Reading: `.github/workflows/mutants.yml`, with the schedule, the manual trigger and pull requests, and no push trigger, as the plan's table gives.
14. **Shards.** Reading: eight shards, round-robin, so each holds about an eighth of every crate's mutants; the same eight on a pull request, where most shards find no mutant in the diff and pass at once.
15. **Timeouts.** The spike left to this step how the nightly job counts a timeout. Reading: as a failure, like a missed mutant, since a mutant the tests catch only by running out of time is not shown caught; cargo-mutants' own timeout, set from each baseline, stands; a mutant that can only run forever is excluded in `.cargo/mutants.toml` with that reason (spike, reading 8).
16. **Two jobs.** The plan's `mutants` job runs cargo-mutants and the hand list. Reading: two jobs in one workflow, `mutants` in shards and `hand-mutants` once, on the same triggers, so the hand list neither waits for nor repeats in a shard.
17. **How an entry names its test.** The plan says "test that must fail". Reading: a package, a target and a test's full name, run with `--exact`, so one entry names one test and no filter can match more.
18. **What killed means.** Reading: the mutant builds, and its test, as the only test run, fails or dies before its summary. A mutant that does not build, a timeout and a failure of Cargo without the test failing are not killed and fail the run, since none shows that the test notices the change.
19. **A baseline per entry.** Reading: each entry's test runs first on the unchanged copy and must pass as the one test run, so a misspelt name or a test already failing cannot count as a kill.
20. **A copy, not the checkout.** Ayva's runner edits files in place and puts them back. Reading: a copy under `target/hand-mutants/src`, kept up to date by content, building into `target/hand-mutants/target`, so a run stopped halfway leaves the checkout as it was, and a later run rebuilds only what changed and never builds from a stale mutant.
21. **The timeout.** Reading: 900 seconds for each Cargo call, Ayva's limit, which `--timeout` changes.
22. **When the hand list runs.** Reading: with the `mutants` workflow, every night, on demand and on every pull request; a push to the main branch is checked by the next night's run.
23. **The mutation policy** (question 22). Reading: as the default says, cargo-mutants per crate before it lands, every survivor killed or explained in `.cargo/mutants.toml`, the workspace every night and the diff on pull requests, and a hand list for rule text. Default taken on 2026-12-06 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault.

## Done when

- `python3 -B -m unittest discover -s tools/tests -t tools` passes every case above.
- `python3 tools/check_workflow.py` passes on the repository, and fails with the canary removed or moved after the tests (J9, J10).
- The `no-network` job's canary fails to connect before the tests run, and the release tests pass with no network.
- `python3 tools/hand_mutants.py` reports the sample mutant killed, and a listed test that survives fails the run (J20, J21).
- Every rule of the workflow test fails a case when removed (J17).
- Every reading has a default.
