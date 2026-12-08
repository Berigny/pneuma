# E19-T05 · Record the capture paths the first slice ships

## Summary

**Role** reviewer. **Target** a table of capture paths with their test outcomes, and the owner's decision in `docs/decisions.md`. **Depends on** [E19-T01](E19-T01-claude-code-hooks.md), [E19-T02](E19-T02-desktop-sessions-and-files.md), [E19-T03](E19-T03-copy-and-export-match.md) and [E19-T04](E19-T04-capture-card-tests.md).

## Tasks

1. List each capture path of design 10's first slice: the Claude Code plugin, Desktop sessions, Desktop chat capture cards, and paste with the hotkey.
2. Give each path its pass or fail from E19-T01 to E19-T04, with the evidence.
3. Put the table, the restatement eval's procedure and any normalisation difference to the owner.
4. Record the owner's choice of paths in `docs/decisions.md`, and any normalisation change as a new evidence-set version (question 8).
5. Assert `capture-paths-approved` once the entry is in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-19-03 and RULE-19-04. Paths and normalisation recorded as the owner's decision.
- [ ] RULE-19-03. No chosen path lacks a recorded pass, and capture cards are chosen only at 95% single-write or more.
- [ ] RULE-19-04. A normalisation change, if any, names its new evidence-set version.

## Verification

On the owner's Mac, from the repository root, once the owner's entry is in `docs/decisions.md`:

```sh
P=development/epics/epic-19-client-tests/epic-19-client-tests.spl
git log -1 --format=%H -- docs/decisions.md
hence task assert '(given capture-paths-approved)' "$P" --agent reviewer --task capture-paths-record
HENCE_AGENT=reviewer hence task complete capture-paths-record "$P" --agent reviewer
```

Record the commit of the entry in the Result. If a chosen path has no recorded pass, assert `capture-path-unproven` instead and record the defect here.

## Notes

[First slice](../../../../docs/design.md#first-slice) in design 10: capture by the Claude Code plugin; Desktop sessions and Desktop chat capture cards, each if its phase 0 test passes; and paste.

Question 8 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). The evidence set holds the compare and witness normalisations as parameters, so a change moves its hash ([decisions.md, 2026-12-06](../../../../docs/decisions.md#2026-12-06)).

[Epic 26](../../epic-26-capture-paths/README.md) ships only the paths recorded here.

## Result

Pending. Ticket verification not run.
