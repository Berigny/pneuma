# Finding 04 · What survived the long replay

**Keep the reader in the experiment.** It found more target records than the plain window on all three fresh histories and left every silence control empty. It also returned obsolete replies, and most independent rare statements on the fresh histories were still missing. This measures whether the requested synthetic record was retrieved. A displayed reply is insufficient evidence for a lasting fact.

## The original misses

The [original comparison](01-diagnosis.md) counted **200 questions about 12 single-mention facts** aged at least 23 four-day periods. We reproduced the original input and output bytes for all four histories, including their separate residence controls. The window, ordinary recall and widening without retention all missed every one of these 200 questions. With retention and a final check we recovered 82 questions about six facts.

| Earlier reason for missing | Recovered / probes |
|---|---:|
| Words only in the prompt | 12 / 49 |
| Neither side matched | 2 / 13 |
| Paste | 0 / 35 |
| Faded | 68 / 68 |
| Rolled off | 0 / 35 |

A question can reach a reply by a recognized topic even when its words never occurred in the reply. No prompt was returned. All 82 hits were on hooks, out of 165 hook probes. No paste or rolled-off Thin source was restored. Recurring questions about one durable statement can make a small gain look large.

## Paired results

Each row of the main comparison uses a separate history or set of histories. Only **Fresh total** pools the three fresh rows. Each tag is seed and length in four-day periods. The five-year run extends past five years to allow for the initial statement. The extra 640-period run was added after inspecting the ages in the planned sample. It stays separate.

| History | Asked | Window | Ordinary | Retained and checked | Wins / losses vs window | Nonempty / silence controls | Stale only / at risk |
|---|---:|---:|---:|---:|---:|---:|---:|
| Original four | 1,046 | 618 | 351 | 730 | 251 / 139 | 0 / 364 | 11 / 202 |
| 8201-92 | 143 | 80 | 35 | 85 | 25 / 20 | 0 / 37 | 5 / 34 |
| 8202-276 | 392 | 222 | 130 | 240 | 61 / 43 | 0 / 133 | 0 / 78 |
| 8203-496 | 679 | 395 | 272 | 486 | 158 / 67 | 0 / 251 | 0 / 134 |
| **Fresh total** | **1,214** | **697** | **437** | **811** | **244 / 130** | **0 / 421** | **5 / 246** |
| Extra 8204-640 | 910 | 514 | 285 | 685 | 215 / 44 | 0 / 290 | 9 / 174 |

The original and fresh recall bounds are 67.36–72.13% and 64.51–69.04% with the harness's two one-sided 95% bounds. The observed false responses are below the strict 5% target on every history. The corresponding upper bounds for the original, pooled fresh and extra controls are 0.82%, 0.71% and 1.03%. With only 37 controls in 8201-92 its upper bound is 7.78%. Repeated questions share sources and histories. These bounds describe the benchmark convention and cannot establish performance on independent users.

**A stale-only response still matters on an answerable question.** The earlier grade and display can be valid even when the current replacement is unavailable. In 47-92, probe `p00166` retrieved `t000362` 27 periods after a correction on a paste. The largest such gap on the fresh histories was 38 periods (152 days) on 8201-92, `p00155`, `t000286`. Neither case is a silence control. All stale results for the combined reader were misses. It disclosed zero closed or tainted turns and returned zero wrong subjects or predicates on these runs, including the dated panel. That leaves a material version problem. Before any live use, test explicit, replayable invalidation when newer evidence cannot be read. An unverified replacement cannot establish the new value.

### Rare, by age

Cells give questions recovered / asked, then distinct facts recovered at least once / represented. An age threshold counts each qualifying question once. The columns overlap. A dash means unmeasured. The window and ordinary readers retrieved zero on every measured cell.

| History | ≥ 23 periods, about three months | ≥ 92, about one year | ≥ 456, about five years |
|---|---:|---:|---:|
| Original | 82 / 200 · 6 / 12 | 38 / 104 · 2 / 6 | — |
| 8201-92 | 0 / 24 · 0 / 3 | — | — |
| 8202-276 | 0 / 85 · 0 / 3 | 0 / 58 · 0 / 3 | — |
| 8203-496 | 45 / 146 · 1 / 3 | 36 / 120 · 1 / 3 | 0 / 1 · 0 / 1 |
| Fresh total | 45 / 255 · 1 / 9 | 36 / 178 · 1 / 6 | 0 / 1 · 0 / 1 |
| Extra | 72 / 216 · 1 / 3 | 64 / 190 · 1 / 3 | 18 / 53 · 1 / 3 |

Fresh three-month probes split into 45 / 227 hook and 0 / 28 card. In the extra history all 216 used hooks. On **all** original questions, direct / alternate wording recovered 363 / 525 and 367 / 521. Fresh results were 439 / 639 and 372 / 575. These are generated English formulations within a finite vocabulary.

### What each step contributed

Each cell gives hits, nonempty controls and probes containing any stale version. A hit needs all required targets. It can also include stale or irrelevant material. Each guard rejects incomplete or ambiguous sets. The veto always sees all projected versions, including retained sources. It cannot add a candidate. Thus the comparison isolates what retention lets the reader **return**.

