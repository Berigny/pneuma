# CI: contract

This contract fixes the CI checks that foundation steps F0.5 and F0.6 add and that belong to no crate. From F0.5: the `no-network` job, which runs the release tests inside one network namespace with no network after a step named `canary` shows that nothing can connect; the workflow test, which keeps that order in `.github/workflows/ci.yml`; the `mutants` workflow, which runs cargo-mutants over the workspace on demand and over a pull request's changes; and the hand-mutant runner with its list. From F0.6: `rust-toolchain.toml`, which pins an exact Rust release and records its `char::UNICODE_VERSION`; the check every pinned job runs against it; the `stable` job, which runs the `rust` job's checks on the newest release as an early warning that cannot fail the run; the `macos` job; and the rules that keep those jobs in shape. From E42-T10: the test report each job that runs tests writes and keeps as a run artifact (section 12). It implements the Linux half of design section 10's MVP check (f), "No network connections", and foundation sections 2.5 and 4.5 as planned there and in section 7.1's F0.5 and F0.6 rows. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 1 ("no network use") and 10 (MVP check (f)); foundation sections 2.5 (cargo-mutants and the hand list), 4.5 (the `no-network` and `mutants` jobs), 4.6 (`tools/hand_mutants.py` and its list), 7.1 (F0.5) and 12 (question 22, the mutation policy); `docs/decisions.md`, "Defaults taken" (the mutation policy); `docs/spikes/codes-and-walks.md`, section 9.2 and reading 8, which leaves to this step how the nightly job counts a timeout; [scan.md](scan.md), reading 40, on Cargo run by a test in a job with no network. For F0.6: foundation sections 3.3 (`pneuma-recall`: `char::UNICODE_VERSION` is part of the term index's identity, checked against "the value recorded beside the pinned toolchain"), 4.5 ("Toolchain", and the `rust`, `stable` and `macos` rows), 4.6 (`rust-toolchain.toml`), 5.10, 7.1 (F0.6) and 7.3 (risk 6: a floating toolchain changes std's Unicode tables without a commit); rustup's stable channel on 2026-12-06. Ayva `deploy/ubuntu/appdeploy/tests/mutate_sealed_drop.py:26-40` for the hand list's shape: each entry names one change, the exact text to replace, which must occur once, its replacement, and the test that must then fail, and a surviving mutant fails the run. No Ayva code is copied. The evidence store came from CER and is the app's own; CI no longer reads CER's repository (section 11).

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
| `rust-toolchain.toml` | The pin and the Unicode version recorded beside it (section 6.1). |
| `tools/toolchain.py` | The pin's check, the stable job's report and the rules for the jobs that use the pin (sections 6 to 10). |
| `.github/workflows/ci.yml`, jobs `rust`, `vectors`, `no-network`, `macos`, `windows`, `purity`, `scan`; `mutants.yml`, both jobs | The pinned jobs (section 7). |
| `.github/workflows/ci.yml`, jobs `stable` and `macos` | The early warning (section 8) and the macOS job (section 9). |
| `tools/tests/test_toolchain.py` | The tests of sections 6 to 10. |
| `crates/pneuma-scan/tests/workflows.rs` | J45, which `cargo test` runs (section 10). |
| `tools/test_report.py` | The test report: a command's output kept, and the report written from it (section 12). |
| `.github/workflows/ci.yml`, jobs `rust`, `macos`, `windows`, `vectors`, `purity`, `no-network` | The jobs that write and keep a test report (section 12). |
| `tools/tests/test_test_report.py` | The tests of section 12. |
| `.github/workflows/ci.yml`, job `vectors`, step "The Epic 40 spike and its tests" | The Epic 40 spike's tests, `tools/tests/test_spike_epic40_query.py`, kept for the job's report (reading 48). They are the spike's, not cases of this contract. |
| `.github/workflows/ci.yml`, job `vectors`, step "The client probe's tests" | The [client probe](../../spikes/clients/README.md)'s tests, `python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v`, kept for the job's report (reading 57). They are the probe's, not cases of this contract. |
| `.github/workflows/ci.yml`, job `macos`, step "The thin MCP spike's tests" | The [thin MCP spike](../spikes/mcp-thin.md)'s tests, `cargo test --manifest-path spikes/mcp-thin/Cargo.toml --locked`, kept for the job's report (reading 50). They are the spike's, not cases of this contract. |
| `.github/workflows/ci.yml`, jobs `macos` and `windows`, step "The trial setup's tests" | The [trial setup](../spikes/mcp-thin.md#one-command-setup)'s tests, `python3 -B -m unittest discover -s spikes/mcp-thin/tests -p 'test_*.py' -v`, kept for each job's report (reading 60). They are the spike's, not cases of this contract. |
| `.github/workflows/ci.yml`, job `deny`, step "The thin MCP spike under deny.toml, with no chrono" | The spike's own graph checked against the repository's `deny.toml`, and `chrono` refused in it (reading 50). |
| `.github/workflows/ci.yml`, job `macos`, step "The render probe's tests" | The [render probe](../../spikes/render-probe/README.md)'s tests, `python3 -B -m unittest discover -s spikes/render-probe -p 'test_*.py' -v`, kept for the job's report (reading 51). They are the probe's, not cases of this contract. |
| `.github/workflows/ci.yml`, job `macos`, step "The MCP probe's tests" | The MCP probe's tests (`spikes/mcp-probe`, [E22-T01](../../development/epics/epic-22-security-and-platform/tickets/E22-T01-mcp-library-check.md)), `cargo test --manifest-path spikes/mcp-probe/Cargo.toml --locked`, kept for the job's report (reading 52). They are the probe's, not cases of this contract. |
| `.github/workflows/ci.yml`, job `deny`, step "The MCP probe under deny.toml, with no chrono" | The probe's own graph checked against the repository's `deny.toml`, and `chrono` refused in it (reading 52). |
| `.github/workflows/ci.yml`, job `msrv`, step "The MCP probe on 1.89" | The probe checked on 1.89.0 with every target (reading 52). |
| `.github/workflows/ci.yml`, job `macos`, step "The keychain probe's tests" | The keychain probe's tests (`spikes/keychain-probe`, [E22-T03](../../development/epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md) and [E22-T02](../../development/epics/epic-22-security-and-platform/tickets/E22-T02-signing-check.md)), `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked`, kept for the job's report (readings 56 and 59). They are the probe's, not cases of this contract. |
| `.github/workflows/ci.yml`, job `deny`, step "The keychain probe under deny.toml, with no chrono" | The keychain probe's own graph checked against the repository's `deny.toml`, and `chrono` refused in it (reading 56). |
| `.github/workflows/ci.yml`, job `macos`, step "The capture-card probe's tests" | The [capture-card probe](../../spikes/clients/card/README.md)'s tests ([E19-T04](../../development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md)), `python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v`, kept for the job's report (reading 58). They are the probe's, not cases of this contract. |
| `.github/workflows/similarity-models.yml` | The comparison of the two candidate similarity models (F6.4), run by hand only, needed by no job and required by no branch rule; the [spike note](../spikes/similarity-models.md) says what it runs. Not a case of this contract; J18 reads it, as every workflow. |

There is no generator, Python reference or vector folder: every case is a test of a tool, on the repository and on planted faults. Each case id names the Python tests whose names begin with `test_` and the id in lower case: J9 is `test_j9_the_canary_step_removed_fails`; J45 names Rust tests that begin with `j45_`. J26 checks that every id below has a test and every test an id. CI runs each test file in its own job, as its third command (section 10): `test_toolchain.py` in `rust`, `test_no_network.py` in `no-network` and `test_hand_mutants.py` in `hand-mutants`, each by `python3 -B -m unittest discover -s tools/tests -t tools -p <file> -v`, which in `ci.yml` the test report's prefix keeps for the job's report (section 12); `test_test_report.py` runs the same way in `rust`, as its fourth command. All of them run together, from the repository's root, with `python3 -B -m unittest discover -s tools/tests -t tools`. Standard library only, Python 3.13 in CI.

## 1. The no-network job

### 1.1 Its steps

The job uses `ubuntu-latest`. It runs on pull requests, pushes to `main`, manual dispatch, and the nightly schedule:

1. checkout, the pinned toolchain and its check (section 7), Python 3.13 and Node 22, which the codes round trip runs when it is there, as in the `rust` job;
2. `python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/tests -t tools -p test_no_network.py -v`: the workflow test and the tests of sections 1 and 2, so the job checks its own shape before it runs, their output kept for the job's test report (section 12);
3. `cargo fetch --locked`, the one step that uses the network;
4. `bash tools/offline.sh open`, which makes one namespace with no network;
5. `canary`: `python3 -B tools/canary.py`, inside the namespace;
6. `python3 -I tools/test_report.py run cargo test --workspace --locked --offline --release`, inside the same namespace, with `CARGO_NET_OFFLINE=true`, so that Cargo run by a test, as `pneuma-scan`'s tests run it, stays offline too;
7. `python3 -I tools/test_report.py write --vectors`, inside the namespace, with the job key and the run's id, attempt, commit and event set in the script's own text (reading 47), then the upload of the report, the one step after the tests outside it (section 12). Both run with `if: always()`, so a failed run keeps its report too.

Steps 5 to 7 name `bash tools/offline.sh enter {0}` as their shell. GitHub writes each step's script to a file and runs that line with the file's path for `{0}`, so `offline.sh` runs the script inside the namespace that step 4 opened. A step that fails ends the job, so a canary that connects stops it before the tests run. The tests build inside the namespace as well, so nothing they compile can reach the network either.

### 1.2 The namespace

- **`open`** fails, exit 1, when `unshare` or `nsenter` is missing. It then makes a user namespace holding a network namespace, `unshare --user --map-current-user --net`, and where user namespaces are off, a network namespace through sudo, `sudo -n unshare --net`; when neither works it fails. A holder process, which only sleeps, keeps the namespace alive from step to step. The record, in `$RUNNER_TEMP/pneuma-offline`, holds the holder's process id, the way the namespace was made and the namespace's id as `/proc` names it (`net:[<inode>]`). `open` fails if the holder does not start within ten seconds, if its namespace cannot be read, or if it is the caller's own, and then leaves no record; it fails too if a namespace is already open.
- **`enter SCRIPT`** fails unless the holder still holds the recorded namespace, which is not the caller's own, so a holder that has gone cannot leave its process id to an unrelated process. It runs `bash --noprofile --norc -eo pipefail SCRIPT`, as GitHub runs a bash step, in the namespace, as the caller's own user: in a user namespace through `nsenter --preserve-credentials`; through sudo with `nsenter --setuid --setgid` of the caller, the environment kept and `PATH` and `HOME` passed. The script holds no capability the caller lacks, so file permissions hold inside as they do outside.
- **`close`** ends the holder and removes the record: the files `pid`, `pid.new`, `mode` and `net`, then the folder, which is then empty. It removes nothing else: a folder that holds any other file or folder, or that is a link, is refused, exit 1, with nothing removed, since `PNEUMA_OFFLINE_DIR` may name any folder. A failed `open` removes its record the same way. The job does not call it: the runner ends a job's processes when the job ends.
- A new network namespace holds only its loopback interface, which stays down, so nothing sent inside it can leave, not even to the machine's own services.

### 1.3 Tests

- **J1.** `open` fails with `offline: unshare is missing` when `unshare` is not on the path, and with `offline: nsenter is missing` when only `nsenter` is not, leaving no record. `enter` with no namespace open fails, and an unknown command exits 2.
- **J2.** Where a namespace can be made: a step entered twice sees the same network namespace, not the caller's, as the caller's own user, with no capability for a caller that is not root; the canary passes there; a failing command and a failing pipeline fail the step; a second `open` fails; after `close`, `enter` fails.
- **J3.** Where a namespace can be made: `enter` fails when the holder has gone.
- **J46.** `close` with nothing open passes; a stale record and an empty folder are removed; a folder that also holds another file, a hidden one, or a record's name as a folder, and a link to a folder, are refused and kept whole.

J2 and J3 are skipped, saying so, where no namespace can be made; the job's steps 4 to 6 run the same path on each main push in any case.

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
- **J42.** With only the connect passing, only the lookup, or neither, the canary exits 1 with its `FAILED` line; with both, it exits 0 and says it passed.

## 3. The workflow test

### 3.1 Its rules

`python3 tools/check_workflow.py [WORKFLOW]` reads `.github/workflows/ci.yml` by default and fails, exit 1, listing every problem with the file's path, unless each rule holds. A step is **in the namespace** when its `shell` is exactly `bash tools/offline.sh enter {0}`, which enters the one namespace the open step recorded, so "the same namespace" is a fact the test reads from the file.

| Rule | It requires |
|---|---|
| `rule_triggers` | The workflow has the `push` and `pull_request` triggers. |
| `rule_job` | A job `no-network` with a list of steps, on an `ubuntu-` runner, with no `if` and no `continue-on-error`. |
| `rule_fetch` | A step outside the namespace runs exactly `cargo fetch --locked`, before the namespace opens. |
| `rule_open` | Exactly one step runs exactly `bash tools/offline.sh open`, outside the namespace; no `env` of the workflow, the job or a step sets `PNEUMA_OFFLINE_DIR` or `PNEUMA_OFFLINE_MODE`. |
| `rule_canary` | Exactly one step is named `canary`. It runs exactly `python3 -B tools/canary.py`, in the namespace, after the namespace opens and before the first step that runs `cargo test`. |
| `rule_tests` | A step runs exactly `python3 -I tools/test_report.py run cargo test --workspace --locked --offline --release`, and every step that runs `cargo test` is in the namespace. |
| `rule_inside` | Every step after the namespace opens is in it, but a step that only uses `actions/upload-artifact`, with no `run` or `shell`, after every step that runs `cargo test`: the upload of the test report, which runs no command and comes after every test. |
| `rule_before` | Before the namespace opens, no step runs Cargo but the fetch. |
| `rule_unconditional` | The fetch, the open, the canary and every step that runs `cargo test` carry no `if` and no `continue-on-error`, so none can be skipped or fail softly. |
| `rule_guard` | The `rust` job, with no `if` and no `continue-on-error`, has exactly one step that runs exactly `python3 -I tools/test_report.py run python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py -v`, with no `if`, `continue-on-error` or `shell`. Those tests hold `rule_guards` (section 10), which requires this job's own workflow test, so neither step can be dropped while the other runs. |

`check(text, rules)` runs any subset of `RULES`, so the test can remove each rule (Ablation). Exit 2 is a usage error.

### 3.2 The reader

Python's standard library has no YAML reader, and a third-party one would be the tools' first dependency. `check_workflow.load` reads the YAML this repository writes: block mappings and sequences, including those that start on a dash's line; plain, single-quoted and double-quoted scalars on one line; literal block scalars, `|` and `|-`; and comments. Every scalar is a string. It refuses, with the line: a tab in indentation; a document marker or directive; flow collections, anchors, aliases, tags and folded scalars; a block scalar that keeps its trailing lines; a plain scalar that runs over lines or holds a colon and a space; an unclosed quote; an escape other than `\\`, `\"`, `\/`, `\n` and `\t`; a key given twice; a sequence on a key's line; and indentation it cannot place. A workflow it reads therefore means what it reads, and one it cannot read fails the test rather than passing it. Its results on both workflow files were compared with a full YAML library when they were written (How this was checked).

### 3.3 Tests

- **J8.** The repository's `ci.yml` passes, and the script says so.
- **J9.** The `canary` step removed fails.
- **J10.** The `canary` step moved after the test step fails, naming both steps.
- **J11.** The `canary` step moved before the namespace opens, taken out of the namespace, run with other arguments, renamed, or given twice fails; so does a shell that differs from the enter command by a space or a word, and any step that runs `cargo test` before the canary, not only the release tests.
- **J12.** The test step without `--offline`, `--release`, `--locked` or `--workspace`, outside the namespace, or with `|| true` fails.
- **J13.** The fetch removed, or moved after the namespace opens, fails.
- **J14.** No open step, two, one inside a namespace, or a step that sets `PNEUMA_OFFLINE_DIR` fails.
- **J15.** A step outside the namespace after it opens, the step right after the open included, and a Cargo command before it opens, also after another command in the same run, each fail; a longer word that holds `cargo` passes.
- **J16.** `if` or `continue-on-error` on the fetch, the open, the canary or the test step, `if` on the job, a macOS or Windows runner, a workflow without `pull_request`, and a job renamed each fail.
- **J17.** Each rule in `RULES` alone catches one planted fault: with it removed, that fault passes.
- **J18.** The reader reads a sample of every form it takes into the values shown in the test, a comment after a plain scalar and an empty `|` block among them, refuses each form listed in 3.2 with its message, and reads both workflow files.
- **J44.** The `rust` job's toolchain tests removed, changed, given twice, without the test report's prefix, with `if`, `continue-on-error` or a `shell` of their own, the job with `if` or `continue-on-error`, or the job renamed, each fail.
- **J52.** The repository's `no-network` job writes its report in the namespace and uploads it after the tests. The upload moved before the tests, given a `run`, or replaced by another action, the write step taken out of the namespace, and the upload with no step that runs the tests before it, each fail.
- **J19.** The script names the file and each problem, reports a file it cannot read with its line, and exits 2 on bad arguments.

## 4. The mutants workflow

`.github/workflows/mutants.yml` is a workflow of its own, so a run started by hand starts only its jobs. It runs on demand and on every pull request, not on a push (foundation 4.5), and not on a schedule: the owner's decision of 2026-12-09 replaced the plan's nightly run, whose eight shards took 400 to 1,200 runner minutes a night, with a run started by hand at the end of each milestone (reading 23).

- **`mutants`** runs in eight shards. Each installs cargo-mutants 27.1.0 with `cargo install --locked` and runs `cargo mutants --workspace --shard <k>/8 --sharding round-robin`; on a pull request it adds `--in-diff` with `git diff <base> HEAD`, so only mutants in the lines the pull request changes run. `.cargo/mutants.toml` keeps each crate's mutants to that crate's own tests and lists every exclusion with its reason. A missed mutant fails the shard (cargo-mutants exits 2), and so does a timeout (exit 3); a shard with no mutants, or a diff with no Rust, passes. The step first limits each process it starts to 8 GiB of address space (`ulimit -v 8388608`), so a mutant whose loop fills memory fails its tests with an allocation error, which counts as caught, instead of taking the runner down (reading 53). Every test binary of `pneuma-evidence`, `pneuma-coordinate` and `pneuma-log`, and `pneuma-store`'s unit tests, start a time bound in their first test, so a mutant that stops a loop from advancing fails its tests after 120 seconds instead of timing out (reading 54). A last step runs, as root, the three mutants of `pneuma-store` that change only what the store does for root, which `.cargo/mutants.toml` excludes from the steps before it, and keeps their report as the artefact `mutants-root-shard-<k>` (reading 55). The workspace's dev profile builds `curve25519-dalek`, `ed25519-dalek` and `libsqlite3-sys` optimised, as CER's did, which no mutant rebuilds; on the owner's Mac it brought `pneuma-store`'s property test from over 180 seconds to 104, and each mutant of the store runs it. Each shard keeps its `mutants.out` report as an artefact. Its toolchain is the pin (section 7), which has clippy, which `pneuma-scan`'s tests run, and it sets up Node, which the codes round trip runs.
- **`hand-mutants`** runs the runner's own tests (section 5.3), then `python3 -B tools/hand_mutants.py` over the whole list.

Each crate is still run by hand with `cargo mutants -p <crate>` before it lands, and its result goes in its contract's Mutants section (the mutation policy, `docs/decisions.md`).

## 5. The hand list and its runner

### 5.1 The list

`tools/hand_mutants.toml` holds only `[[mutant]]` entries, at least one, each with these fields and no other:

| Field | What it holds |
|---|---|
| `name` | What the change does to a rule, as a reader would say it; unique in the list. |
| `file` | The file, as a plain path from the repository's root: not absolute, no `..`. |
| `old` | The text to replace. It occurs in the file exactly once, or, with `after`, at least once after it. |
| `new` | Its replacement, not equal to `old`. |
| `test` | The test that must fail: `{ package, target, name }`, where `package` is a Cargo package, `target` is an integration test's name or `lib` for the library's unit tests, and `name` is the test's full path within that target. |
| `after` | Optional. A text that occurs in the file exactly once. The change then goes at the first occurrence of `old` after the end of this text, so an entry can name one copy of a line that repeats, such as one case's copy of a rule set's line in a vector file (F1.4). |

The list starts with one entry, the runner's sample against `pneuma-walks` (Mutants). The rule sets, erasure and grades add theirs as their steps land: a default rule made fixed, an outranking pair reversed, a conflict key widened, a parameter moved by one, an erasure step dropped (foundation 2.5). F1.4 adds the first four for the rule engine's vector sets, and the draft sets under `rules/` add fourteen of their own, the same four kinds among them ([reason.md](reason.md), "Mutants"). F2.5 adds five for the grades: each of the decay set's windows and its period moved by one, against the grade crate's claims test ([grades.md](grades.md), "Mutants"). F3.1 adds five for placement: the fallback moved, the highest holding block chosen, a media type's case and trailing tab kept, and an entry dropped from the place set's type list, against the place crate's vector tests ([place.md](place.md), "Mutants"). F3.7 adds three for the overlap bands: 4/5 moved to 3/5, 1/5 moved to 2/5, and the larger count read where design 8 says the smaller. F3.2 adds seven for matching: every segment counted as a word, a tab trimmed from a witness, an id's digit `f` refused, a form feed read as JSON whitespace, a number's leading zero allowed, the text view's pieces joined by a space, and a step dropped from the evidence set's `compare_norm`, against the match crate's vector tests ([match.md](match.md), "Mutants"). F3.3a to F3.3f add 43 as the five decided sets become final, each against a case of the decide vectors or a set's pin: two for the place set's other-session condition, six for the evidence set's refusals and its taint sources, seven for the standing set's variables, overturn targets and fixed rule, nine for the recall set's skip reasons, `has-hit`, its conflict key and its abstain order, nine for the links set's overturn conditions, quoting rule, outranking pair, conflict keys and moved pair, and, at F3.3f, ten more, so that each set has each of foundation 2.5's four kinds its text allows, five of them against the pins of the evidence set's parameters and the place set's type list rather than a case ([decide.md](decide.md), section 8.4 and "Mutants"). F3.4 adds ten for `pneuma-decide`'s bounds, readings, stamps and a hash, against the crate's own tests ([decide.md](decide.md), "Mutants"). F3.5b adds ten for `pneuma-state`'s tables, readings and stamps, and F3.6 one for the order seam; the fixes after F3's review add ten, for the replay's checks of a stamp's sets, the runs the fold keeps and the batches the order seam hands each set; the fixes after its recheck ten, for each set's run under the every-order seam and what the fold keeps whole; and the fixes after its second recheck one, for the write batch `due_events` folds a list in, 32 for the state crate in all ([state.md](state.md), "Mutants").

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
- **J23.** Every problem in a list is reported, with its entry, and nothing runs: a name given twice, a replacement equal to its text, a text that occurs three times or not at all, a path outside the repository, a missing file, a test name or target that Cargo would not take, an unknown field, a missing field, a field that is not text, a test that is not a table, an unknown test field, an `after` that occurs three times or not at all, is blank, or has no `old` after it; and a file that is not TOML, is empty or holds no entries. A text that repeats is no problem when an `after` that occurs once precedes it.
- **J24.** The checkout never changes, the copy is put back after each entry so the next entry's baseline sees the original, the copy holds new files Git would keep but not ignored ones or `.git`, and a file left in the copy by an earlier run is removed. With `after`, the change goes at the first `old` after the end of that text, and an entry so placed runs and is put back like any other.
- **J25.** A `NAME` selects entries; one that selects nothing exits 2; `--check` runs nothing; a timeout that is not a positive whole number, a missing value and an unknown option each exit 2 with the usage line on standard error, on a list that reads, running nothing.

## 6. The pin

### 6.1 `rust-toolchain.toml`

The file pins the release that every `cargo` and `rustc` run in the checkout uses, through rustup, unless a command names another toolchain:

```toml
[toolchain]
channel = "1.100.1"
profile = "minimal"
components = ["rustfmt", "clippy"]

[recorded]
char-unicode-version = "18.0.0"
```

- `[toolchain]` is rustup's table. `channel` is an exact release, three numbers with no leading zero, never `stable`, a two-part version, a date channel or a name with a host. `components` includes `rustfmt`, which the `rust` job's format step runs, and `clippy`, which its clippy step, the `purity` job and `pneuma-scan`'s tests run. `profile` and `targets` may be given; `path` and any other key may not.
- `[recorded]` holds `char-unicode-version`: the `char::UNICODE_VERSION` of the pinned release, as three numbers. rustup reads only `[toolchain]`. The term index's identity test (foundation 3.3, `pneuma-recall`) reads this value when it lands.
- No other table.

1.100.1 is the newest release in rustup's stable channel on 2026-12-06; its `char::UNICODE_VERSION` is 18.0.0 (1.89.0's is 16.0.0). A new pin is a commit of its own that changes both tables; the check below fails when the recorded version is not the pinned release's.

