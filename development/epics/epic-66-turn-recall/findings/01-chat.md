# When can a chat share source checks?

**Keep verification local to the read.** The [trial](../../../../spikes/turn-chat/README.md) saved seven of 27 retrieval checks. All seven savings came from questions that reached the same source through multiple topics. A full chat was faster in 55 of 100 paired offline runs. This sample supports a narrower benefit for overlapping questions.

## Mechanism

The [paired reader](../../../../spikes/lasting-facts/src/prompt_pairs.rs) already shares checks within one lookup. The [comparison](../../../../spikes/assistant-eval/src/harness/chat.rs) asks one lookup per named topic at the same timestamp, scope, log position and rule version. The normal arm uses that reader unchanged. The shared arm remembers each verified or failed result by record ID across those lookups. Errors propagate. A single immutable borrow covers the whole selection. The map drops before the provider call and every write. No source text, grade, resolved answer or permission is cached. Capture and its two receipt checks are separate.

The comparison tests full ordered lookup results and quoted excerpts on the same read. Then separate vaults measure independent turns. Both use the eval harness's scripted clock, memory log, temporary blobs, prompt transcript witnesses and simulated idle closure. The only admitted text is a matching clause from an earlier, served, person-origin prompt. These Thin prompts support attributed speech in this trial. They establish no current instruction or independent fact. The reply gets no display witness. The reader withholds all excerpts on missing or competing values. A generated reply cannot create a user statement. The script never admits a partial result at the lookup limit.

## Local release evidence

One warm-up, then 100 pairs of fresh ten-turn chats on Windows. Alternate which reader starts at each turn and reverse that order on the next run. Both arms gave all 1,000 expected replies, including withholding on turns 7 and 9. Scores come after selection. Five questions had usable prior statements. A stateless offline answer with empty context gave none of those five. The provider has a simple scripted response rule. This does not measure general language understanding.

Each row sums the named turns per run. The table shows median milliseconds, normal then shared, and the number of runs with a strictly faster shared arm. Capture includes the fold, index update and receipt checks. Whole turns run from the client step through response, capture and return of both IDs. This includes the pipe, formatting and offline provider. It excludes startup, UI rendering and network latency.

| Turns | Retrieval checks | Read ms | Faster reads | Whole ms | Faster whole |
|---|---:|---:|---:|---:|---:|
| All ten | 27 → 20 | 15.22 → 13.01 | 88 | 99.95 → 97.70 | 55 |
| Shared source, 5, 6 and 10 | 17 → 10 | 9.67 → 7.68 | 89 | 36.13 → 34.29 | 52 |
| Four topics, 6 alone | 8 → 4 | 4.05 → 3.01 | 93 | 12.27 → 11.14 | 80 |
| Single topic, 3, 7 and 9 | 7 → 7 | 3.84 → 3.76 | 52 | 29.66 → 28.26 | 56 |
| Disjoint topics, 4 | 3 → 3 | 1.73 → 1.68 | 48 | 9.75 → 9.61 | 61 |

The full-chat p95 was 131.86 → 117.18 ms. Capture alone had a median of 81.85 → 81.48 ms. For a check on noise, the 40th and 61st ordered within-pair savings were +1.35 and +2.74 ms for reads but −1.57 and +5.90 ms for full chats. For turn 6 alone the full-turn bounds were +0.62 and +1.47 ms. Those ranks give a distribution-free median interval with about 96% coverage for independent draws. Runs on the same machine may be correlated. A one-off network result cannot resolve effects this small.

## Chat design and limits

The comparison borrows three ideas seen in the separate chat application at `b5051662`. Its backend separates recalled material from assistant continuity, its middleware builds the provider request and its surface exposes ledger scope. Here the Rust reader owns the scope and selects only requested statements, the client forwards only the question and quoted clauses, and the [preview layout](https://github.com/Berigny/pneuma/pull/103) shows receipts and sources per turn. No other ledger, code dependency or user data enters retrieval. The live workflow uses none of the preview code.

The earlier [parsing measurement](../../epic-65-retrieval-continuity/findings/01-parsing.md) included repeated claim work on denser replies. This trial reuses no parse and does no extra verification to inflate the baseline. It measures the workload in front of the provider. The three multi-topic questions share one scripted note. There is no evidence of their frequency in normal use. The trial assumes exclusive control of its throwaway vault. A borrowed handle by itself would not stop a second process changing a file. Prove that boundary and test concurrent erasure before a product change.

## Provider check and second local series

The [first live comparison](https://github.com/Berigny/pneuma/actions/runs/52066881872) at `41ce026` failed its strict answer check. Both readers agreed on all ten responses and all seven questions were correct, including silence for missing and disputed tags. The provider returned UNKNOWN on two single-tag statements instead of acknowledging them. Its requests had labelled every message as a question. The revised request identifies the operation from the visible punctuation and puts the words in a neutral text field. The expected answers and scoring are unchanged.

On that first exchange normal and shared retrieval took 3.44 and 3.16 ms across the script. The corresponding provider totals were 3,700 and 3,953 ms. Elapsed whole-chat totals were 3,734 and 3,989 ms. The saved checks cannot account for the network variation. The [ordinary run](https://github.com/Berigny/pneuma/actions/runs/52066830734) separately refused the workflow display name. Its name now uses lower-case words and a hyphen.

After the message change a second 100-pair local series gave the same 27 and 20 checks and all 1,000 expected responses in each arm. Read medians were 15.01 and 13.10 ms with 84 wins. Whole-chat medians were 100.37 and 97.49 ms with 52 wins. Within-pair savings at ranks 40 and 61 were +1.04 to +2.70 ms for reads and −2.02 to +5.05 ms for whole chats. The four-topic turn alone took 12.27 and 11.17 ms with 85 wins. Disjoint lookups saved no checks and their read median rose from 1.63 to 1.70 ms. Keep both series visible. No speed threshold depends on these observations.
