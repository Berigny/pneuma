# E14-T07 · Capture settings and recorded gaps

## Summary

**Role** engineer. **Target** the `capture-on`, `capture-off` and `not-captured` events in `pneuma-capture`, with the gap vectors. **Depends on** [E14-T01](E14-T01-turn-close.md).

## Tasks

1. Write `capture-on` and `capture-off` events when a project's hooks or a chat's capture mode is turned on or off.
2. At turn close, find a gap from the client's turn or prompt ids, or its transcript, where the hook gives them, and write `not-captured` with the session, the span and a cause: `capture-off`, `app-not-running`, `hook-lost` or `unknown`.
3. Treat turns written late from the hook spool ([E23-T02](../../epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md)) as captured, not as a gap.
4. A gap counts nothing, changes no grade and is never read as an abstention.
5. Write the gap vectors: off then on writes both events and a `capture-off` gap; a skipped turn id writes a `hook-lost` or `unknown` gap; spooled turns make no gap; a client with no ids makes no gap and says gaps cannot be seen.

## Acceptance criteria

- [ ] RULE-14-08. The gap vectors pass on MemLog and SqliteLog.
- [ ] RULE-14-08. A gap changes no grade, count or recall result.
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and the gap causes are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
cargo test --locked -p pneuma-capture
cargo mutants -p pneuma-capture
```

Record the revision and the CI run in the Result, then `HENCE_AGENT=engineer hence task complete capture-gaps development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Design 6, "Gaps are recorded"; [decisions](../../../../docs/decisions.md), 2026-12-12. Not a foundation step: it comes from the review of the BCP-2026 draft (section 3.1, capture at occurrence; section 7.1, an absent process is not proof of anything).

[E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md)'s `session` view shows each gap. Which clients give turn ids is [E19-T01](../../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md)'s finding.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:capture-gaps"
context = "epic-14"
goal = "Capture going on and off, and turns the app missed, are events that change no grade."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-08-events"
says = "On, off and missed turns are written as events with a cause."
artifacts = [{ path = "docs/design.md", section = "Writing" }]
checks = []
captured = []

[[claim]]
id = "rule-14-08-inert"
says = "A gap changes no grade, count or recall result."
artifacts = [{ path = "docs/design.md", section = "Writing" }]
checks = []
captured = []
```
