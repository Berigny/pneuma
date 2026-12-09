# E04-T02 · F3.7 pneuma-place overlap bands

## Summary

**Role** engineer. **Target** `pneuma-place`'s `Cover`, `Band` and `bands`, `tools/ref/place.py` bands, `spikes/vectors/place/bands.json` and place.md's section on bands. **Depends on** [E04-T01](E04-T01-place-crate.md).

## Tasks

1. Write `bands(c, parent, siblings)` with design 8's starting bands as whole-count comparisons (`5 x |C n S| >= 4 x |C|` and so on), returning every band that holds.
2. Write band vectors at each boundary (4/5 and 1/5, one either side), the 'same as' pair from design 10's Bills and Invoices case on synthetic record sets, a sibling inside the candidate and an empty candidate.
3. Add the property that sibling order never changes the result, and removal.

## Acceptance criteria

- [ ] RULE-04-02. The band vectors pass in Python and Rust, the same-as pair included.
- [ ] RULE-04-02. Sibling order never changes the result.
- [ ] RULE-04-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_place_vectors.py --check
cargo test --locked -p pneuma-place --test vectors --test props --test contract
python3 -B tools/hand_mutants.py placement
cargo mutants -p pneuma-place
```

## Notes

Step F3.7 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [place crate contract](../../../../docs/contracts/place.md#5-overlap-bands), section 5, gives the bands. F3.7 needs only F3.1 ([foundation 7.1](../../../../docs/foundation.md#71-milestones-and-steps)).

## Result

Open. Committed at `c1104a8` and `8fd9e96`. Pushed to main in the merge `7af4f68`; CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](../findings/04-milestone-review.md), and found nothing in the bands' code or cases.

The review's fixes are recorded in the place crate contract. place.md records the local checks: the crate reads all 69 band cases and recounts the "same as" pair; `tools/hand_mutants.py placement` killed all eight entries; cargo-mutants over `pneuma-place` found 152 mutants, 134 caught, 18 unviable and none missed.
