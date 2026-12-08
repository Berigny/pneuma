# Finding 01 · The security and platform checks foundation 8.1 leaves outside

- **Kind** Fact from the foundation's mapping, its deferred items and the account plan.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E22-T01 to E22-T04, RULE-22-01 to RULE-22-04 and CLAIM-22-01 to CLAIM-22-03.

## What was checked

- The security and platform rows of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items).
- The MCP server, keychain and recovery-key rows of [foundation 11](../../../../docs/foundation.md#11-deferred), and question 7 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account).
- "Codes and walks" and the security and platform checks in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and the round-trip vector in [the codes-and-walks spike](../../../../docs/spikes/codes-and-walks.md).

## What was found

| Check | What the docs say, and what is ready |
|---|---|
| The Rust MCP library | `rmcp` 3.12.1 with `default-features = false` and server, macros and transport-io, since its defaults pull `chrono`, which has an unmaintained-crate advisory (RUSTSEC-2026-0543); `tokio` 1.54.1 at least; `schemars` 1.2.3. Library calls, codes as strings and refusals as values are ready. |
| Protocol revisions | When the server lands: stdout carries only the protocol, checked by a canary at the most verbose log level; a refusal is a tool result; codes stay strings in every revision from 2024-11-05 to 2026-07-28. |
| The 194-bit code | `spikes/vectors/round-trip.json` holds it in an MCP message and an export file, beside the double it must never become. Its round trip through MCP waits for the server. |
| Signing | One signed binary in the first slice. The keychain signer and key store use `security-framework` 3.7, macOS only; the `KeyStore` and `Signer` seams and `MemKeyStore` are ready. |
| Key restore | F5.5 restores from the recovery secret alone. The keychain and the show-once screen wait for the app. Question 7's default seals each new key-file key to a recovery public key. |
| Hostile markdown | A phase 0 security check, with nothing in the foundation. |

## Consequence

Each check needs a Mac, a probe or a UI the foundation does not build, so each runs here on synthetic data. The results set what Epics 24, 25 and 27 take: the library and its features, the signing set-up, the keychain restore path and the renderer's settings. The signing identity is the owner's choice ([E22-T02](../tickets/E22-T02-signing-check.md)).
