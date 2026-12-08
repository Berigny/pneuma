# E21-T01 · Compare the candidate similarity models on the Mac

## Summary

**Role** engineer. **Target** the F6.4 spike in `spikes/similarity/`, run on the Mac over the approved text, with each candidate's measures in the Result. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E09-T99](../../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md); inside this plan it is a root task (`no-deps-model-comparison`).

## Tasks

1. Check that `test-text-approved` holds, and keep the approved text in a folder outside the repository.
2. Run the F6.4 spike on the Mac for each candidate of design 12 item 3, on synthetic text first and then on the approved text.
3. Record build time, query time at 50,000 entries and added size for each candidate.
4. Run each candidate twice on the Mac and check that the inferred lists are identical.
5. Run each candidate's 8-bit form, and record its size and whether its lists match the 32-bit form's.

## Acceptance criteria

- [ ] RULE-21-01 and RULE-21-02. Each model's measures recorded with no content committed.
- [ ] RULE-21-02. Two runs on one Mac give identical lists for each candidate, or the difference is recorded.
- [ ] RULE-21-02. Whether an 8-bit form will do is recorded for each candidate.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
git rev-parse HEAD
git status --porcelain
```

Run the spike as its note under `docs/spikes/` says, with the text folder outside the repository. `git status --porcelain` must show no text added. Keep the measures in the Result, with no content. Then `HENCE_AGENT=engineer hence task complete model-comparison development/epics/epic-21-model-and-quote-limits/epic-21-model-and-quote-limits.spl --agent engineer`.

## Notes

Item 3 in [design 12](../../../../docs/design.md#still-to-decide), and the spikes on a synthetic 50,000-record vault in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes).

F6.4 ([E09-T04](../../epic-09-scale-and-gate-c/tickets/E09-T04-model-comparison-spike.md)) compared the candidates on synthetic text and left the floor and step open. This ticket repeats the comparison on the Mac, with the approved text.

Design 12 item 3 names the two candidates. This plan names them only by their place there ([finding 01](../findings/01-model-candidates.md)).

[Finding 02](../findings/02-test-text.md): the owner decides the test text, and none of it is committed. Once the owner's entry is in `docs/decisions.md`, and before this ticket or E21-T02 starts, the reviewer records it with `hence task assert '(given test-text-approved)' development/epics/epic-21-model-and-quote-limits/epic-21-model-and-quote-limits.spl --agent reviewer`.

## Result

Pending. Ticket verification not run.
