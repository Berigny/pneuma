# E07-T06 · F4.5 pneuma-recall thin: text view, exact index, filters, order, abstain, hit verification and use facts

## Summary

**Role** engineer. **Target** `crates/pneuma-recall` (thin) and `tools/ref/recall.py`. **Depends on** [E07-T03](E07-T03-vault-reads.md), [E06-T99](../../epic-06-decide-and-state/tickets/E06-T99-finalise.md) and [E04-T99](../../epic-04-place-and-match/tickets/E04-T99-finalise.md).

## Tasks

1. Build `terms()`, normaliser v1 over the text view, and `TermId`.
2. Build `ExactIndex`, rebuilt from the log, with the place and includes filters and the tier order with an id tie-break.
3. Verify each hit through the vault, and abstain through `pneuma-decide`.
4. Write use facts with ids only.
5. Refuse `limit` above 20 and `cites` above 16, and add the `cites?` parameter. Settle a place at the core, the decide crate contract's open question (reading 42): F4.5's deliverables and foundation 5.10 list it among the refusals, while spine check 7 has it abstain `unknown-place`. Either way it returns no hit.
6. Write small recall vectors from `tools/ref/recall.py`. Record the defaults of questions 10 and 18.

## Acceptance criteria

- [ ] RULE-07-07. Use facts never contain query words.
- [ ] RULE-07-07. Unknown terms leave the index byte-identical.
- [ ] RULE-07-06. The spine's recall checks (7-9) pass once F4.7 lands, each hit verified on read.
- [ ] RULE-07-01. Zero unexplained mutants, CI is green, and the defaults of questions 10 and 18 are recorded in `docs/decisions.md`.
- [ ] RULE-07-01. Reading 42 is settled: decide.md and the spine test record whether a place at the core is refused or abstains, and with which code, and the query returns no hit.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_recall_vectors.py --check
cargo test --locked -p pneuma-recall
cargo test --locked -p pneuma-synth --test spine
cargo mutants -p pneuma-recall
```

## Notes

Step F4.5 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-recall`](../../../../docs/foundation.md#pneuma-recall-f4-thin-f9), and "Recall" in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify).

F4.5 needs F4.2b, F3.6 ([E06-T04](../../epic-06-decide-and-state/tickets/E06-T04-state-replay.md)) and F3.2 ([E04-T03](../../epic-04-place-and-match/tickets/E04-T03-match-part-one.md)). Handoffs are whole-epic, so the plan waits for E04-T99 and E06-T99.

Questions 10 and 18 are in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). The cap of 16 was decided on 2026-12-06 ([decisions](../../../../docs/decisions.md#2026-12-06)); question 18 adds the parameter that carries it.

The [decide crate contract](../../../../docs/contracts/decide.md#open-questions), "Open questions", leaves a place at the core to F4.5 (reading 42). The decide set abstains (L7-unknown-place-core), and [foundation 6.1](../../../../docs/foundation.md#61-the-spine-three-turns), check 7, expects that abstention. If F4.5 refuses the query first, spine check 7 changes with it, as a recorded scope change ([finding 02](../findings/02-open-questions.md)).

Gate C times recall first with this thin exact half ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)) and again in full at F9.1a ([E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md)).

## Result

Pending. Ticket verification not run.
