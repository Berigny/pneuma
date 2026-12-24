# Pneuma development workspace

Start at the [audit roadmap](roadmap.md), [next tickets](status.md), [build phases](phases.md) and the [epic index](epics/README.md). The design is [docs/design.md](../docs/design.md); its section 10 sets the phases. The Rust foundation's plan is [docs/foundation.md](../docs/foundation.md), with its steps in [docs/foundation-steps.json](../docs/foundation-steps.json). The rules for changing the repository are in [AGENTS.md](../AGENTS.md).

Read the ticket, the epic README, the epic contract and the claim register, then the synthesis and cited findings. An epic contract is the epic's `epic-NN.contract.yaml`. A crate contract is a spec under [docs/contracts/](../docs/contracts/README.md), such as the reason or grades contract; the CI contract there belongs to no crate. The epic contract owns the epic's acceptance rules. For a foundation step it restates foundation section 7.1 and docs/foundation-steps.json; where they disagree, those two win and the epic is wrong. The SPL plan expresses dependencies and closure. Each ticket records its verification and result.

Before building, review the findings, resolve the decisions the ticket needs and agree its scope with the owner. Record scope changes in the epic before implementing them. The owner's decisions go in [docs/decisions.md](../docs/decisions.md), with their dates.

## Work a ticket with its record

pneuma is built with the logic it ships (design section 10, "Built with its own logic"). Each ticket is a subject: its record block is the ticket's evidence record, walked through the same eight positions and the same constraint and adaptation passes as a subject walk ([ticket records](ticket-records.md), [subject walk contract](../docs/contracts/subject-walk.md), [docs/proposed.md](../docs/proposed.md)). Any agent given a ticket, of any make, follows these steps. They also make the work checkable: each step leaves something in git or CI that a reviewer can read.

### 1. Take one ticket that is ready

A ticket is ready when the plan says so: `hence query explain ready-<task> <plan.spl>` concludes it, or the epic README lists it as next. Without Hence, `python3 -I development/tools/plan_walk.py --no-hence <plan.spl>` still runs the plan on pneuma's engine. Take one ticket. Do not start a ticket whose dependencies are open, and do not widen it to neighbouring tickets.

### 2. Read before writing

In this order: [AGENTS.md](../AGENTS.md); the ticket; the epic README, contract and claim register; the design sections and contracts the ticket links; and the [decisions](../docs/decisions.md) it cites. Where the ticket and the design disagree, the design wins: stop, and report the difference instead of choosing.

### 3. Open the record first

If the ticket has no record block, add one from the [template](ticket-template.md) before any code, in a commit of its own, so the history shows the claims came before the work. One `[[claim]]` per acceptance criterion; list as artifacts the files the work will change, with `section` for a part of a Markdown file. Leave the record unpinned: no `commit`, no `sha256` and no `captured`. Its status is then unknown, which is correct for open work.

### 4. Walk the ticket through the ontology

Fill the record and plan the work by position. Constraint is what a pass requires; adaptation is what can give way within it (design section 2).

| Position | Ask | Where it goes |
|---|---|---|
| 0 Origin | Why does this ticket exist, and from what request? | `subject`, `context`, `goal`; the ticket's Notes |
| O (constraint) | What must hold before the work: dependencies done, AGENTS.md rules, fixed rules in the design and contracts? | The plan's ready rule; checked, never assumed |
| X (adaptation) | What may give way: defaults, exceptions, choices left open, the owner's decisions? | Scope agreed with the owner; `docs/decisions.md` |
| 1 Distinction | What exactly is claimed delivered? | One `[[claim]]` per acceptance criterion |
| 2 Relation | Which files, sections, tests and rules support each claim? | `artifacts`, and the tests that check them |
| O (constraint) | What is checked: pinned hashes, and CI runs that GitHub's record confirms | `sha256` at close; `captured` |
| X (adaptation) | What would overturn each claim: a changed artifact, a dispute, an upstream block | The overturn conditions; `disputed` if a claim proves false |
| 3 Manifestation | What status follows? | Derived by `plan_walk.py`, never written |

A ticket that changes how pneuma itself works, such as a new rule version or a decision, continues on the transformative path: 4 Variation (what alternatives were open), 5 Regulation (what rule or decision selected one), 6 Coupling (what else the change touches) and 7 Actualisation (where the change shows as stable: tests, vectors, a hash). Say these in the Result.

