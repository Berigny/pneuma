# Handover: the model-agnostic Pneumeral runtime

For Codex. Start with [INITIATION](INITIATION.md) and [AGENTS.md](../AGENTS.md). This note assigns no completion facts; each ticket's record and CI pin is the evidence.

## The direction

Pneumeral is a standalone, long-lived assistant: **identity and state live in the Pneuma suite, inference is a pluggable component**. Models are interchangeable workers under one continuous identity, not the owners of memory.

Decided 2026-12-30 ([decisions](../docs/decisions.md#model-agnostic-runtime), [design section 13](../docs/design.md#13-the-identity-core)):

- Identity is a version chain of signed `identity/0` records with a derived read model, plus `anchor/0` and `anchor-withdrawal/0`. No sidecar `identity.json`.
- DID-shaped aliases with no network dependency; the vault owner's signer sponsors genesis and every identity change. Models may propose anchors, never sponsor them.
- Model workers are admitted only after a recorded eval baseline, signed by the sponsor.
- No git forge holds canonical state; mirrors are optional and subordinate to erasure.
- The foundation and its gates (E09–E45, E23–E29) are unchanged. The runtime adds a track, it does not replace one.

## What already works

- Paired chat UI (E72) with API, browser and offline providers behind one `complete` interface; per-turn provider selection; provider connection via one-click browser sign-in or macOS Keychain key entry (E82-T04).
- Five-step onboarding wizard: vault creation, real recovery-key ceremony with confirmation, live client health checks (E82-T03), provider setup, guided first record.
- Reply capture uses the provider selection and turn id in its event key. Readable attribution from the log remains open. See [runtime evidence and remaining tests](epics/epic-85-continuity-validation/findings/01-runtime-boundaries.md).
- `node/test/continuity.test.js` (E85-T01): mid-session model swap with byte-identical identity inputs, turn 1 recalled for model B, capture attributed `mock-a` then `mock-b`.
- `npm run acceptance:macos` (E82-T99): 11 checks including offline-only traffic and the restore-from-recovery-key and migration drills. `recovery_key_restores_vault_into_an_empty_key_store` proves restore into an empty key store.

## Remaining implementation

| Epic | Next tickets | Notes |
|---|---|---|
| E82 onboarding | T06 updates/migration polish, T99 acceptance extension, T01 packaging and T07 Windows custody (blocked: signing identity, Windows machine) | T01/T07 stay planned with limits recorded. |
| E83 identity core | T01 signed identity records, T02 memory anchors, T03 identity restore | T01 is the design-amendment implementation; anchors follow E59-T08 and E14-T05. |
| E84 orchestration | T01 provider registry + admission records, T03 vault rehydration, T02 routing policies | T02's routing rules are the owner's decision. |
| E85 continuity validation | T02 overflow re-injection, T03 offline degraded mode, T04 cross-device continuity | Persona-failure criteria are a reviewer/owner decision at T99. |

Foundation track, independent: the E09 Gate C rerun, E54-T04 sealed pieces, E49-T02–T04 host rerun, E59-T04–T07 index measurement, E51-T03 early trial after E09 (pair it with E82 onboarding).

## Integration order after the plan review

The batches below allocate files. Each ticket still follows its plan. The first pass of A proves E85-T01 and characterises what a restarted server loses. E84-T03 needs both the provider registry and the reviewed signed identity interface. C first checks E82-T02 and the recovery acknowledgement across restarts. Keep T06 and the full acceptance review separate. D can exercise offline recall independently of generation. The integration lead owns the shared server and bridge changes for read-only recall and recovery. Coordinate them with B and keep a separate branch for each ticket.

The design amendment and the signed identity fields are recorded in [design section 13](../docs/design.md#13-the-identity-core). A provider needs a verified sponsor and a passed baseline for its exact deployment. Registry admission alone does not decide task routing. Keep the routing decision and persona assessment with their named owners.

For F, inspect the existing records before scheduling anything. E09-T03 is pinned, with later timing misses under review at T99. E54-T04 and the E59 layout measurements already have records. Start with the [recall recheck](epics/epic-09-scale-and-gate-c/findings/10-recall-recheck.md) and E59-T99. Do not repeat a scale job just to mark these tasks complete.

## Parallel batches (non-colliding file scopes)

One ticket per branch; open record blocks before code; close on CI. Keep every batch inside its file scope; if a needed edit falls outside it, coordinate rather than widening.

| Batch | Tickets | File scope | Do not touch |
|---|---|---|---|
| **A · Rehydration** | E84-T03 | `spikes/local-http-api/node/src/server.js`, `node/src/recallClient.js`, new session-read modules, `node/test/continuity.test.js`, `node/test/server.test.js` | Rust bridge, `public/`, `capture_bridge.rs` |
| **B · Identity core** | E83-T01, then E83-T02 | `spikes/local-http-api/src/lib.rs`, `src/main.rs`, `tests/capture_bridge.rs`, `node/src/identityClient.js` | `node/src/server.js`, `public/`, acceptance script |
| **C · Acceptance & migration** | E82-T06, E82-T99 (script only) | `spikes/local-http-api/node/acceptance-macos.mjs`, `node/package.json`, `node/test/onboarding.test.js` | `src/lib.rs`, `server.js`, `public/` |
| **D · Offline degraded mode** | E85-T03 | `spikes/local-http-api/public/app.js`, `public/onboarding.js`, `public/onboarding.css`, `public/index.html`, `node/test/ui.test.js` | `server.js`, Rust, acceptance script |
| **E · Registry & admission** | E84-T01, E84-T02 (preference sets) | `spikes/local-http-api/node/src/provider.js`, `node/src/customProviders.js`, `node/src/openrouterAuth.js`, `node/src/preferences.js`, `public/providerForm.js`, `node/test/customProviders.test.js`, `node/test/providerForm.test.js`, `node/test/openrouterAuth.test.js` | `server.js`, `public/`, Rust |
| **F · Foundation** | E09-T03 rerun, E54-T04, E59-T04–T07 | `crates/`, `spikes/lasting-facts/`, `spikes/assistant-eval/`, CI workflows | `spikes/local-http-api/` entirely |
| **G · PII pseudonymisation** | E84-T04 | `spikes/local-http-api/node/src/pii.js`, `node/src/redactingProvider.js`, `node/test/pii.test.js` | `public/`, Rust, `server.js` beyond the decorator wiring |
| **H · Leaderboards** | E84-T05 | `spikes/local-http-api/node/src/leaderboard.js`, `node/test/leaderboard.test.js`, `public/app.js`, `public/index.html`, `public/styles.css`, plus the `/api/chat` record hook and `/api/leaderboard*` routes in `server.js` | Rust. Coordinate with batch A before rewriting those `server.js` regions |

Sequencing inside and across batches:

1. Start the ready work in A through F together, following the integration order above. B owns `tests/capture_bridge.rs`. Keep C in its own files.
2. **E85-T02 (overflow re-injection)** starts after A lands, because it extends rehydration; it shares A's scope.
3. **E83-T03 (identity restore)** starts after B lands, reusing B's record shapes and the existing restore drill.
4. **E84-T02 (routing policies)** starts after E lands and the owner records the routing rules.
5. E82-T01 needs the app binary and signing identity. E82-T07 needs the provider storage handoff and a Windows custody drill. E82-T99 needs both platforms. E85-T04 waits for E83-T03, including E53's sealed exchange.
6. **E85-T99** reviews all scenarios after A–E land; persona-failure criteria are decided there with the owner.

## Working rules for this track

- Synthetic data only, in throwaway vaults outside the repository. No real conversations in commits.
- No model names in code, docs or commit text (runtime env vars are fine). Run `cargo run -p pneuma-scan -- leak` before every commit; delete `spikes/local-http-api/target` first (it scans untracked binaries).
- Keep the spike isolated: no changes to the foundation's rules, grades, standing or store formats. Model-written anchors go through E14-T05 verified use.
- Similarity only proposes; the rule engine confirms. Routing is deterministic configuration, never a model judging itself.
- Offline means recall without generation works; local generation stays bounded by E71's 4-of-17 finding and is labelled as degraded.
- Records pin only on passing CI. Local runs go under `checks`, never `captured`.

## Controlled memory integration

[E87](epics/epic-87-controlled-memory/findings/SYNTHESIS.md) exercises the signed baseline and both chat interfaces in a separate synthetic listener. Manual provider setup stays separate from admission. The selector supplies ordered candidates for a task, and the host checks a source-specific grant before sending one bounded value. The [trial contract](../spikes/local-http-api/README.md#controlled-memory-trial) is available for the routing work. Preserve the independent restore witness and keep hardware control disabled.
