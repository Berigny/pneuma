# E55-T02 · Count the steps between two places

## Record

```record
trace = "ticket-walk/0"
subject = "task:steps-between"
context = "epic-55"
goal = "Third audit section 4.2 and design section 7. Tell a place's own kind from its cousins."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-55-02"
says = "`pneuma-depth` gives the steps between two paths through the place they share: length(a) + length(b) − 2 × shared depth. It tells a place's own kind, 1 step, from its cousins, 4 steps, where shared depth gives 1 for both. Tests check the vectors, that it is a distance on every pair of one block's 703 paths, and the four-point rule of a tree on sampled paths, and the Python reference agrees."
artifacts = [
  { path = "crates/pneuma-depth/src/lib.rs" },
  { path = "crates/pneuma-depth/tests/depth.rs" },
  { path = "tools/make_codes_walks_vectors.py" },
  { path = "docs/spikes/codes-and-walks.md" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Third audit section 4.2 and design section 7. Read the [contract](../epic-55.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Add the function beside `shared_depth`, which stays as it is.
2. Add the vectors, recomputed on 2026-12-23: (1,0,0) and (1,3,0) are 1 step apart; (1,0,0) and (1,3,7), 2; (1,3,0) and (1,5,2), 3; (1,3,7) and (1,5,2), 4; (1,0,0) and (12,0,0), 2.
3. Count, in one block, the pairs shared depth leaves tied and steps tells apart. Of 237,627 pairs at shared depth 1, 26 are 1 step apart and 219,700 are 4.
4. Two blocks share no slot, so steps says nothing about which blocks are alike. Which modes two blocks share is the lattice's to say, in E55-T05.

## Acceptance criteria

- [ ] RULE-55-02. `pneuma-depth` gives the steps between two paths through the place they share: length(a) + length(b) − 2 × shared depth. It tells a place's own kind, 1 step, from its cousins, 4 steps, where shared depth gives 1 for both. Tests check the vectors, that it is a distance on every pair of one block's 703 paths, and the four-point rule of a tree on sampled paths, and the Python reference agrees.

## Verification

```sh
hence query explain ready-steps-between development/epics/epic-55-place-paths/epic-55-place-paths.spl
cargo test --locked -p pneuma-depth
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
