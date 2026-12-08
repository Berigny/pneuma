# E29-T05 · Record every MVP check

## Summary

**Role** reviewer. **Target** the MVP table (a) to (y), with each result and its evidence. **Depends on** [E29-T01](E29-T01-mvp-suite-on-app.md), [E29-T02](E29-T02-cross-client-checks.md), [E29-T03](E29-T03-app-no-network.md) and [E29-T04](E29-T04-real-model-check.md).

## Tasks

1. Gather the results of [E29-T01](E29-T01-mvp-suite-on-app.md) to [E29-T04](E29-T04-real-model-check.md) into one table of the 25 checks.
2. Give each check pass, fail or not run, with a link to its evidence: a CI run, a ticket Result or a recorded observation.
3. For each check that does not pass, record the owner's reason in `docs/decisions.md` and link it.

## Acceptance criteria

- [ ] RULE-29-01 and RULE-29-04. Each check (a) to (y) has a pass, fail or not-run result with its evidence.
- [ ] RULE-29-04. Any check that does not pass has the owner's recorded reason.

## Verification

On the owner's Mac, from the repository root, once the table is in the Result:

```sh
HENCE_AGENT=reviewer hence task complete mvp-record development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl --agent reviewer
```

## Notes

The checks are listed in [design 10](../../../../docs/design.md#mvp-checks). [Finding 01](../findings/01-mvp-map.md) maps each one to its foundation step and to the ticket that runs it here.

## Result

Pending. Ticket verification not run.