| Reader | Original | Fresh |
|---|---:|---:|
| Window | 618 · 364 · 10 | 697 · 421 · 9 |
| Ordinary | 351 · 213 · 14 | 437 · 249 · 8 |
| Guard ordinary | 279 · 0 · 2 | 369 · 0 · 1 |
| Widen current | 661 · 211 · 27 | 743 · 243 · 19 |
| Widen current and guard | 546 · 0 · 5 | 644 · 0 · 2 |
| Include retained | 873 · 211 · 183 | 948 · 243 · 223 |
| Include retained and guard | 730 · 0 · 11 | 811 · 0 · 5 |

The ordinary candidates are the common fallback, checked for eligibility. Widening takes the union of the complete requested topic regions before the same fallback. The second order promotes an earned constraint then adaptation pair from the **same category and pass** on the native record walk. The two orders gave exactly the same displayed lists before and after the guard on all histories. No walk-only win or loss occurred. The subject role experiment in [08](08-subject-from-words.md) and [09](09-selective-affinity.md) is separate.

Every arm is charged the window's full-turn cost rounded up in quarters of bytes, including prompts, with a maximum of 1,024 estimated tokens. Prompt lengths are used for budget accounting only. The native vault and experimental readers also have the vault's 20-item limit. The native window can exceed 20 items. Holding it to 20 as well yielded 357 and 402 hits on the original and fresh histories. Combined gains / losses against that control were 444 / 71 and 477 / 68. The original window exposed closed material on 45 probes and tainted material on 1,260, ordinary on 0 and 582 respectively. The fresh counts were 15 and 1,500 for the window and 0 and 744 for ordinary.

### Dated and multiple people

These are separate histories with extra turns. Single-person probes ask about one previous date or two endpoints of a move. Two-person probes require both current homes. The guard checks the latest eligible start on or before each date, suppresses ties and requires distinct endpoints. Missing evidence can still hide a move.

| Histories | Asked | Window | Ordinary | Retained and checked |
|---|---:|---:|---:|---:|
| Original, one person | 376 | 24 | 200 | 258 |
| Original, two people | 188 | 6 | 15 | 148 |
| Fresh, one person | 436 | 8 | 269 | 364 |
| Fresh, two people | 218 | 0 | 12 | 122 |

Against the window, the original panel gained 388 and lost 12. The fresh panel gained 478 and lost none. Nonempty silence controls were 0 / 564 and 0 / 654. Stale-only responses were 16 / 744 and 10 / 866 at risk. The at-risk denominator uses the harness's excluded superseded versions, including controls. Original and fresh gains use independent timelines. Do not add this panel to the previous totals.

## Reproduction

Use the implementation revision in [the record](../tickets/E60-T04-longitudinal.md). Local Windows release runs used the pinned compiler and Python 3.13.11. The following equivalent shell commands run the full matrix from the repository root.

```sh
set -eu
out=target/longitudinal
mkdir -p "$out"
export CARGO_TARGET_DIR="$PWD/target/eval-build"
cargo build --manifest-path spikes/assistant-eval/Cargo.toml --release --bins --locked
bin="$CARGO_TARGET_DIR/release/assistant-eval"
for tag in 47-92 47-276 1-92 1-276 8201-92 8202-276 8203-496 8204-640
do
  set -- --seed "${tag%-*}" --periods "${tag#*-}"
  "$bin-person" "$@" --out "$out/plain-$tag.jsonl"
  "$bin-harness" "$@" --projection --trace --word-order --out "$out/single-$tag.jsonl"
  if [ "$tag" != 8204-640 ]
  then
    "$bin-person" "$@" --axes-probes --out "$out/expanded-$tag.jsonl"
    "$bin-harness" "$@" --projection --axes-probes --out "$out/multi-$tag.jsonl"
  fi
done
python3 -I spikes/assistant-eval/longitudinal.py --check
python3 -I spikes/assistant-eval/longitudinal.py "$out"
```

- [Projection](../../../../spikes/assistant-eval/src/harness/projection.rs) emits pre-use changes for witnessed, scoped reply bytes only. The first path takes current replies. The second also admits inspection of faded Established replies. Neither restores rolled-off Thin, paste, outside, disputed, tainted, withdrawn or erased sources. Only ordinary recall writes use events. A reader that changed later history could have different results. This is a replay of fixed cuts, with no physical restore or test of independent model behavior.
- [Reader and scorer](../../../../spikes/assistant-eval/longitudinal.py) keep questions, display text and the cut apart from keys, probe categories, fact events and future dates. The reader recognizes a bounded set of topics and acknowledgment forms. It checks explicit revisions and dropped candidates. Simulated hooks and cards can establish what was displayed. They cannot by themselves verify a person's assertion, extend the approved predicates or authorise a current answer.
- `counts.json` has SHA-256 for each complete run and for the control with projection rows removed. It includes age, source combination, wording, kind, losses, wrong subjects and relationships, stale, silence, budgets, exact bounds and unmeasured ages. `paired.jsonl` gives the ordered ids and scored differences for every probe, including 0, 1, 2, 3 and the scoped O and X visits for each projected source. Null means outside the projection. Only the scorer uses target ids.
- Local SHA-256 for `counts.json` was `ae44aadc62e44f7d1360edba0cde93981172af425d053711098bfabac7a70557`. For `paired.jsonl` it was `7cf157a9913cf7ae184d006fdc43e265a2869b39db7c081b1bbbe874fd34aa01`. The named CI checks exercise small histories and counterexamples. The full matrix is a local measurement.
