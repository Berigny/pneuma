# Finding 01 · Outside sign-ins follow passkeys, and Claude sign-in is not possible

- **Kind** Fact from the accounts plan.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E36-T01 to E36-T04, RULE-36-01 to RULE-36-03 and CLAIM-36-01.

## What was checked

- [auth.md, release 2](../../../../docs/auth.md#release-2-passkeys) and [then outside sign-ins](../../../../docs/auth.md#then-outside-sign-ins).
- [auth.md, section 1](../../../../docs/auth.md#1-who-a-person-is): what each method links to the DID.
- [auth.md, section 4](../../../../docs/auth.md#4-what-sign-in-with-claude-can-and-cannot-do): why a Claude sign-in is not possible.
- [auth.md, section 6](../../../../docs/auth.md#6-decisions-still-to-make), item 4.

## What was found

| Method | What auth.md says |
|---|---|
| Passkeys | `webauthn-rs`, first as a second factor, then for signing in without a password. About 400 to 650 lines, plus 100 to 150 of JavaScript. Signing in through the system browser avoids the web-view gaps. |
| Google | Issuer and `sub`. Code exchanged on the server, and brand verification to show the app's name and logo. One to two days. |
| Microsoft | `tid` and `oid`, which needs the `profile` scope. The `/common` endpoint takes personal and work accounts, and each token's issuer is checked against its own tenant. Some work tenants need admin consent. Two to three days. |
| ChatGPT | Only if pneuma is open source or OpenAI admits it to its trial. First test whether `sub` stays the same across installs. |
| Claude | Not possible: Anthropic's terms forbid offering Claude.ai login in a third-party app. |
| Kept OIDC checks | The code flow with PKCE, with state and nonce in a signed 10-minute cookie; RS256 only; keys from the issuer's own list, refetched at most once a minute; issuer, audience, expiry and nonce checked; a transport that reaches one host over https, follows no redirects and caps size and time; settings that fail closed; and logs with reason codes only. One test per check fails when the check is removed. |

The OIDC client crate is not chosen yet, and `openidconnect` is a candidate. Nothing here has run yet.

## Consequence

E36-T01 adds passkeys, E36-T02 Google and E36-T03 Microsoft, each with the rule tests and the kept checks. E36-T04 waits for the owner and its conditions. No Claude sign-in is planned. [E36-T01](../tickets/E36-T01-passkeys.md) · [E36-T02](../tickets/E36-T02-google-sign-in.md) · [E36-T03](../tickets/E36-T03-microsoft-sign-in.md) · [E36-T04](../tickets/E36-T04-chatgpt-sign-in.md)
