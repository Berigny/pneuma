# Finding 01 · Accounts arrive with the first hosted part

- **Kind** Fact from the accounts plan, the agent rules and the owner's decision log.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E35-T01 to E35-T04, RULE-35-01 to RULE-35-04 and CLAIM-35-01.

## What was checked

- [auth.md](../../../../docs/auth.md#short-answer), sections 1 to 6.
- [AGENTS.md, Accounts, when they arrive](../../../../AGENTS.md#accounts-when-they-arrive).
- [decisions.md, 2026-12-06](../../../../docs/decisions.md#2026-12-06): the Accounts entry.

## What was found

| Part | What the documents say |
|---|---|
| When | The first build has no account. Accounts arrive with the first hosted part: phase 5 sync, or the phase 4 relay if it is hosted. The decision log also names sharing and remote MCP. |
| Who a person is | A DID minted at random by the account service at sign-up, which the person never picks or sees. One table maps each method to it, never by email or a hash of a name. |
| Release 1 | Passwords under NIST SP 800-63B-4 with Argon2id, one-time codes under RFC 6238, recovery codes shown once and stored hashed, and throttling with the same work for unknown users. About 2,350 to 3,800 lines before tests. |
| Desktop link | Sign-in in the system browser, with OAuth, PKCE and a loopback redirect (RFC 8252). The app holds no client secret. Remote MCP reuses this flow. |
| Sessions | Minted in-process from proof. Refresh tokens rotate, and reuse revokes the family. Exporting keys or erasing needs a fresh sign-in. |
| Rules | AGENTS.md lists the account rules, and auth.md section 5 gives each a test, ten in all. |
| Build or buy | Default: an own Rust service. A managed identity service (auth.md section 3) documents hosted pages for password, one-time code and passkey sign-in, and its price and limits are not checked. |
| First methods | auth.md puts passkeys in release 2. The decision log lists an authenticator app or a passkey as the second factor among the first methods. |

The decision log and auth.md differ on when passkeys arrive. This plan follows auth.md's release order and puts the choice to the owner in E35-T01, as auth.md section 6 item 2 leaves it open. Which hosted part comes first, and where sharing and remote MCP go, are also the owner's.

## Consequence

E35-T01 compares build and buy and puts the choices to the owner. E35-T02 builds release 1 once `account-service-approved` is recorded. E35-T03 adds the desktop link, and E35-T04 tests every rule. [E35-T01](../tickets/E35-T01-build-or-buy.md) · [E35-T02](../tickets/E35-T02-account-service.md) · [E35-T03](../tickets/E35-T03-desktop-link-and-sessions.md) · [E35-T04](../tickets/E35-T04-account-rule-tests.md)
