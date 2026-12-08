# E39-T02 · Rotate keys

## Summary

**Role** engineer. **Target** rotation of the checkpoint signing key, with every earlier event still verifying. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-key-rotation`).

## Tasks

1. Confirm with the owner which keys phase 5 rotates.
2. Rotate the signing key as a logged event, so the verifier knows which key was in force at each seq.
3. Stop at each step of a rotation in a test, and check the vault still opens and verifies.
4. Verify the whole log after a rotation: every event and checkpoint before it and after it.

## Acceptance criteria

- [ ] RULE-39-02. Keys rotate, and every event written before the rotation still verifies.
- [ ] RULE-39-02. A crash at each rotation step leaves a vault that opens and verifies.
- [ ] An old checkpoint signed by the old key still verifies, and a new one signed by the old key is refused.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete key-rotation development/epics/epic-39-checkpoint-signing-and-key-rotation/epic-39-checkpoint-signing-and-key-rotation.spl --agent engineer
```

## Notes

[Design 10, later phases](../../../../docs/design.md#later-phases) names key rotation in phase 5 without saying which keys.

Key-file rotation and its fault points are in [E08-T01](../../epic-08-erasure-and-recovery/tickets/E08-T01-key-file-rotation.md). The keychain signer is in [E25-T01](../../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md).

CLAIM-39-01 is reviewed against this ticket's cases.

## Result

Pending. Scope to refine before starting.
