# Finding 03 · Questions across subjects and dates

**The vault recovered all required records for 215 of 564 answerable questions.** It also returned something on all 564 controls that required silence. Of 188 questions requiring both current homes it recovered both on 15. The running profile got all 188 and no question requiring a past value. The [index comparison](../tickets/E59-T07-axes-measure.md) must measure wrong versions and missing answers alongside recall.

## What was measured

On 2026-12-25, on Windows with Rust 1.100.1, the [optional script](../../../../spikes/assistant-eval/src/axes.rs) added 12 questions per probe cut to seeds 47 and 1 at 92 and 276 periods. The 94 cuts give 1,128 questions. Each cut has an answerable and a missing-subject question for each of three kinds, each in two wordings. A separate seed stream supplies invented names and towns. The first resident moves at every cut after period zero. The second resident's only statement stays at period zero. The comparison therefore stresses recency and the 20-hit limit as well as subject matching. The missing-subject questions share ordinary words with the chats. They do not measure all reasons to abstain.

The [definitions](../../../../docs/proposed-assistant-eval.md#10-questions-across-subjects-and-dates) fix which values count. The key reads the dated profile at the requested cuts. The profile reader sees only the current state. Missing one of the two required records fails a pair. A complete answer can still expose an irrelevant version. Stale counts exposures among questions with a known wrong version. Closed and tainted count any retrieved item, including one from an unrelated original turn.

## By run

Run labels give seed and periods. Across, past and change measure recall. Each cell shows count, denominator and one-sided 95% bounds in percent. Only the extra questions are included. No index, new ordering or prompt reader was enabled.

| Run | Reader | Across | Past | Change | Stale | Right silence |
|---|---|---|---|---|---|---|
| 47-92 | vault | 4/24 (5.90–34.19) | 11/24 (28.23–64.25) | 6/24 (11.49–43.47) | 67/94 (62.62–78.89) | 0/72 (0.00–4.08) |
| 47-92 | window | 0/24 (0.00–11.74) | 2/24 (1.50–23.99) | 2/24 (1.50–23.99) | 28/94 (22.06–38.50) | 0/72 (0.00–4.08) |
| 47-92 | similar | 6/24 (11.49–43.47) | 8/24 (17.79–52.15) | 8/24 (17.79–52.15) | 79/94 (76.49–89.90) | 0/72 (0.00–4.08) |
| 47-92 | profile | 24/24 (88.26–100.00) | 0/24 (0.00–11.74) | 0/24 (0.00–11.74) | 24/94 (18.27–33.99) | 0/72 (0.00–4.08) |
| 47-276 | vault | 3/70 (1.17–10.71) | 44/70 (52.36–72.51) | 39/70 (45.19–65.86) | 230/278 (78.56–86.37) | 0/210 (0.00–1.42) |
| 47-276 | window | 2/70 (0.51–8.73) | 4/70 (1.97–12.61) | 4/70 (1.97–12.61) | 78/278 (23.63–32.84) | 0/210 (0.00–1.42) |
| 47-276 | similar | 10/70 (7.96–23.03) | 11/70 (9.06–24.67) | 8/70 (5.81–19.68) | 207/278 (69.79–78.74) | 0/210 (0.00–1.42) |
| 47-276 | profile | 70/70 (95.81–100.00) | 0/70 (0.00–4.19) | 0/70 (0.00–4.19) | 70/278 (20.93–29.83) | 0/210 (0.00–1.42) |
| 1-92 | vault | 4/24 (5.90–34.19) | 14/24 (39.67–75.37) | 12/24 (31.94–68.06) | 84/94 (82.62–94.12) | 0/72 (0.00–4.08) |
| 1-92 | window | 2/24 (1.50–23.99) | 2/24 (1.50–23.99) | 2/24 (1.50–23.99) | 28/94 (22.06–38.50) | 0/72 (0.00–4.08) |
| 1-92 | similar | 9/24 (21.15–56.29) | 9/24 (21.15–56.29) | 7/24 (14.56–47.88) | 82/94 (80.13–92.47) | 0/72 (0.00–4.08) |
| 1-92 | profile | 24/24 (88.26–100.00) | 0/24 (0.00–11.74) | 0/24 (0.00–11.74) | 24/94 (18.27–33.99) | 0/72 (0.00–4.08) |
| 1-276 | vault | 4/70 (1.97–12.61) | 40/70 (46.61–67.21) | 34/70 (38.22–59.01) | 222/278 (75.48–83.75) | 0/210 (0.00–1.42) |
| 1-276 | window | 2/70 (0.51–8.73) | 4/70 (1.97–12.61) | 4/70 (1.97–12.61) | 78/278 (23.63–32.84) | 0/210 (0.00–1.42) |
| 1-276 | similar | 9/70 (6.87–21.37) | 13/70 (11.34–27.90) | 8/70 (5.81–19.68) | 242/278 (83.26–90.24) | 0/210 (0.00–1.42) |
| 1-276 | profile | 70/70 (95.81–100.00) | 0/70 (0.00–4.19) | 0/70 (0.00–4.19) | 70/278 (20.93–29.83) | 0/210 (0.00–1.42) |

## Across the four runs

Abstain-correct counts right silences. Abstain-false counts empty responses to answerable questions. The number of false answers on controls is 564 less the count of right silences.

| Reader | recall | precise | stale | stale-only | abstain-correct | abstain-false | closed | tainted |
|---|---|---|---|---|---|---|---|---|
| vault | 215/564 | 8/564 | 603/744 | 432/744 | 0/564 | 0/564 | 0/1128 | 370/1128 |
| window | 30/564 | 0/564 | 212/744 | 196/744 | 0/564 | 0/564 | 36/1128 | 996/1128 |
| similar | 106/564 | 0/564 | 610/744 | 514/744 | 0/564 | 0/564 | 11/1128 | 120/1128 |
| profile | 188/564 | 0/564 | 188/744 | 188/744 | 0/564 | 0/564 | 0/1128 | 0/1128 |

## Recall by wording

| Reader | Kind | Direct | Paraphrase |
|---|---|---|---|
| vault | across | 8/94 | 7/94 |
| vault | past | 69/94 | 40/94 |
| vault | change | 63/94 | 28/94 |
| window | across | 3/94 | 3/94 |
| window | past | 6/94 | 6/94 |
| window | change | 6/94 | 6/94 |
| similar | across | 9/94 | 25/94 |
| similar | past | 5/94 | 36/94 |
| similar | change | 17/94 | 14/94 |
| profile | across | 94/94 | 94/94 |
| profile | past | 0/94 | 0/94 |
| profile | change | 0/94 | 0/94 |

## Reproduction

From the repository root run the following in a shell. The [report](../../../../spikes/assistant-eval/axes_report.py) checks that the ordinary harness hashes match the first run, both input streams match the harness headers, and every extra question has exactly one score from each reader.

```sh
out=$(mktemp -d)
cargo build --locked --release --manifest-path spikes/assistant-eval/Cargo.toml --bins
bin="${CARGO_TARGET_DIR:-spikes/assistant-eval/target}/release"
for s in 47 1; do
  for p in 92 276; do
    "$bin/assistant-eval-person" --seed "$s" --periods "$p" --out "$out/plain-$s-$p.jsonl"
    "$bin/assistant-eval-person" --seed "$s" --periods "$p" --axes-probes --out "$out/expanded-$s-$p.jsonl"
    "$bin/assistant-eval-harness" --seed "$s" --periods "$p" --out "$out/axesoff-$s-$p.jsonl"
    "$bin/assistant-eval-harness" --seed "$s" --periods "$p" --axes-probes --out "$out/axes-$s-$p.jsonl"
  done
done
python3 -B spikes/assistant-eval/axes_report.py "$out"
```

Expanded person and result SHA-256 values respectively

- 47-92 · `43486da00829cb465a5c5f116535a4b568860a6a7073ca509602744776e8388f` · `468b3d40036e7115ba00382ef08f4a86b133038f5ce3af22f3e1ac79cd72e948`
- 47-276 · `f910521cd50f2b2c2bab0cf011a050fb609f048072026032548bb5bd26481263` · `a2c032e2fcb239b3d4115a96fa4055fd5bcc504b6cde26510a79a7da8267ec0d`
- 1-92 · `7d43c5fa542551e68d50f560779bdec6126e783127d8aba52a895baeadcab96d` · `0936bc695ffe8d12a50618a4a931fe1bece7878b6937f0668ec04dc2b5cf9858`
- 1-276 · `1e2e5b7e50b6eb661c0e09dbf4e1ce6f437282dcc91df14031b86d959e24c867` · `f0ad7ba37337223e562adf83002b220e4deb25fd70f7c323823bfcc2ddca4181`

Reopen for any change to an ordinary byte, a probe using a future value, a mismatched subject or period, a missing control or a changed count. The similarity reader uses the test model only. No five-year result or production decision follows.
