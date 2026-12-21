# Evidence for Epic 53

E39 signs checkpoints externally after the first slice, and E38 syncs only after accounts (E35). The second audit (2026-12-21, section 6) proposes a public timestamp service that receives only a hash, and sync of sealed per-device segments through any shared folder, with erasure applied before anything received is indexed.

The timestamp service needs a network, so it must stay a separate opt-in tool: the vault and its tests stay in the `no-network` job. Sync before accounts changes E38's entry, so both start with the owner's decision. The spikes use synthetic vaults and recorded proofs only.

[Roadmap disposition](../../../roadmap.md#0-priority-work-from-the-second-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

A spike sends anything but a checkpoint root off the machine, needs the vault to open a connection, or a synced copy brings back erased data. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

The owner has a recorded decision on an external timestamp service and on sync before accounts, from spikes that verify offline and bring back no erased data. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
