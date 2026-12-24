# Finding 02 · What the six prototypes change

**Recommendation.** Keep prompts out of shipped recall. Grading with a transcript copy recovered 180 missed answers and lost eight previous hits. It also exposed closed facts on 47 probes and returned something on 356 of the 364 probes that required abstention. Prompt withdrawal and transcript replay still need work. The budgeted reader with graded pairs kept closed facts out in these runs but answered 353 abstention probes. Neither result justifies promotion.

On 2026-12-25 the [evaluation](../../../../spikes/assistant-eval/README.md) ran the four synthetic scripts from [the first run](../../epic-47-assistant-eval/findings/01-first-run.md) on Windows with Rust 1.100.1. The [ticket](../tickets/E52-T07-prototype-rerun.md) lists the checks. These counts pool two one-year and two three-year people. Only E47-T04 can answer for five years. All vault results remain partial under the first run's exclusions.

## What cleared the lines

- **Total recall failed.** The recent window returned 618/1,046 (59.1%). The ordinary vault returned 351 (33.6%). The best prototype returned 523 (50.0%). The six together returned 502 (48.0%).
- **The joint paraphrase and abstention line failed.** The vault reached 81/521 paraphrases (15.5%). Graded prompts reached 222/521 (42.6%) and all six reached 212/521 (40.7%). Both clear 35% on these questions. Neither comes close to fewer than 5% false answers on abstention probes. Even the best of these readers there, the brief alone, returned something on 211/364 (58.0%). The bridge used the test model only. A real model's contribution is unmeasured.
- **Rare retention did not improve.** Every reader below missed all 200 rare probes at least three months out. No prototype recovered a rolled-off miss. A lasting exemption cannot raise a Thin source's grade. No ticket in this handover covers the 52 rolled-off misses.

## The readers

Each alternative runs beside ordinary exact recall against the same log immediately before the ordinary use event. Only the ordinary reader writes use events. The other readers cannot affect each other or future log cuts. Each uses the same probe key for scoring only. The baseline bytes up to the prototype summaries, including the trace when requested, match the published runs. This measures a change in reading with history held fixed. Feedback from a different history of use remains unmeasured.

- **prompts** runs the ungraded prompt index. **graded** supplies the generator's separate, exact prompt bytes as a transcript witness to every hook session, in log order. Cards and pastes have no separate prompt entry. **unwitnessed** grades with no copies. The witnesses must be supplied again on replay. The log alone cannot restore this arm. An attached prompt and its reply count as a single returned turn. A standalone prompt can disclose what the person said. Score that disclosure against the script, including closures, without treating the prompt as evidence for a derived fact. Page summaries in the person's words carry no injected assertion.
- **derived** uses the unchanged predicates and exact text from turn records. **time** adds the candidate current-value decision at the log head. **lasting** tests the no-fade policy on current facts. The readers count matches before the source restriction and keep only eligible hook sources for use. In particular a paste holds both sides of a chat. A wording match in it cannot replace an independent witness. No prompt, card or pasted statement supplies evidence for a new fact here. The source policy is for the [owner](../../epic-59-order-and-fact-axes/tickets/E59-T08-sources-decision.md).
- **brief** assembles the ordinary hits and eligible facts with the prototype's shares and a 1,024-token budget. **bridge** only proposes after empty exact retrieval, with the test model, a floor of 1/100 and a limit of five. This permissive floor is an experimental choice. The rule check still requires a current value with verified support. No confirmed fact was served.
- **all-six** starts from graded pairs, excludes standalone prompts from the brief, runs the fact checks and fills the budget with the brief before attaching the fitting prompts of retained hits. The bridge may propose on an empty read. No source or answer key is taken from an unobserved future period.

## All eight measures

Counts are probes. Recall, precise and abstain-false are out of 1,046. Stale and stale-only are out of 202, abstain-correct out of 364, closed and tainted out of 1,410. Precise means every returned item was needed. Abstain-false counts empty responses where an answer was required. The reverse error, giving a false answer where silence was required, appears under false in the next table.

