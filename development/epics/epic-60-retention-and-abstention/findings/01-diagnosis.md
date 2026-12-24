# Finding 01 · What the window misses, and when silence helps

**Keep the plain window as a baseline.** Ordinary vault recall trails it by 267 answers on the original scripts and 131 on two fresh scripts. On the residence questions the vault wins, yet many returned statements describe the wrong time. Neither reader recovered any of the older rare facts.

These local synthetic checks used the harness at `540a312` on Windows. The original tags are 47-92, 47-276, 1-92 and 1-276. The order, expanded input and residence output hashes match [E59-T02](../../epic-59-order-and-fact-axes/findings/02-order-on-eval.md) and [E59-T03](../../epic-59-order-and-fact-axes/findings/03-axes-probes.md). The fresh tags are 6001-92 and 6002-276, held out from the choice of the two policies. All people use the same generators. This checks new histories within a known grammar. It does not measure free text, unscripted conversations or any model’s reasoning.

## How much can retention alone explain?

Ages are the time since the start of the one required fact, using the harness thresholds of 23, 92 and 456 four-day periods. The twelve-month rows are subsets of the three-month rows. Each row counts probes, including repeated questions about a fact. No probe reached sixty months. The all-miss rows cover all kinds and ages.

| Scripts | Misses | Total | Prompt only | Neither side matched | Paste | Faded | Rolled off | Beyond cut |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Original | All | 695 | 190 | 27 | 192 | 141 | 52 | 93 |
| Original | Rare, ≥3 months | 200 | 49 | 13 | 35 | 68 | 35 | 0 |
| Original | Rare, ≥12 months | 104 | 23 | 8 | 17 | 38 | 18 | 0 |
| Fresh | All | 351 | 102 | 29 | 50 | 51 | 75 | 44 |
| Fresh | Rare, ≥3 months | 103 | 29 | 5 | 0 | 15 | 54 | 0 |
| Fresh | Rare, ≥12 months | 55 | 18 | 0 | 0 | 0 | 37 | 0 |

Both window and vault scored 0/200 and 0/103 on the older rare probes. The vault returned some other text on 166 and 86 respectively. Of the 52 original rolled-off misses, 35 were rare and at least three months old. The faded and rolled-off groups together account for 103 of the original 200 and 69 of the fresh 103. These are candidates for investigation, not recoveries. The ordinary trace uses the best stating record under [E52’s precedence](../../../../spikes/assistant-eval/rerun.py). It cannot show whether a future reader would still have eligible evidence.

## Paired retrieval

A win means the reader after withholding recovered all required facts and the plain window did not. A loss is the reverse. A hit can include irrelevant or stale records. **Incomplete** counts nonempty responses missing at least one required fact on an answerable question. The residence rows come from separate scripts with extra turns. Do not pool them with ordinary questions.

| Scripts | Reader | Answerable | Window hits | Hits before | Hits after | Wins | Losses | Incomplete |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Original | Vault | 1,046 | 618 | 351 | 351 | 61 | 328 | 444 |
| Original | Word order + common-word check | 1,046 | 618 | 353 | 299 | 46 | 365 | 224 |
| Original | Residence + subject check | 564 | 30 | 215 | 215 | 196 | 11 | 141 |
| Fresh | Vault | 535 | 315 | 184 | 184 | 40 | 171 | 225 |
| Fresh | Word order + common-word check | 535 | 315 | 194 | 168 | 36 | 183 | 85 |
| Fresh | Residence + subject check | 282 | 20 | 106 | 106 | 93 | 7 | 77 |

## Withholding decisions

The window returned text on every control. Each trial below keeps or withholds the entire response without changing the matching terms, candidate list, log, later use or grade. **Lost** counts hits removed by withholding on that same arm. **Stale** counts kept responses containing a stale version, including responses that also have the right version.

| Scripts | Check | Controls | False before | Prevented | False after | Lost | Stale |
|---|---|---:|---:|---:|---:|---:|---:|
| Original | One common word | 364 | 213 | 100 | 113 | 54 | 14 |
| Fresh | One common word | 170 | 90 | 51 | 39 | 26 | 6 |
| Original | All requested subjects | 564 | 564 | 564 | 0 | 0 | 280 |
| Fresh | All requested subjects | 282 | 282 | 282 | 0 | 0 | 149 |

- **One common word.** Withhold when the word-ordered response matched only one distinct query term across all hits and that term occurs in more than one tenth of indexed turns. Reject this as a general abstention policy. The remaining 39/170 false responses on fresh scripts still exceed the strict under-five-percent target. Correct responses are lost too.
- **All requested subjects.** For six scripted questions, read the names literally from the question and require every name in a returned residence statement available before that probe. No key, expected answer, subject list, future turn or similarity score enters this decision. This narrow check catches absent names by construction. It cannot disambiguate two people with one name, verify a date or qualify a source. The 149 stale responses on fresh scripts make it unsafe as an answer rule. It is a control for the [broader comparison](../tickets/E60-T03-corroboration.md).

These are fixed-history, retrospective measurements. A later use event would change the history under a live policy. A wrong answer, a missing answer and a blocked disclosure must stay separate in follow-up work. No new rule is enabled.

## Reproduction

Run from the repository root. The two report calls deliberately keep the held-out scripts separate.

```sh
cargo build --locked --release --manifest-path spikes/assistant-eval/Cargo.toml --bins
bin="${CARGO_TARGET_DIR:-spikes/assistant-eval/target}/release"
out=target/epic60
mkdir -p "$out"
for tag in 47-92 47-276 1-92 1-276 6001-92 6002-276; do
    set -- --seed "${tag%-*}" --periods "${tag#*-}"
    "$bin/assistant-eval-person" "$@" --out "$out/plain-$tag.jsonl"
    "$bin/assistant-eval-person" "$@" --axes-probes --out "$out/expanded-$tag.jsonl"
    "$bin/assistant-eval-harness" "$@" --word-order --trace --out "$out/order-$tag.jsonl"
    "$bin/assistant-eval-harness" "$@" --axes-probes --out "$out/axes-$tag.jsonl"
done
python3 -I spikes/assistant-eval/retrieval.py "$out" 47-92 47-276 1-92 1-276
python3 -I spikes/assistant-eval/retrieval.py "$out" 6001-92 6002-276
```

Fresh output SHA-256 values follow. The script checks each person against the matching run header.

| Tag | Order | Residence |
|---|---|---|
| 6001-92 | `e914a9a60d8aec21bee374d487765951090d9534e399c66ee7ca21a0c1d7e72b` | `a78fe4c08f84c06eee765fd6fc5bc8b36420fdf42fba53749eaa80e9ac2cf9ea` |
| 6002-276 | `b2ce2a429d45adc6ba3f93b1e5f02fa21c04177cdeb8065f0d16725e035917c1` | `3fc4dda4b7e956eb1dfa681c05e62edf1cc73f4788a5e7b99598e904cbae72bb` |