### Aim for the full score

Aim each ticket at the full score of design section 5: a faithful copy, well linked, checked and used. It never means correct, and it is never a gate. A ticket's record is graded like any record, on three factors. Each counts items; 1 or 2 items give level 1, 3 to 5 level 2, and 6 or more level 3. The lowest level sets the grade, so no factor makes up for another. A grade is counted by `plan_walk.py` ([E42-T12](epics/epic-42-plan-with-own-logic/tickets/E42-T12-ticket-grades.md)), never written.

| Factor | One item per | What you do for it |
|---|---|---|
| Intact | Check passed: the record is valid; its subject, context and goal match the plan; every claim has artifacts and each is pinned; every pin matches at the commit; the record names its commit; the Result names that commit and a cited run. A pin that does not match sets intact to 0 | Pin every artifact at close, keep the pins true, and name the commit and run in the Result |
| Linked | Link resolved: each claim named for its epic's contract rule; each artifact `section` in the design or a contract; each dependency in the task's ready rule; a citation of the decisions log; each later ticket that depends on it or cites it | Name each claim for the rule it serves and pin the section that states that rule |
| Constraint-and-adaptation | Constraint: each CI job that GitHub's record confirms for a claim. Adaptation: the record's commit merged into main, Hence's completion of the task, the epic handoff's acceptance, and each later task completed on top of it. 0 if either half is empty | Cite every job that checks a claim; the uptake comes from the owner and later work |

A ticket at close can reach intact and linked at level 3, with constraint from its CI jobs and adaptation from the merge, so it starts at established at best. Durable and the full score come only with uptake: the handoff and later tickets building on it. A disputed claim marks a thin ticket disputed, as a standing contradiction does a thin record; the claim itself is defeated either way. `plan_walk.py` prints each ticket's grade under its status, with its counts, its lowest factor and what would raise it. A revision should raise the lowest factor rather than polish the others: re-pin what changed, link a claim to the rule it serves, or add the capture that is missing.

### 5. Keep the evidence classes apart

- A check you ran yourself goes under `checks`. It is recorded and supports nothing.
- Only a CI run on GitHub, confirmed by GitHub's own record at the pinned commit, goes under `captured`. Never paste a tool's output as evidence.
- Never write a status, tick an acceptance box before CI passes, or edit a pinned record to make it pass. If a claim turns out false, add `disputed` with the reason and keep it.
- Inferred stays inferred: a model's suggestion, a similarity match or a summary is never a checked fact (design section 9).
- Use the plain words. Internal terms appear only in design section 2, and the leak scan refuses them elsewhere.

### 6. Build, then close on CI

Work on a branch named for the ticket and open a pull request; the owner merges it. Merge with a merge commit, never a squash or a rebase, so the commit a record pins stays in main's history. When CI passes on the commit to be pinned:

```sh
python3 -I development/tools/plan_walk.py --at <commit> --pin development/epics/epic-NN-*/tickets/ENN-TNN-*.md
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
cargo run --locked -p pneuma-scan -- leak
```

Then cite the run and its jobs under each claim's `captured`, and write the Result: the revision, the run, what was not run, and anything changed from the ticket. `hence task complete` runs on the owner's Mac (below); an agent without Hence leaves it to the owner and says so.

#### Milestone batches

Under [E51-T05](epics/epic-51-first-users-sooner/tickets/E51-T05-process-tiers.md), independent ready tickets in **one** of the following groups may share a milestone branch, a passing run and a single records follow-up. Each ticket still opens with its own record and closes by section 6. All ordinary CI jobs still run. The saving comes from testing and pinning the group together.

| Process | Eligible paths | Before the milestone |
|---|---|---|
| Product | `plugins/pneuma/`, `spikes/clients/` | Run the affected interface and integration tests |
| Experiment | `spikes/assistant-eval/`, `spikes/lasting-facts/`, `spikes/render-probe/`, `spikes/similarity/`, `spikes/term-fingerprint/` | Run the isolated spike checks |
| Full | All others, including all `crates/`, `rules/`, `evidence/`, `scan/`, manifests at the root, tools, workflows, plans and policy | Every current check and full ticket procedure |