### 6.2 The check

`python3 tools/toolchain.py [--root DIR] check`, with `DIR` the repository's root by default, reads the pin and lists every problem with it, failing, exit 1, before anything runs if there is one. Then, in `DIR`, so that rustup chooses the toolchain that Cargo would choose there:

1. `rustc -vV` gives the release, from its `release:` line;
2. `rustc --edition 2021 -o PROBE PROBE.rs` builds, in a temporary folder, a program that prints `char::UNICODE_VERSION` as `major.minor.update`, and the check runs it.

It passes, exit 0, when the release is the pinned `channel` and the program prints the recorded version, and prints a line for each: `toolchain: rustc 1.100.1 (20ddd0171 2026-11-25): the release rust-toolchain.toml pins`, then `toolchain: char::UNICODE_VERSION is 18.0.0, as recorded beside the pin`. Otherwise it fails, exit 1, naming the pinned and found value of each that differs. A rustc that cannot run, a `-vV` with no release, a probe that does not build and a probe that prints no version each exit 2, saying which.

### 6.3 The report

`python3 tools/toolchain.py [--root DIR] report` runs the same two steps and prints the release and the Unicode version beside the pin's: the pinned release, or newer or older than it, compared as numbers; and the Unicode version as recorded, or both versions. It passes, exit 0, whatever they are: the `stable` job runs it on the newest release, where a difference is the news. When `GITHUB_ACTIONS` is `true` and the Unicode versions differ, it also prints a GitHub warning annotation, so the run's summary shows it. A pin with a problem, or a rustc that cannot answer, exits 2.

