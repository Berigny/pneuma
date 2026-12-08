# Finding 01 · Gate C's limits are set for the Linux runner

- **Kind** Fact from the plan's test plan and gates.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E09-T03, RULE-09-05, RULE-09-06 and CLAIM-09-01. The quote check is E13-T01's.

## What was checked

- [Foundation 5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c), its table and the paragraph after it.
- Gate C in [foundation 7.2](../../../../docs/foundation.md#72-gates), and risk 5 in [7.3](../../../../docs/foundation.md#73-risk-register).
- The `scale` job in [foundation 4.5](../../../../docs/foundation.md#45-ci).

## What was found

| Measure | Limit, in release builds on the CI runner (4 cores, Linux) |
|---|---|
| Write 50,000 records in capture batches, sealing included | Report only (CER alone: 10.24 s at batch 5) |
| Exact recall, 1-3 terms with scope and filters, per-hit verification included | p95 at most 50 ms |
| Quote check at turn close | p95 at most 100 ms; timed in F7.1 ([E13-T01](../../epic-13-quotes/tickets/E13-T01-quote-check.md)) |
| Full recount after a rule-version change | At most 60 s in all, resumable by batch |
| Capture wait while an idle pass writes a batch of 200 events | p95 at most 250 ms |
| End-of-run checkpoint | Report only (CER: 0.0317 s) |
| Erase one record, both index rebuilds included | At most 5 s |
| Index load from its snapshot, or rebuild from the log | At most 2 s, or at most 60 s |
| CER `verify_store` plus pneuma's replay | At most 60 s together (CER alone: 2.62 s) |
| Brute-force similarity over 50,000 seeded entries of 384 numbers | p95 at most 50 ms, with identical lists across two runs |
| Resident memory of the indexes | At most 300 MB |

## Consequence

Gate C holds when every measure is within its limit. Within 3 times, an amendment is recorded, such as a persistent index in a SQLite file opened with CER's exact `rusqlite`, or incremental verification. Beyond 3 times, wider work stops until the owner picks the amendment. CER's numbers are from Linux, not macOS; Mac timings are [E20-T02](../../epic-20-mac-timings-and-idle/tickets/E20-T02-mac-timings.md)'s. Gate C is re-checked at F7.1 for the quote check and at F9.1a for recall in full.
