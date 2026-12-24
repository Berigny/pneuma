# Finding 02 · Moving the 20-hit cut

**Thirty of 93 cut misses became hits. Twenty-eight hits fell out.** Recall moved from 351 to 353 of 1,046, with precision unchanged at 66 fully relevant answers. None of the 213 false answers on 364 abstention probes went away. The two word keys alone leave the recall gap open. The [full order](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md) still needs its own comparison.

## Method

On 2026-12-25, Rust 1.100.1 on Windows ran the [four scripts](../../epic-47-assistant-eval/findings/01-first-run.md) against the vault and the alternative reader on the same history. Both answer before the ordinary use event. The alternative writes nothing. It reconstructs the unfiltered probes' posting union in scope, applies the same age, grade and skip checks and verifies hits in order through the vault. The run stops if the reconstructed tier and id order disagrees with the original hits. Sorting by tier descending, more distinct matches first, smallest posting length first and record id ascending then precedes the 20-hit cut. No word is dropped. A term present in three quarters of records still matches. Shared depth, fade as an ordering key, similarity and unused count remain unmeasured.

## Measures

Runs are seed and period count. Each cell gives successes over applicable probes and the harness's one-sided 95% bounds in percent. Precise counts answers with only needed items. Right silence is empty on an abstention probe. Wrong silence is empty when a fact was needed. A false answer returns something when silence was required.

| Run | Order | Recall | Precise | Right silence | Wrong silence | False answers |
|---|---|---|---|---|---|---|
| 47-92 | vault | 42/138 (23.99–37.52) | 13/138 (5.66–14.56) | 17/42 (27.67–54.33) | 39/138 (21.99–35.25) | 25/42 (45.67–72.33) |
| 47-92 | word-order | 47/138 (27.36–41.28) | 13/138 (5.66–14.56) | 17/42 (27.67–54.33) | 39/138 (21.99–35.25) | 25/42 (45.67–72.33) |
| 47-276 | vault | 134/391 (30.29–38.43) | 32/391 (6.01–10.84) | 41/134 (24.05–37.80) | 90/391 (19.54–26.80) | 93/134 (62.20–75.95) |
| 47-276 | word-order | 126/391 (28.31–36.34) | 32/391 (6.01–10.84) | 41/134 (24.05–37.80) | 90/391 (19.54–26.80) | 93/134 (62.20–75.95) |
| 1-92 | vault | 43/133 (25.63–39.64) | 6/133 (1.98–8.71) | 22/47 (34.21–59.73) | 24/133 (12.76–24.43) | 25/47 (40.27–65.79) |
| 1-92 | word-order | 47/133 (28.44–42.74) | 6/133 (1.98–8.71) | 22/47 (34.21–59.73) | 24/133 (12.76–24.43) | 25/47 (40.27–65.79) |
| 1-276 | vault | 132/384 (30.35–38.58) | 15/384 (2.42–5.96) | 71/141 (43.11–57.58) | 98/384 (21.88–29.45) | 70/141 (42.42–56.89) |
| 1-276 | word-order | 133/384 (30.60–38.84) | 15/384 (2.42–5.96) | 71/141 (43.11–57.58) | 98/384 (21.88–29.45) | 70/141 (42.42–56.89) |

## Misses

These are misses per probe needing a fact. Where a matching eligible record exists, a miss is a cut. The other five groups are unchanged. Prompt means only the person's words match, neither means both sides miss and paste means the matching records are all collapsed pastes.

| Run | Order | prompt | neither | paste | faded | rolled | cut |
|---|---|---|---|---|---|---|---|
| 47-92 | vault | 39/138 (21.99–35.25) | 5/138 (1.43–7.47) | 13/138 (5.66–14.56) | 19/138 (9.20–19.55) | 3/138 (0.59–5.53) | 17/138 (8.00–17.91) |
| 47-92 | word-order | 39/138 (21.99–35.25) | 5/138 (1.43–7.47) | 13/138 (5.66–14.56) | 19/138 (9.20–19.55) | 3/138 (0.59–5.53) | 12/138 (5.09–13.71) |
| 47-276 | vault | 57/391 (11.72–17.85) | 18/391 (2.99–6.76) | 60/391 (12.42–18.67) | 88/391 (19.06–26.26) | 4/391 (0.35–2.33) | 30/391 (5.57–10.27) |
| 47-276 | word-order | 57/391 (11.72–17.85) | 18/391 (2.99–6.76) | 60/391 (12.42–18.67) | 88/391 (19.06–26.26) | 4/391 (0.35–2.33) | 38/391 (7.36–12.55) |
| 1-92 | vault | 31/133 (17.39–30.14) | 4/133 (1.03–6.75) | 19/133 (9.56–20.26) | 5/133 (1.49–7.75) | 14/133 (6.47–15.97) | 17/133 (8.31–18.56) |
| 1-92 | word-order | 31/133 (17.39–30.14) | 4/133 (1.03–6.75) | 19/133 (9.56–20.26) | 5/133 (1.49–7.75) | 14/133 (6.47–15.97) | 13/133 (5.87–15.10) |
| 1-276 | vault | 63/384 (13.36–19.84) | 0/384 (0.00–0.78) | 100/384 (22.37–29.99) | 29/384 (5.45–10.16) | 31/384 (5.90–10.74) | 29/384 (5.45–10.16) |
| 1-276 | word-order | 63/384 (13.36–19.84) | 0/384 (0.00–0.78) | 100/384 (22.37–29.99) | 29/384 (5.45–10.16) | 31/384 (5.90–10.74) | 28/384 (5.23–9.87) |

