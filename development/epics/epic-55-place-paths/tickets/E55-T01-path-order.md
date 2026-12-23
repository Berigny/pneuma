# E55-T01 · Number place paths so a place and all under it are one range

## Record

```record
trace = "ticket-walk/0"
subject = "task:path-order"
context = "epic-55"
goal = "Third audit section 4.1 and design section 7. Give each path one number that keeps a place and all under it together."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-01"
says = "`pneuma-depth` gives each of the 18,278 paths the number 841 × x1 + 29 × x2 + x3, under which a place and every place under it are exactly one range. A test checks all 12,831,156 pairs of a place that can hold kinds and a path against the slot-by-slot answer, and the Python reference agrees on the vectors."
artifacts = [
  { path = "crates/pneuma-depth/src/lib.rs" },
  { path = "crates/pneuma-depth/tests/all_pairs.rs" },
  { path = "tools/make_codes_walks_vectors.py" },
  { path = "docs/spikes/codes-and-walks.md" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 4.1 and design section 7. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Add the number and a place's range to `pneuma-depth`, beside `z`, which stays as it is: z weighs the last slot most, this number the first. Whole numbers below 2^16.
2. Test every pair, and that the number is distinct for every path.
3. Add the vectors, recomputed on 2026-12-23: (1,0,0) is 841 with the range 841 to 1681; (1,3,0) is 928 with 928 to 956; (1,3,7) is 935; (12,0,0) is 10092 with 10092 to 10932; (12,5,0) is 10237 with 10237 to 10265; (26,26,26) is 22646.
4. It numbers paths only. No term id is ever given a place in it.

## Acceptance criteria

- [ ] RULE-55-01. `pneuma-depth` gives each of the 18,278 paths the number 841 × x1 + 29 × x2 + x3, under which a place and every place under it are exactly one range. A test checks all 12,831,156 pairs of a place that can hold kinds and a path against the slot-by-slot answer, and the Python reference agrees on the vectors.

## Verification

```sh
hence query explain ready-path-order development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-depth
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
