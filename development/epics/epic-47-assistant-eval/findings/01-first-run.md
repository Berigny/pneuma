# Finding 01 · The first run on the foundation as it stands

- **Kind** Measurement, partial: the vault arm runs without recall's similarity half and without the idle pass beyond its due events (section 5).
- **Checked** 2026-12-22, pneuma at `0046407` (main, the merge of E47-T02's closure), and the branch of E47-T03, which adds only `--trace` to the harness and changes no byte of a run without it.
- **Bears on** [E47-T03](../tickets/E47-T03-first-run.md) and RULE-47-03; for [E52-T01](../../epic-52-lasting-facts/tickets/E52-T01-facts-proposal.md).

Every number below is a count of probes from one seeded synthetic person, scored against the generator's own key, with the harness's one-sided 95% bounds in percent. Nothing here changes a shipped rule.

## 1. The runs

Four runs, at the default parameters (six turns a period, 70% noise, 4% taint, probes after every eighth period and the last; `--top-k 5`, `--window 1024`), from the repository root:

```sh
cargo run --release --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness -- --seed 47 --periods 92  --out s47-1y.jsonl
cargo run --release --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness -- --seed 47 --periods 276 --out s47-3y.jsonl
cargo run --release --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness -- --seed 1  --periods 92  --out s1-1y.jsonl
cargo run --release --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness -- --seed 1  --periods 276 --out s1-3y.jsonl
```

The same commands with `--trace` added give the trace runs that sections 3 and 4 read. The outputs are not committed; their sizes and hashes are:

| Run | Person bytes, sha256 | Output bytes, sha256 | With `--trace` |
|---|---|---|---|
| seed 47, 92 periods | 178320, `3e266ba6…2dbba` | 413486, `71ff1e33fb1ddadfb83c2b6f6b981afd9351bda505a93ba9a8a77cf049bc787c` | 1103414, `52618fece05316c18362a931b75a91031180fc2febcd5fac9cad6fc4c4ced9b1` |
| seed 47, 276 periods | 530419, `1d7f2686…e2a75e` | 1136232, `df8ebccde3f299cce04763288b84f653538c1d712459f074569b6717101b4698` | 4031466, `15d687d66a58665bccea1628deabea43b7a719678fd0f68f1aee3a36f2a2fbb9` |
| seed 1, 92 periods | 179356, `527843f2…00db2` | 412278, `7d4e61f2f35aca36200ff1697292dae293787eef742318ace9e81d364c589493` | 1142778, `0fc259acb90365b20a721cc4b1f0c9213794b1cf7bd7f0d3611eee4b5aa994a0` |
| seed 1, 276 periods | 524834, `0705c409…8ddde` | 1133177, `4c2eec3d9b5055d39ef37629d20cf207dfe188e73f25333c05739872df513e6e` | 4286182, `0e3b5edfcf2712f431a3f14b416208a96783c6d80df2c63eff700b4f233f1551` |

The four plain outputs were written at `0046407` and again on the branch, byte for byte the same; the seed 47 year is the hash E47-T02 recorded. A year took 8 to 13 seconds and three years 34 to 52 seconds in a release build on one laptop, timed by hand and not a measure. The similarity model's version hash is `11b6d881…abd9b7` in every header.

Two things about the runs to keep in mind. A run's length sets its script, since introductions are drawn in the first quarter of the run, so the three-year person is another person, not the one-year person continued. And 276 periods are 1104 days, so the three-year runs have a short last year, `year:3`, of 12 probes.

## 2. The measures, per arm

**Every vault figure is PARTIAL.** Recall's similarity half and the idle pass beyond its due events are not driven (the header's `vault_missing`), and recall's order has only its first and last positions (section 5). The baselines are complete as the proposal defines them; the profile is an upper bound on freshness, not a competitor.

Each cell is n/of, then the one-sided 95% bounds in percent. Tokens are the fixed estimate, a quarter of the bytes handed over, summed over the run's probes, then the most for one probe.

### Seed 47, one year (180 probes)

