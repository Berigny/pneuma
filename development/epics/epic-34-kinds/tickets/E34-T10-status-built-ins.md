# E34-T10 · Let a rule read a claim's status from an earlier stage

## Summary

**Role** engineer. **Target** built-ins that read a registered claim's status from a completed earlier stage, in the reference engine and `pneuma-rules`, under a new engine id. **Depends on** [E34-T08](E34-T08-subject-status-reference.md).

[Finding 03](../findings/03-ontology-integration.md), I06.

## Tasks

1. Ask the owner to confirm a new engine id, `pneuma-reason/1`, before any change. Shipped rule sets stay on `pneuma-reason/0`, with their hashes, and the engine runs each set under the id it names.
2. Add built-ins beside `undecided:<conflict id>` that read whether a registered claim was unknown or unresolved at a completed earlier stage. Keep the closed-world limit of [proposal §7](../../../../docs/proposed.md): such a read gives no support to the claim or its opposite.
3. Extend the checker: a status built-in may appear only in the body of a rule whose head is a request for a check, never in a rule concluding a world claim, an evidence item, a confirmed link, a hit, eligibility, a band or an opening. It reads only earlier stages, and an overturn condition may not read it.
4. Implement the same in `tools/ref/reason.py` and add conformance vectors to `spikes/vectors/reason/` for each built-in and each refusal.
5. Add each new checker refusal and each built-in's guard to `tools/hand_mutants.toml`, as a rule-text change requires.

## Acceptance criteria

- [ ] The owner's confirmation of the engine id is in the Result.
- [ ] A rule can request a check for an unknown or unresolved point, and the request adds no support to either side.
- [ ] The checker refuses each misuse in task 3 with its own code. Every shipped set's id and hash are unchanged.
- [ ] The Rust engine and the reference agree on every new conformance vector, and the new hand mutants are killed.

## Verification

Record the revision, the owner's confirmation and the check runs in the Result.

```sh
python3 tools/check_vectors.py
python3 -B tools/hand_mutants.py --check
cargo test -p pneuma-rules --release
cargo run -p pneuma-scan -- rules
HENCE_AGENT=engineer hence task complete status-built-ins development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

[Subject walk contract §3](../../../../docs/contracts/subject-walk.md) asks for this read. [Design §9](../../../../docs/design.md#9-how-decisions-are-made-the-rule-engine) makes a new engine or rule version its own event.

## Result

Planned. Waiting for the owner's confirmation of the engine id.
