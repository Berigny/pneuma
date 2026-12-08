# E29-T01 · Run the MVP suite on the app's build

## Summary

**Role** engineer. **Target** the MVP matrix suite of E17-T04, run against the app's build on MemLog and SqliteLog. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../../epic-28-similarity-runtime/tickets/E28-T99-finalise.md); inside this plan it is a root task (`no-deps-mvp-suite-on-app`).

## Tasks

1. Check out the app's build at the checked revision, with the pinned toolchain and CER at its pinned commit.
2. Run the MVP matrix suite of [E17-T04](../../epic-17-freeze-and-hardening/tickets/E17-T04-mvp-suite.md) against that revision on MemLog and SqliteLog.
3. Check that CI on GitHub is green at the same revision, the `no-network` and `macos` jobs included.
4. Record each CI-runnable check with its result and the scenario or step that shows it. Mark the app halves of (a), (f), (h) and (r) as run by E29-T02 to E29-T04.

## Acceptance criteria

- [ ] RULE-29-03. Every CI-runnable MVP check passes on the app's build on MemLog and SqliteLog.
- [ ] RULE-29-01. Each check run here has a recorded result: pass, fail or not run.
- [ ] RULE-29-02. Every scenario uses scripted synthetic chats.

## Verification

From the repository root, at the app's build revision:

```sh
cargo test --locked -p pneuma-synth
python3 -B tools/check_vectors.py
cargo run --locked -p pneuma-scan -- leak
```

Record the revision, the result of each check and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete mvp-suite-on-app development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl --agent engineer`.

## Notes

The MVP checks are in [design 10](../../../../docs/design.md#mvp-checks) and [foundation 8.2](../../../../docs/foundation.md#82-mvp-checks). [E17-T04](../../epic-17-freeze-and-hardening/tickets/E17-T04-mvp-suite.md) builds the suite and runs it in CI before the app exists ([finding 01](../findings/01-mvp-map.md)).

This ticket carries all six first-slice handoffs, so it starts once E23-T99 to E28-T99 are accepted.

## Result

Pending. Ticket verification not run.
