# E39-T01 · Sign checkpoints externally

## Summary

**Role** engineer. **Target** checkpoints that carry a signature from outside the machine. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-external-checkpoint-signing`).

## Tasks

1. Refine the scope with the owner, and record who signs externally.
2. Add the external signature to each checkpoint without changing the store's record formats: through its signer seam, or beside its own signature line.
3. Have the verifier check the external signature, so a rebuilt store fails without the anchor file alone.
4. Keep the anchor file and its check as they are.

## Acceptance criteria

- [ ] RULE-39-01 and RULE-39-03. Checkpoints carry a signature from outside the machine, and a rebuilt store is detected without relying on the anchor file alone.
- [ ] RULE-39-03. The store's record formats keep their bytes: every vector under `evidence/` and `spikes/vectors/` is unchanged.
- [ ] A case rebuilds a store and the verifier reports it.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete external-checkpoint-signing development/epics/epic-39-checkpoint-signing-and-key-rotation/epic-39-checkpoint-signing-and-key-rotation.spl --agent engineer
```

## Notes

[Design 5, checks and limits](../../../../docs/design.md#checks-and-limits) and [design 11](../../../../docs/design.md#11-risks).

Checkpoints and the anchor file are in [E08-T04](../../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md), and the verifier in [E16-T03](../../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md).

## Result

Pending. Scope to refine before starting.