### 6.4 Tests

- **J27.** The repository's pin reads, with an exact release and a recorded version. Each of these is reported, and a pin with several problems reports every one: a channel `stable`, `1.100`, a date channel, a name with a host, a leading zero or a number; a table other than the two; `path`; a component list without `rustfmt` or without `clippy`; a recorded version with two parts or given as a number; another key under `[recorded]`; no `[recorded]`; no `[toolchain]`; a file that is not TOML.
- **J28.** With a stand-in for rustc: the pinned release and the recorded version pass and print both lines, and rustc is called for `-vV` and then for the probe; another release, one the pin's is a prefix of included, another version, or both, fail, naming the pinned and found values.
- **J29.** A rustc that names no release, or names it only inside a longer line, a probe that does not build, a probe that prints no version, a probe that prints one but exits non-zero, and no rustc on the path each exit 2; a pin with a problem, or none, fails before rustc runs.
- **J30.** The check passes on this repository with the rustc here, which in CI is the pin.
- **J31.** `report` passes on a newer release with another Unicode version and says both, with a warning annotation only on GitHub; on the pinned release it says so and warns of nothing; on an older one it says older; releases compare as numbers, part by part; a pin it cannot read or a probe that does not build exits 2, and the first runs no rustc.
- **J32.** No command, an unknown one, two, and `--root` without a folder or after the command exit 2 with the usage line.

## 7. The pinned jobs

### 7.1 Which jobs, and their first two commands

A **pinned job** is each of `rust`, `vectors`, `no-network`, `macos`, `windows`, `purity`, `scan` and `scale` in `ci.yml` and `mutants` and `hand-mutants` in `mutants.yml`, and any other job in either workflow that runs Rust (a step that runs `cargo`, `rustc`, `rustup`, `rustfmt` or `rustdoc`, or that uses a toolchain action), except `msrv`, `deny` and `stable` (sections 7.2 and 8). `scale` is F6.3's (section 13). In a pinned job:

1. the first step that runs a command runs exactly `rustup toolchain install --no-self-update`, which installs the release, profile and components that `rust-toolchain.toml` names, and nothing else;
2. the second runs exactly `rustc -V` and then `python3 -B tools/toolchain.py check`: the job prints `rustc -V` and compares it, and the Unicode version, with the pin before it runs anything else;
3. neither of the two has `if` or `continue-on-error`, and the job has no `continue-on-error`, so a rustc that is not the pin fails the run. `macos` alone has `continue-on-error: true` on the job (section 9.2), so there a rustc that is not the pin fails the job's own check and not the run;
4. no step uses a toolchain action (`dtolnay/rust-toolchain`, `actions-rs/toolchain`, `actions-rust-lang/setup-rust-toolchain`);
5. nothing chooses another toolchain: no `RUSTUP_TOOLCHAIN` in the workflow's, the job's or a step's `env`, or anywhere in a step's commands (set for one command, exported, or written to `$GITHUB_ENV` for the steps after), no `+toolchain` after `cargo`, `rustc`, `rustdoc` or `rustfmt`, and no `rustup run`, `default`, `override`, `update`, `install` or `toolchain install` of a named toolchain.

Actions, such as checkout and setup-python, may come before or between the two commands. Each pinned job sets up Python 3.13 before the check. rustup passes the toolchain it chose to the processes it starts, so Cargo run by a test, or by cargo-mutants in its copy of the tree, runs the pin too.

### 7.2 Jobs with a toolchain of their own

`msrv` and `deny` install 1.89.0 with `dtolnay/rust-toolchain@1.89.0`. Since `rust-toolchain.toml` would choose the pin for a bare `cargo`, every `cargo` command in them names `+1.89.0`, the release their one toolchain action installs: `cargo +1.89.0 check …` in `msrv`, and `cargo +1.89.0 deny …` in `deny`, whose cargo-deny reads the graph through that Cargo's metadata. `deny` has a second step for the thin MCP spike, whose `cargo +1.89.0 deny` and `cargo +1.89.0 tree` commands name the spike's manifest (reading 50), and a third for the MCP probe, whose commands name the probe's; `msrv` has a second step, `cargo +1.89.0 check` on the probe's manifest (reading 52).

### 7.3 Tests

- **J33.** The repository's pin and both workflows pass the rules of section 10, and `jobs` says so; the pinned jobs are the ten above.
- **J34.** The `rust` job taking `dtolnay/rust-toolchain@stable` instead of the install fails, naming both. The install removed from any pinned job, or the check removed, fails, naming the job. An install of a named toolchain, a check without `rustc -V`, the check after a Cargo step, `if` or `continue-on-error` on either step, and `continue-on-error` on the job each fail. `RUSTUP_TOOLCHAIN` in the workflow's, a job's or a step's `env` fails, and so does the variable in a step's commands, for one command, exported, through `env` or written to `$GITHUB_ENV`, and each way of choosing another toolchain in a run. A pinned job removed fails; a new job that runs Cargo, or that uses a toolchain action, without the pin fails; a new job that runs no Rust passes.
- **J35.** `deny` running a bare `cargo`, `msrv` naming `+1.90.0`, and `msrv` installing `stable` each fail; `cargo-deny`, a command of its own, is not taken for Cargo.

## 8. The stable job

### 8.1 Its steps

`stable` runs on `ubuntu-latest` on the workflow's triggers, with no `if`. Its `env` sets `RUSTUP_TOOLCHAIN: stable`, which rustup puts before the toolchain file, and its one toolchain action, `dtolnay/rust-toolchain@stable` with `rustfmt` and `clippy`, installs the newest stable release. Then it sets up Python 3.13 and Node 22, prints `rustc -V` and runs `python3 -B tools/toolchain.py report` in one step, and runs the `rust` job's Cargo steps: format, clippy, the debug tests and the release tests, each step equal to the `rust` job's, in the same order. No step in it sets `RUSTUP_TOOLCHAIN`, in its `env` or its commands, or names another toolchain.

### 8.2 It cannot block a merge

- `continue-on-error: true` on the job: a failure in it shows on its own check but leaves the run's conclusion a success.
- No job in either workflow `needs` it, so nothing waits for it or is skipped by it.
- It is not a required check. Branch protection is set in the repository's settings, outside the files, so this point is the owner's to keep: `stable` is never named a required status check.

The workflow has a manual trigger, `workflow_dispatch`, with one boolean input, `stable_fails`, false by default. In the `stable` job, a step with `if: inputs.stable_fails` runs `exit 1`. A manual run with the input set fails the `stable` job and leaves the run passing, which is how the acceptance line "a deliberate failure in the stable job leaves the workflow mergeable" is checked once. Push and pull-request runs carry no inputs, so the step never runs there.

### 8.3 Tests

- **J36.** The job removed fails. Without `RUSTUP_TOOLCHAIN: stable`, with the pinned release's action instead of `@stable`, without `clippy`, with `if`, on a macOS runner, with `+1.100.1` in a step, or with `RUSTUP_TOOLCHAIN` in a step's `env` or written to `$GITHUB_ENV` by a step, it fails. A Cargo step changed in `stable` only, given an `if` or an `env` there only, removed from `stable` only, or added to `rust` only fails; the same step removed from both passes. Without the report step it fails.
- **J37.** Without `continue-on-error: true`, or with `false`, it fails. A job in `ci.yml` or `mutants.yml` that needs `stable`, alone or in a list, fails. The planted step removed, or with another `if`, fails; so does the manual trigger removed, its input given another type, or true by default.

