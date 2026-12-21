# Epic 48 · Compact exact index for Gate C

Bring the exact index's resident memory under Gate C's 300 MB at 50,000 records without changing what recall returns, its order or any record format.

**Priority** From the [second audit's disposition](../../roadmap.md#0-priority-work-from-the-second-audit), planned 2026-12-21. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E48-T01 can start now: it changes only the in-memory layout. E48-T02 runs only if memory after E48-T01 is still above the limit. E48-T03 follows E48-T01.

**Exit check** The scale job at 50,000 records reports index memory at most 300 MB, recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the snapshot loads within 2 s.

**Handoff** Give E09-T03 the revision, the scale job run and the memory figure for the Gate C rerun. E09-T03 now waits for this handoff.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E48-T01 · Store each record id once and point postings at it](tickets/E48-T01-record-handles.md) | engineer | none |
| [E48-T02 · Pack postings into one sorted layout if memory is still over](tickets/E48-T02-compact-postings.md) | engineer | E48-T01 |
| [E48-T03 · Load the compact index's snapshot within Gate C's limits](tickets/E48-T03-compact-snapshot.md) | engineer | E48-T01 |
| [E48-T99 · Finalise and hand off](tickets/E48-T99-finalise.md) | reviewer | E48-T01, E48-T02, E48-T03 |

## Review

A layout change alters a hit, its order, an explanation or an abstention, an older snapshot is misread, or the memory figure comes from a smaller run. If demonstrated, assert `recall-changed-by-layout`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-48.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-48-compact-index.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
