# E23-T02 · Spool hook deliveries while the ingester is down

## Summary

**Role** engineer. **Target** a spool for hook deliveries that arrive while the ingester is down, drained by the ingester on restart. **Depends on** [E23-T01](E23-T01-app-binary.md).

## Tasks

1. Write a hook delivery to a spool file under the vault's folder when the ingester does not answer.
2. Drain the spool in arrival order when the ingester starts, through the same write path as a live delivery.
3. Return the original receipt for a re-delivery, and write late and out-of-order deliveries as the foundation does.
4. Test a delivery made while the ingester is down, a crash while draining, and a re-delivery after the drain.

## Acceptance criteria

- [ ] RULE-23-03. Each spooled delivery is written once.
- [ ] RULE-23-03. A re-delivery returns the original receipt, and a crash while draining loses nothing and writes nothing twice.
- [ ] RULE-23-03. Late and out-of-order deliveries are written, flagged as the foundation flags them.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-app
cargo test --locked -p pneuma-vault -p pneuma-capture
```

Then `HENCE_AGENT=engineer hence task complete hook-spool development/epics/epic-23-app-and-ingester/epic-23-app-and-ingester.spl --agent engineer`.

## Notes

"Spooling hook deliveries while the ingester is down" in [foundation 11](../../../../docs/foundation.md#11-deferred).

Re-delivery and late deliveries are F4.2b's and F8.1a's ([E07-T03](../../epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md), [E14-T01](../../epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md)). The spool only holds deliveries until the ingester can take them.

Where the spool lives, and its format, are not set in the docs. The spool holds hook payloads, so it gets the same secret screen and erasure as any capture once written.

## Result

Pending. Ticket verification not run.
