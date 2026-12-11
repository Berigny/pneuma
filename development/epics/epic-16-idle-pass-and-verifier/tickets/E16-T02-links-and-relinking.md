# E16-T02 · F10.2 Links end to end, relinking, a new rule version and idle-rerun

## Summary

**Role** engineer. **Target** the links set wired through the idle pass, relinking in `pneuma-idle` and `pneuma-state`, and `crates/pneuma-synth/scenarios/idle-rerun.json`. **Depends on** [E16-T01](E16-T01-idle-pass.md).

## Tasks

1. Wire `pneuma-rules-links/0` through the idle pass: propose links, and count one only once the rule engine confirms it on a checked fact.
2. On a move or place correction, retire the links the old path supported, add those the new path supports, and recount both records, in one batch.
3. List the person's acts that name two or more records as joint uses, and record which acts count.
4. Re-run the affected decisions after rule set n + 1 ships, within the run's budgets.
5. Write `idle-rerun`: an idle pass, a re-run that writes nothing, a place correction that relinks, a resume after a budget stop, and a new rule version re-run.
6. Run N5 and N6 end to end, on synthetic kind paths.

## Acceptance criteria

- [ ] RULE-16-03. MVP (u): every grade or link change in a run has its event.
- [ ] RULE-16-03. MVP (b): a retraction restores its target's grade at the next recount, and `idle-rerun` passes on MemLog and SqliteLog.
- [ ] RULE-16-03. N5 and N6 pass end to end.
- [ ] RULE-16-03. After set n + 1 ships, old events verify under n and new ones name n + 1.
- [ ] RULE-16-01. Zero unexplained mutants, CI is green, and the joint-use reading is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_idle_vectors.py --check
python3 -B tools/make_decide_vectors.py --check
cargo test --locked -p pneuma-idle
cargo test --locked -p pneuma-state
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-idle
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete links-and-relinking development/epics/epic-16-idle-pass-and-verifier/epic-16-idle-pass-and-verifier.spl --agent engineer`.

## Notes

Step F10.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-idle`](../../../../docs/foundation.md#pneuma-idle-f10), "Relinking" and "A new rule version", the scenario in [6.2](../../../../docs/foundation.md#62-later-scenarios), and "Confirming links" and "Relinking" in [design 5](../../../../docs/design.md#5-the-grade).

Question 19's default was taken on 2026-12-06 ([decisions](../../../../docs/decisions.md#2026-12-06)). The [decide crate contract](../../../../docs/contracts/decide.md#open-questions) notes that a move retires no first-slice link, so relinking shows only on synthetic kind paths (N5, N6-kind) ([finding 03](../findings/03-handed-on-questions.md)).

Which acts are a joint use ([decide.md](../../../../docs/contracts/decide.md#readings), reading 59) is settled here, with the capture of acts from [E14-T02](../../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md).

The idle pass is measured on a Mac in [E20-T03](../../epic-20-mac-timings-and-idle/tickets/E20-T03-idle-pass-spike.md), and its settings are proposed in [E20-T04](../../epic-20-mac-timings-and-idle/tickets/E20-T04-idle-settings.md).

## Result

Pending. Ticket verification not run.