## 9. The macos job

### 9.1 Its steps

`macos` runs on `macos-latest` on the workflow's triggers, with no `if`: it is a pinned job (section 7), so its rustc is checked against the pin as on Linux. After the pin and its check, and Python 3.13 and Node 22, so the codes round trip runs:

1. `cargo check --workspace --all-targets --locked`;
2. after it, `cargo test --locked -p pneuma-lattice -p pneuma-walks -p pneuma-codes -p pneuma-depth`: the spike's tests in a debug build, where the all-pairs depth test stays ignored as in any debug run. The test report's prefix may stand before it (section 12), and in `ci.yml` does.

Neither step has `if` or `continue-on-error`. There is no network namespace. F4.1 and F4.2a add `pneuma-vault`'s tests to this job, and F4.7 a step of its own for the spine, `cargo test --locked -p pneuma-synth --test spine` through the test report's prefix ([synth.md](synth.md), section 6); a later `cargo test` step, or more crates in this one, leave the rule satisfied. E24-T05 adds such a step after the spine for the thin MCP spike, outside the workspace (reading 50), E22-T04 one after it for the render probe's tests (reading 51), E22-T01 one after that for the MCP probe, also outside the workspace (reading 52), E22-T03 one after that for the keychain probe, outside the workspace too (reading 56), and E19-T04 one after that for the capture-card probe's tests (reading 58). On Linux the `rust` job runs the spine with the rest of the workspace, in a debug and a release build.

### 9.2 It cannot fail the run

GitHub often has no macOS runner to give. The job then waits, is cancelled with no step run, and until 2026-12-24 that marked the whole run failed though every other job had passed. The owner chose to go by the Linux and Windows jobs for now ([E01-T07](../../development/epics/epic-01-guards-and-plumbing/tickets/E01-T07-mac-job-soft.md); `docs/decisions.md`, 2026-12-24). So, as for `stable` (section 8.2):

- `continue-on-error: true` on the job: a failure in it, or a run in which no runner takes it, shows on its own check and leaves the run's conclusion to the other jobs.
- No job in either workflow `needs` it, so nothing waits for it or is skipped by it.
- It is not a required check, which the owner keeps in the repository's settings.

What this gives up: a test that fails only on macOS no longer fails the run. It still fails the job, which shows on the pull request, and no step of the job may be skipped or fail softly, as before. A ticket's record that cites the `macos` job, or a test in `test-report-macos`, is still supported only by a run in which that job passed, since the record's check reads the job's own conclusion and not the run's ([ticket records](../../development/ticket-records.md)). This is for now: when runners are to be had again, the owner may take the line out, and `rule_macos` then changes with it.

### 9.3 Tests

- **J38.** The job removed fails; on `macos-14` or `ubuntu-latest` it fails; `if` on the job fails, and `if` or `continue-on-error` on the check or the tests fails. The check without `--all-targets` fails. The tests without any one spike crate, with `|| true`, or before the check fail. The spike's crates split over two steps, with `pneuma-vault` and the spine beside them, pass.

## 10. The rules for the jobs

`python3 tools/toolchain.py [--root DIR] jobs` reads `rust-toolchain.toml` and the two workflows with the reader of section 3.2, and fails, exit 1, listing every problem with its file's path, unless the pin reads (section 6.1) and each rule holds. A file it cannot find or read fails it too, with the file's path.

| Rule | It requires |
|---|---|
| `rule_triggers` | `ci.yml` runs on unfiltered pull requests, pushes to `main` without path filters, and manual and nightly runs. |
| `rule_pinned` | Every pinned job installs and checks the pin, as section 7.1 says. |
| `rule_own` | `msrv` and `deny` name their one exact release in every `cargo` command (section 7.2). |
| `rule_stable` | `stable` runs, on the newest release, the `rust` job's Cargo steps and the report (section 8.1). |
| `rule_stable_soft` | `stable` cannot fail the run, nothing needs it, and a manual run can plant a failure in it (section 8.2). |
| `rule_macos` | `macos` runs on `macos-latest`, checks the workspace and then runs the spike's tests (section 9.1); it cannot fail the run and nothing needs it (section 9.2). |
| `rule_guards` | Each tool's own tests run in their job as its third command, right after the pin's check: `test_toolchain.py` in `rust`, `test_no_network.py` in `no-network`, the reference package's tests in `vectors` and `test_hand_mutants.py` in `hand-mutants` (`GUARDS`), each step exactly that command with no `if`, `continue-on-error` or `shell`, in a job with neither of the first two. In `ci.yml` the command is the test report's prefix, `python3 -I tools/test_report.py run`, then the tests (section 12). |

`check_flows(flows, rules)` runs any subset of `RULES`, so the test can remove each rule (Ablation). The `rust` job runs these tests, J33 among them, before its Cargo steps, as the `no-network` job runs its workflow test first. The two keep each other: `rule_guards` requires the workflow test's step and its own, and the workflow test's `rule_guard` requires the toolchain tests' step. A change that drops both at once is caught by J45, a Rust test that `cargo test` runs in the `rust`, `stable` and `no-network` jobs, which reads both workflows' text and requires each step of `GUARDS`, exactly, with no `if`, `continue-on-error` or `shell`, in a job with neither of the first two.

- **J39.** `ci.yml` without `pull_request`, or without `push`, fails.
- **J40.** Each rule in `RULES` alone catches one planted fault: with it removed, that fault passes.
- **J43.** `GUARDS` is the four steps above, the three in `ci.yml` with the test report's prefix and the one in `mutants.yml` without it. Each removed, changed, after another command, with `if`, `continue-on-error` or a `shell`, its job with `if` or `continue-on-error`, or its job removed, fails.
- **J45.** On the repository, each step of `GUARDS` stands in its job; each removed, changed, with `if`, `continue-on-error` or a `shell`, its job with `if` or `continue-on-error`, or its job renamed, fails; each job and its tests are named in `tools/toolchain.py`.
- **J41.** `jobs` names each file and problem: a pin with a floating channel and a `stable` job that may fail the run; a workflow it cannot read, with the line; a workflow that is missing.

## 11. CER, a private repository

This section is history. Until Epic 43 the workspace took its evidence store's crates from CER's repository at a pinned commit, and that repository is private, so a runner could fetch it only with a credential. Both workflows then set, for every job, `CARGO_NET_GIT_FETCH_WITH_CLI`, so Cargo fetched git dependencies with the `git` command, and one git URL rewrite through `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_0` and `GIT_CONFIG_VALUE_0`, which put the token in the repository secret `PAT11` into CER's address alone. A manual workflow, `cer-access.yml`, printed what that token could see of CER's repository. A run without the secret, such as a pull request from a fork, failed at its first Cargo command, as the push run of a797927 (run 47743082666) did on 2026-12-07, after the repository went private.

The owner decided on 2026-12-16 to drop CER and keep its evidence store as the app's own ([decisions](../decisions.md), "Owner's decision: drop CER, and take its evidence store into the app"). E43-T01 copied the four crates, `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, from CER at commit `015d60cd` into the workspace, with the files their tests read under `evidence/` and CER's notice in `NOTICE`; the store now changes only through this app's tickets. E43-T02 removed the rewrite, `CARGO_NET_GIT_FETCH_WITH_CLI` and `cer-access.yml`, so no job reads CER's repository or names the secret, and every job runs with the secret absent from its environment. Whether the secret itself is deleted is the owner's choice, recorded in E43-T02's Result.

There is no test of its own: Cargo's lock file names no git source, so a job that needed CER's repository could not fetch it, and every job that runs Cargo passing with no credential is the check.

## 12. Test reports

A captured claim names a CI job; a passing job does not show which tests ran in it. Each job that runs tests therefore keeps a report of them, which `development/tools/plan_walk.py` reads when a ticket's record names a test ([ticket records](../../development/ticket-records.md), section 3; design section 10; [decisions](../decisions.md), 2026-12-12, "Tickets cite tests, not just jobs").

### 12.1 Which jobs

The jobs of `ci.yml` that run libtest or unittest tests write a report: `rust`, `macos`, `windows`, `vectors`, `purity` and `no-network` (`REPORTING` in `tools/test_report.py`). `scan` runs `pneuma-scan`'s checks but no test; `msrv` only checks the build; `deny` runs cargo-deny; `node` runs Node scripts, which are neither libtest nor unittest; none writes one. `stable` runs the `rust` job's Cargo steps with the same prefix, as section 8 requires, but keeps no report: its release is not the pin and its result cannot fail the run, so a capture should not rest on it. `mutants.yml` keeps its own `mutants.out` reports (section 4), which E42-T13 reads.

### 12.2 Keeping a command's output

In those jobs, every command that runs tests is run through `python3 -I tools/test_report.py run COMMAND...`: `cargo test` in each of its forms, and `python3 -B -m unittest discover` for the tools' tests, the reference package's tests, the Epic 40 spike's tests, the client probe's tests and the planning tools' tests; and in `macos`, `cargo test --manifest-path spikes/mcp-thin/Cargo.toml --locked` for the thin MCP spike `python3 -B -m unittest discover -s spikes/render-probe -p 'test_*.py' -v` for the render probe, `cargo test --manifest-path spikes/mcp-probe/Cargo.toml --locked` for the MCP probe, and `cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked` for the keychain probe. The prefix runs the command with its output and errors on one stream, passes that stream through to the job's log as it comes, keeps a copy in `target/test-report/command-<n>.log` with a line for it in `target/test-report/commands.jsonl` (its arguments, exit status and log), and exits with the command's own exit status: 128 plus the signal's number for a command a signal ended, 127 for one that could not start. No pipe stands between the command and the step's shell, so the step fails exactly when the command does. The command's text after the prefix is unchanged. The rules of sections 3 and 10 compare the commands they name with the prefix, exactly; the `macos` rule takes the spike's tests with it or without it (section 9.1).

### 12.3 The report

After the tests, `python3 -I tools/test_report.py write`, with `--vectors` in `rust`, `macos`, `vectors` and `no-network`, writes `target/test-report.json`:

| Key | What it holds |
|---|---|
| `format` | `pneuma-test-report/0`. |
| `job` | The job key, from `GITHUB_JOB`; `--job KEY` names one where that is not set. |
| `run`, `attempt`, `commit`, `event` | `GITHUB_RUN_ID`, `GITHUB_RUN_ATTEMPT`, `GITHUB_SHA` and `GITHUB_EVENT_NAME`, as text; null outside CI. |
| `rustc` | What `rustc -V` prints in the job: the pin, which section 7 checks; null when rustc does not answer. |
| `vectors` | With `--vectors`, `{ path, sha256 }` for every file under `spikes/vectors/`, sorted by path: the vector files the job's tests can read, as the checkout holds them. Without it, empty. |
| `commands` | For each command kept, in order: `command`, its arguments joined as a shell would quote them; `exit`; `kind`, `unittest` when an argument is `unittest`, else `libtest`; and `tests`, how many tests were read from it. |
| `tests` | For each test read: `id`, `result` and `command`, the index of the command that ran it. A test run twice, as the debug and release builds run it, is listed twice. |

