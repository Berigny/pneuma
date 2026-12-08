# Finding 01 · The app binary, ingester and scheduling wait for the macOS app

- **Kind** Fact from the foundation's deferred items and the design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E23-T01 to E23-T04, RULE-23-01 to RULE-23-05, CLAIM-23-01 and CLAIM-23-02.

## What was checked

- The app, spooling and licence-notice rows of [foundation 11](../../../../docs/foundation.md#11-deferred).
- [First slice](../../../../docs/design.md#first-slice) in design 10, and [Writing](../../../../docs/design.md#writing) in design 6.
- [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account).
- The README's Licence section and `docs/decisions.md` on origin/main at `7da99aa` (2026-12-07), not in `665f331`.

## What was found

| Item | Why it waits, and what is ready |
|---|---|
| The app binary and its ingester; scheduling by OS idle time; the daily fallback | Needs the macOS app. Ready: budgets as settings, and resume. |
| Spooling hook deliveries while the ingester is down | The app's ingester process. Ready: a re-delivery returns the original receipts, and late and out-of-order deliveries are written (F4.2b, F8.1a). |
| Third-party licence notices (`cargo-about` 0.9.3) | Needed for the signed app. Ready: the `deny.toml` licence list. On origin/main, any binary pneuma ships carries CER's `LICENSE` and `NOTICE` and the licence notices of every other dependency. |
| One writer | Design 6: one ingester holds the store lease, and hook input is labelled unauthenticated. |
| No network, no account | MVP (f). The `no-network` job covers the libraries; the app binary's half waits for it. The first build has no account. |

## Consequence

The foundation leaves each piece ready but unassembled. [E23-T01](../tickets/E23-T01-app-binary.md) assembles the binary over the foundation's crates, [E23-T02](../tickets/E23-T02-hook-spool.md) adds the spool, [E23-T03](../tickets/E23-T03-idle-scheduling.md) schedules the idle pass with the settings Epic 20 records, and [E23-T04](../tickets/E23-T04-licence-notices.md) ships the notices with every binary.

## Since then

The merge `7af4f68` brought `7da99aa` into the F3 work and was pushed to main on 2026-12-08; CI run 48001745889 at `7af4f68` passed 10 of 10 jobs. The README and `docs/decisions.md` in main say any binary pneuma ships carries CER's `LICENSE` and `NOTICE` and the licence notices of every other dependency.
