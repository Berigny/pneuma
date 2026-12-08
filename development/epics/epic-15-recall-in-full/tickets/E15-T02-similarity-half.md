# E15-T02 · F9.1b Recall's similarity half: inferred[], labels, notice and taint kept out

## Summary

**Role** engineer. **Target** `inferred[]` in `pneuma-recall`, labelled similar with the notice, and the recall vectors for the similarity half with the test model. **Depends on** [E15-T01](E15-T01-exact-half.md) and [E09-T99](../../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md).

## Tasks

1. List similarity results in `inferred[]`, labelled similar with the notice, never as a hit.
2. Keep tainted records out of `inferred[]`. Write the `received` taint event when a turn receives a tainted record in `hits[]` or from `get`.
3. Return an empty `inferred[]` and a notice when the model cannot run.
4. Write recall vectors for an abstaining recall with `inferred[]` entries, and check that one machine gives identical inferred lists with the test model.
5. Plant a token in a tool output, check that it reaches no similarity entry, and check that runs leave the state unchanged.

## Acceptance criteria

- [ ] RULE-15-04. MVP (o): similarity results are labelled inferred and change no record, place or grade.
- [ ] RULE-15-04. MVP (r) with the test model: the same query, index and model return the same inferred list on one machine.
- [ ] RULE-15-04. MVP (v): an abstaining recall with `inferred[]` entries returns empty `hits[]`, its reason and the notice.
- [ ] RULE-15-04. A planted token from a tool output reaches no similarity entry, and no tainted record is in `inferred[]`.
- [ ] RULE-15-01. Zero unexplained mutants, CI is green, and the recall generator's `--check` passes.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_recall_vectors.py --check
cargo test --locked -p pneuma-recall
cargo run --locked -p pneuma-scan -- deps
cargo mutants -p pneuma-recall
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete similarity-half development/epics/epic-15-recall-in-full/epic-15-recall-in-full.spl --agent engineer`.

## Notes

Step F9.1b in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-similar`](../../../../docs/foundation.md#pneuma-similar-f6), "Taint" in [foundation 3.3, `pneuma-recall`](../../../../docs/foundation.md#pneuma-recall-f4-thin-f9), and [design 7, "The similarity half"](../../../../docs/design.md#the-similarity-half).

F9.1b needs F9.1a and F6.1 ([E09-T01](../../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)). Handoffs are whole-epic, so the plan waits for E09-T99.

[decide.md](../../../../docs/contracts/decide.md#readings), reading 18, has recall write the `received` taint event at F8.3 and F9.1b. The streams half of the planted-token check is F8's capture ([foundation 5.9](../../../../docs/foundation.md#59-pneuma-capture), "Streams").

The real model and its runtime wait ([foundation 11](../../../../docs/foundation.md#11-deferred)). MVP (r) with the real model is checked on the app in [E29-T04](../../epic-29-first-slice-acceptance/tickets/E29-T04-real-model-check.md).

## Result

Pending. Ticket verification not run.
