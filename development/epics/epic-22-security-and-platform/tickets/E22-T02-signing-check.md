# E22-T02 · Check signing on macOS

## Summary

**Role** engineer. **Target** one signed binary on the Mac, and a keychain signer probe in `spikes/keychain-probe/` that signs and verifies a synthetic checkpoint. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-signing-check`).

## Tasks

1. Record the owner's choice of signing identity in `docs/decisions.md`, with no key material.
2. Sign a release build of the MCP probe with that identity on the Mac, and verify the signature.
3. In the keychain probe, keep a test signing key in the macOS Keychain through `security-framework` 3.7, and sign through the store's `Signer` trait (`pneuma-store`).
4. Sign a synthetic checkpoint with it, and verify the checkpoint as the vault does.
5. Record the tool versions, the macOS version and each outcome. Delete the test key afterwards.

## Acceptance criteria

- [ ] Signing result recorded with tool versions.
- [ ] The signed binary passes `codesign --verify --strict` on the Mac.
- [ ] A synthetic checkpoint signed through the keychain verifies.
- [ ] No key material or certificate file is in the repository or the Result.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
cargo build --manifest-path spikes/mcp-probe/Cargo.toml --locked --release
B=spikes/mcp-probe/target/release/mcp-probe
codesign --verify --strict --verbose=2 "$B"
cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked
```

Sign `$B` with the chosen identity before the `codesign --verify` line. Record the outputs in the Result. Then `HENCE_AGENT=engineer hence task complete signing-check development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

[First slice](../../../../docs/design.md#first-slice) in design 10: one signed binary and a keychain signer. [Foundation 11](../../../../docs/foundation.md#11-deferred): the keychain signer and key store use `security-framework` 3.7, macOS only, behind the `KeyStore` and `Signer` seams.

The signing identity is the owner's (the epic contract's open item). The Result says which kind of identity was used, never a key or a certificate.

[E25-T01](../../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md) builds the keychain store and signer, and [E25-T04](../../epic-25-keys-and-signing/tickets/E25-T04-signed-binary.md) signs the shipped binary as settled here.

## Result

Pending. Ticket verification not run.
