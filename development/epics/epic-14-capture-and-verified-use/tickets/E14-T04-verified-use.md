# E14-T04 · F8.2 Verified use at turn close, unused counts and outside-read

## Summary

**Role** engineer. **Target** `verified_uses`, `unused_counts` and `UseCheck::ALL` in `pneuma-capture`, `ScopeCounter` for `ExactIndex` in `pneuma-recall`, and the `quoting-turns` and `outside-read` scenarios. **Depends on** [E14-T02](E14-T02-adaptation-events.md), [E14-T03](E14-T03-taint-sources.md), [E13-T99](../../epic-13-quotes/tickets/E13-T99-finalise.md) and [E14-T06](E14-T06-session-lineage.md).

## Tasks

1. Build `verified_uses` at turn close through `pneuma-decide`'s evidence rules. Its inputs are the reply, the session's use facts since its prompt (since its previous turn for a card), the returned records' texts and a `ScopeCounter`.
2. Add a link item and a constraint item to both records for a quote, plus adaptation to the used record. Add one link item to each for an id alone. Count each once per citing session, and only from a captured, untainted reply.
3. Count a record that is only in `inferred[]` only when the reply quotes it.
4. Build `unused_counts`: at most one per session for a returned hit the reply does not use, reset by a verified use. A return with no captured reply counts as neither.
5. Implement `ScopeCounter` for `ExactIndex`: phrase lookup by postings, then a byte check.
6. Write `uses.json` and `unused.json`, the `quoting-turns` and `outside-read` scenarios with expected grades from Python, and `UseCheck::ALL` with a removal test.

## Acceptance criteria

- [ ] RULE-14-04. `quoting-turns` passes: B reaches Durable at the full score, and A reaches levels (3, 2, 3), 192.
- [ ] RULE-14-04. MVP (s): a verified quote adds link and constraint items to both records, an id alone a link item only, and an unused return changes no grade. MVP (q) holds.
- [ ] RULE-14-04. A model's own recall or `get` adds nothing, and a tainted reply's quotes and ids add nothing to any record.
- [ ] RULE-14-05. `outside-read` passes: a web read mid-session taints the later replies only, and their quotes add nothing.
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, and the capture and recall generators' `--check` pass.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
python3 -B tools/make_recall_vectors.py --check
cargo test --locked -p pneuma-capture
cargo test --locked -p pneuma-recall
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-capture
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete verified-use development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Step F8.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-capture`](../../../../docs/foundation.md#pneuma-capture-f4-thin-f8), "Verified use" and "Unused count", [5.9](../../../../docs/foundation.md#59-pneuma-capture), "Verified use", and the scenarios in [6.2](../../../../docs/foundation.md#62-later-scenarios).

F8.2 needs F8.1b, F8.1c and F7.1 ([E13-T01](../../epic-13-quotes/tickets/E13-T01-quote-check.md)). Handoffs are whole-epic, so the plan waits for E13-T99 as well as E07-T99.

Design 5 sets the counting rules ([the grade](../../../../docs/design.md#5-the-grade)). The quote limits are first rule-version defaults, labelled by hand in [E21-T02](../../epic-21-model-and-quote-limits/tickets/E21-T02-quote-labelling.md).

Design 11 names the loop this step guards: regrading can feed itself ([finding 02](../findings/02-adaptation-and-taint-risks.md)).

## Result

Pending. Ticket verification not run.
