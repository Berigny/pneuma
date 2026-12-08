# Finding 01 · Question 9 decides whose scope the quote check counts

- **Kind** Fact from the design, the plan and the crate contracts.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E13-T01, RULE-13-02, RULE-13-03 and CLAIM-13-01.

## What was checked

- The quote rule in [design 5](../../../../docs/design.md#5-the-grade).
- "Quotes" in [foundation 3.3, `pneuma-match`](../../../../docs/foundation.md#pneuma-match-f3-quotes-f7), and question 9 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- [match.md](../../../../docs/contracts/match.md#7-what-pneuma-match-part-1-does-not-decide), section 7, and [decide.md](../../../../docs/contracts/decide.md#4-the-evidence-set), section 4 and reading 69.
- Risk 5 in [foundation 7.3](../../../../docs/foundation.md#73-risk-register).

## What was found

| Source | What it says |
|---|---|
| Design 5 | A quote counts when the span has at least 12 words, appears in exactly one record returned in the turn, and is found in fewer than three other records in the read scope. |
| Foundation 3.3, `pneuma-match` | Maximal spans on word boundaries of the normalised reply. Siblings count as one record. A span inside text pneuma itself put in that turn's tool results is refused as `mirror`. One verified use per (reply, record): the first qualifying span by byte offset. |
| Question 9, foundation 12 | Default: the replying session's default read scope as of the reply batch's read seq, siblings counted as one record. Not yet in `docs/decisions.md`. |
| The evidence set, decide.md | `min_words` and `max_other` are parameters of `pneuma-rules-evidence/0`. No code reads them until F7.1 (reading 69). |
| Risk 5, foundation 7.3 | The quote rule needs a scope-wide phrase count over sealed text, which may be too slow at 50,000 records. |

## Consequence

The scope that question 9 picks sets how many records `ScopeCounter` reads for each span, so it bears on the timing that gate C re-checks at F7.1. E13-T01 records the default, or the owner's choice, before the timing ([E13-T01](../tickets/E13-T01-quote-check.md)). The limits stay parameters of the evidence set, so a change after labelling is a new version of the set.
