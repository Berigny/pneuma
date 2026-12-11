# E34-T06 · Run the subject walk during a turn

## Summary

**Role** engineer. **Target** the harness instruction, turn-close derivation and lineage readout. **Depends on** [E34-T05](E34-T05-subject-replay.md). Reuses the app and MCP handoff available through [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md).

## Tasks

1. Give the harness the subject-and-goal instruction. Accept structured proposals with source references and record their provenance.
2. At turn close, save the proposal and derive the subject trace through the ingester. Keep the subject pending when its kind is unavailable. Use later checked evidence to derive a linked revision.
3. Serve the trace through lineage and provide the summary fields that the inline record card uses.

## Acceptance criteria

- [ ] RULE-34-05. A scripted turn reaches S1 or S2 according to its goal. A later checked observation revises the trace while the original remains readable.
- [ ] An unresolved claim, missing kind or absent proposal leaves capture and reply delivery usable.
- [ ] Lineage explains the current status and names the checked evidence or overturn condition.

## Verification

Record the revision, synthetic turn script, checks and lineage evidence in the Result.

```sh
HENCE_AGENT=engineer hence task complete subject-turn development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Result

Planned. Implementation verification has not run.
