# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Windows, Linux and the mirror come after the macOS slice](01-platforms.md) | Checked against the design and the plan | The seams are ready. The key stores and the mirror layout are not designed. |

## Resolution order

1. Refine the scope: the key stores and the mirror's layout. [E32-T01](../tickets/E32-T01-windows-and-linux-builds.md)
2. Build both platforms and write the mirror, side by side. [E32-T01](../tickets/E32-T01-windows-and-linux-builds.md) · [E32-T02](../tickets/E32-T02-markdown-mirror.md)
3. Review the claim and hand off. [E32-T99](../tickets/E32-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| The key store on Windows and on Linux | The owner | The choice, in `docs/decisions.md`, linked from E32-T01's Result |
| The mirror's layout and where it is written | The owner | The layout, linked from E32-T02's Result |
