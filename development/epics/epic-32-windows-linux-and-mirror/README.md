# Epic 32 · Windows, Linux and a Markdown mirror

**Status** Outline. Starts after acceptance of [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md). Scope to refine before starting.

Build the app for Windows and Linux, and write a Markdown mirror of the vault. Scope to refine before starting.

**Exit check** Windows and Linux builds pass the workspace's checks, and the Markdown mirror is erased with its records.

**Entry** Accept [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), and assert `epic-29-handoff-accepted` in this plan. E32-T01 and E32-T02 are root tasks inside it and can run side by side.

**Handoff** Provide the Windows and Linux builds with their measured key stores and durable writes, the Markdown mirror with its erasure and canary, and the ticket Results at the checked revision.

## Demo

Erase a record and show its mirror file is gone.

1. On a synthetic vault, write the Markdown mirror and show one record's mirror file.
2. Erase that record in the app. The tombstone lists what remains.
3. The mirror file is gone, and the erasure canary finds no trace of the record in the mirror.
4. The same workspace checks pass on the Windows and Linux builds.

## Reuse from earlier work

| Earlier work | What Epic 32 reuses |
|---|---|
| [E01-T04](../epic-01-guards-and-plumbing/tickets/E01-T04-scan-guards.md) and [E01-T06](../epic-01-guards-and-plumbing/tickets/E01-T06-toolchain-pin.md) | The dependency and purity guards, the toolchain pin and the per-platform CI jobs. |
| [E07-T01](../epic-07-vault-and-spine/tickets/E07-T01-vault-core.md) | The `KeyStore` and `sync_durable` seams, behind which each platform adds its own store and flush. |
| [E08-T02](../epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md) and [E08-T03](../epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md) | The erasure steps and the erasure canary, which the mirror joins. |
| [E17-T02](../epic-17-freeze-and-hardening/tickets/E17-T02-content-canary.md) | The content canary over everything the vault produces. |
| [E25-T01](../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md) | The keychain store on macOS, the model for the store on each other platform. |

## Planning artifacts

- [Contract](epic-32.contract.yaml)
- [Hence SPL plan](epic-32-windows-linux-and-mirror.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E32-T01 · Build the app for Windows and Linux](tickets/E32-T01-windows-and-linux-builds.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E32-T02 · Write a Markdown mirror](tickets/E32-T02-markdown-mirror.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E32-T99 · Finalise and hand off](tickets/E32-T99-finalise.md) | reviewer | [E32-T01](tickets/E32-T01-windows-and-linux-builds.md) and [E32-T02](tickets/E32-T02-markdown-mirror.md) | Outline |
