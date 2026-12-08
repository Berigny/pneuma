# Finding 02 · Questions 16 and 27 are due in F9

- **Kind** Fact from the plan's open questions and the decision record.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E15-T03, E15-T04, RULE-15-01, RULE-15-05, RULE-15-06 and CLAIM-15-03.

## What was checked

- Questions 16 and 27 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- "Brief" and "Views" in [foundation 3.3, `pneuma-recall`](../../../../docs/foundation.md#pneuma-recall-f4-thin-f9).
- [docs/decisions.md](../../../../docs/decisions.md), entries of 2026-12-05 to 2026-12-07.

## What was found

| Question | Default, and where it is taken |
|---|---|
| 16, brief contents | The session's own last turns plus the top hits of an implied recall over the same scope and skips, untainted only, within a fixed size. It writes a use fact as `get` does. Taken at F9.2 ([E15-T03](../tickets/E15-T03-get-brief-and-two-clients.md)). |
| 27, what `history` returns | The record's grade, place and links at each seq where one of them changed, each with the event that changed it. Ids, codes and `why` tokens only, no text. Taken at F9.3 ([E15-T04](../tickets/E15-T04-views.md)). |

## Consequence

Neither is in `docs/decisions.md` yet. Each ticket records the default, or the owner's other choice (RULE-15-01). The brief's default writes a use fact as `get` does, so F8.2's verified use reads what the brief returned. `history` returns no text, so it writes no use fact (RULE-15-06).