**Ids.** A libtest test's id is `package::target::name`. Cargo's `Running` line names the source and the test binary; the package is the folder the pinned release builds the binary in, `target/<profile>/build/<package>/<hash>/out/`, and in the older `deps/` layout the package whose `Cargo.toml` sits above the source its dep-info file names (`?` when neither says). The target is `lib` for `src/lib.rs`, else the binary's name without its hash; a `Doc-tests` line gives the crate with `-` for `_`, and the target `doc`. The name is libtest's, without ` - should panic`. A unittest test's id is its full dotted name, as `tests.test_toolchain.Jobs.test_j33_...`; before Python 3.11, whose verbose output stops at the class, the method's name is added.

**Results.** libtest's `ok`, `FAILED` and `ignored` give `ok`, `failed` and `ignored`; unittest's `ok`, `FAIL`, `ERROR`, `skipped`, `expected failure` and `unexpected success` give `ok`, `failed`, `error`, `skipped`, `expected-failure` and `unexpected-success`. A failing subtest fails its test. A test whose line is split by output from a process it started takes the next line that is only a result; one that never gets a result is `unknown`. Lines in libtest's account of its failures and after unittest's line of `=`, which quote the tests' own output, are not read. Colour codes are removed first.

`write` exits 0 once the report is written, whatever the tests' results, 1 when it cannot be written and 2 on a usage error or with no job key. It runs with `if: always()`, so a failed job keeps its report too; in `no-network` it runs in the namespace (section 1.1).

### 12.4 The artifact

`actions/upload-artifact`, pinned by its full commit (v7.0.2), keeps `target/test-report.json` as the run artifact `test-report-<job>`, zipped, with `if: always()`, `if-no-files-found: error`, `overwrite: true`, so a job run again replaces its report as GitHub's record replaces the job, and `retention-days: 90`, the longest a public repository allows; the action takes the repository's own limit where that is shorter. GitHub's record gives each artifact the sha256 of its zip, which plan_walk checks against the bytes it downloads.

### 12.5 Tests

- **J47.** cargo test's output, coloured, with a library's unit tests, two packages' integration tests of one name, a doc test, a test that should panic, `ok`, `FAILED` and `ignored`, a result split by a stray line, and a failure's quoted output, gives each test's id and result, and no test from the quote. A binary in the older layout is placed by its dep-info file, or `?`.
- **J48.** unittest's verbose output gives each result above, a docstring's line, a failing subtest, a split result, a test with no result as `unknown`, and the older bracketed name; a real unittest run, through `run`, reads back.
- **J49.** `run` passes output and errors through on one stream, keeps a copy, and exits 0, 3, 143 for a command ended by SIGTERM and 127 for one that cannot start, each kept in `commands.jsonl`; `main` without a command, or with an unknown one, exits 2 with the usage line.
- **J50.** `write` gives every key of 12.3, the vectors only with `--vectors`, each command's exit status, kind and count, and each test with its command; `--job` names the job; no job key, or an unknown or incomplete argument, exits 2; a job that kept no command writes empty lists.
- **J51.** In `ci.yml`, each job of `REPORTING` runs every `cargo test` and `unittest` command with the prefix, writes the report after its last test with `if: always()`, and uploads it after that as `test-report-<job>`, with the action pinned by a full commit and the settings of 12.4; no other job uploads one.

## 13. The scale job

Foundation 5.11's timings, F6.3's ([synth.md](synth.md), section 10). Question 23's default runs the 50,000-record run nightly and on demand, and each push only the 2,000-record check ([decisions](../decisions.md), "Gate C").

### 13.1 When it runs

`ci.yml` runs on a schedule, `17 2 * * *`, at 02:17 UTC each night, as well as on pushes to `main`, pull requests, and manual dispatch. The `scale` job's `if` is `github.event_name == 'schedule' || (github.event_name == 'workflow_dispatch' && inputs.scale)`: nightly, and when started by hand with the input `scale` set, as `gh workflow run ci.yml --ref <branch> -f scale=true`. A push or pull request skips it, which GitHub counts as passing. The other jobs have no `if` and run nightly too, on the default branch; their checks are the same as on a main push. The input `sizes`, records at each size, comma-separated, defaults to `2000,4000,8000,16000,50000`; a scheduled run has no inputs and takes that default.

### 13.2 Its steps

The job is pinned (section 7), with a `timeout-minutes` of 350, under GitHub's six hours:

1. checkout, the pin's install, Python 3.13, and `rustc -V` with the toolchain check;
2. `cargo build --locked --release -p pneuma-synth`, which builds every timing binary;
3. `target/release/pneuma-time-scale` with the sizes, a deadline of 18,000 seconds, `timings.json` in `target/` and a table in Markdown beside it. The step fails, and so the job, when a measure failed or a limit of foundation 5.11 did not hold ([synth.md](synth.md), section 10.5), as foundation 4.5 asks: the job "fails outside gate C's limits";
4. with `if: always()`, the table appended to the job's summary, and `actions/upload-artifact`, pinned by its full commit (v7.0.2), keeping `target/timings.json` and each measure's line as the artifact `timings`, with `if-no-files-found: error` and `retention-days: 90`.

The job writes no test report (section 12): it runs no test, and no claim cites it by a test. A ticket's record cites the run by its id and the job `scale`, and reads its numbers from the artifact.

### 13.3 Tests

`pneuma-synth`'s `timing::the_scale_job_runs_only_nightly_and_by_hand` reads `ci.yml`: the job's one `if` is the one above, the workflow has a schedule and the input `scale`, the job builds the release binaries, runs the driver and uploads `timings.json` as `timings`, and no other job runs a timing binary. `generated::each_push_runs_only_the_2000_record_check` still holds: no job a push starts runs `pneuma-synth-vault`. J33 holds `scale` among the pinned jobs.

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
| J11 | The `canary` step before the open, outside the namespace, with a near shell, with arguments, renamed, twice, after another test step | Each fails |
| J12 | The test step without each flag, outside the namespace, with `\|\| true` | Each fails |
| J13 | The fetch removed or after the open | Each fails |
| J14 | No open, two, one inside, a moved record | Each fails |
| J15 | A step outside after the open, right after it too; Cargo before it, after another command too; a word holding `cargo` | Each fails; the word passes |
| J16 | `if` or `continue-on-error` on each step and the job; macOS or Windows; no pull requests; no job | Each fails |
| J17 | Each rule removed in turn, against its planted fault | The fault passes only without its rule |
| J18 | Every form the reader takes; every form it refuses; both workflow files | The values shown; the line and message; both read |
| J19 | A file with problems, one that cannot be read, bad arguments | The path and each problem, exit 1; the line, exit 1; exit 2 |
| J20 | The repository's list; its sample entry | Reads; killed |
| J21 | A mutant the named test does not notice | `SURVIVED`, exit 1, the checkout unchanged |
| J22 | Mutants killed, surviving, unviable, dying, timing out; bad baselines; Cargo's arguments | The outcome table; exit 0 only when all are killed |
| J23 | Lists with each problem, an `after` with each problem among them, and files that are not lists | Every problem with its entry, exit 2, nothing run; a repeated text after a single `after` is no problem |
| J24 | Two entries on one file; new, ignored and stale files; entries with `after` | The checkout unchanged; the copy put back; only the files Git keeps; the change at the first `old` after `after` |
| J25 | Names that select some entries and none; `--check`; bad timeouts and options on a list that reads | The selection; exit 2; nothing run; exit 2 with the usage line, nothing run |
| J26 | This table and the four test files | Every id has a test, and every test an id |
| J27 | The repository's pin; pins with each problem | Reads; every problem reported |
| J28 | A stand-in rustc of the pinned release and Unicode version, then of others | Exit 0 with both lines; exit 1 naming the pinned and found values |
| J29 | A rustc with no release line, a probe that does not build, prints no version or exits non-zero, no rustc; a pin with a problem | Exit 2 for each; exit 1 with no rustc run |
| J30 | The check on this repository | Exit 0: the rustc here is the pin |
| J31 | `report` on a newer, the same and an older release; a pin it cannot read | Exit 0, saying how each differs, with a warning on GitHub; exit 2 |
| J32 | Bad arguments | Exit 2 |
| J33 | The repository's pin and workflows | No problem; exit 0 |
| J34 | A pinned job without the pin's install or check, with them late, changed or soft, with another toolchain chosen, in `env` or in a step's commands; a pinned job removed; a new job that runs Rust | Each fails; a job with no Rust passes |
| J35 | `msrv` and `deny` with a bare or wrong `cargo +` | Each fails |
| J36 | `stable` removed, on the pin, without its env, components or report, with `RUSTUP_TOOLCHAIN` in a step, with a Cargo step that differs from the `rust` job's | Each fails |
| J37 | `stable` without `continue-on-error: true`; a job that needs it; no planted step or manual input | Each fails |
| J38 | `macos` removed, on another runner, with `if`, with a soft step, without the check or a spike crate's tests | Each fails; more test steps pass |
| J39 | `ci.yml` without `pull_request` or `push` | Each fails |
| J40 | Each rule removed in turn, against its planted fault | The fault passes only without its rule |
| J41 | A pin and a workflow with problems, one that cannot be read, one missing | The path and each problem, exit 1 |
| J42 | The canary with only the connect passing, only the lookup, neither, and both | Exit 1 and `FAILED` for the first three; exit 0 and `passed` for both |
| J43 | Each step of `GUARDS` removed, changed, late, soft or with a shell; its job soft or removed | Each fails |
| J44 | The `rust` job's toolchain tests removed, changed, twice, soft or with a shell; the job soft or renamed | Each fails |
| J45 | The workflows' text, through `cargo test`; each step of `GUARDS` removed, changed or soft, its job soft or renamed | No problem on the repository; each fault fails |
| J46 | `close` with nothing, a stale record, an empty folder, a folder holding anything else, a link | Exit 0 and removed for the first three; exit 1 and kept whole for the rest |
| J47 | cargo test's output with each result, layout, split line and quoted failure | Each test's id and result; nothing from the quote |
| J48 | unittest's verbose output with each result, a subtest, a split line; a real run | Each test's id and result |
| J49 | `run` with commands that pass, fail, are ended by a signal or cannot start; bad arguments | Output passed through and kept; the command's exit status; exit 2 |
| J50 | `write` with and without `--vectors` and a job key; bad arguments; nothing kept | Every key; exit 2; empty lists |
| J51 | The jobs of `ci.yml` | The jobs that run tests keep and upload their report; no other job does |
| J52 | The `no-network` job's report steps moved, changed or taken out of the namespace | Each fails; the repository's passes |
| J53 | `macos` without `continue-on-error: true`, or with `false`; a job that needs it; `macos` without the pin's check; any other pinned job with `continue-on-error` | Each fails; the repository's `macos` has it |

## Claims

None: the design quotes no number for these checks.

## Conformance

- **Files and envelope.** None: these tools write no vector files, and no second implementation is planned.
- **Error codes.** None: the tools report in plain lines and exit 0 (passed), 1 (failed) or 2 (could not run, or usage).
- **Decimal members.** None.
- **Byte for byte.** The workflow test's commands: the fetch, the open, the canary and the test step are compared exactly, and so is the step's `shell`. The toolchain rules' commands: the install, the check and the report, the `macos` job's check, and the `stable` job's Cargo steps against the `rust` job's, compared as whole steps.
- **Carried as text or hex.** None.

