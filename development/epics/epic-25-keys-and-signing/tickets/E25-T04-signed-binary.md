# E25-T04 · Sign the app binary

## Summary

**Role** engineer. **Target** the shipped binary, signed with the identity E22-T02 recorded, verified on a fresh Mac. **Depends on** [E25-T01](E25-T01-keychain-store.md) and [E22-T99](../../epic-22-security-and-platform/tickets/E22-T99-finalise.md).

## Tasks

1. Sign the release binary with the recorded identity, as E22-T02 settled.
2. Copy it to a fresh Mac and verify the signature there.
3. Record the signing tool versions and the checks, with no key material.

## Acceptance criteria

- [ ] Signature verified on a fresh Mac.
- [ ] No key or certificate file is in the repository or the Result.

## Verification

On a fresh Mac, in the folder that holds the copied binary:

```sh
sw_vers -productVersion
codesign --verify --strict --verbose=2 pneuma
spctl --assess --type execute --verbose pneuma
```

Record the outputs. Then, on the owner's Mac, `HENCE_AGENT=engineer hence task complete signed-binary development/epics/epic-25-keys-and-signing/epic-25-keys-and-signing.spl --agent engineer`.

## Notes

[First slice](../../../../docs/design.md#first-slice) in design 10: one signed binary. The identity and set-up are [E22-T02](../../epic-22-security-and-platform/tickets/E22-T02-signing-check.md)'s.

The binary name follows [E23-T01](../../epic-23-app-and-ingester/tickets/E23-T01-app-binary.md)'s proposal.

## Result

Pending. Ticket verification not run.
