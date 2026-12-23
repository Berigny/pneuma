# Epic 54 · A smaller index snapshot, opened in pieces

Cut the memory that loading the exact index's snapshot adds at its peak, with a smaller snapshot that is sealed and opened in pieces, without changing what recall returns or any record format.

**Priority** From the [third audit's disposition](../../roadmap.md#0b-work-from-the-third-audit), planned 2026-12-23. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E54-T01 can start now: it only measures. The format tickets wait for the owner's decision in E54-T02, since a load under the present limit needs a new sealed snapshot format ([decisions](../../../docs/decisions.md), 2026-12-22).

**Exit check** The scale job at 50,000 records reports the snapshot's size and a load's peak and time against the limits of E54-T02, recall's hits, order, explanations and abstentions are byte-equal to the present index on the same vault, and a snapshot in the old format or with a damaged piece is rebuilt, never read as good.

**Handoff** Give E15-T01 the snapshot path for the full exact index, and E47-T04 the load figures its review of the limit needs.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E54-T01 · Measure what the snapshot's bytes and a load's peak are made of](tickets/E54-T01-snapshot-parts.md) | engineer | none |
| [E54-T02 · Decide on a new snapshot format and a load's limit](tickets/E54-T02-snapshot-format-decision.md) | reviewer | E54-T01 |
| [E54-T03 · Write the index's snapshot in a compact form](tickets/E54-T03-compact-body.md) | engineer | E54-T02 |
| [E54-T04 · Seal and open the snapshot in pieces](tickets/E54-T04-sealed-pieces.md) | engineer | E54-T03 |
| [E54-T99 · Finalise and hand off](tickets/E54-T99-finalise.md) | reviewer | E54-T01, E54-T02, E54-T03, E54-T04 |

## Review

A new layout or sealing alters a hit, its order, an explanation or an abstention, an old, cut-off or reordered snapshot is read as good, or a figure comes from a run smaller than 50,000 records. If demonstrated, assert `snapshot-read-wrongly`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-54.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-54-snapshot-in-pieces.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