## Ablation

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| Each rule of the workflow test | `check_workflow.RULES` | `check(text, rules)` with the rule left out | J17: the canary removed (`rule_canary`), the tests without `--offline` (`rule_tests`), the fetch removed (`rule_fetch`), the open removed (`rule_open`), a step outside after the open (`rule_inside`), a build before it (`rule_before`), a soft canary (`rule_unconditional`), a macOS runner (`rule_job`), no pull requests (`rule_triggers`), the `rust` job without the toolchain tests (`rule_guard`) |
| Each rule for the jobs that use the pin | `toolchain.RULES` | `check_flows(flows, rules)` with the rule left out | J40: the `scan` job taking the newest stable release (`rule_pinned`), the `rust` job without the toolchain tests (`rule_guards`), `deny` running a bare `cargo` (`rule_own`), `stable`'s clippy unlike the `rust` job's (`rule_stable`), `stable` able to fail the run (`rule_stable_soft`), `macos` on another runner and `macos` able to fail the run (`rule_macos`), no pull requests (`rule_triggers`) |

## Mutants

### Hand list

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-walks/src/check.rs` | `if on(Check::InwardBeforeFullRound) && inward && !s.full_round() {` | `if on(Check::InwardBeforeFullRound) && inward && false {` | `pneuma-walks`, `walks`, `t9_every_vector_gives_its_verdict` (J20) |

The sample lets an inward hop through before a full round, against movement rule R7; the walk vectors refuse such a hop, so T9 fails.

### cargo-mutants

None: neither step changes any Rust. The `mutants` workflow runs the whole workspace from F0.5 on, on the pinned release from F0.6.

## How this was checked

- `python3 -B -m unittest discover -s tools/tests -t tools`: every case above, as root, and the namespace and canary cases again as an unprivileged user, where `open` made a user namespace and the steps inside held no capability. Both ways of making the namespace, through a user namespace and through sudo, ran the canary inside and passed.
- The job's steps 3 to 6, run locally as the job runs them: `cargo fetch --locked`, then `offline.sh open`, then the canary and `cargo test --workspace --locked --offline --release` through `offline.sh enter`. The canary failed to connect with "network is unreachable" and to look up with "temporary failure in name resolution", and the 156 release tests passed; again from an empty Cargo home and an empty target folder, so that the fetch brought every crate, CER's included, and the build ran with no network. Outside the namespace, the canary connected and failed.
- `python3 tools/check_workflow.py` on the repository; the reader's values for both workflow files were compared with a full YAML library's (read with `on` as a string and every scalar as text), and agreed.
- `python3 tools/hand_mutants.py`: the sample was killed. cargo-mutants 27.1.0: `--in-diff` with `--shard` and `--sharding round-robin` lists the mutants of the diff's lines, a diff with no Rust exits 0, and a shard with no mutants exits 0.
- Not run: the two workflows on GitHub's runners. Whether `ubuntu-latest` makes the namespace through a user namespace or through sudo, and that its resolver answers with `EAI_AGAIN` inside it, are first seen in the job's first run; the canary fails the job if either is otherwise.

For F0.6, on 2026-12-06:

- rustup's stable channel (its manifest of 2026-11-27) names 1.100.1 (20ddd0171 2026-11-25), installed here with `rustup toolchain install --no-self-update` in the repository, which read the file's channel, profile and components. The probe printed 18.0.0 with 1.100.1 and with 1.100.0, and 16.0.0 with 1.89.0. rustup 1.29.3 read the toolchain with the `[recorded]` table beside it and said nothing of it, and passed the toolchain it chose to the processes it started, as `RUSTUP_TOOLCHAIN`.
- `python3 -B -m unittest discover -s tools/tests -t tools`: every case above, J30 with the pinned rustc here.
- `python3 tools/toolchain.py check` passed here; with `RUSTUP_TOOLCHAIN=1.89.0` it failed, naming 1.89.0 and 16.0.0. `report` with `RUSTUP_TOOLCHAIN=stable`, which is 1.100.0 here, said older than the pin and passed. `jobs` passed on the repository.
- The `rust` job's steps on the pin: format, clippy, debug and release tests; the `stable` job's Cargo steps with `RUSTUP_TOOLCHAIN=stable` (1.100.0 here, not the newest); the `no-network` job's steps as in F0.5, now on the pin; the `msrv` job's check and the `deny` job's check with `+1.89.0`; the `purity` and `scan` jobs' commands; the hand list.
- The `macos` job's commands could not run on macOS here. `cargo check --workspace --all-targets --locked --target aarch64-apple-darwin` on the pin passed on Linux, and the spike's tests passed as the job runs them, on Linux.
- Both workflow files read the same through this repository's reader and a full YAML library.
- Not run: the workflows on GitHub's runners, the manual run with `stable_fails` that shows a failing `stable` job leaves the run passing, and the `macos` job on `macos-latest`. They are first seen in the first runs after a push.

On GitHub's runners, on 2026-12-06, the checks F0.5 and F0.6 could not run here:

- The push run of commit 09fab93 (run 47652809240) passed all ten jobs. The `rust`, `no-network` and `macos` jobs each printed `rustc 1.100.1 (20ddd0171 2026-11-25)` and the check's two lines, the second `char::UNICODE_VERSION is 18.0.0, as recorded beside the pin`, on `ubuntu-latest` and on `macos-latest`. The `no-network` job's canary failed to connect inside the namespace and its release tests passed there.
- The manual run with `stable_fails` set (run 47653169088) failed the `stable` job and passed the run; the other nine jobs passed.

For the F0 review's fixes, on 2026-12-06:

- `python3 -B -m unittest discover -s tools/tests -t tools`, as root, with J2 and J3 making namespaces here; `cargo test -p pneuma-scan --test workflows` (J45).
- Each new case failed on the code before its fix: J34 and J36 with `RUSTUP_TOOLCHAIN` unread in run text, J45 with the toolchain tests' step removed from `ci.yml` and the workflow test's step given `if` (`check_workflow.py` and `toolchain.py jobs` failed on the same file), J42 with the verdict on either attempt, J46 with the old `close`, and J25 with a zero timeout taken.
- Hand mutants of the boundaries, each killed: the release line unanchored, the probe's exit status ignored, releases compared as text, any runner but macOS taken for Linux, the step right after the open left unread, only the release tests counted before the canary, and the enter shell compared after trimming.

For F1.4, which adds `after` to the hand list, on 2026-12-06:

- `python3 -B -m unittest discover -s tools/tests -t tools`, J23 and J24 with the `after` cases among them; `python3 -B tools/hand_mutants.py --check` and `python3 -B tools/hand_mutants.py` on the repository's list: the sample and the rule engine's four entries killed, each by its own case. A check outside the runner put each entry's change into `conformance.json` and found that only its named case changed.

For E42-T10, the test report, on 2026-12-13:

- `python3 -B -m unittest discover -s tools/tests -t tools`: J47 to J52 and every earlier case, on macOS, where J1 and J22 fail as before (no `unshare`, and `/private/var` for `/var`); `cargo test -p pneuma-scan --test workflows` (J45) with the prefixed steps.
- `tools/test_report.py run` over `cargo test --locked -p pneuma-codes -p pneuma-walks` with the pinned release: 38 tests read, each `ok` with its package and target, as many as libtest printed. Over the report tool's own tests, its 11 tests.
- `development/tools/plan_walk.py`'s download of a run's artifact through `gh`, on a `mutants.out` artifact of run 49031551390: the bytes matched the sha256 GitHub's record gives it.
- Both workflow files read through this repository's reader and through Ruby's YAML library.
- Not run: the jobs on GitHub's runners, so the first artifacts `test-report-<job>`, their upload with the prefix inside the namespace, and the action's retention are first seen in the first run after a push.

For E01-T07, the macOS job that cannot fail the run, on 2026-12-24:

- `python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py`: J53 and every earlier case of the toolchain rules, J38 and J40 as changed among them; `python3 -B tools/toolchain.py jobs` on the repository.
- Seen before the change: on pull requests 62 to 66 and 68 the `macos` job was cancelled with no step run and no runner named, and each run was marked failed with every other job passed.
- Not shown: that GitHub counts a job it cancels for want of a runner as it counts a failed one under `continue-on-error`. Its documentation says the line keeps a run from failing "when a job fails". The first run after this change in which no runner comes shows it, and the ticket's Result records what it showed.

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
11. **The workflow test's place.** Reading: Python with its own reader of the YAML this repository writes, run as the job's first command after the pin's install and check, so the job checks its own shape every time it runs; the reader refuses whatever it does not take, so it cannot misread a workflow into passing. Its step is required in turn by `rule_guards`, which the `rust` job runs, and by J45, which `cargo test` runs, so removing it fails a run.
12. **Skipped or soft steps.** The plan says the job fails if the canary connects. Reading: the fetch, the open, the canary and the tests may carry no `if` and no `continue-on-error`, and the job neither, since either would let the job pass without them.
13. **A workflow of its own for mutants.** A schedule in `ci.yml` would start every job in it each night. Reading: `.github/workflows/mutants.yml`, with the manual trigger and pull requests, and no push trigger, as the plan's table gives. Its schedule was removed by the owner's decision of 2026-12-09 (reading 23).
14. **Shards.** Reading: eight shards, round-robin, so each holds about an eighth of every crate's mutants; the same eight on a pull request, where most shards find no mutant in the diff and pass at once.
15. **Timeouts.** The spike left to this step how the workspace run counts a timeout. Reading: as a failure, like a missed mutant, since a mutant the tests catch only by running out of time is not shown caught; cargo-mutants' own timeout, set from each baseline, stands; a mutant that can only run forever is excluded in `.cargo/mutants.toml` with that reason (spike, reading 8).
16. **Two jobs.** The plan's `mutants` job runs cargo-mutants and the hand list. Reading: two jobs in one workflow, `mutants` in shards and `hand-mutants` once, on the same triggers, so the hand list neither waits for nor repeats in a shard.
17. **How an entry names its test.** The plan says "test that must fail". Reading: a package, a target and a test's full name, run with `--exact`, so one entry names one test and no filter can match more.
18. **What killed means.** Reading: the mutant builds, and its test, as the only test run, fails or dies before its summary. A mutant that does not build, a timeout and a failure of Cargo without the test failing are not killed and fail the run, since none shows that the test notices the change.
19. **A baseline per entry.** Reading: each entry's test runs first on the unchanged copy and must pass as the one test run, so a misspelt name or a test already failing cannot count as a kill.
20. **A copy, not the checkout.** Ayva's runner edits files in place and puts them back. Reading: a copy under `target/hand-mutants/src`, kept up to date by content, building into `target/hand-mutants/target`, so a run stopped halfway leaves the checkout as it was, and a later run rebuilds only what changed and never builds from a stale mutant.
21. **The timeout.** Reading: 900 seconds for each Cargo call, Ayva's limit, which `--timeout` changes.
22. **When the hand list runs.** Reading: with the `mutants` workflow, on demand and on every pull request; a push to the main branch is checked by the run started at the end of its milestone, and a change to rule text is checked with `python3 tools/hand_mutants.py` before it is pushed.
23. **The mutation policy** (question 22). Reading: as the default says, cargo-mutants per crate before it lands, every survivor killed or explained in `.cargo/mutants.toml`, the workspace every night and the diff on pull requests, and a hand list for rule text. Default taken on 2026-12-06 under the owner's approval of recommended defaults (2026-12-05). The owner's decision, 2026-12-09: the workspace run is started by hand at the end of each milestone, not every night; the rest of the default stands ([docs/decisions.md](../decisions.md)).

F0.6 takes no default of foundation section 12; these are its own readings.

24. **Which release.** The plan says "the stable one current at F0.6". Reading: 1.100.1, the newest release in rustup's stable channel on 2026-12-06, a point release after 1.100.0.
25. **Where the Unicode version is recorded.** The plan says "beside the pin". Reading: in `rust-toolchain.toml` itself, in a `[recorded]` table beside rustup's `[toolchain]`, so the two values live in one file and change in one commit; rustup reads only its own table. A comment would hold the value as well but could not be read as data.
26. **How the check learns the Unicode version.** rustc reports none. Reading: the check builds and runs a three-line program with the rustc the job uses, in the repository's folder so that rustup chooses that rustc, and compares what it prints.
27. **How a pinned job installs the pin.** Reading: `rustup toolchain install --no-self-update` with no toolchain named, which installs what the file names (rustup 1.28 and later), rather than an action given the release, so the release is written once; `--no-self-update` keeps rustup as the runner has it.
28. **Which jobs are pinned.** The plan names `rust`, `vectors`, `no-network` and `scale`. Since the file chooses the toolchain for every `cargo` and `rustc` run in the checkout, a job that installs another release with an action runs the pin all the same, or installs it on first use. Reading: every job that runs Rust installs and checks the pin, so `purity`, `scan`, `mutants`, `hand-mutants` and `macos` join the plan's; `scale` is pinned since F6.3 added it (section 13); `msrv` and `deny` keep 1.89.0 and `stable` the newest release, each naming its own.
29. **The vectors job.** It runs no Rust yet. Reading: it installs and checks the pin anyway, as the plan names it, so a generator that later builds or runs Rust uses the same release.
30. **Prints and compares.** The plan says each pinned job prints `rustc -V` and a step compares it with the file. Reading: the job's first command installs the pin and its second prints `rustc -V` and runs the check, which compares the release and the Unicode version; nothing that could run Rust comes before them.
31. **The jobs with their own toolchain.** Reading: `msrv` and `deny` name `+1.89.0` in every `cargo` command, since a bare one would run the pin; `deny` stays on 1.89.0, whose Cargo gives cargo-deny the graph, as before.
32. **What the stable job runs.** The plan says "the rust job's steps on the newest release". Reading: the `rust` job's Cargo steps, equal step for step, after `dtolnay/rust-toolchain@stable` and with `RUSTUP_TOOLCHAIN: stable` on the job, which rustup puts before the file; not the pin's install and check, which would fail whenever a new release is out, nor the toolchain tests, which do not depend on the release. It prints `rustc -V` and the report instead.
33. **The early warning on Unicode.** Reading: the report says how the newest release's Unicode version differs from the recorded one and, on GitHub, adds a warning annotation, since nothing fails on it until the term index's test lands.
34. **Cannot block a merge.** Reading: `continue-on-error: true` on the job, so its failure leaves the run passing; no job needs it; and it is never a required check, which branch protection decides outside the repository's files and which the owner keeps (open question).
35. **The deliberate failure.** The plan checks it "once by a manual run". Reading: a manual trigger with a boolean input, `stable_fails`, false by default, plants `exit 1` in the `stable` job; push and pull-request runs carry no inputs, so the step never runs there, and the check can be repeated without editing the workflow.
36. **The macos job's toolchain.** The plan does not say. Reading: the pin, which the file chooses there in any case, checked as on Linux, so macOS and Linux differ only by platform.
37. **The spike's tests on macOS.** Reading: `cargo test --locked` with the four spike crates in a debug build, as `cargo test` runs them, where the all-pairs depth test stays ignored; Node 22 is set up, so the codes round trip runs as on Linux. The rule asks only that the four crates' tests run after the check, so later steps add the vault's tests and the spine beside them.
38. **The macOS runner.** Reading: exactly `macos-latest`, as the plan says, which follows GitHub's newest macOS image; the rule refuses a pinned image label.
39. **Python in every pinned job.** Reading: `actions/setup-python` 3.13 in each job that runs the check, as the other tools run on, rather than the runner's own Python (`tomllib` needs 3.11).
40. **Where the rules run.** Reading: `tools/toolchain.py jobs` runs through the toolchain tests (J33) in the `rust` job, before its Cargo steps, as the `no-network` job runs its own workflow test first. A test that is not run proves nothing, so each tool's tests are themselves required: `rule_guards` keeps every job's tools' tests as its third command, the workflow test's `rule_guard` keeps the toolchain tests that hold `rule_guards`, and J45, a Rust test, keeps all four from `cargo test`, which the `rust`, `stable` and `no-network` jobs all run, so dropping the tools' tests unseen would take dropping the workspace's tests from all three as well. The vectors job's reference-package tests join the three the plan names, as the same kind of step.
41. **One copy of a repeated line** (F1.4). Foundation 2.5's hand list names a file, a text and its replacement, and this contract held the text to one occurrence. A vector file repeats a rule set's lines in every case built from that set, and a hand mutant on rule text must change one named case. Reading: an optional `after`, a text that occurs once in the file, such as the case's `"name"` line; the change goes at the first occurrence of `old` after it. An entry without `after` keeps the rule of one occurrence, so a mutant still names exactly one place, and `--check` reports each entry that does not.

E42-T10 takes no default of foundation section 12; these are its own readings.

42. **Plain output, not JSON.** libtest's JSON output needs `-Z unstable-options`, which the pinned release refuses. Reading: the report is read from libtest's plain output and unittest's verbose output, which both releases print in the shapes 12.3 reads, and a line it cannot read leaves a test out of the report, so a capture that names it is refused rather than taken.
43. **A prefix, not a pipe.** A pipe into `tee` would hide the command's exit status from a step that does not set `pipefail`, and GitHub's default shell does not. Reading: a prefix that runs the command itself and exits with its status, so every step fails exactly as it did, and its text names the command whole.
44. **Which vector files the job read.** The jobs do not trace their reads. Reading: every file under `spikes/vectors/`, in the jobs whose tests read them, `rust`, `macos`, `vectors` and `no-network`; `purity`'s tests read fixtures of their own.
45. **The upload in the no-network job.** An action runs in the runner, not in the namespace, and needs the network. Reading: the write step runs in the namespace, and the upload is the one step allowed outside it after the open, only after every test step and only as an action with no command of its own.
46. **How long a report is kept.** Reading: 90 days, the most a public repository allows, which the action lowers to the repository's own limit; when it expires, a capture that names a test is no longer verified (ticket records, section 3).
47. **The run's values in the namespace.** On GitHub's runners the namespace is entered through `sudo`, which drops the environment whatever `--preserve-env` asks, so `GITHUB_JOB` and the run's values never reach a step inside it, and the first run on the runners wrote no report. Reading: the `no-network` write step sets `GITHUB_JOB`, `GITHUB_RUN_ID`, `GITHUB_RUN_ATTEMPT`, `GITHUB_SHA` and `GITHUB_EVENT_NAME` in its own script, from expressions GitHub fills in before the script runs, so the report carries them in either way of entering the namespace.

E40-T07 takes no default of foundation section 12; this is its own reading.

48. **The Epic 40 spike in the vectors job.** The ticket asks that CI's `vectors` job run the spike, so that the epic's claims can cite a capture. Reading: a step after the reference package's tests, by the prefix of section 12.2, runs `tools/tests/test_spike_epic40_query.py`, one of whose tests runs the spike's script itself and requires it to pass. A ticket cites the test by its id in `test-report-vectors`. The script's run is not a step of its own, since its output names no test the report could read. The step is not one of `rule_guards`' third commands. The test file checks that the job keeps it, with no `if`, `continue-on-error` or `shell`, which a local run of every test in `tools/tests` catches when the step is gone; CI itself cannot, since the check runs in that step.
49. **The moved design-system evidence pilot.** At `965a967` the vectors job ran the design-system pilot tests and kept them in `test-report-vectors`. The sibling design-system repository now owns that pilot, its tests and their CI report. It uses a pinned Pneuma reference and the same reporting tool. The vectors job here continues to run the Epic 40 integration spike.

E24-T05 takes no default of foundation section 12; this is its own reading.

50. **The thin MCP spike in the macos and deny jobs.** The spike lives outside the workspace, with its own `Cargo.toml` and `Cargo.lock`, so no workspace step builds or checks it, and its ticket's claims need a capture. Reading: its tests run in `macos`, after the spine, by the prefix of section 12.2, on the platform of its first client and in a job with no mirror to keep (`stable` repeats only the `rust` job's Cargo steps), and a record cites a test by its id in `test-report-macos`, `pneuma-mcp-thin::stdio::<name>`. `deny` checks the spike's graph with the repository's `deny.toml` (`--config deny.toml`, an option of cargo-deny itself, before `check`), reads the spike's tree once so that a lock or fetch failure fails the step, and then requires `cargo tree -i chrono` to fail, as foundation 11's MCP server row asks. That command stays the step's last, since `bash -e` does not stop at a command negated with `!`, and only the script's last status carries its failure. cargo-deny 0.22 refuses `--config` after `check`, so the option stands before it. Neither step is one of `rule_guards`' third commands, and no rule of sections 3 or 10 names them; dropping one is caught only by its ticket's citation, which would name a test or job that no longer runs it.

E22-T04 takes no default of foundation section 12; this is its own reading.

51. **The render probe in the macos job.** The probe renders hostile records in WKWebView, which only macOS has, and its ticket's claims need a capture. Reading: a step after the thin MCP spike's, by the prefix of section 12.2, runs `python3 -B -m unittest discover -s spikes/render-probe -p 'test_*.py' -v`, and a record cites a test by its id in `test-report-macos`, `test_render_probe.<class>.<name>`. The tests build `probe.swift` with the runner's own Xcode (`xcrun swiftc`) into a temporary folder and listen on 127.0.0.1 only. On macOS they never skip: a missing `xcrun` or `swiftc`, a build that fails, a listener that cannot bind or a web view that does not load fails them with a message naming which, so the job cannot pass them unrun. As with reading 48, the step is not one of `rule_guards`' third commands and no rule of sections 3 or 10 names it; the probe's test file checks that the job keeps it, with no `if`, `continue-on-error` or `shell`.

E22-T01 takes no default of foundation section 12; this is its own reading.

52. **The MCP probe in the macos, deny and msrv jobs.** The probe lives outside the workspace, with its own `Cargo.toml` and `Cargo.lock`, as the thin MCP spike does, and its ticket's claims need a capture. Reading: its tests run in `macos`, after the thin MCP spike's and any later spike's, by the prefix of section 12.2, and a record cites a test by its id in `test-report-macos`, `pneuma-mcp-probe::stdio::<name>` or `pneuma-mcp-probe::lib::<path>`. `deny` checks the probe's graph as reading 50 checks the spike's: `--config deny.toml` before `check`, the tree read once, and `cargo tree -i chrono` last and required to fail. RULE-22-01 also asks that the probe build on 1.89, so `msrv` runs `cargo +1.89.0 check --manifest-path spikes/mcp-probe/Cargo.toml --all-targets --locked` after its workspace check. The thin MCP spike is not added to `msrv`: reading 50 and its ticket ask only for `macos` and `deny`, and nothing in this contract treats the two alike there, so whether it joins is a choice for its own epic. The three steps carry no `if` and no `continue-on-error`. None is one of `rule_guards`' third commands, and no rule of sections 3 or 10 names them; dropping one is caught only by its ticket's citation.

E43-T01 takes no default of foundation section 12; these are its own readings, from its pull request's first `mutants` runs (49794719867 and 49832528928), in which every shard failed.

53. **A memory limit on each shard.** In both runs the same four shards of eight, 1, 3, 4 and 7, stopped between 20 seconds and 7 minutes after their baselines, each while a mutant's tests ran: GitHub's runner received a shutdown signal, and where the log shows it the kernel had killed cargo-mutants (exit 137). The logs do not name the mutant in flight. Run locally, mutants of the copied crates whose loops never end and grow a list each time round, such as `Big::is_zero` made always false in `pneuma-coordinate`, took a test binary past 4 GB in seconds; the runner has 16 GB. No shard's log shows a full disk, and the shards that finished took 66 to 148 minutes of their 300. Reading: the step runs `ulimit -v 8388608` before cargo-mutants, so each process it starts, Cargo, rustc and each test binary alike, may hold 8 GiB of address space, and a test binary that asks for more gets an allocation error and aborts. cargo-mutants counts that as a failing test, so the mutant is caught, which it is: its tests fail rather than end. The limit applies only to the `mutants` job. A test that needs more than 8 GiB would fail every run, baseline included, and none does.
54. **A time bound in the copied crates' tests.** The same runs timed five mutants out, each a loop that no longer advances (a cursor stepped by `*= 1`, a `>=` on an unsigned exponent, a merkle loop whose `&&` became `||`), and cargo-mutants set each timeout from the baseline, at 1,213 to 1,587 seconds, so a shard spent almost an hour on two. A timeout fails the run (reading 15), and these mutants cannot finish. Reading: every test binary of `pneuma-evidence`, `pneuma-coordinate` and `pneuma-log`, unit tests included, has a test named `a_bound_stops_a_run_that_hangs`, which sorts first, so libtest starts it first, and which starts a thread that ends the process with a failure after 120 seconds; each binary takes under 10 seconds unmutated. A hanging mutant so fails its tests after two minutes and is caught. The crates' mutants are not excluded for it: the bound shows the change, as a timeout does, without failing the run. `pneuma-store`'s unit tests have the bound too, since the next run (49908019824) timed out one of its mutants there, `push_lines` with `last < from` made `==`, which reads a log that goes back for ever; its integration tests have none, since no mutant hung them, and its property test alone takes up to 160 seconds unmutated on CI.
55. **Mutants that only root can show.** Run 49908019824, the first with readings 53 and 54, had no shard stopped and one timeout. Of the mutants it missed in `pneuma-store`, three change only what the store does for root: `give_to_store_owner` made to do nothing, or to skip only for root (`!=` made `==`), and `owns` made always true. As any other user the first two leave `LOCK` as it was, and the third is true of every file that user can make, so no test can tell them apart unless it runs as root; the crate's tests do so then (a `LOCK` root creates belongs to the owner of `log.db`; a reader of another user's `log.db` reads it as an immutable file), as `ci.yml`'s `no-network` job runs them. Reading: `.cargo/mutants.toml` excludes the three from the steps that run as the runner's user, and each shard's last step runs them under `sudo`, with the same 8 GiB limit, `--no-config` and the config's other two settings given on the command line, each shard its share, after `cargo fetch --locked` and with `CARGO_NET_OFFLINE=true`, since `sudo` drops the environment that reaches CER; it runs unless the run was cancelled, so a miss in the steps before it does not hide its result. Running every mutant as root instead would lose the cases that only another user shows (a file root can read whatever its mode). cargo-mutants 27.1.0 selects a struct-field mutant (`delete field … from struct … expression`) whatever `--re` or `exclude_re` says, so this step runs the store's three that remain, which the steps before it run and catch too, and an equivalent one cannot be excluded: `import`'s fold of the export's lines named one option and took the rest from `VerifyOptions::default()`, and now names both with the same values, so the mutant that dropped the named one, whose only effect was on a report the fold never makes, is gone.

E22-T03 takes no default of foundation section 12; this is its own reading.

56. **The keychain probe in the macos and deny jobs.** The probe holds a synthetic vault's recovery key in a macOS keychain, which only macOS has, and lives outside the workspace with its own `Cargo.toml` and `Cargo.lock`, as the MCP probe does; its ticket's claims need a capture. Reading: its tests run in `macos`, after the MCP probe's, by the prefix of section 12.2, and a record cites a test by its id in `test-report-macos`, `pneuma-keychain-probe::restore::<name>` or `pneuma-keychain-probe::ci::<name>`. Each test makes its own keychain file in a temporary folder with a password drawn for it, tells Keychain Services to show the process no dialog, and deletes its items and the file at the end, pass or fail; none reads or changes the runner's login keychain, default keychain or search list. `deny` checks the probe's graph as reading 52 checks the MCP probe's, with `cargo tree -i chrono` last and required to fail. The probe is not added to `msrv`: its ticket asks for no 1.89 check, though `cargo +1.89.0 check` passes on it. Neither step carries `if` or `continue-on-error`, and neither is one of `rule_guards`' third commands; the probe's own `ci` tests check that both steps are there, with no `if`, `continue-on-error` or `shell`.

E19-T01 takes no default of foundation section 12; this is its own reading.

57. **The client probe in the vectors job.** The probe's scripted chats run headless Claude Code on the owner's own login, which no runner has, so CI cannot run them; its ticket's claims can still cite the tests of what reads their payloads. Reading: a step after the Epic 40 spike's, by the prefix of section 12.2, runs `python3 -B -m unittest discover -s spikes/clients -p test_compare.py -v`, and a record cites a test by its id in `test-report-vectors`, `test_compare.<class>.<name>`. The tests use synthetic payloads only and start no client; one checks `compare.py`'s normalisation against `spikes/vectors/match/normalise.json`. Only `test_compare.py` is named, so test files that other tickets add under `spikes/clients/` run only where their own steps name them. As with reading 48, the step is not one of `rule_guards`' third commands and no rule of sections 3 or 10 names it; the test file checks that the job keeps it, with no `if`, `continue-on-error` or `shell`.

E19-T04 takes no default of foundation section 12; this is its own reading.

58. **The capture-card probe in the macos job.** The probe is a stdio MCP server in Python with a local view, standard library only, and its ticket's claims need a capture. Reading: its tests run in `macos`, after the keychain probe's, by the prefix of section 12.2, and a record cites a test by its id in `test-report-macos`, `test_card.<Class>.<name>`. They need no host and start none: they drive the server over stdio and in process on synthetic text, and run the view's script in Node, which the job sets up, against a stand-in host; with `CI` set a missing Node fails them rather than skipping. `macos` is chosen over `vectors` because the hosts it checks run on the Mac and the other probes' tests are there. The step carries no `if`, `continue-on-error` or `shell`, and is not one of `rule_guards`' third commands; the probe's own test checks that it is there.

E22-T02 takes no default of foundation section 12; this is its own reading.

59. **The signing check in the keychain probe.** E22-T02's tests are the keychain probe's `signing` tests, so the step of reading 56 runs them and a record cites a test by its id in `test-report-macos`, `pneuma-keychain-probe::signing::<name>`. Each makes its own throwaway keychain as reading 56's tests do, and makes a self-signed code-signing certificate in it with the runner's `/usr/bin/openssl` and `/usr/bin/security`, its key passed between them in memory; the keychain, the key and the certificate's files are deleted at the end, pass or fail. Two build the MCP probe for release once, with `cargo build --manifest-path spikes/mcp-probe/Cargo.toml --locked --release`, whose crates the MCP probe's step has fetched, and sign a copy of it, never the build itself. Nothing is added to the runner's trust settings, so the runner's `codesign`, like the Mac's, finds no identity in the untrusted certificate; the copy signed ad hoc is the one verified with `codesign --verify --strict`. The owner's one signed run, `sign_once`, trusts the certificate in the person's own trust settings, so it is ignored: the step skips it, and the report gives it as `ignored`. The other tests of that run give it a stand-in trust step that changes nothing. No step is added and no rule names the tests.

E24-T08 takes no default of foundation section 12; this is its own reading.

60. **The trial setup in the macos job and a windows job.** The setup writes hook commands that each client runs through its own shell, `cmd.exe` on Windows, and makes a private folder through Windows' own access lists, so tests on one platform say little about the other. Reading: its tests run in `macos`, after the thin MCP spike's, whose debug build they use, and in `windows`, a job on `windows-latest` that builds the server and runs only them. Both use the prefix of section 12.2, and a record cites a test by its id in `test-report-macos` or `test-report-windows`, `test_setup.<Class>.<name>`. `windows` is a pinned job (section 7) and keeps a report without `--vectors`, since it reads none. Its steps that are compared with the rules name `bash`, so that each command's failure stops the step. The tests use throwaway folders and scripted hook inputs, and start no client. They do not qualify the workspace on Windows, which is [Epic 32](../../development/epics/epic-32-windows-linux-and-mirror/README.md)'s.

61. **The macos job cannot fail the run.** The plan made `macos` a job like the others, and reading 12's kind of rule kept it from failing softly. On 2026-12-24 the owner said, of runs failed only because no macOS runner took the job: "with this issue with mac lack of runner, happy we leverage windows or linux for now", and then asked for the job to be made unable to fail a run. Reading: `continue-on-error: true` on the job and nothing needing it, as for `stable`; the job stays pinned and its steps stay hard, so when a runner comes the job itself still fails on a wrong rustc or a failed test; a record that cites it still needs it to have passed. "For now" is the owner's, so the line is expected to go when runners are to be had.

## Done when

- `python3 -B -m unittest discover -s tools/tests -t tools` passes every case above but J45, which `cargo test -p pneuma-scan --test workflows` passes.
- Each tool's tests run in their job, and dropping or softening a step that runs them fails a rule (J43, J44, J45).
- `python3 tools/check_workflow.py` passes on the repository, and fails with the canary removed or moved after the tests (J9, J10).
- The `no-network` job's canary fails to connect before the tests run, and the release tests pass with no network.
- `python3 tools/hand_mutants.py` reports the sample mutant killed, and a listed test that survives fails the run (J20, J21).
- Every rule of the workflow test fails a case when removed (J17).
- `python3 tools/toolchain.py check` passes in every pinned job, which prints `rustc -V` first; `python3 tools/toolchain.py jobs` passes on the repository (J30, J33).
- Every rule for the jobs that use the pin fails a case when removed (J40).
- `stable` runs on the workflow's triggers and cannot fail the run; a manual run with `stable_fails` shows its failure leaving the run passing, once.
- `macos` checks the workspace and runs the spike's tests on `macos-latest` on the workflow's triggers, and cannot fail the run (J53).
- Each job of 12.1 writes `target/test-report.json` and keeps it as `test-report-<job>`, and a step that runs tests fails exactly when its command does (J47 to J52).
- Every reading has a default.
