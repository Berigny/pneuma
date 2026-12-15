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

Turn close in full, which this ticket builds on, is [E14-T01's Result](E14-T01-turn-close.md#result).

## Result

In progress, on 2026-12-15.

Built the adaptation events in `crates/pneuma-capture`, from the Python reference `tools/ref/capture.py` first. A prompt's origin is the client's report, so an automated prompt is written with origin `automated` and the turn it closes counts no next-prompt adaptation. A paste, `PasteReceived` with the app's id for it, is written at once by the person as a `paste` turn with no prompt, previous turn or provenance item; it joins the latest capture of its text by another path, else the latest paste of it, and a reply or card joins the latest paste of its text while no capture of it came before, so the fold keeps a paste out of recall until its copy group holds a capture by another path, and a second paste is the person's copy, never a witness. `CaptureMode` mints the chat's session id and writes its chat setting; `CardCalled` writes a `card` turn by the service naming the card before it, Collapsed at write, and `CardShown` with an equal hash writes its witness, after which the fold grades it Thin. `ActTaken` writes the person's attach, copy or reuse of graded records, counted by the fold once per record per UTC day, and after an act or a batch whose witness joins an earlier record the capturer writes the lineage events the fold lists as due for those records, in a batch of its own. `CaptureRule::ALL` (`automated`, `paste-match`, `paste-repeat`, `card-chain`, `card-witness`, `lineage`) has a `without_rule` seam, and `vectors::leaving_out_any_capture_rule_fails_a_vector`, like the generator, shows that leaving out each changes a vector. The capturer now folds at CER seqs, and `Capturer::detach` and `resume` keep its memory across a loan of the vault, so the synth runner keeps one capturer for a run and takes a `paste` step; `crates/pneuma-synth/scenarios/pastes-and-siblings.json` passes on `MemLog` and `SqliteLog`. `spikes/vectors/capture/turns.json` gains W23-W30, T14, T15 and the refusals R1-R3 and R7, which replace the refusals of pastes, cards and acts with `later-step`. The contracts `docs/contracts/capture.md` (section 8, readings 30 to 42) and `docs/contracts/synth.md` (section 6.2, readings 29 and 30) and `docs/decisions.md` ("Readings of adaptation events", 2026-12-15) record the readings. A local `cargo mutants --in-diff` over the change tested 90 mutants: 57 caught, 32 unviable and 1 missed, after an earlier run had missed three; all four were test gaps, now tested (per-rule removal cases, W24's later capture and W30), and a third run over the lineage functions caught all 8 of its mutants (contract, "cargo-mutants"). The capture's ten hand mutants are killed, five of them new. The three-turns spine is unchanged.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:adaptation-events"
context = "epic-14"
goal = "Every automated prompt, paste, capture card and act is written as it arrives, with its actor, and only the person's own acts and matched copies add adaptation, each grade it raises followed by a lineage event."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-03-mvp-l"
says = "MVP (l): an automated prompt has a non-person actor and adds no adaptation."
artifacts = [{ path = "docs/contracts/capture.md", section = "8.1 Automated prompts" }, { path = "spikes/vectors/capture/turns.json" }, { path = "crates/pneuma-capture/tests/vectors.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test vectors scripted_sessions", by = "local" }]
captured = []

[[claim]]
id = "rule-14-03-vectors-and-scenario"
says = "The capture vectors for adaptation pass, and pastes-and-siblings passes on MemLog and SqliteLog."
artifacts = [{ path = "spikes/vectors/capture/turns.json" }, { path = "tools/ref/capture.py" }, { path = "tools/make_capture_vectors.py" }, { path = "crates/pneuma-synth/scenarios/pastes-and-siblings.json" }, { path = "crates/pneuma-synth/tests/pastes.rs" }, { path = "docs/contracts/synth.md", section = "6.2 Pastes and siblings" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test vectors", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test pastes", by = "local" }]
captured = []

[[claim]]
id = "rule-14-02-mvp-q-write"
says = "A copy or reuse raises the grade by a lineage event, the write side of MVP (q)."
artifacts = [{ path = "docs/contracts/capture.md", section = "8.5 Lineage events" }, { path = "crates/pneuma-capture/src/capturer/adapt.rs" }, { path = "crates/pneuma-capture/tests/capture.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture an_act_and_its_lineage_event_read_at_cer_seqs", by = "local" }]
captured = []

[[claim]]
id = "rule-14-01-mutants"
says = "Zero unexplained mutants, CI is green, and the capture generator's --check passes."
artifacts = [{ path = "docs/contracts/capture.md", section = "Mutants" }, { path = "docs/decisions.md", section = "Readings of adaptation events" }, { path = "tools/hand_mutants.toml" }]
checks = []
captured = []
```
