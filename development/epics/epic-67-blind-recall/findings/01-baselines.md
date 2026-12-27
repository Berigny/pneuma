# E67-T01 · Recent window and searchable notes

Both arms take the same chronological turn list and explicit token budget. Each call observes the supplied statuses and text afresh. Blank and blocked turns supply no candidates, consume no returned budget and appear in no session note. Ambiguous duplicate IDs are omitted even when one copy is live. Each returned turn is charged the frozen Unicode word-and-punctuation count of its literal text plus the same count of its ID. The regex runs on the original strings.

- The window takes a suffix of the live, nonblank history and returns newest first. It stops at the first whole turn that cannot fit.
- The Markdown reader renders one chronological session document. Each turn is a fenced literal block with escaped ID and day metadata. Fence length exceeds the longest run of backticks in the body. BM25 indexes the recorded spans of the literal bodies only. It uses Unicode word runs, NFC after casefolding, distinct query words, positive Okapi IDF, `k1=1.2` and `b=0.75`. Equal scores prefer the later list position. A question with no matching word yields an empty ranking. The ranked pack visits the full ranking in order and skips a turn if it cannot fit.

Use `bm25(question, turns)[:20]` for the Markdown candidate diagnostic. Use `window(turns, full_tokens)[:20]` for the window candidate diagnostic when `full_tokens` covers every eligible ID and body. For the returned packs, call `markdown(question, turns, budget)` and `window(turns, budget)` with the same actual cap. The first twenty are a diagnostic. The pack can include later ranks. `session_notes(turns)` renders the session in memory without persisting the source text. [Baseline API](../../../../spikes/blind-recall/baselines.py)

## Local authored comparison

The long fixture has 121 live turns and 2,173 text-and-ID tokens. Its common cap is 651, the floor of 30 percent of the full cost. The short fixture has three live turns and 32 tokens under the common short-history cap of 4,096. The short result is reported separately. [Synthetic fixtures and cost checks](../../../../spikes/blind-recall/test_baselines.py)

| Fixture | Question | Window first twenty, newest first | BM25 first twenty, ranked | Window returned turns / tokens | Markdown returned turns / tokens |
| --- | --- | --- | --- | ---: | ---: |
| Long | `opaline kiln key` | `ledger-120` through `ledger-101` | `kiln-0` | 36 / 648 | 1 / 13 |
| Long | `ledger entry` | `ledger-120` through `ledger-101` | `ledger-120` through `ledger-101` | 36 / 648 | 36 / 648 |
| Long | `falcon` | `ledger-120` through `ledger-101` | Empty | 36 / 648 | 0 / 0 |
| Short | `brass compass` | `route:3`, `route:2`, `route:1` | `route:1` | 3 / 32 | 1 / 12 |

The recent pack retains `ledger-120` through `ledger-085` for each long query. The ledger query has 120 positive BM25 candidates and returns the same 36 rows. The early kiln-key turn lies outside the window and is returned by BM25. Both short packs include the compass turn. These authored retrieval observations measure candidate reach and returned context only. Answer support, independent recall and disclosure rates require the later comparison.

## Separate historical estimate

`historic_window(turns)` uses the old budget of 1,024 estimated tokens. It rounds each body’s UTF-8 byte length up in groups of four, charges no ID, stops at the first oversized turn and returns the retained suffix oldest first. The old harness also reported the ceiling of the total returned bytes divided by four. The table shows both estimates on the same currently live text used here. It adapts the old math to the fixture's single text field. [Historic window](../../../../spikes/assistant-eval/src/harness.rs#L1666)

| Fixture | Historical selected IDs, oldest first | Turns | Sum charged against 1,024 | Aggregate byte estimate |
| --- | --- | ---: | ---: | ---: |
| Long | `ledger-070` through `ledger-120` | 51 | 1,020 | 1,013 |
| Short | `route:1` through `route:3` | 3 | 26 | 26 |

## Local verification

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_baselines.py'
```

The named tests check token and ID costs, a window barrier and ranked packing, term frequency and inverse frequency, deterministic ties, same-day ordering, Unicode, empty queries and turns, literal Markdown framing, live edits and forgotten turns, ambiguous IDs, and the separate byte estimate. The comparison uses only these authored fixtures.
