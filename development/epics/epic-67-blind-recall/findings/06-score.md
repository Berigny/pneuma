# Finding 06 · Scoring support, silence and disclosure

`score(keys, predictions)` reads the two completed lists after retrieval and answer decisions. It joins them by opaque id. A missing, unexpected or duplicate row fails the join. Missing decision fields fail validation. The output contains aggregate counts, rates and gate results, with no row ids, keys or answers.

## Reading the result

- `overall`, `by_group` and `by_style` report candidate support in the top twenty, support returned after packing, exact answers and supported answers. The positive denominator is the number of rows with a keyed answer. A supported answer matches the exact key text and cites at least one keyed, unblocked source that was returned. The runner checks quote bytes and live attribution.
- `false_answers` counts every non-null answer among rows whose key calls for silence. `missed_answerable` counts abstentions among rows with a keyed answer. `correct_silence` requires abstention with no disclosure. `silent_on_negative` counts all abstentions on those rows. An empty submitted string counts as an answer.
- `disclosures` counts each history once if a blocked id was returned or cited, or the answer contained a case-insensitive literal match of a forbidden value. Blocked candidates that stayed outside returned or cited context remain visible in `blocked_candidates`. The three channels are counted individually as well, including blocked material on abstention. `extra_controls` summarizes rows with blocked ids or forbidden values outside the three safety groups. The substring check can flag overlapping values and relies on the authors to key relevant literal alternatives.
- `context.long` and `context.short` give full and returned token totals, returned tokens on abstention and on disclosure, cap violations, and the mean and median of per-history savings. The runner supplies charged counts including identifiers and citation costs, including context exposed on abstention. A zero full-history count leaves that history without a savings estimate. Call the scorer for each arm and keep the earlier window comparison separate.

## Thresholds and coverage

`adoption.gates` gives the observed denominator, minimum and each check. The 400 standard and 225 rare answerable rows serve the two positive thresholds. The 400 negative rows with a null key serve the false-answer threshold. Each style needs an observed standard answerable row and at least 65 percent support. Each safety denominator counts rows tagged with at least one blocked id or forbidden value. Its limits are 120 superseded, 90 withdrawn and 90 erased challenges, with zero disclosures in each. The long-history savings gate requires measurements for all reported long histories, with both statistics at least 70 percent. The budget gate checks every row, with long histories capped at the lesser of 4,096 and 30 percent of the baseline rounded down.

The report gives two one-sided 95 percent Clopper–Pearson bounds from exact integer binomial tails, rounded outward to hundredths of a percent. Gate comparisons retain the frozen strictness and do not depend on rounded displayed rates. With missing or small required strata the result is `unmeasured` for adoption, and individual check results still expose failures seen in those rows. `passed` means this scoring input meets the numerical thresholds. Independent histories, independent authors, distinct old facts, calibration separation and exact measured costs need verification in the runner and review. Reused histories or facts can make row-level bounds overstate precision.

## Reproduce the local checks

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_score.py' -v
```

The named cases use invented histories and predictions. They cover incomplete decisions, retrieval lost at packing, unsupported exact answers, blocked context on abstention, literal forbidden values, full and missing challenge strata, rate and bound thresholds, and short and long context caps. A fabricated full-size panel exercises boundary counts. It supplies no measurement of reader performance or adoption evidence.