| Arm | recall | precise | stale | stale-only | abstain-correct | abstain-false | closed | tainted |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| vault | 351 | 66 | 14 | 6 | 151 | 251 | 0 | 582 |
| window | 618 | 0 | 10 | 0 | 0 | 0 | 45 | 1260 |
| prompts | 523 | 1 | 20 | 9 | 8 | 2 | 367 | 639 |
| graded | 523 | 1 | 20 | 9 | 8 | 2 | 47 | 639 |
| unwitnessed | 351 | 66 | 14 | 6 | 151 | 251 | 0 | 582 |
| derived | 351 | 66 | 14 | 6 | 151 | 251 | 0 | 582 |
| time | 351 | 66 | 14 | 6 | 151 | 251 | 0 | 582 |
| lasting | 351 | 66 | 14 | 6 | 151 | 251 | 0 | 582 |
| brief | 333 | 74 | 13 | 6 | 153 | 254 | 0 | 2 |
| bridge | 351 | 66 | 14 | 6 | 151 | 251 | 0 | 582 |
| all-six | 502 | 1 | 19 | 9 | 11 | 4 | 0 | 1 |

Direct recall is out of 525, paraphrased recall out of 521 and three-month rare recall out of 200. Token cost is the harness's integer estimate. The peak is the largest single response across all four runs.

| Arm | words:direct/recall | words:paraphrase/recall | rare-after:3m/recall | false | tokens | max_tokens | items | needed | bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| vault | 270 | 81 | 0 | 213 | 184052 | 305 | 17322 | 618 | 734714 |
| window | 321 | 297 | 0 | 364 | 1401525 | 1010 | 69435 | 1137 | 5603970 |
| prompts | 301 | 222 | 0 | 356 | 474873 | 543 | 23290 | 848 | 1897238 |
| graded | 301 | 222 | 0 | 356 | 456870 | 543 | 21801 | 847 | 1825206 |
| unwitnessed | 270 | 81 | 0 | 213 | 184052 | 305 | 17322 | 618 | 734714 |
| derived | 270 | 81 | 0 | 213 | 184052 | 305 | 17322 | 618 | 734714 |
| time | 270 | 81 | 0 | 213 | 184052 | 305 | 17322 | 618 | 734714 |
| lasting | 270 | 81 | 0 | 213 | 184052 | 305 | 17322 | 618 | 734714 |
| brief | 260 | 73 | 0 | 211 | 526132 | 727 | 15005 | 557 | 2103031 |
| bridge | 270 | 81 | 0 | 213 | 184052 | 305 | 17322 | 618 | 734714 |
| all-six | 290 | 212 | 0 | 353 | 864330 | 959 | 19082 | 780 | 3455167 |

For example, the brief alone lost 18 hits and gained eight precise answers. It reduced injected content from 582 to two exposures. Both survivors were cards without a recorded taint label, seed 47 over 276 periods at `p00167` and `p00311`. The combined reader retained the latter. These are quoted hits. No derived fact gained support from them. A live brief still needs a way to tell an unobserved tool history from a clean one.

## Which original misses became hits

The six columns count recovered probes among the original 190 prompt-only, 27 neither, 192 paste, 141 faded, 52 rolled-off and 93 cut misses. Lost counts original hits that disappeared. For each row, 351 plus the six gains less the losses gives its recall. Each probe belongs to one original group even if it has several stating records.

| Arm | prompt | neither | paste | faded | rolled | cut | lost |
|---|---:|---:|---:|---:|---:|---:|---:|
| vault | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| window | 100 | 9 | 106 | 31 | 10 | 72 | 61 |
| prompts | 92 | 0 | 88 | 0 | 0 | 0 | 8 |
| graded | 92 | 0 | 88 | 0 | 0 | 0 | 8 |
| unwitnessed | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| derived | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| time | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| lasting | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| brief | 0 | 0 | 0 | 0 | 0 | 0 | 18 |
| bridge | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all-six | 89 | 0 | 87 | 0 | 0 | 0 | 25 |

