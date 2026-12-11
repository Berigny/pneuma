# E14-T02 · F8.1b Adaptation events: automated prompts, pastes, cards and acts

## Summary

**Role** engineer. **Target** adaptation events in `pneuma-capture`, with `CaptureRule::ALL`, and `crates/pneuma-synth/scenarios/pastes-and-siblings.json`. **Depends on** [E14-T01](E14-T01-turn-close.md).

## Tasks

1. Record an automated prompt with a non-person actor and no adaptation.
2. Keep a paste as "saved, not yet in recall" until a capture by another path matches it. The match is then a witness and a copy. Count a second paste as adaptation, never as a witness.
3. Mint the session id per chat, and number capture cards under it, each linking to the previous one. Write a card Collapsed, and Thin once its witness arrives and its session id resolves.
4. Count copy, reuse and attach acts as adaptation once per record per UTC day, each raising the grade by a lineage event.
5. Take provenance items from client data only, never typed by the person or passed by a model.
6. Add `CaptureRule::ALL` with a removal test, the capture vectors for adaptation and the `pastes-and-siblings` scenario.

## Acceptance criteria

- [ ] RULE-14-03. MVP (l): an automated prompt has a non-person actor and adds no adaptation.
- [ ] RULE-14-03. The capture vectors for adaptation pass, and `pastes-and-siblings` passes on MemLog and SqliteLog.
- [ ] RULE-14-02. A copy or reuse raises the grade by a lineage event, the write side of MVP (q).
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, and the capture generator's `--check` passes.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
cargo test --locked -p pneuma-capture
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-capture
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete adaptation-events development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Step F8.1b in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-capture`](../../../../docs/foundation.md#pneuma-capture-f4-thin-f8), "Pastes", "Capture cards", "Automated prompts" and "Provenance items", [5.9](../../../../docs/foundation.md#59-pneuma-capture), and the scenario in [6.2](../../../../docs/foundation.md#62-later-scenarios).

Design 11 names the risk: hooks cannot always tell automated prompts from the person's ([finding 02](../findings/02-adaptation-and-taint-risks.md)). The per-client signal that tells them apart waits for the client tests ([Epic 19](../../epic-19-client-tests/README.md)).

Capture cards ship in the first slice only if their phase 0 test passes ([design 12](../../../../docs/design.md#decided), "Pastes; capture cards").

## Result

Pending. Ticket verification not run.
