# Finding 01 · Windows, Linux and the mirror come after the macOS slice

- **Kind** Fact from the design's phase list and the foundation's platform seams.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E32-T01, E32-T02, RULE-32-01 to RULE-32-03 and CLAIM-32-01.

## What was checked

- [Design 10, later phases](../../../../docs/design.md#later-phases): Windows, Linux and a Markdown mirror in phase 2.
- [Design 6, writing](../../../../docs/design.md#writing): what erasure removes and rebuilds.
- [Foundation 11](../../../../docs/foundation.md#11-deferred): the keychain signer and store are macOS only, and full-flush cost needs a Mac.
- The foundation's guards and supply-chain targets (sections 3.2 and 4.4).

## What was found

| Part | What the documents say |
|---|---|
| Key store | The keychain signer and store use `security-framework`, macOS only. The foundation leaves `KeyStore` and `Signer` seams. |
| Durable writes | `sync_durable` is a full flush on Apple targets and `fsync` on Linux. Nothing is said for Windows. |
| Targets | The supply-chain check lists two Apple targets and one Linux target. No Windows target is listed. |
| Guards | Codes are decimal strings in every layer, floats are denied outside one adapter, and pure crates touch no file, network, clock or thread. |
| Mirror | Design 10 names a Markdown mirror in phase 2 and says nothing of its layout. |
| Erasure | Erasure destroys the blob key, deletes blobs, index rows and similarity entries, rebuilds both indexes and the write-ahead log, and lists what remains. |

The design gives no layout for the mirror and no key store for Windows or Linux, so both are for the owner to settle when the scope is refined. A mirror is one more copy of content, so erasure must reach it.

## Consequence

E32-T01 builds both platforms behind the existing seams and measures each store and flush before relying on it. E32-T02 writes the mirror and joins it to erasure and the canary. [E32-T01](../tickets/E32-T01-windows-and-linux-builds.md) · [E32-T02](../tickets/E32-T02-markdown-mirror.md)