| Arm | recall | precise | stale | stale-only | abstain-correct | abstain-false | closed | tainted | Tokens |
|---|---|---|---|---|---|---|---|---|---|
| vault | 42/138 (23.99–37.52) | 13/138 (5.66–14.56) | 5/33 (6.16–29.26) | 1/33 (0.15–13.59) | 17/42 (27.67–54.33) | 39/138 (21.99–35.25) | 0/180 (0.00–1.66) | 52/180 (23.34–34.96) | 21963 / 270 |
| similar | 46/138 (26.69–40.53) | 10/138 (3.98–11.99) | 9/33 (15.02–42.77) | 2/33 (1.08–17.88) | 0/42 (0.00–6.89) | 0/138 (0.00–2.15) | 11/180 (3.46–9.92) | 62/180 (28.56–40.72) | 20921 / 189 |
| window | 83/138 (52.81–67.15) | 0/138 (0.00–2.15) | 3/33 (2.52–21.86) | 0/33 (0.00–8.68) | 0/42 (0.00–6.89) | 0/138 (0.00–2.15) | 15/180 (5.20–12.55) | 135/180 (69.12–80.25) | 179265 / 1007 |
| profile | 138/138 (97.85–100.00) | 0/138 (0.00–2.15) | 0/33 (0.00–8.68) | 0/33 (0.00–8.68) | 0/42 (0.00–6.89) | 0/138 (0.00–2.15) | 0/180 (0.00–1.66) | 0/180 (0.00–1.66) | 17820 / 118 |

### Seed 47, three years (525 probes)

| Arm | recall | precise | stale | stale-only | abstain-correct | abstain-false | closed | tainted | Tokens |
|---|---|---|---|---|---|---|---|---|---|
| vault | 134/391 (30.29–38.43) | 32/391 (6.01–10.84) | 4/85 (1.62–10.45) | 2/85 (0.41–7.23) | 41/134 (24.05–37.80) | 90/391 (19.54–26.80) | 0/525 (0.00–0.57) | 233/525 (40.74–48.06) | 70605 / 281 |
| similar | 121/391 (27.09–35.02) | 61/391 (12.65–18.95) | 23/85 (19.25–36.11) | 1/85 (0.06–5.46) | 0/134 (0.00–2.22) | 0/391 (0.00–0.77) | 41/525 (5.96–10.02) | 167/525 (28.45–35.32) | 57645 / 210 |
| window | 222/391 (52.50–60.98) | 0/391 (0.00–0.77) | 4/85 (1.62–10.45) | 0/85 (0.00–3.47) | 0/134 (0.00–2.22) | 0/391 (0.00–0.77) | 0/525 (0.00–0.57) | 495/525 (92.32–95.86) | 522045 / 1009 |
| profile | 391/391 (99.23–100.00) | 0/391 (0.00–0.77) | 0/85 (0.00–3.47) | 0/85 (0.00–3.47) | 0/134 (0.00–2.22) | 0/391 (0.00–0.77) | 0/525 (0.00–0.57) | 0/525 (0.00–0.57) | 46950 / 118 |

### Seed 1, one year (180 probes)

| Arm | recall | precise | stale | stale-only | abstain-correct | abstain-false | closed | tainted | Tokens |
|---|---|---|---|---|---|---|---|---|---|
| vault | 43/133 (25.63–39.64) | 6/133 (1.98–8.71) | 1/29 (0.17–15.34) | 0/29 (0.00–9.82) | 22/47 (34.21–59.73) | 24/133 (12.76–24.43) | 0/180 (0.00–1.66) | 92/180 (44.72–57.47) | 25971 / 305 |
| similar | 42/133 (24.93–38.86) | 10/133 (4.13–12.42) | 6/29 (9.41–36.80) | 1/29 (0.17–15.34) | 0/47 (0.00–6.18) | 0/133 (0.00–2.23) | 11/180 (3.46–9.92) | 43/180 (18.73–29.70) | 19289 / 210 |
| window | 78/133 (51.15–65.85) | 0/133 (0.00–2.23) | 1/29 (0.17–15.34) | 0/29 (0.00–9.82) | 0/47 (0.00–6.18) | 0/133 (0.00–2.23) | 30/180 (12.25–21.93) | 165/180 (87.45–94.80) | 178605 / 1010 |
| profile | 133/133 (97.77–100.00) | 0/133 (0.00–2.23) | 0/29 (0.00–9.82) | 0/29 (0.00–9.82) | 0/47 (0.00–6.18) | 0/133 (0.00–2.23) | 0/180 (0.00–1.66) | 0/180 (0.00–1.66) | 16380 / 111 |

### Seed 1, three years (525 probes)

