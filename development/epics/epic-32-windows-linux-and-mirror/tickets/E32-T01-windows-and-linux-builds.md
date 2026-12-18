# E32-T01 · Build the app for Windows and Linux

## Summary

**Role** engineer. **Target** app builds for Windows and Linux, with a key store and durable writes on each. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-windows-and-linux-builds`).

## Tasks

1. Refine the scope with the owner: the key store on each platform.
2. Add a Windows target to CI and the supply-chain check, which list Apple and Linux targets only, and build the app for Linux.
3. Run every workspace check on both builds, the guards included.
4. Add a key store behind the `KeyStore` seam on each platform, and measure it.
5. Measure durable writes through `sync_durable` on each platform before relying on them.

## Acceptance criteria

- [ ] RULE-32-01 and RULE-32-02. Windows and Linux builds pass the workspace's checks, with a key store and durable writes measured on each.
- [ ] RULE-32-01. Codes stay decimal strings, and every guard runs on each platform.
- [ ] Each measurement is recorded with the platform, its version and the revision.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete windows-and-linux-builds development/epics/epic-32-windows-linux-and-mirror/epic-32-windows-linux-and-mirror.spl --agent engineer
```

## Notes

[Foundation 11](../../../../docs/foundation.md#11-deferred): the keychain store is macOS only, and the flush cost is measured on a Mac.

On Apple targets the vault flushes a capture batch once, with `rustix`'s plain `fsync` ([E09-T05](../../epic-09-scale-and-gate-c/tickets/E09-T05-batch-vault-syncs.md)); the owner accepted that for testing and asked for a Windows way to do the same ([decisions](../../../../docs/decisions.md), 2026-12-18).

The seams are in [E07-T01](../../epic-07-vault-and-spine/tickets/E07-T01-vault-core.md). The macOS store is in [E25-T01](../../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md), and the CI jobs in [E01-T06](../../epic-01-guards-and-plumbing/tickets/E01-T06-toolchain-pin.md).

## Result

Pending. Scope to refine before starting.
