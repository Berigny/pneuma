# E23-T01 · Build the app binary and its ingester

## Summary

**Role** engineer. **Target** a macOS app crate (proposed: `pneuma-app`, binary `pneuma`) that starts the ingester as the vault's only writer over the foundation's crates. **Depends on** [E17-T99](../../epic-17-freeze-and-hardening/tickets/E17-T99-finalise.md) and [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-app-binary`).

This work also requires [E45-T99](../../epic-45-rigour-review/tickets/E45-T99-finalise.md). Check `epic-45-handoff-accepted` in this plan.

## Tasks

1. Add the app crate, built for macOS, over the foundation's crates and nothing that opens a network connection.
2. Start one ingester process that takes the store lease, so it is the only writer of the vault.
3. Route every capture and event through the ingester, with hook input labelled unauthenticated.
4. Hold no account and no login.
5. Run the binary with a network monitor on the Mac and record that it makes no connection.

## Acceptance criteria

- [ ] RULE-23-01 and RULE-23-02. One writer, no network, no account.
- [ ] RULE-23-01. A second writer fails to take the store lease.
- [ ] RULE-23-02. The deny job and the deps guard pass, and a network monitor sees no connection from the binary.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo +1.89.0 deny --locked check
cargo run --locked -p pneuma-scan -- deps
cargo test --locked -p pneuma-app
cargo build --locked --release -p pneuma-app
```

Run `target/release/pneuma` through a scripted synthetic session with a network monitor running, and record that no connection was seen. Then `HENCE_AGENT=engineer hence task complete app-binary development/epics/epic-23-app-and-ingester/epic-23-app-and-ingester.spl --agent engineer`.

## Notes

The app row of [foundation 11](../../../../docs/foundation.md#11-deferred), and [First slice](../../../../docs/design.md#first-slice) in design 10: macOS, one signed binary, one ingester.

[Writing](../../../../docs/design.md#writing) in design 6: one ingester holds the store lease. [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account): no account in the first build.

The crate and binary names are this plan's proposal. MVP (f) on the real app is run again in [E29-T03](../../epic-29-first-slice-acceptance/tickets/E29-T03-app-no-network.md).

## Result

Pending. Ticket verification not run.
