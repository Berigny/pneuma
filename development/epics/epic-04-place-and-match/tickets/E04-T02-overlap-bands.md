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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `006cf90`, where the epic's tasks were completed in Hence, and citing the jobs of CI run 48942257594 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:overlap-bands"
context = "epic-04"
goal = "Overlap bands pass in Python and Rust whatever the sibling order."
commit = "006cf903ee23ed6e617f2949c951d9723da5a21f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-04-02-bands"
says = "The band vectors pass in Python and Rust, the same-as pair included."
artifacts = [{ path = "crates/pneuma-place/src/bands.rs", sha256 = "471b8c8bb8aaf589ef21f955856557a0bbb09f8485cfa2205218612e3567fe2b" }, { path = "tools/make_place_vectors.py", sha256 = "c1a44758525a326e32dec59cb583b9a2f869cc6493093f75dc396e73b36f7a68" }, { path = "docs/contracts/place.md", section = "5. Overlap bands", sha256 = "6d7602095fed309e4bcd4aa743e2c9ad072be96ad76bdbb675deab8252c585c8" }]
checks = [{ command = "python3 -B tools/make_place_vectors.py --check", by = "local" }, { command = "cargo test --locked -p pneuma-place --test vectors --test props --test contract", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }, { run = "48942257594", job = "vectors" }]

[[claim]]
id = "rule-04-02-sibling-order"
says = "Sibling order never changes the result."
artifacts = [{ path = "crates/pneuma-place/tests/props.rs", sha256 = "7b933acfffdc23fe2447ba932cb568b1d578ee1b8dd3beb618c106c55302619e" }, { path = "docs/contracts/place.md", section = "6. Properties", sha256 = "aaac3df75dae4071c62a4b4e4cbf1325a6e213f7443ea1d816b093d3dba61854" }]
checks = [{ command = "cargo test --locked -p pneuma-place --test vectors --test props --test contract", by = "local" }]
captured = [{ run = "48942257594", job = "rust" }]

[[claim]]
id = "rule-04-01-mutants"
says = "Zero unexplained mutants, and CI is green."
artifacts = [{ path = "docs/contracts/place.md", section = "cargo-mutants", sha256 = "819c1b82b245c6c5abcf64c408ae8434ab9a44db3867a6b7c08286a7d559d90c" }]
checks = [{ command = "python3 -B tools/hand_mutants.py placement", by = "local" }, { command = "cargo mutants -p pneuma-place", by = "local" }]
captured = []
```
