# Finding 03 · Questions 11 and 23 are due at gate C

- **Kind** Fact from the plan's open questions and the decision record.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E09-T02, E09-T03, RULE-09-01 and CLAIM-09-01.

## What was checked

- Questions 11 and 23 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- [docs/decisions.md](../../../../docs/decisions.md), all entries to 2026-12-07.
- [docs/contracts/ci.md](../../../../docs/contracts/ci.md#7-the-pinned-jobs), section 7 and reading 28.

## What was found

| Question | Default |
|---|---|
| 11, index storage | In memory, rebuilt from the log, sealed to a snapshot under a key that changes at each erasure. A SQLite file, opened with CER's exact `rusqlite`, only if gate C fails. |
| 23, the 50,000-record run | Nightly and on demand. Each push runs only the 2,000-record determinism check. |

## Consequence

Neither is in `docs/decisions.md` yet. E09-T03 records both with gate C. If gate C fails, question 11's alternative is one of the amendments the owner may pick. The `scale` job joins the pinned jobs when it lands, as ci.md's reading 28 says.
