# Finding 02 · Four MVP checks need the real app

- **Kind** Fact from the plan's MVP table and deferred list.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E17-T04, RULE-17-06 and CLAIM-17-03.

## What was checked

- The MVP checks in [foundation 8.2](../../../../docs/foundation.md#82-mvp-checks).
- The deferred items in [foundation 11](../../../../docs/foundation.md#11-deferred).
- The first-slice tickets of [Epic 29](../../epic-29-first-slice-acceptance/README.md) that run the app-side checks.

## What was found

| MVP check | What CI shows, and what waits for the app |
|---|---|
| (a) A decision is recalled in another client, verified | F9.2 with two synthetic clients. Real clients wait for client adapters and hooks. First slice: [E29-T02](../../epic-29-first-slice-acceptance/tickets/E29-T02-cross-client-checks.md). |
| (f) No network connections | The `no-network` job with its canary step, `deny.toml` bans and no networking crate in the tree. The app binary's half waits for it. First slice: [E29-T03](../../epic-29-first-slice-acceptance/tickets/E29-T03-app-no-network.md). |
| (h) Hooks add no model output | Deferred: it needs a client. `print_stdout` is denied, so stdout stays the protocol's. First slice: [E29-T02](../../epic-29-first-slice-acceptance/tickets/E29-T02-cross-client-checks.md). |
| (r) The same query, index and model return the same inferred list | F6.1 and F9.1b with the test model. The real model waits. First slice: [E29-T04](../../epic-29-first-slice-acceptance/tickets/E29-T04-real-model-check.md). |

## Consequence

F11.2c runs every other check, and the CI halves of (a), (f) and (r), on MemLog and SqliteLog. RULE-17-06 covers every CI-runnable check, so the app-side halves are outside it, and the suite does not count them as passed. [Epic 29](../../epic-29-first-slice-acceptance/README.md) runs them on the app.
