# Epic 39 · Checkpoint signing and key rotation

**Status** Outline. Starts after acceptance of [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md). Scope to refine before starting.

Add external checkpoint signing and key rotation, with every earlier event still verifying. Scope to refine before starting.

**Exit check** Checkpoints carry an external signature, and keys rotate with every earlier event still verifying.

**Entry** Accept [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), and assert `epic-29-handoff-accepted` in this plan. E39-T01 and E39-T02 are root tasks inside it and can run side by side.

**Handoff** Provide externally signed checkpoints, signing-key rotation with every earlier event still verifying, and the ticket Results at the checked revision.

## Demo

Rotate the signing key and verify the whole log, old and new checkpoints.

1. On a synthetic vault, an idle-pass run writes a checkpoint that carries a signature from outside the machine.
2. The signing key is rotated.
3. The verifier checks the whole log: every event and checkpoint before the rotation, and every one after it.
4. A rebuilt copy of the store fails the external check, even with no anchor file at hand.

## Reuse from earlier work

| Earlier work | What Epic 39 reuses |
|---|---|
| [E08-T04](../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md) | Checkpoints, the anchor file and the offline export. |
| [E08-T01](../epic-08-erasure-and-recovery/tickets/E08-T01-key-file-rotation.md) | Key-file rotation: generations, put before delete, and fault points at each step. |
| [E25-T01](../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md) | The keychain signer and store on macOS. |
| [E16-T03](../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md) | The full verifier, which checks the anchor file and exports. |

## Planning artifacts

- [Contract](epic-39.contract.yaml)
- [Hence SPL plan](epic-39-checkpoint-signing-and-key-rotation.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E39-T01 · Sign checkpoints externally](tickets/E39-T01-external-checkpoint-signing.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E39-T02 · Rotate keys](tickets/E39-T02-key-rotation.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E39-T99 · Finalise and hand off](tickets/E39-T99-finalise.md) | reviewer | [E39-T01](tickets/E39-T01-external-checkpoint-signing.md) and [E39-T02](tickets/E39-T02-key-rotation.md) | Outline |