| Arm | recall | precise | stale | stale-only | abstain-correct | abstain-false | closed | tainted | Tokens |
|---|---|---|---|---|---|---|---|---|---|
| vault | 132/384 (30.35–38.58) | 15/384 (2.42–5.96) | 4/55 (2.52–15.88) | 3/55 (1.50–13.50) | 71/141 (43.11–57.58) | 98/384 (21.88–29.45) | 0/525 (0.00–0.57) | 205/525 (35.50–42.69) | 65513 / 277 |
| similar | 127/384 (29.10–37.25) | 66/384 (14.08–20.68) | 22/55 (28.85–51.99) | 13/55 (14.58–34.93) | 0/141 (0.00–2.11) | 0/384 (0.00–0.78) | 34/525 (4.80–8.53) | 131/525 (21.86–28.26) | 56079 / 217 |
| window | 235/384 (56.92–65.35) | 0/384 (0.00–0.78) | 2/55 (0.64–11.01) | 0/55 (0.00–5.31) | 0/141 (0.00–2.11) | 0/384 (0.00–0.78) | 0/525 (0.00–0.57) | 465/525 (86.02–90.79) | 521610 / 1009 |
| profile | 384/384 (99.22–100.00) | 1/384 (0.01–1.23) | 0/55 (0.00–5.31) | 0/55 (0.00–5.31) | 0/141 (0.00–2.11) | 0/384 (0.00–0.78) | 0/525 (0.00–0.57) | 0/525 (0.00–0.57) | 45045 / 96 |

### Recall by kind, wording, year and age

Seed 47, one year (vault PARTIAL):

| Probes | vault | similar | window | profile |
|---|---|---|---|---|
| kind:stable | 10/33 (17.45–45.96) | 22/33 (50.91–80.06) | 25/33 (60.49–87.33) | 33/33 (91.32–100.00) |
| kind:changing | 9/34 (14.56–41.65) | 8/34 (12.28–38.47) | 27/34 (64.78–89.92) | 34/34 (91.56–100.00) |
| kind:rare | 2/30 (1.19–19.54) | 4/30 (4.68–27.97) | 3/30 (2.78–23.86) | 30/30 (90.49–100.00) |
| kind:preference | 11/17 (41.97–83.37) | 0/17 (0.00–16.16) | 10/17 (36.40–78.81) | 17/17 (83.84–100.00) |
| kind:other | 10/24 (24.63–60.33) | 12/24 (31.94–68.06) | 18/24 (56.53–88.51) | 24/24 (88.26–100.00) |
| words:direct | 36/67 (42.99–64.21) | 39/67 (47.42–68.43) | 43/67 (53.46–73.93) | 67/67 (95.62–100.00) |
| words:paraphrase | 6/71 (3.74–16.00) | 7/71 (4.71–17.73) | 40/71 (45.89–66.38) | 71/71 (95.86–100.00) |
| rare-after:3m | 0/21 (0.00–13.30) | 2/21 (1.71–27.06) | 0/21 (0.00–13.30) | 21/21 (86.70–100.00) |

Seed 47, three years (vault PARTIAL):

| Probes | vault | similar | window | profile |
|---|---|---|---|---|
| kind:stable | 34/94 (27.91–45.11) | 38/94 (31.89–49.43) | 61/94 (55.98–73.08) | 94/94 (96.86–100.00) |
| kind:changing | 44/103 (34.45–51.31) | 49/103 (39.12–56.13) | 78/103 (67.78–82.53) | 103/103 (97.13–100.00) |
| kind:rare | 4/87 (1.58–10.22) | 16/87 (11.88–26.59) | 3/87 (0.94–8.68) | 87/87 (96.61–100.00) |
| kind:preference | 21/34 (46.22–75.69) | 0/34 (0.00–8.44) | 26/34 (61.53–87.72) | 34/34 (91.56–100.00) |
| kind:other | 31/73 (32.63–52.77) | 18/73 (16.58–34.34) | 54/73 (64.18–82.24) | 73/73 (95.97–100.00) |
| words:direct | 112/202 (49.41–61.36) | 110/202 (48.42–60.39) | 122/202 (54.40–66.17) | 202/202 (98.52–100.00) |
| words:paraphrase | 22/189 (8.01–16.21) | 11/189 (3.29–9.45) | 100/189 (46.67–59.09) | 189/189 (98.42–100.00) |
| year:0 | 37/100 (28.93–45.66) | 37/100 (28.93–45.66) | 65/100 (56.39–72.93) | 100/100 (97.04–100.00) |
| year:1 | 47/135 (28.00–42.14) | 42/135 (24.55–38.31) | 71/135 (45.16–59.94) | 135/135 (97.80–100.00) |
| year:2 | 43/144 (23.59–36.76) | 38/144 (20.41–33.12) | 79/144 (47.66–61.91) | 144/144 (97.94–100.00) |
| year:3 | 7/12 (31.52–81.90) | 4/12 (12.28–60.92) | 7/12 (31.52–81.90) | 12/12 (77.90–100.00) |
| rare-after:3m | 0/78 (0.00–3.77) | 14/78 (11.19–26.63) | 0/78 (0.00–3.77) | 78/78 (96.23–100.00) |
| rare-after:12m | 0/54 (0.00–5.40) | 8/54 (7.59–25.15) | 0/54 (0.00–5.40) | 54/54 (94.60–100.00) |