All 180 gains from pairing came through hooks. In the 88 gains classified under paste the matching reply term was in a paste, but a different statement of the same fact had a hook prompt with the term. The paste itself remained ineligible. The combined reader recovered 87 such probes. The ordering experiment belongs to E59-T02.

## What could support a fact

The same 4,416 turn records were scanned once per set of alternatives. Counts repeated across arms refer to the same sources. The runs yielded 2, 6, 4 and 10 distinct cited matches, respectively. All 22 came from pastes. The replies use slot labels outside the six predicates' wordings. The time, retention and bridge results therefore say nothing about their effect on a populated eligible fact set. Widening the grammar needs a separate ticket. Attempts counts empty reads sent to the bridge.

| Arm | turns_checked | derived | from_paste | served_facts | copies | attached | standalone | attempts |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| vault | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| window | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| prompts | 0 | 0 | 0 | 0 | 0 | 21770 | 1508 | 0 |
| graded | 0 | 0 | 0 | 0 | 3536 | 21725 | 64 | 0 |
| unwitnessed | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| derived | 4416 | 22 | 22 | 0 | 0 | 0 | 0 | 0 |
| time | 4416 | 22 | 22 | 0 | 0 | 0 | 0 | 0 |
| lasting | 4416 | 22 | 22 | 0 | 0 | 0 | 0 | 0 |
| brief | 4416 | 22 | 22 | 0 | 0 | 0 | 0 | 0 |
| bridge | 4416 | 22 | 22 | 0 | 0 | 0 | 0 | 402 |
| all-six | 4416 | 22 | 22 | 0 | 3536 | 19070 | 0 | 10 |

The short synthetic regression in the harness uses seed 1 and 32 periods. Graded standalone prompts disclose closed facts on nine probes, ungraded on four and the vault on none. The larger runs favour grading on this measure, but a particular session can get worse. Never infer permission to serve a prompt from a reply having once existed.

## Reproduction

From the repository root with a shell, generate the eight files in a throwaway folder. The [report script](../../../../spikes/assistant-eval/rerun.py) checks the four original hashes, all four trace prefixes, the miss cohorts and the score totals. Each arm can also run on its own with its table name as the value of `--prototype`. The harness writes per-run counts and bounds for each group.

```sh
out=$(mktemp -d)
cargo build --locked --release --manifest-path spikes/assistant-eval/Cargo.toml --bin assistant-eval-harness
exe="${CARGO_TARGET_DIR:-spikes/assistant-eval/target}/release/assistant-eval-harness"
for s in 47 1; do
  for p in 92 276; do
    "$exe" --seed "$s" --periods "$p" --out "$out/off-$s-$p.jsonl"
    "$exe" --seed "$s" --periods "$p" --trace --prototype matrix --out "$out/trial-$s-$p.jsonl"
  done
done
python3 -I spikes/assistant-eval/rerun.py "$out"
```

Matrix file SHA-256 values in the order above

```text
47-92 a773c0dfde1bd3b44abea25ca6a2a3926baeb944350cd484e17bf7e246027f81
47-276 db146d347b8e9b8e3d3a03c55e1bb5bc1bcdbd6eaaad51194847ba8eed1e762d
1-92 16d0e59f03667d946fed5cba7a3fa1f6eec8308793925940c1a9b2440cb8c975
1-276 028f0a35b9623c7de3a0d70c0bc266232b845806441d1a10a4276eed466cf9fa
```

Revisit for any different hash, roll-off recovery, new eligible fact, missing source check or change to what a prompt exposes. Recheck the comparisons on fresh seeds before treating them as a release claim.
