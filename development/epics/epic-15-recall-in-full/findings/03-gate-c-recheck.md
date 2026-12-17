# Finding 03 · Recall must stay within gate C's limit at F9.1a

- **Kind** Fact from the plan's gates, timings and risks.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E15-T01, RULE-15-02 and CLAIM-15-01.

## What was checked

- Gate C in [foundation 7.2](../../../../docs/foundation.md#72-gates), and risk 5 in [7.3](../../../../docs/foundation.md#73-risk-register).
- The table and the last paragraph of [foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c).
- F9.1a in [foundation-steps.json](../../../../docs/foundation-steps.json), and gate C at F6.3 ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)).

## What was found

| Source | What it says |
|---|---|
| Foundation 5.11, the limit | Exact recall, 1-3 terms with scope and filters, per-hit verification included: p95 at most 50 ms, at 50,000 records on the 4-core Linux runner. |
| Foundation 5.11, when it is timed | First with the thin exact half (F4.5) at F6.3, then again with the full one (F9.1a), which must stay inside the same limit. |
| F9.1a deliverables | The full order key, budgets, scope as a key range, siblings joined at query time, the snapshot and index identity, and hit verification through the vault. |
| Gate C, Otherwise | Within 3 times: an amendment is recorded, for example a persistent index in a SQLite file opened with the store's exact `rusqlite`, or incremental verification. Beyond 3 times: wider work stops until the owner picks the amendment. |
| Risk 5, foundation 7.3 | Scale: recall, among others, is too slow at 50,000 records. Retired in F6 by gate C. |

## Consequence

The full exact half does more work per query than the thin one that F6.3 timed, so gate C is checked again rather than carried over. [E15-T01](../tickets/E15-T01-exact-half.md) re-times recall in the `scale` job and records the re-check in `docs/decisions.md`. The reviewer then asserts `gate-c-recorded`, which the plan needs before it can close.
