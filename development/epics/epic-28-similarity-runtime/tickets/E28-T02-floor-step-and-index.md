# E28-T02 · Apply the floor and step and rebuild the index

## Summary

**Role** engineer. **Target** the recorded floor and step applied as settings, and the similarity index rebuilt with the real model beside the old one. **Depends on** [E28-T01](E28-T01-model-runtime.md).

## Tasks

1. Set the inferred floor and the step from the owner's entry at E21-T04.
2. Rebuild the index with the real model beside the old one, and swap it with one rename. The old index serves until then.
3. Label every result inferred, and keep tainted records out.
4. Check that erasure removes the record's entries from every index folder.

## Acceptance criteria

- [ ] RULE-28-02. Results labelled inferred.
- [ ] RULE-28-02. The floor and step are those in the owner's entry.
- [ ] RULE-28-02. Erasure removes the record from every index folder.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-similar -p pneuma-recall
cargo test --locked -p pneuma-idle
```

Then `HENCE_AGENT=engineer hence task complete floor-step-and-index development/epics/epic-28-similarity-runtime/epic-28-similarity-runtime.spl --agent engineer`.

## Notes

Rebuild and swap are F6.1's ([E09-T01](../../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)), and the labels and taint F9.1b's ([E15-T02](../../epic-15-recall-in-full/tickets/E15-T02-similarity-half.md)).

[The similarity half](../../../../docs/design.md#the-similarity-half) in design 7: labelled inferred, never evidence.

## Result

Pending. Ticket verification not run.
