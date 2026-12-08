# Finding 01 · CER has no erasure yet, so gate B tests replay after erasure

- **Kind** Fact from the plan's gates and risks and from the design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E08-T02, E08-T03, E08-T05, RULE-08-03, RULE-08-07, CLAIM-08-01 and CLAIM-08-02.

## What was checked

- Gate B in [foundation 7.2](../../../../docs/foundation.md#72-gates), and risks 3 and 7 in [7.3](../../../../docs/foundation.md#73-risk-register).
- [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5): "Erasure" and "Matching copies".
- Design 5, ["Checks and limits"](../../../../docs/design.md#checks-and-limits), and design 6, ["Writing"](../../../../docs/design.md#writing).
- [docs/decisions.md](../../../../docs/decisions.md#defaults-taken), 2026-12-07, question 4.

## What was found

| Source | What it says |
|---|---|
| Design 5, "Checks and limits" | A verifier recomputes every grade as of any seq. |
| Design 6, "Writing" | Erasure destroys the blob key, re-wraps the key file, and deletes blobs, index rows and similarity entries. It appends a tombstone that lists what remains. |
| Risk 3, foundation 7.3 | Erasure breaks verifiability. CER has no erasure yet (CER `docs/roadmap.md:295`). Retired in F5 by gate B; design 5 and 6 are amended if replay needs erased bytes. |
| Risk 7, foundation 7.3 | Content leaks into what cannot be erased, or a copy survives erasure. F5.2 is one of the steps that retire it, by the canary. |
| Gate B, foundation 7.2 | Holds if, with erasures interleaved in every scripted session, replay from logged check facts gives the written grades, and byte re-checks report `erased` for tombstoned records and `blob-altered` or `blob-missing` otherwise. If not, design 5 and 6 are amended on which counted items survive erasure (question 4) before F6. |
| Question 4's fold part, decisions.md 2026-12-07 | Taken at F3.5a: items counted while a record verified stay counted, and a recount after erasure adds no new item from it. The verifier's listing and the tombstone's list of events are F5's. |

## Consequence

Gate B tests that replay never needs erased bytes. F5.4 interleaves seeded erasures in every scripted session through SqliteLog and compares replay with the written grades ([E08-T05](../tickets/E08-T05-erase-one-and-gate-b.md)). The canary of F5.2 tests the other half, that only the listed traces remain ([E08-T03](../tickets/E08-T03-erasure-canary.md)). Backups and exports made before an erasure still hold content (design 11); the tombstone lists them, and nothing more is claimed for them.
