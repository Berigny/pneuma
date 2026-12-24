# E15-T01 · F9.1a Recall's exact half in full

## Summary

**Role** engineer. **Target** recall's exact half in full in `pneuma-recall`, with `SkipReason::ALL` and `OrderKey::ALL`, the recall vectors from `tools/ref/recall.py`, and the recall measure re-timed in the `scale` job. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md), [E14-T99](../../epic-14-capture-and-verified-use/tickets/E14-T99-finalise.md) and [E09-T99](../../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md); inside this plan it is a root task (`no-deps-exact-half`).

## Tasks

1. Build the full order key: tier, shared depth with `near`, terms matched, rarest matched term, fade ticks, similarity in hundredths, unused count, checkpointed first, seq, then record id.
2. Add budgets, which return what a query has with `truncated: true` and `why_not: budget`, never an abstain reason. Enforce scope as a key range.
3. Join records linked by sibling or witness events into one hit at query time, with a `siblings` count and an `unfolded` token, until the idle pass writes a fold.
4. Reuse the `pneuma-snapshot/0` path from [E09-T09](../../epic-09-scale-and-gate-c/tickets/E09-T09-snapshot-load.md) with the full exact index. Recheck the applied seq, index identity (normaliser and text-view versions, `char::UNICODE_VERSION`) and rule-set hashes. Confirm that full recall rebuilds on a stale header or a changed identity.
5. Verify hits through the vault, and add the Unicode-version test. Return each hit's taint label from the state at the answer's head.
6. Write `queries.json`, `order.json` and `abstain.json` from `tools/ref/recall.py`, and re-time recall in the `scale` job.
7. Record gate C's recall re-check in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-15-02. MVP (d) and (i): a hand-edited log fails verify and recall abstains, and a term in 75% of records still matches.
- [ ] RULE-15-03. MVP (n): no term id is a category prime. A stale header or a changed index identity rebuilds the index, and a `char::UNICODE_VERSION` other than the recorded one fails with a message naming both.
- [ ] RULE-15-05. MVP (m): tainted turns stay out of the brief, checked here on the exact half and again with the brief at F9.2.
- [ ] RULE-15-07. Each hit that is a tainted record carries its taint label, as design section 7 requires, and an untainted hit carries none. A hit whose taint the person cleared carries none.
- [ ] RULE-15-02. The recall measure, re-timed in the `scale` job with the full exact half, is within gate C's limit of 50 ms at p95.
- [ ] RULE-15-02. If it is not: within 3 times an amendment is recorded, and beyond 3 times wider work stops until the owner picks the amendment.
- [ ] RULE-15-01. Zero unexplained mutants, CI is green, and the recall generator's `--check` passes.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_recall_vectors.py --check
cargo test --locked -p pneuma-recall
cargo run --locked -p pneuma-scan -- primes
cargo build --locked --release -p pneuma-synth
cargo mutants -p pneuma-recall
```

The `scale` job runs nightly and on demand on GitHub Actions; read the recall measure from its `timings.json`. Once the re-check is in `docs/decisions.md`, the reviewer records it on the owner's Mac with `hence task assert '(given gate-c-recorded)' "$P" --agent reviewer --task exact-half`, where `P=development/epics/epic-15-recall-in-full/epic-15-recall-in-full.spl`. If recall is outside its limit, the reviewer asserts `recall-timing-unproven` instead. Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete exact-half development/epics/epic-15-recall-in-full/epic-15-recall-in-full.spl --agent engineer`.

## Notes

Step F9.1a in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-recall`](../../../../docs/foundation.md#pneuma-recall-f4-thin-f9), "Recall" in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify), and the recall row of [5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c).

F9.1a needs F4.5 ([E07-T06](../../epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md)), F8.3 ([E14-T05](../../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md)) and F6.3 ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)). Handoffs are whole-epic, so the plan waits for E07-T99, E09-T99 and E14-T99.

Gate C is re-checked here, not carried over from F6.3 ([gates](../../../../docs/foundation.md#72-gates), and [finding 03](../findings/03-gate-c-recheck.md)).

Risk 6 of [foundation 7.3](../../../../docs/foundation.md#73-risk-register) lists F9.1a among its steps: std's Unicode tables differ between toolchains, so their version is part of the index identity (question 10).

The taint label on hits was added on 2026-12-23 as a fix: design section 7 returns text "with its taint label", and [E47-T03's first run](../../epic-47-assistant-eval/findings/01-first-run.md) found that hits carry none ([decision](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead), item 2).

The order key's two word positions, terms matched and rarest matched term, are measured on the eval ahead of this ticket by [E59-T02](../../epic-59-order-and-fact-axes/tickets/E59-T02-order-on-eval.md), added on 2026-12-25 from the [fourth audit's disposition](../../../roadmap.md#0d-work-from-the-fourth-audit): in [E47-T03's first run](../../epic-47-assistant-eval/findings/01-first-run.md) 93 of the vault's 695 misses were cut by the limit of 20 hits under the thin order. Its figures are an input to task 1 here and change nothing this ticket must build or show.

## Result

Pending. Ticket verification not run.
