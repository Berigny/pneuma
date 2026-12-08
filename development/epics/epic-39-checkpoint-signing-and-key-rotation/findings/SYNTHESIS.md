# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Only the anchor file detects a rebuilt store today](01-checkpoint-signing.md) | Checked against the design and the plan | Only the anchor file detects a rebuilt store today. Which keys rotate is a reading for the owner to confirm. |

## Resolution order

1. Refine the scope: who signs externally, and which keys rotate. [E39-T01](../tickets/E39-T01-external-checkpoint-signing.md)
2. Add external signing, and rotate the signing key, side by side. [E39-T01](../tickets/E39-T01-external-checkpoint-signing.md) · [E39-T02](../tickets/E39-T02-key-rotation.md)
3. Review the claim and hand off. [E39-T99](../tickets/E39-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Who signs checkpoints externally | The owner | The choice, in `docs/decisions.md`, linked from E39-T01's Result |
| Which keys phase 5 rotates | The owner | The reading, linked from E39-T02's Result |
