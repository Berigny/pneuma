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

- [x] RULE-14-03. MVP (l): an automated prompt has a non-person actor and adds no adaptation.
- [x] RULE-14-03. The capture vectors for adaptation pass, and `pastes-and-siblings` passes on MemLog and SqliteLog.
- [x] RULE-14-02. A copy or reuse raises the grade by a lineage event, the write side of MVP (q).
- [x] RULE-14-01. Zero unexplained mutants, CI is green, and the capture generator's `--check` passes.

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

Done on 2026-12-16.

Built the adaptation events in `crates/pneuma-capture`, from the Python reference `tools/ref/capture.py` first. A prompt's origin is the client's report, so an automated prompt is written with origin `automated` and the turn it closes counts no next-prompt adaptation. A paste, `PasteReceived` with the app's id for it, is written at once by the person as a `paste` turn with no prompt, previous turn or provenance item; it joins the latest capture of its text by another path, else the latest paste of it, and a reply or card joins the latest paste of its text while no capture of it came before, so the fold keeps a paste out of recall until its copy group holds a capture by another path, and a second paste is the person's copy, never a witness. `CaptureMode` mints the chat's session id and writes its chat setting; `CardCalled` writes a `card` turn by the service naming the card before it, Collapsed at write, and `CardShown` with an equal hash writes its witness, after which the fold grades it Thin. `ActTaken` writes the person's attach, copy or reuse of graded records, counted by the fold once per record per UTC day, and after an act or a batch whose witness joins an earlier record the capturer writes the lineage events the fold lists as due for those records, in a batch of its own. `CaptureRule::ALL` (`automated`, `paste-match`, `paste-repeat`, `card-chain`, `card-witness`, `lineage`) has a `without_rule` seam, and `vectors::leaving_out_any_capture_rule_fails_a_vector`, like the generator, shows that leaving out each changes a vector. The capturer now folds at CER seqs, and `Capturer::detach` and `resume` keep its memory across a loan of the vault, so the synth runner keeps one capturer for a run and takes a `paste` step; `crates/pneuma-synth/scenarios/pastes-and-siblings.json` passes on `MemLog` and `SqliteLog`. `spikes/vectors/capture/turns.json` gains W23-W30, T14, T15 and the refusals R1-R3 and R7, which replace the refusals of pastes, cards and acts with `later-step`. The contracts `docs/contracts/capture.md` (section 8, readings 30 to 42) and `docs/contracts/synth.md` (section 6.2, readings 29 and 30) and `docs/decisions.md` ("Readings of adaptation events", 2026-12-15) record the readings. A local `cargo mutants --in-diff` over the change tested 90 mutants: 57 caught, 32 unviable and 1 missed, after an earlier run had missed three; all four were test gaps, now tested (per-rule removal cases, W24's later capture and W30), and a third run over the lineage functions caught all 8 of its mutants (contract, "cargo-mutants"). The capture's ten hand mutants are killed, five of them new. The three-turns spine is unchanged.

**Closed on 2026-12-16.** Pull request 22's CI run 49584869691 and mutants run 49584869649 passed; the push run's macOS job found no runner. Before the merge, main was merged in: the synth runner kept both its capturer memory and E09-T02's `sync` flag, and the synth contract's readings 16 and 17 became 29 and 30 after E09-T02's 16 to 28. Merged to main as `1100b0e`, whose CI run 49591425088 passed every job but macOS, which found no runner on three attempts. The record is pinned at `13f6404`, the merge of E08-T02 after it, whose CI run 49598875291 passed 10 of 10 jobs, its macOS job on a second attempt after the first found no runner. The claims cite the `rust` job's test report for the capture and synth tests by name, the `vectors` job for the generators' `--check`, and the `rust`, `vectors`, `scan` and `macos` jobs whole for CI staying green.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:adaptation-events"
context = "epic-14"
goal = "Every automated prompt, paste, capture card and act is written as it arrives, with its actor, and only the person's own acts and matched copies add adaptation, each grade it raises followed by a lineage event."
commit = "13f64040807cf2ad7410ba86529734c70d1819c7"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-03-mvp-l"
says = "MVP (l): an automated prompt has a non-person actor and adds no adaptation."
artifacts = [{ path = "docs/contracts/capture.md", section = "8.1 Automated prompts", sha256 = "eaa06c25cd25ac74ad407a112b1f8758badfef136322b3784692741c30332dad" }, { path = "spikes/vectors/capture/turns.json", sha256 = "ef91ff4839b163a23eb8583758870e4f19d8c20360ca6969ab70d9d6efa9fa57" }, { path = "crates/pneuma-capture/tests/vectors.rs", sha256 = "ce2e6e47df29fd1a320721c5cc9d7d1b647db2e5d7b82d159ca09518449a3d81" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test vectors scripted_sessions", by = "local" }]
captured = [
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::leaving_out_any_capture_rule_fails_a_vector", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
]

[[claim]]
id = "rule-14-03-vectors-and-scenario"
says = "The capture vectors for adaptation pass, and pastes-and-siblings passes on MemLog and SqliteLog."
artifacts = [{ path = "spikes/vectors/capture/turns.json", sha256 = "ef91ff4839b163a23eb8583758870e4f19d8c20360ca6969ab70d9d6efa9fa57" }, { path = "tools/ref/capture.py", sha256 = "1e27d5ad659799647d3a81d00e06336bf60119609a0b2deb851f859d59b07292" }, { path = "tools/make_capture_vectors.py", sha256 = "d044663dc697bd35207b27d4ecaa887bbf6c638d446c77f3d4f1bd55f36704a8" }, { path = "crates/pneuma-synth/scenarios/pastes-and-siblings.json", sha256 = "9e6ec55f85e31eb549adba0662337a78fc94cd7dcf92369b2bf615b79c360d9e" }, { path = "crates/pneuma-synth/tests/pastes.rs", sha256 = "36db71dd010820964750fdb7d08312c327d0102ce6a1452033fa624ba9e331a5" }, { path = "docs/contracts/synth.md", section = "6.2 Pastes and siblings", sha256 = "edea676c1059a62820edad790c2271b107dde09554e250f6f08ea23e4600aa5a" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test vectors", by = "local" }, { command = "cargo test --locked -p pneuma-synth --test pastes", by = "local" }]
captured = [
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_sqlite_log", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::refusals_change_nothing", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::leaving_out_any_capture_rule_fails_a_vector", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-synth::pastes::pastes_and_siblings_on_mem_log", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-synth::pastes::pastes_and_siblings_on_sqlite_log", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "vectors" },
]

[[claim]]
id = "rule-14-02-mvp-q-write"
says = "A copy or reuse raises the grade by a lineage event, the write side of MVP (q)."
artifacts = [{ path = "docs/contracts/capture.md", section = "8.5 Lineage events", sha256 = "af9245a870cda3ede631f50d3c86a0d66047863621784f9eb1ba3bb076314161" }, { path = "crates/pneuma-capture/src/capturer/adapt.rs", sha256 = "e723817d6a23922db541edfe7b052a6b3436672e0a4fb666960467ccbfb9c39c" }, { path = "crates/pneuma-capture/tests/capture.rs", sha256 = "0b652416a54e34a513606414dc2165e48032c43ed1ed65ed302ab406a9e3748e" }]
checks = [{ command = "cargo test --locked -p pneuma-capture --test capture an_act_and_its_lineage_event_read_at_cer_seqs", by = "local" }]
captured = [
  { run = "49598875291", job = "rust", test = "pneuma-capture::capture::an_act_and_its_lineage_event_read_at_cer_seqs", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::capture::a_restart_finds_a_paste_and_its_lineage_event_held", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
  { run = "49598875291", job = "rust", test = "pneuma-capture::vectors::scripted_sessions_on_mem_log", report = "77b3d3e738d3db9267013578ac154d38a15731c18279115c3cf7d18076a3ed9f" },
]

[[claim]]
id = "rule-14-01-mutants"
says = "Zero unexplained mutants, CI is green, and the capture generator's --check passes."
artifacts = [{ path = "docs/contracts/capture.md", section = "Mutants", sha256 = "fb71f7e0adf88f788f6e9c19c96932a3de9fdf79fedfcfd8845b1ef3e9301fe5" }, { path = "docs/decisions.md", section = "Readings of adaptation events", sha256 = "8a2c47f6ced56505e77c495f926bd6b836488b13517cc8db6314cde419ab35aa" }, { path = "tools/hand_mutants.toml", sha256 = "0cb49d6cbe37e4559540af07b48a8ae80212899211fa1a75e349a4d18f8e93b1" }]
checks = []
captured = [
  { run = "49598875291", job = "rust" },
  { run = "49598875291", job = "vectors" },
  { run = "49598875291", job = "scan" },
  { run = "49598875291", job = "macos" },
]
```
