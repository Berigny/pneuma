# Desktop trial handoff

2026-12-18. Start with [E24-T07](epics/epic-24-mcp-server/tickets/E24-T07-desktop-memory.md) and the [setup and tool contract](../docs/spikes/mcp-thin.md). The ticket records the claims. These local observations do not close them.

## What you can reproduce

The Windows plugin under `plugins/pneuma` launches the thin server on demand. Its five skills use seven tools. A scripted transcript and matching final reply provide a witness. A manual answer without that witness stays at the lowest grade. The server explains recall eligibility and can abstain when two records have equal standing for recall. This says nothing about which design decision is correct.

The handover pattern comes from the design-system integration reviewed at `097e4479` in the other project. That project keeps the original pagination pilot, approvals, release checks and decision replay. This repository keeps the generic [vocabulary example](epics/epic-40-shared-vocabularies/README.md) and the [memory boundary](../docs/reuse-for-a-design-system.md#5-what-each-project-owns). No other checkout is needed.

In `spikes/mcp-thin/src/held.rs`, `handover` binds one eligible record to the current log head, client, scope, grade, period and rules. A second session supplies the original pin before reading anything that records use. Check the returned reference in full. A changed head requires fresh investigation. The tool sends no transcript and grants no approval.

## Repeat the local checks

Use scripted data only. Follow the setup above for the native executable and plugin. Close any active trial writer first. The exercise leaves synthetic records in the trial vault. Use distinct temporary vaults for concurrent tests.

```sh
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml
cargo test --locked -p pneuma-store --lib
cargo test --locked -p pneuma-vault --test reads --test writes
python -B -m unittest discover -s spikes/clients -p test_compare.py
python -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py
python -B spikes/mcp-thin/desktop_trial.py --codex <native-executable>
```

On Windows the first five commands passed 33, 74, 38, 23 and 15 tests respectively. The last exercised two independent app-server sessions, discovery, a witnessed answer and a manual answer, pin recheck after restart, retrieval, explanations, comparison and vault verification. It used no model turn. File and directory sync and exclusive lease checks cover ordinary reopen and simulated faults. The store formats are unchanged.

## Where to start

| Work | First action | Boundary |
|---|---|---|
| Trial verification, E24-T07 | Repeat the commands above and inspect `spikes/mcp-thin/tests/stdio.rs` and `desktop_trial.py`. Check for a change of head between sessions. | The existing macOS job runs the thin tests. Obtain passing CI for the Windows exercise before claiming that coverage. Recheck older claims flagged for changed artifacts independently. |
| Client research | Compare the scripted events in `src/hook.rs` under the spike with the [Epic 19](epics/epic-19-client-tests/README.md) probe method. Document missing live observations. | Automatic capture and desktop chat remain unverified. E31-T01 waits on E29-T99. |
| Vocabulary research | Reproduce the Epic 40 query tests and missing-entry case. Keep profile versions and subject identity explicit. | E40-T09 waits for Epic 34. Do not import external decisions or mint new meanings from labels. |

For production, follow the [build summary](status.md) and each plan's entry conditions. Gate C precedes Epic 13, then E14-T04 and E14-T05 cover verified use and model-written records. E15-T03 and E15-T04 own full retrieval, explanations and views. The single writer belongs in the Epic 23 ingester. Epic 24's production server waits on Epics 22 and 23. Windows key custody and power-loss testing remain platform work for Epic 32. Keep real conversations out of the trial.

For closure, cite passing jobs at the tested commit and follow [ticket records](ticket-records.md). Keep manual runs under `checks`. Never promote a local result to a CI capture.
