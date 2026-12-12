# Pneuma development workspace

Start at the [build phases](phases.md) and the [epic index](epics/README.md). The design is [docs/design.md](../docs/design.md); its section 10 sets the phases. The Rust foundation's plan is [docs/foundation.md](../docs/foundation.md), with its steps in [docs/foundation-steps.json](../docs/foundation-steps.json). The rules for changing the repository are in [AGENTS.md](../AGENTS.md).

Read the ticket, the epic README, the epic contract and the claim register, then the synthesis and cited findings. An epic contract is the epic's `epic-NN.contract.yaml`. A crate contract is a spec under [docs/contracts/](../docs/contracts/README.md), such as the reason or grades contract; the CI contract there belongs to no crate. The epic contract owns the epic's acceptance rules. For a foundation step it restates foundation section 7.1 and docs/foundation-steps.json; where they disagree, those two win and the epic is wrong. The SPL plan expresses dependencies and closure. Each ticket records its verification and result.

Before building, review the findings, resolve the decisions the ticket needs and agree its scope with the owner. Record scope changes in the epic before implementing them. The owner's decisions go in [docs/decisions.md](../docs/decisions.md), with their dates.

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

Clone pneuma into a local folder and run `rustup toolchain install` there, which installs the release `rust-toolchain.toml` pins (1.100.1). Give git read access to CER's private repository at the pinned commit through a credential helper, such as the macOS keychain, and keep every token out of the repository and out of ticket Results ([CI contract](../docs/contracts/ci.md), section 11). Install Python 3.13 as `python3`, Node 22, cargo-deny 0.22.3 and cargo-mutants 27.1.0, the versions CI uses. Then run the local checks from the repository root and record the results in [E18-T01](epics/epic-18-mac-workspace/tickets/E18-T01-mac-checkout.md):

```sh
rustc -V && python3 -B tools/toolchain.py check
cargo test --workspace --locked
cargo test --workspace --locked --release
cargo run --locked -p pneuma-scan -- leak
python3 -B -m unittest discover -s tools/ref/tests -t tools
python3 -B tools/check_vectors.py
```

Epics 18 to 22 wait for this Mac: they hold the phase 0 work that needs it, real clients or a person.

## Record work already done

F0 to F2 are done. Every F3 step has been in main since the merge `7af4f68`, and the later fixes from the review of the state work (F3.5a to F3.6), `8272ec4` to `6c87ed4`, since `64bdc67`. The F3 milestone review is recorded, and its fixes, `6975414` to `ddd7fcc`, are committed on main but not yet pushed. The tickets of the work already done hold the evidence in their Results. Once every plan validates, run the commands in [backfill.md](backfill.md) once, in order, as [E18-T03](epics/epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md) asks. Hence writes the time of recording as `:at`; the Result keeps the real dates and commits.

## The structural lint

From the repository root, `python3 -I development/tools/spl_lint.py --root . development/epics/*/*.spl` checks each plan's forms, ticket files, pending defaults and closure coverage, and must report 0 errors. It is an offline pre-check, not Hence. On 2026-12-08 Hence 0.7.0 for Linux passed every plan with `hence plan validate <plan> --strict` (exit 0, no errors) and replayed backfill.md in a scratch copy ([Epic 18, finding 02](epics/epic-18-mac-workspace/findings/02-hence-linux-run.md)); [E18-T02](epics/epic-18-mac-workspace/tickets/E18-T02-hence-validation.md) repeats the validation on the Mac. The only warnings are "Rule '…' has no source annotation (defaults to anonymous)", one per rule, which Hence 0.7.0 also gives its own example plan; they do not fail `--strict`. `python3 -I development/tools/plan_walk.py development/epics/*/*.spl` runs every plan on pneuma's own rule engine, checks that it agrees with Hence, and derives each recorded ticket's status ([ticket records](ticket-records.md)).

The layout follows the development-folder layout, adapted to pneuma.