1. Open the individual records first. Note the full Git id of the base immediately before the group's implementation. Keep the implementation range inside one row. A change to the store, vault, rule engine, grades, verifier or scanner always takes the full path.
2. After milestone CI passes, use section 6's `--at` with the tested commit and pass all the ticket paths to one `--pin` invocation. In each closing record add `batch = { tier = "experiment", base = "<40-digit Git id>" }` before the first `[[claim]]`. Use `"product"` for the product row. Omit `batch` for the full process. Each claim needs its own pinned artifacts and the jobs that actually checked it in the common passing run. Complete each task separately through Hence.
3. Run `python3 -I tools/process_tiers.py` in a full checkout and the usual strict walker. The `scan` job checks every declared batch, including ones introduced on direct pushes. It checks ancestry, every intermediate change, both sides of moves, regular file modes and every claimed path. All changed files must be covered by the group's claims. A mixed range, missing diff or unknown path fails a batch. Use full records instead. The path check gives no evidence status and cannot substitute for the walker or named CI results.

### 7. How the work is judged

A reviewer reads the git history and the record, not the agent's account of them:

- the record came before the code, with one claim per criterion;
- every claim is strictly established or defeasibly warranted at its pinned commit, from CI captures only, and `plan_walk.py --strict` reports no problem;
- no status was written by hand, no hand check was cited as evidence, and no criterion was ticked before CI passed;
- the design's rules held: no internal terms, no model names, no words mapped to primes, codes as decimal strings, and similarity never used as evidence;
- the Result says what was not run, and any scope change is in the epic and `docs/decisions.md`;
- the ticket's counted grade, and which factor is lowest.

### Brief for an agent

Paste this, with the ticket's path, to hand a ticket to an agent:

```text
Work ticket <path to ticket> in the pneuma repository. Follow development/INITIATION.md,
"Work a ticket with its record", steps 1 to 7, and AGENTS.md. Open the record block before
writing code, in its own commit. Walk the ticket through the positions in step 4, aim for the
full score as "Aim for the full score" counts it, and keep the evidence classes in step 5 apart. Work on a branch named for the ticket and open a pull
request; do not merge it. Report what CI ran, what was not run, and any place where the
ticket and the design disagree.
```

## Work the plan with Hence

Hence runs on the owner's Mac. Run these commands from the epic directory, here Epic 07's. Replace the plan file, task name and closure literal for other epics.

```sh
hence plan validate epic-07-vault-and-spine.spl --strict
hence plan board epic-07-vault-and-spine.spl
hence task next epic-07-vault-and-spine.spl --agent engineer
HENCE_AGENT=engineer hence task complete vault-core epic-07-vault-and-spine.spl --agent engineer
hence query why-not epic-07-closure-ready epic-07-vault-and-spine.spl
```

