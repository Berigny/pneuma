# Finding 02 · When a rare fact can still be cited

**A lasting predicate helped only when the source already had enough support.** After the plain window and ordinary recall lost the original turn, two readers retained its Established fact at ages 23, 92 and 456 four-day periods. Neither kept the Thin source at any of those cuts. One later use of the original changed none of these results.

## Paired scripts

[The replay](../../../../spikes/lasting-facts/tests/retention.rs) writes synthetic hook replies through the capturer into throwaway vaults. In one script the single rare statement is the first turn. In the other it is the middle turn, with a predecessor and successor. The resulting grades are Thin and Established. Each runs twice. One ordinary call later in the write period cites the source, or an unmatched query logs the same number of calls without citing it. Scoring writes no events. The shared chat clock and later noise turns are identical.

Each cell counts scripts where the original turn is returned or supports a current fact, out of two histories for that grade. The three ages are separate checks of the same histories.

| Source and cut | Plain window | Ordinary | E52 lasting | Rebuilt lookup |
|---|---:|---:|---:|---:|
| Established, before displacement | 2 | 2 | 2 | 2 |
| Established, after displacement through age 20 | 0 | 2 | 2 | 2 |
| Established, age 21 and at 23, 92, 456 | 0 | 0 | 2 | 2 |
| Thin, before displacement | 2 | 2 | 2 | 0 |
| Thin, after displacement at age 0 | 0 | 2 | 2 | 0 |
| Thin, age 1 and at 23, 92, 456 | 0 | 0 | 0 | 0 |

- **Window.** Count the newest contiguous whole turns within 1,024 estimated tokens, rounding each prompt, newline and reply up together at four bytes per token. The target still fits after the first 507-token distraction. The next 507-token turn pushes it out. The control uses the script’s lengths and ids. Its raw inclusion confers no right to use a source.
- **Ordinary.** Ask shipped exact recall for the subject. A Thin turn rolls off at age 1. An Established one fades at its third tick, age 21. Missing one posting independently of age also loses an ordinary hit. Rebuilding the ordinary index from the intact log restores that hit.
- **E52.** Derive from scoped hook replies and require both a current value under E52-T03 and an eligible source under E52-T04. The predicate is on the lasting list. No exemption raises a grade.
- **Rebuilt lookup.** Rebuild a subject and predicate map of eligible source ids from verified current claims at the cut. This narrower experimental policy takes only Established or Durable sources of lasting predicates. It loses even a fresh Thin hit. It serves no other client or project and takes no authority from the old index.

## Last good and first excluded cuts

The original undated statement holds at age 29 and just before the replacement is logged at age 30. A dated correction enters at age 30 for day 120. The rule engine resolves the full scoped set and its prefixes. The earliest prefix that supersedes the original supplies the replacing record’s write period to the lasting policy. The old statement immediately ceases to support the answer, even though it would still pass the age check alone. Its next ticks occur at ages 35, 42 and 49. The last cut before its third tick is age 48. The new turn itself fades from ordinary recall between ages 50 and 51. Its disappearance from the returned hits never restores the original.

A failed verification blocks both fact readers even when the log position is unchanged. A conflicting statement in another project does not interfere. Two incompatible in-scope claims of equal standing leave the answer undecided. A taint, withdrawal or erasure at age 23 removes the original from both readers through age 456. Only an explicit restore after a withdrawal permits reuse. When a separate eligible statement still supplies the value, that source survives alone. Erasing it leaves no usable source. Old candidate ids are checked against the current map on every read, including after rebuilding the fold and indexes from the log.

## Limits and reproduction

Run `cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test retention`. The five named checks cover state transitions and equality of the measured outputs on replay. This is a local controlled experiment with a known subject and a single accepted grammar, no subsequent retractions of a replacement and no future starts. It checks old candidate ids against a rebuilt vault view. It does not restore a physical backup, run a full five-year conversation or establish how many of [the earlier misses](01-diagnosis.md) a product could recover. The paired longitudinal comparison remains [E60-T04](../tickets/E60-T04-longitudinal.md).