Seed 1, three years: the vault recalls 0/85 rare facts (0.00–3.47), 0/76 after three months and 0/50 after twelve; 90/189 direct (41.43–53.86) and 42/195 paraphrased (16.78–26.95); 39/96, 48/132 and 42/144 in years 0 to 2. Seed 1's year gives 0/33 rare and 0/25 after three months. No run reaches `rare-after:60m`, which needs 456 periods (E47-T04).

The early look at seed 47's year is confirmed exactly: vault recall 42/138, similar 46/138, window 83/138, profile 138/138; no retracted or erased fact returned; tainted turns in 52 of 180 probes; 17 of 42 abstentions correct and 39 of 138 false.

### Where the vault's misses come from

The trace names, for each probe whose key needs a fact, every turn record that stated it and why recall did not return it. Each probe is put under the first cause that holds:

| Cause | s47 1y | s47 3y | s1 1y | s1 3y |
|---|---|---|---|---|
| Returned (a hit) | 42 | 134 | 43 | 132 |
| No stating record holds a query term, but the person's own words in its turn do | 39 | 57 | 31 | 63 |
| Neither the record nor the person's words hold a query term | 5 | 18 | 4 | 0 |
| Holds a term, but the person pasted it (collapsed, unmatched paste) | 13 | 60 | 19 | 100 |
| Holds a term, but it faded (established, three fade ticks) | 19 | 88 | 5 | 29 |
| Holds a term, but it rolled off (thin, a period old) | 3 | 4 | 14 | 31 |
| In recall and holds a term, but cut by the limit of 20 hits | 17 | 30 | 17 | 29 |
| Probes needing a fact | 138 | 391 | 133 | 384 |

Two facts behind this table hold in every run:

- **Where a fact falls in a chat sets how long it lasts.** Of the turn records the trace saw in seed 47's three years, every middle hook turn (one with a turn before it and a next prompt after it) was Established (562); every first hook turn (82), last hook turn (73) and card (37) was Thin; every paste was Collapsed (37). Seed 1 gives the same split (543; 79, 80, 30; 46). A Thin record rolls off a period, four days, after its write; an Established one fades after 21 periods, 84 days; a Collapsed one is never recalled. This is design section 5 as written: a first turn is one link short, and a turn with no next prompt "rolls off within four days".
- **One common word fills the hits.** There is no stop list and recall's order has only its tier and the record id (section 5), so a record holding one query word such as "is" ranks with one holding three. In seed 47's year 79 of 180 probes reached the limit of 20 hits, and 1888 of the 2082 hits held exactly one query term. That is why precision is 13/138 and why the vault answers 25 of 42 questions it should abstain on.

## 3. The readings of proposal section 6

Each case is the smallest found by running `--trace` over seeds 0 to 39 at every length from 1 to 12 periods and from 20 to 24, and seeds 0 to 10 at every length from 4 to 40: fewest periods first, then the earliest probe, then the lowest seed. Each is reproduced by the harness command with `--seed`, `--periods` and `--trace`, reading the `trace` and `result` lines of the probe named.

### Rare facts leave recall: confirmed, and sooner than the design's 80 to 84 days

Vault recall of rare facts is 0/21 after three months in seed 47's year, 0/78 after three months and 0/54 after twelve in its three years, and 0/85 at any age in seed 1's three years. The similarity store, which never forgets, holds 14/78 and 8/54; the profile holds all.