## Changed answers

Changed includes a permutation of the same hits. Membership counts only changes to the set of turns. Gained and lost compare the probe's required answer. The smallest examples in the four runs, taking the fewest indexed turn records then the fewest eligible candidates, both occur at 142 records and 33 eligible candidates on seed 47, 92 periods. Probe `p00039` gains `t000123` with three matching terms. Probe `p00041` loses `t000083` with one.

| Seed | Periods | Changed | Membership | Gained | Lost |
|---|---|---|---|---|---|
| 47 | 92 | 71 | 45 | 8 | 3 |
| 47 | 276 | 208 | 154 | 5 | 13 |
| 1 | 92 | 84 | 59 | 6 | 2 |
| 1 | 276 | 175 | 131 | 11 | 10 |

## False answers and their costs

Call a word common when its posting in the caller's scope holds **more than 10%** of indexed turn records at the probe. Exactly 100 of the 213 false answers had just one distinct matched word across all returned hits and that word was common. In 163 every matched word was common. The rows count separate retrospective choices on the ordered hits. No two terms together means no one hit matched at least two distinct query terms. Under half together means no one hit matched at least half the distinct query terms, including unknown words in the denominator.

| Hypothetical reason for silence | False answers prevented | Hits lost |
|---|---|---|
| one common word | 100 | 54 |
| only common words | 163 | 87 |
| no two terms together | 157 | 107 |
| under half together | 196 | 172 |

Each choice would sacrifice correct answers. I recommend testing additional corroboration on held-out probes before considering any change to abstention. No rule or new reason for abstention is adopted. A change belongs to the owner and a new rule version.

## Reproduction