Install Hence with `curl -fsSL https://files.anuna.io/hence/latest/install.sh | bash`, as its [getting-started guide](https://docs.hence.run/getting-started.html) says; `curl -fsSL https://hence.run/install | bash` is a short form that runs the same script. The script fetches the release from files.anuna.io and puts the binary in `~/.local/bin`; if that folder is not on your PATH, call `~/.local/bin/hence`. Hence is in beta, so record `hence --version` in every Result, and run `hence plan validate <plan> --strict` on every plan before relying on it. The [CLI reference](https://docs.hence.run/cli-reference.html) gives each command's syntax, and the source is on [Codeberg](https://codeberg.org/anuna/hence).

`--agent` is a global flag. Use `--agent engineer` for engineering tickets and `--agent reviewer` for review tickets, handoffs and finalisation; `HENCE_AGENT` and `HENCE_PLAN` set defaults for a shell. Hence's CLI reference says `task complete` reads its agent from `HENCE_AGENT`; in Hence 0.7.0, `--agent` sets it too and overrides the variable. Every `task complete` here sets both, as in `HENCE_AGENT=reviewer hence task complete finalise <plan.spl> --agent reviewer`, so either reading records the intended role. Check that the `(claims ...)` block it appends names `agent:<role>` for the intended role. A task name is the plan's `task-` literal without that prefix, and the ticket file's slug. A ready action identifies the next ticket for manual handoff. Epic 07 starts with [E07-T01](epics/epic-07-vault-and-spine/tickets/E07-T01-vault-core.md) (F4.1) and [E07-T04](epics/epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md) (F4.3) once the epic-01 and epic-03 handoffs are asserted; the rest of it waits for Epics 04 and 06.

Each plan lists its pending facts near the top: every handoff, review, claim, gate, approval, stretch-selection or overturn fact a reviewer records later has a default such as `(normally r-pending-epic-01-handoff-accepted agent-reviewer-available (not epic-01-handoff-accepted))`. The default keeps the fact false until `hence task assert '(given <fact>)'` records it, and the asserted fact beats the default. Without it, `hence plan validate --strict` refuses the plan, because a literal nothing defines is an error there. To record a fact, assert it; never delete its default. Hence 0.7.0 completes a task whose ready rule does not hold without refusing it, so check first that `hence query explain ready-<task> <plan.spl>` does not print "is NOT concluded"; it exits 0 either way.

Record the Hence version, the machine, the checked revisions and the outcome in the ticket. Use `HENCE_AGENT=<role> hence task complete <task> <plan.spl> --agent <role>` after the acceptance checks have evidence. Record unrun checks as **not run**. Every ticket opens with a record block and closes by pinning it at the commit its CI run passed and citing that run ([ticket records](ticket-records.md), [template](ticket-template.md), AGENTS.md "Tickets"). Finalisation reviews the epic contract, claim register, verification and the files the epic changed. Record the closure facts named in the plan's header only after the checks support them, each with `hence task assert '(given <fact>)' <plan.spl> --agent reviewer --task finalise`. If an overturn condition is shown to hold, assert its trigger and record the defect in the ticket. The reviewer may record the remediation fact after rechecking it, keeping the original finding.

Epics use separate SPL files. After the successor reviewer accepts the predecessor's finalisation Result, link that Result from the successor's first ticket and assert the handoff fact in the successor plan. For example, in Epic 02:

```sh
hence task assert '(given epic-01-handoff-accepted)' epic-02-rule-engine.spl --agent reviewer
```

A handoff covers the whole earlier epic. Where docs/foundation-steps.json lets a step start sooner, its ticket's Notes name the step it needs.

## Set up a Mac

These instructions cover a new checkout. [Epic 18](archive/README.md) records the original setup and validation.

Clone pneuma into a local folder and run `rustup toolchain install` there, which installs the release `rust-toolchain.toml` pins (1.100.1). The build needs no access to any other repository: the evidence store is the app's own, copied from CER at commit `015d60cd` ([NOTICE](../NOTICE); [CI contract](../docs/contracts/ci.md), section 11). Keep every token out of the repository and out of ticket Results. Install Python 3.13 as `python3`, Node 22, cargo-deny 0.22.3 and cargo-mutants 27.1.0, the versions CI uses. Then run the local checks from the repository root and keep repeat measurements under the current ticket's checks. Preserve the original [E18-T01](epics/epic-18-mac-workspace/tickets/E18-T01-mac-checkout.md) Result:

```sh
rustc -V && python3 -B tools/toolchain.py check
cargo test --workspace --locked
cargo test --workspace --locked --release
cargo run --locked -p pneuma-scan -- leak
python3 -B -m unittest discover -s tools/ref/tests -t tools
python3 -B tools/check_vectors.py
```

Epics 19 to 22 still need a Mac, client observations or a person for selected checks. Follow the current ticket dependencies.

## Preserve earlier work

[The archive](archive/README.md) lists the earlier handoffs and one-time backfill. Do not repeat it on a live plan. Keep paths stable for strict checks and compare the pinned evidence with any new revision that relies on it.

## The structural lint

From the repository root, `python3 -I development/tools/spl_lint.py --root . development/epics/*/*.spl` checks each plan's forms, ticket files, pending defaults and closure coverage, and must report 0 errors. It is an offline pre-check, not Hence. On 2026-12-08 Hence 0.7.0 for Linux passed every plan with `hence plan validate <plan> --strict` (exit 0, no errors) and replayed backfill.md in a scratch copy ([Epic 18, finding 02](epics/epic-18-mac-workspace/findings/02-hence-linux-run.md)); [E18-T02](epics/epic-18-mac-workspace/tickets/E18-T02-hence-validation.md) repeats the validation on the Mac. The only warnings are "Rule '…' has no source annotation (defaults to anonymous)", one per rule, which Hence 0.7.0 also gives its own example plan; they do not fail `--strict`. `python3 -I development/tools/plan_walk.py development/epics/*/*.spl` runs every plan on pneuma's own rule engine, checks that it agrees with Hence, and derives each recorded ticket's status ([ticket records](ticket-records.md)).

The layout follows the development-folder layout, adapted to pneuma.