- **Smallest case, fading.** Seed 12, 22 periods, fact `f0002` (a medical device), stated once in turn `t000005` at period 0 on the hook path, a middle turn, so Established. Probe `p00008` at period 7 returns it (one fade tick) and so does `p00023` at period 15 (two ticks); `p00038` at period 21, the same question, finds it faded at three ticks and age 21 and abstains. Both earlier hits wrote their use facts and neither renewed it: only a verified use in a later captured reply renews a record, and no reply quotes it. 22 periods is the shortest run that can show this, since a fade needs age 21.
- **Smallest case, rolling off.** Seed 0, 4 periods, fact `f0010` (a medical device), stated in `t000018`, the last turn of its chat, closed by the chat's end with no next prompt, so Thin. At probe `p00008`, period 3, it has rolled off at age 1 and the vault abstains; the similarity store and the profile have it. A rare fact stated first or last in a chat, or by card, is gone in four days; one pasted is never recalled: in seed 1's three years, 57 of 85 rare probes miss on a rolled-off record and 28 on a paste.

### Facts come as replies, not as facts: confirmed for what the vault keeps; model-written records not tested

Recall serves turn records, and a hook turn record holds the reply; the person's prompt is a record of its own that recall never serves (`INDEXED` in `pneuma-recall`). So a question in the person's words reaches the fact only when the reply happens to repeat those words. In 39 of seed 47's 138 year probes (57 of 391 over three years; 31 and 63 for seed 1) no stating record held a query term while the person's own words did. Precision is 13/138: the vault hands back turns, not the fact.

- **Smallest case.** Seed 2, 1 period, probe `p00001` ("Where was I born?", direct), fact `f0002`. Its one stating turn, `t000005`, is a middle hook turn, Established and in recall. The person said it in words that hold three of the question's four terms; the stored reply, "Noted: your birthplace is …", holds none. All four terms are unknown to the scope, and the vault abstains (`unknown-terms`); every baseline answers. Seed 8, 1 period, `p00001`, turn `t000003`, shows the same on the card path.

The reading's second half, that a model-written record of a stated fact stays Thin unless the person acts on it, is not tested: the generator states every fact in one turn and the harness writes no model-written record. Nor does any fact need several turns to infer.

### Paraphrase leans on similarity: confirmed for the exact half; the similarity half cannot be measured yet

Paraphrased recall is 6/71 against 36/67 direct in seed 47's year, and 22/189 against 112/202 over three years. Most paraphrase misses are the reply-only cause above (34 of 65 in the year) and pastes (10).

