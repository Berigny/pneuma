# Finding 01 · Only the anchor file detects a rebuilt store today

- **Kind** Fact from the design's limits and risks and the foundation's vault.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E39-T01, E39-T02, RULE-39-01 to RULE-39-03 and CLAIM-39-01.

## What was checked

- [Design 5, checks and limits](../../../../docs/design.md#checks-and-limits): only an off-machine anchor file detects a rebuilt store.
- [Design 11](../../../../docs/design.md#11-risks): what the app leaves out of CER's real-data gate.
- [Design 10, later phases](../../../../docs/design.md#later-phases): phase 5 external checkpoint signing and key rotation.
- The foundation's anchor file, key-file rotation and recovery (section 3.3, `pneuma-vault`).

## What was found

| Part | What the documents say |
|---|---|
| Today | Grades resist accidental or third-party edits, not someone who controls the device. Only an off-machine anchor file detects a rebuilt store. |
| Anchor file | `pneuma-anchor/0` holds the log id, the store key, the checkpoint object and its signature line, the size, the head and the root. It is checked by a consistency proof after growth, or by root at equal size. |
| Checkpoints | One per idle-pass run, since a checkpoint hashes the whole log. |
| Risk | The app sets aside CER's real-data gate, without keys bound to people, trusted time or copies off the machine. |
| Key-file rotation | Already in the foundation: a new generation under a new key-encryption key, put before delete, at each erasure. This is not the signing key. |
| Phase 5 | External checkpoint signing and key rotation. The design does not say which keys rotate. |

This plan reads "key rotation" as rotating the checkpoint signing key, since the key-file keys already rotate at each erasure. The owner confirms that reading, and who signs externally, when the scope is refined.

## Consequence

E39-T01 adds a signature from outside the machine without changing the store's record formats. E39-T02 rotates the signing key so that every earlier event and checkpoint still verifies. [E39-T01](../tickets/E39-T01-external-checkpoint-signing.md) · [E39-T02](../tickets/E39-T02-key-rotation.md)
