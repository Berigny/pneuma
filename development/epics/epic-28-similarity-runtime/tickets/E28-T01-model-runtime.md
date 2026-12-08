# E28-T01 · Add the model runtime and the chosen model

## Summary

**Role** engineer. **Target** a model runtime behind `SimilarityModel` in `pneuma-similar`'s adapter, loading the owner's chosen model on the Mac. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E21-T99](../../epic-21-model-and-quote-limits/tickets/E21-T99-finalise.md); inside this plan it is a root task (`no-deps-model-runtime`).

## Tasks

1. Add the runtime the chosen model needs, and check it with the deny and msrv jobs.
2. Implement `SimilarityModel` for the chosen model, with `version()` covering the model, its runtime build and settings.
3. Put the model version in every run stamp that uses it.
4. Ship the model files in the form the owner chose, record the added size, and add the model's licence notice to the shipped notices.
5. Return an empty `inferred[]` and a notice when the model cannot run.

## Acceptance criteria

- [ ] RULE-28-01. Model version in every run stamp.
- [ ] RULE-28-01. The added size is recorded on the Mac.
- [ ] RULE-28-02. Floats stay in the adapter, and other crates see hundredths only.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo +1.89.0 deny --locked check
cargo test --locked -p pneuma-similar
cargo run --locked -p pneuma-scan -- purity
```

Record the added size and the model version. Then `HENCE_AGENT=engineer hence task complete model-runtime development/epics/epic-28-similarity-runtime/epic-28-similarity-runtime.spl --agent engineer`.

## Notes

The similarity row of [foundation 11](../../../../docs/foundation.md#11-deferred), and [Sizes](../../../../docs/design.md#sizes) in design 10.

The seam is F6.1's ([E09-T01](../../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)). The choice is [E21-T04](../../epic-21-model-and-quote-limits/tickets/E21-T04-model-and-limits-record.md)'s, and this plan names the model only by that entry.

Notices ship as [E23-T04](../../epic-23-app-and-ingester/tickets/E23-T04-licence-notices.md) set up.

## Result

Pending. Ticket verification not run.