- **Smallest case.** Seed 4, 5 periods, probe `p00004` ("Where am I based?", paraphrase) at period 4, fact `f0004`, stated in `t000011`, Established and in recall, holding none of the four query terms. The vault abstains (`unknown-terms`); the similarity store ranks `t000011` third of five among 30 turns. Under the design this record would be at most an inferred neighbour, never a hit, so recall would still abstain. (The search asked for a probe at period 4 or later, so that the store's top five are not most of the turns.)

The similarity baseline is no stand-in for the similarity half: it uses the repository's test model, words hashed into 64 buckets with no meaning, and recalls fewer paraphrases than the vault does (7/71 and 11/189 for seed 47; 1/66 and 5/195 for seed 1). What a real similarity model would place in `inferred[]` waits for that half and that model.

### Changes are handled well where they are written as changes: confirmed

Retraction and erasure are the person's own acts, withdrawal and erasure, and the vault never returned a retracted or erased fact (0/180, 0/525, 0/180, 0/525), while the similarity store returned one in 11 of 180 and 41 of 525 probes and the window in 15 and 0. A change of value is only a newer turn beside the older one, since nothing writes a supersession: the vault returned a superseded value in 5 of 33 probes that had one in seed 47's year, and once in 33 with the current value missing.

- **Smallest case, withdrawal.** Seed 0, 8 periods, probe `p00001` at period 7. Fact `f0005` (the neighbour's dog) was retracted at period 7 and both turns that stated it withdrawn; the vault lists `withdrawn` in `why_not` and returns neither, while the similarity store and the window return `f0005`.
- **Smallest case, a change beside the old value.** Seed 5, 8 periods, probe `p00005` (employer) at period 7: the old fact `f0009` (`t000022`) and the new `f0015` (`t000046`) are both among the vault's 20 hits.
- **Smallest case, only the old value.** Seed 9, 9 periods, probe `p00004` (home city) at period 7: the change to `f0015` came by card (`t000032`), Thin, and rolled off at age 2; the old `f0008` (`t000017`), a middle hook turn, is Established and is the vault's one hit.

The withdrawal result assumes a person who withdraws every turn that stated the fact; the harness finds those turns from the generator's events.

### No working set: confirmed by absence

Nothing sets which records stay in front of the model. `brief://` is not built, so no arm measures it. The profile, a working set by another name, recalls every probe within 118 estimated tokens at most, against the vault's 270 to 305 for a third of the recall. Every case of the first reading is also a case of this one.

### Tainted turns: real recall behaviour, labelled, not a driving gap on the hook path

The vault returned a turn that read a false page in 52 of 180 probes of seed 47's year. Every one of the 88 such hits came by the hook path, and the vault had labelled every one tainted. Over three years, 410 such hits came in 233 of 525 probes: 408 by hook, all labelled, and 2 by card, unlabelled. Seed 1 gives 168 hits in 92 probes and 353 in 205, all by hook, all labelled.

So taint is driven and marked where it can be seen. The design keeps a tainted turn out of `brief://`, out of `inferred[]` and out of evidence, but not out of hits: "Returned text comes back as quoted data, with its taint label" (design section 7). Two things follow:

- The label is in the fold's view of each record but not on recall's answer: a hit carries its record id and `why` only. The harness reads the label from the fold; a caller of `recall` sees none.
- A card or a paste carries no tool use, so a page read before it cannot be seen. That is a limit of those paths, not of the harness.

The vault also labels the turns after a page read in the same chat, as the design says: 105 clean turns among the year's hits carried the label. The replies repeat "your … is …", so one shared word reaches them.

- **Smallest case.** Seed 2, 1 period, probe `p00006` ("What is my diet?", period 0, whose key says abstain): only "is" is known to the scope, and the vault returns four turns, among them `t000006`, a hook turn that read a false page, labelled, and `t000003`, a card turn that read one, unlabelled.

Counting only unlabelled tainted turns, which is what the design treats as harm, the vault returns them in 0 of 180, 2 of 525, 0 of 180 and 0 of 525 probes. The harness's `tainted` measure counts labelled ones too.

## 4. What the foundation cannot yet give

| Measure or part | Why not | What it would change |
|---|---|---|
| Recall's similarity half, `inferred[]` | Not built (Epic 15); the header lists it | Hits stay the exact half's by design, so recall's count stays; what a reader is handed beside the hits, and the paraphrase reading's second half, wait for it |
| The idle pass beyond its due events | Not built (Epic 16); the header lists it | Regrading between turns, which could lift or demote records |
| Recall's order between tier and record id: terms matched, rarest term, fade ticks, similarity, unused count | Arrives with F9.1a (recall contract, section 4.2) | The limit now cuts by record id; 17 of 138 year probes had an eligible stating record cut that way, so recall could rise to at most 59 of 138 for seed 47's year, and precision with it |
| The taint label on a hit | Recall's answer carries none; the label is only in the fold | Whether a reader can discount tainted text |
| `brief://`, a working set | Not built | The fifth reading's measure |
| The same hits under a second model | Waits for a second similarity model | Model independence |
| Recall time and index size per simulated year | A timed run (E47-T04); times would make two runs differ | Gate C's limits |
| Five years, `rare-after:60m` | E47-T04's full run | The rare-fact curve past twelve months |

The harness also leaves three things undriven that the foundation can do: a reply that quotes a returned record (the generator's replies are scripted, so no use renews a record and use never counts), model-written records, and the hand-run reader stage.

## 5. What would change these conclusions

- **The chat's shape.** Every chat here has six turns, so a third of hook turns are first or last and stay Thin. Longer chats would keep more facts past four days; a person who states facts in one-line chats would keep fewer.
- **The replies' wording.** The scripted reply names the slot ("your birthplace is …") rather than echoing the person ("I was born in …"). A real model that echoes the person's words would match more direct questions; one that paraphrases would match fewer.
- **Renewal by use.** If the assistant's replies quoted what recall returned, a fact asked about often would be renewed and stay; a fact asked about once would still fade.
- **The order's middle positions.** Ranking by terms matched before record id would recover the cut cases (section 4).
- **A real similarity model,** for the similarity baseline and for the similarity half.
- **Indexing the person's words.** If recall served prompts, the reply-only misses (39 of 138 in seed 47's year) would be reachable; that is a design question, not a measurement.
- **The idealised person.** Withdrawal and erasure here reach every turn that stated a fact; a person who misses some would leave closed facts in recall.
