# E29-T04 · Check inferred lists on the app with the real model

## Summary

**Role** engineer. **Target** two recall runs on one Mac with the similarity model chosen in Epic 21, through the app's build. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../../epic-28-similarity-runtime/tickets/E28-T99-finalise.md); inside this plan it is a root task (`no-deps-real-model-check`).

## Tasks

1. Build the similarity index of a synthetic vault with the chosen model on the Mac.
2. Run the same recall twice, in two processes, against the same index and model version.
3. Compare the two `inferred[]` lists byte for byte, and record the model version from the run stamp.

## Acceptance criteria

- [ ] RULE-29-01. MVP (r): the same query, index and model return the same inferred list on one Mac, and the result is recorded.
- [ ] RULE-29-02. The vault is synthetic.

## Verification

Record the Mac, the macOS version, the model version, the query and the hash of each list.

On the owner's Mac, from the repository root, once the results are recorded:

```sh
HENCE_AGENT=engineer hence task complete real-model-check development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl --agent engineer
```

## Notes

MVP (r) in [design 10](../../../../docs/design.md#mvp-checks). [Design 7](../../../../docs/design.md#the-similarity-half): the same query, index and model version give the same answer on the same machine, not across machines.

The model is the one chosen in [Epic 21](../../epic-21-model-and-quote-limits/README.md) and run by [Epic 28](../../epic-28-similarity-runtime/README.md). [E28-T03](../../epic-28-similarity-runtime/tickets/E28-T03-inferred-list-check.md) checks the same property on the runtime before the app is assembled.

## Result

Pending. Ticket verification not run.