Use the E52 [rerun commands](../../epic-52-lasting-facts/findings/02-rerun.md#reproduction) with `orderoff-S-P.jsonl` for the ordinary run and `order-S-P.jsonl` for the second, replacing `--prototype matrix --trace` with `--word-order --trace`. Run `python3 -B spikes/assistant-eval/order_report.py "$out"`. The report checks all four original hashes, each original trace, both orders' denominators and the exact bounds. These are the alternative files' SHA-256 values.

- 47-92 · `e2a19144ccbcea608b4715cf0b734de6b92d2a1100de408805cdf911dda8af95`
- 47-276 · `909d3746937be2304ebaea1d042972dc4e815fe1782680c67c342462312e1951`
- 1-92 · `cb426bfb7a827e3bea030e968bfc3add6580354f74c01ac967f630d8a44dec64`
- 1-276 · `2b9158e0a432fa1fdc78cc0461120c23ec303738af0198711fe39c84a505883f`

## All changed probes

Each list compares ordered record ids, including order-only changes. Reopen for any change to the controls, filtering, verification, probe membership or count.

**47-92** p00001, p00008, p00010, p00011, p00014, p00015, p00023, p00024, p00026, p00027, p00029, p00036, p00037, p00039, p00041, p00044, p00046, p00052, p00053, p00054, p00055, p00059, p00065, p00066, p00067, p00069, p00070, p00071, p00074, p00076, p00081, p00082, p00084, p00089, p00091, p00092, p00095, p00096, p00097, p00098, p00099, p00101, p00104, p00110, p00111, p00114, p00119, p00120, p00129, p00131, p00132, p00134, p00135, p00136, p00137, p00140, p00149, p00152, p00156, p00157, p00158, p00159, p00164, p00166, p00167, p00171, p00172, p00173, p00174, p00176, p00179

**47-276** p00008, p00009, p00016, p00021, p00024, p00029, p00031, p00036, p00037, p00038, p00039, p00041, p00045, p00051, p00053, p00054, p00057, p00059, p00061, p00065, p00066, p00067, p00069, p00071, p00072, p00074, p00077, p00081, p00082, p00083, p00084, p00086, p00089, p00091, p00095, p00097, p00098, p00099, p00100, p00102, p00104, p00105, p00106, p00119, p00120, p00121, p00125, p00131, p00132, p00134, p00135, p00143, p00145, p00146, p00149, p00150, p00161, p00164, p00171, p00173, p00176, p00177, p00179, p00181, p00182, p00186, p00187, p00188, p00189, p00191, p00192, p00193, p00194, p00196, p00197, p00201, p00202, p00203, p00206, p00207, p00209, p00211, p00212, p00214, p00215, p00217, p00218, p00219, p00221, p00224, p00227, p00230, p00239, p00241, p00245, p00246, p00250, p00251, p00252, p00254, p00256, p00257, p00263, p00264, p00269, p00271, p00272, p00275, p00279, p00280, p00281, p00282, p00284, p00287, p00291, p00294, p00296, p00299, p00300, p00301, p00306, p00312, p00314, p00315, p00320, p00326, p00329, p00335, p00336, p00338, p00342, p00344, p00345, p00346, p00351, p00357, p00359, p00366, p00368, p00369, p00371, p00374, p00375, p00376, p00380, p00381, p00383, p00384, p00385, p00387, p00389, p00392, p00396, p00399, p00404, p00405, p00407, p00410, p00414, p00419, p00422, p00425, p00426, p00431, p00432, p00434, p00435, p00436, p00440, p00441, p00444, p00445, p00446, p00447, p00449, p00450, p00456, p00458, p00460, p00461, p00462, p00464, p00465, p00466, p00470, p00471, p00473, p00474, p00475, p00476, p00479, p00482, p00485, p00486, p00488, p00492, p00494, p00496, p00503, p00504, p00507, p00509, p00511, p00512, p00518, p00519, p00524, p00525

**1-92** p00001, p00008, p00014, p00016, p00019, p00022, p00024, p00025, p00026, p00027, p00028, p00029, p00030, p00031, p00032, p00036, p00037, p00038, p00039, p00040, p00043, p00045, p00047, p00049, p00052, p00054, p00055, p00056, p00059, p00061, p00068, p00072, p00074, p00075, p00080, p00082, p00083, p00086, p00089, p00090, p00095, p00096, p00098, p00099, p00100, p00102, p00104, p00110, p00115, p00117, p00119, p00120, p00121, p00122, p00126, p00127, p00128, p00129, p00132, p00134, p00135, p00136, p00137, p00141, p00142, p00144, p00145, p00147, p00149, p00150, p00151, p00155, p00156, p00157, p00159, p00164, p00165, p00170, p00172, p00173, p00174, p00176, p00177, p00179

**1-276** p00008, p00009, p00011, p00012, p00015, p00020, p00023, p00024, p00025, p00026, p00027, p00029, p00031, p00032, p00035, p00036, p00038, p00040, p00041, p00042, p00044, p00046, p00051, p00053, p00054, p00057, p00059, p00065, p00066, p00068, p00069, p00074, p00077, p00080, p00087, p00089, p00090, p00091, p00104, p00106, p00116, p00119, p00121, p00122, p00125, p00132, p00134, p00136, p00137, p00139, p00143, p00147, p00149, p00152, p00154, p00159, p00161, p00164, p00166, p00167, p00170, p00173, p00174, p00176, p00179, p00184, p00188, p00194, p00195, p00196, p00197, p00200, p00201, p00207, p00209, p00211, p00216, p00221, p00224, p00230, p00233, p00234, p00237, p00239, p00242, p00245, p00246, p00248, p00249, p00254, p00257, p00263, p00266, p00269, p00271, p00281, p00282, p00284, p00286, p00287, p00290, p00294, p00295, p00297, p00299, p00310, p00314, p00315, p00329, p00330, p00331, p00341, p00344, p00347, p00354, p00357, p00359, p00360, p00361, p00371, p00372, p00374, p00375, p00376, p00383, p00387, p00389, p00391, p00392, p00395, p00396, p00398, p00401, p00404, p00405, p00406, p00411, p00413, p00414, p00417, p00419, p00421, p00422, p00426, p00428, p00431, p00432, p00435, p00440, p00443, p00446, p00447, p00449, p00450, p00452, p00458, p00461, p00462, p00464, p00466, p00474, p00477, p00479, p00482, p00491, p00494, p00497, p00500, p00501, p00506, p00509, p00519, p00521, p00524, p00525
