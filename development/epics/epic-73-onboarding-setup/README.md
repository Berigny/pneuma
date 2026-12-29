# Epic 73 · Onboarding and setup (Mac & Windows)

Give a person a first-run path into the local app that needs no terminal: install, create the vault, hold the recovery key once, connect their tools, choose inference, and make a first record they can check.

The [first-run vault and recovery ceremony](tickets/E73-T02-vault-first-run.md), the [guided first record](tickets/E73-T05-guided-first-record.md), the [client-connection wizard](tickets/E73-T03-client-connection.md) and [provider key storage](tickets/E73-T04-provider-key-storage.md) run in the isolated local HTTP spike. [Packaging](tickets/E73-T01-installer-packaging.md) and [Windows key custody](tickets/E73-T07-windows-key-custody.md) stay planned until their platform evidence exists; production packaging also waits for the Epic 23 app binary and the owner's signing identity. [Updates and migration](tickets/E73-T06-updates-migration.md) follow the first-run state. The [acceptance drill](tickets/E73-T99-acceptance.md) feeds Epic 29, whose fresh-Mac trust check is an onboarding acceptance test.

[Background](findings/SYNTHESIS.md) · [Contract](epic-73.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-73-onboarding-setup.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E73-T01 · Installer packaging, signing and notarization](tickets/E73-T01-installer-packaging.md) | engineer | Planned: the Epic 23 app binary and the owner's signing identity | Planned |
| [E73-T02 · First-run vault creation and the recovery-key ceremony](tickets/E73-T02-vault-first-run.md) | engineer | None | In the spike |
| [E73-T03 · Client-connection wizard with a health check](tickets/E73-T03-client-connection.md) | engineer | None | In the spike |
| [E73-T04 · Provider setup with Keychain or DPAPI key storage](tickets/E73-T04-provider-key-storage.md) | engineer | None. Windows storage is E73-T07 | In the spike |
| [E73-T05 · Guided first record and the empty state](tickets/E73-T05-guided-first-record.md) | engineer | None | In the spike |
| [E73-T06 · Updates and record-preserving migration](tickets/E73-T06-updates-migration.md) | engineer | E73-T02 | Planned |
| [E73-T07 · Windows key custody and Windows Hello](tickets/E73-T07-windows-key-custody.md) | engineer | E73-T04's storage seam | Planned |
| [E73-T99 · Fresh-machine onboarding acceptance](tickets/E73-T99-acceptance.md) | reviewer | E73-T01 to E73-T07 | Planned |
