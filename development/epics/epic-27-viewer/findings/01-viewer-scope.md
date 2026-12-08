# Finding 01 · The viewer's only changes are place claims, retractions and erasure

- **Kind** Fact from the design and the foundation.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E27-T01 to E27-T04, RULE-27-01 to RULE-27-04 and CLAIM-27-01.

## What was checked

- [First slice](../../../../docs/design.md#first-slice) in design 10.
- The Viewer row of [foundation 11](../../../../docs/foundation.md#11-deferred).
- "Meaning" in [AGENTS.md](../../../../AGENTS.md#meaning): codes are decimal strings in every layer, the viewer's JavaScript included.
- [The uncovered count](../../../../docs/design.md#the-uncovered-count) in design 8, and `pneuma-place` in [foundation 3.3](../../../../docs/foundation.md#pneuma-place-f3).

## What was found

| Point | What the docs say |
|---|---|
| Changes | Place claims (one record or several, and "also" entries), retracting a supersession or contradiction, and erasure. Nothing else. |
| Views | Timeline, record with its why and what would overturn it, siblings, map, export, and the last idle-pass run report. |
| The map | Core and modes open; pairs and trios closed, with uncovered counts on the map. |
| Ready in the foundation | `why` tokens, run reports, the tombstone's remains list, and lineage. |
| Codes | Decimal strings in the viewer's JavaScript, never numbers. |
| Counts | The map shows unmet pair counts per closed pair or trio and uncovered counts per parent (design 8). `pneuma-place` computes both over places in force, and the idle pass keeps them current. The `places` view returns neither (F9.3). |
| Not said | Which call the viewer reads the counts through. |

## Consequence

Every viewer action that writes goes through the foundation's calls for place claims, retraction and erasure. [E27-T03](../tickets/E27-T03-retract-erase-export.md) lists every action and fails if one writes anything else. [E27-T02](../tickets/E27-T02-map-and-places.md) records where the map reads its counts.
