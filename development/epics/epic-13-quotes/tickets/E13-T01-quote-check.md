# E13-T01 · F7.1 pneuma-match quotes and the quote-check timing

## Summary

**Role** engineer. **Target** `docs/contracts/match.md` part 2, quote spans in `tools/ref` over ASCII text, `spikes/vectors/match/quotes.json`, `quotes()` in `pneuma-match`, and the quote-check timing binary in `pneuma-synth`. **Depends on** [E04-T99](../../epic-04-place-and-match/tickets/E04-T99-finalise.md) and [E09-T99](../../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md).

## Tasks

1. Write part 2 of the match crate contract, and the Python quote spans over ASCII text.
2. Build `quotes()` with `ScopeCounter`: maximal spans on word boundaries, `min_words` and `max_other` from the evidence set, siblings as one, the mirror rule, and one use per (reply, record) by first byte offset.
3. Add `QuoteCheck::ALL` and `quotes_without`.
4. Write the vectors: 11 and 12 words; a span in two returned records; 2 and 3 other records in scope; siblings; mirror; CRLF against LF; the first qualifying span; removal.
5. Add the quote-check timing binary to the `scale` job: a 2,000-word reply against 20 returned records, at turn close. Record question 9's default and gate C's re-check.

## Acceptance criteria

- [ ] RULE-13-02 and RULE-13-03. Quote vectors pass and the quote check is timed within 100 ms at p95.
- [ ] RULE-13-02. The quote vectors pass in Rust and Python, and `QuoteCheck` removal passes.
- [ ] RULE-13-02. One use is counted per reply and record pair.
- [ ] RULE-13-03. The `scale` job times the quote check at turn close inside its gate C limit, and the re-check is recorded in `docs/decisions.md`.
- [ ] RULE-13-01. Zero unexplained mutants, CI is green, and question 9's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_match_vectors.py --check
cargo test --locked -p pneuma-match
cargo mutants -p pneuma-match
```

The `scale` job runs the timing on GitHub Actions, nightly or by hand; read `timings.json` from its artefact. Once the re-check is in `docs/decisions.md`, the reviewer records it on the owner's Mac with `hence task assert '(given gate-c-recorded)' "$P" --agent reviewer --task quote-check`, where `P=development/epics/epic-13-quotes/epic-13-quotes.spl`. If the timing is outside its limit, the reviewer asserts `quote-timing-unproven` instead.

## Notes

Step F7.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). "Quotes" in [foundation 3.3, `pneuma-match`](../../../../docs/foundation.md#pneuma-match-f3-quotes-f7), the quote cases in [5.6](../../../../docs/foundation.md#56-pneuma-match), the quote-check row of [5.11](../../../../docs/foundation.md#511-scale-and-timings-gate-c), and [match.md](../../../../docs/contracts/match.md#7-what-pneuma-match-part-1-does-not-decide), section 7.

F7.1 needs F3.2 ([E04-T03](../../epic-04-place-and-match/tickets/E04-T03-match-part-one.md)) and F6.3 ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)). Handoffs are whole-epic, so the plan waits for E04-T99 and E09-T99.

Question 9 is in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner); [finding 01](../findings/01-quote-scope.md) shows why it bears on the timing.

Verified use at turn close, which reads quotes, is F8.2 ([E14-T04](../../epic-14-capture-and-verified-use/tickets/E14-T04-verified-use.md)).

## Result

Pending. Ticket verification not run.
