# Accounts and sign-in

As of 2026-12-06. This note plans accounts for the hosted parts that come later. The first build has none.

## Short answer

- The first desktop build has no account and makes no network calls (design section 1; MVP check (f)).
- Accounts arrive with the first hosted part: phase 5 sync, or the phase 4 capture-card relay if that relay is hosted.
- The account service starts with email and password, a required one-time code from an authenticator app, and recovery codes. Passkeys come next, then Google, then Microsoft.
- A "Sign in with Claude" is not possible: Anthropic's terms forbid it (section 4).

## 1. Who a person is

- **The DID** is an internal identifier. The account service mints it at random at sign-up. The person never picks it, types it or sees it in normal use.
- **No wallet.** No verifiable credentials, no DID the person brings, and no acting for another DID.
- **Links.** One table maps each sign-in method to the DID:
  - a password account: its own account row;
  - Google: the issuer and `sub`, Google's stable user id;
  - Microsoft: `tid` and `oid`, the tenant and the user object id, which do not change. Reading `oid` needs the `profile` scope.
- **Never the email, never a hash of a name.** Providers say an email can change, and a hash ties the DID to one provider and one spelling.
- **Adding a method** needs a signed-in session and a fresh sign-in, never an email match.
- **Vaults** link to the DID by signing a server challenge with their keychain key, while signed in. Before that, a vault has no person DID.
- **Records keep their own access.** Control over each record stays with that evidence object's keys, not with session roles.

## 2. The first build: no account

- A random vault key in the macOS Keychain (`security-framework`). The keychain signer is already budgeted at 300-500 lines (design section 10).
- An optional Touch ID or device-password lock, through the keychain's access flags: about 50-150 lines.
- A recovery key, shown once, that wraps the vault key ("key restore" is a phase 0 security check): about 150-300 lines, with `chacha20poly1305`. Add `argon2` only if a passphrase is offered.
- Lock and recovery screens: about 50-100 lines of JavaScript.
- The local MCP server runs over stdio with no login, as the MCP specification advises for that transport. If a local port is ever opened, it must check `Origin` and should bind 127.0.0.1, and pneuma also requires a per-launch secret.

## 3. The account service, when it comes

### Release 1: password, one-time code, recovery codes

About 2,350-3,800 lines of Rust before tests (an estimate).

- **Passwords** (NIST SP 800-63B-4, OWASP):
  - at least 8 characters while a second factor is required, otherwise 15;
  - no composition rules; allow 64 characters or more;
  - check against breached passwords;
  - Argon2id with 19 MiB, 2 passes and 1 lane, the `argon2` crate's default.
- **One-time codes** (RFC 6238): a 30-second step, one step of drift, each code used once, and the seed encrypted at rest (`totp-rs`).
- **Recovery codes**, shown once and stored hashed. A password reset still asks for the second factor.
- **Throttling**, and the same work for unknown users as for known ones, so timing reveals nothing.
- **The desktop link.** Sign-in runs in the system browser. The app gets its tokens by OAuth with PKCE and a loopback redirect (RFC 8252). Remote MCP reuses this flow. The desktop app holds no client secret.
- **Sessions.** Minted in-process from proof, never over HTTP with a shared service token. `__Host-` cookies, always `Secure`, never readable by scripts. Refresh tokens rotate, and reusing an old one revokes its whole family. Logout revokes on the server. Exporting keys or erasing needs a fresh sign-in.
- **Candidate crates:** `axum`, `tower-sessions`, `tower_governor`, `lettre`, and `oauth2` in the app.

### Release 2: passkeys

- `webauthn-rs`, first as a second factor, then for signing in without a password. About 400-650 lines, plus 100-150 of JavaScript.
- NIST says a verifier at AAL2 shall offer at least one phishing-resistant option, so release 2 should follow release 1 closely.
- **Why the one-time code comes first.** It costs about the same as a passkey and works with any authenticator app. Passkeys in an app's own web view are not yet dependable everywhere (macOS needs associated domains, and there are open reports for WebView2 on Windows Server and for WebKitGTK). Signing in through the system browser avoids those gaps for both.

### Then outside sign-ins

| Order | Provider | Effort | Notes |
|---|---|---|---|
| 1 | Google | 1-2 days | Code exchanged on the server. Brand verification to show the app's name and logo. |
| 2 | Microsoft | 2-3 days | The `/common` endpoint takes personal and work accounts; check each token's issuer against its own tenant. Some work tenants need admin consent. |
| 3 | ChatGPT | 3-5 days | Only if pneuma is open source (self-serve) or OpenAI admits it to its trial. First test whether `sub` stays the same across installs. |
| - | Claude | Not possible | Section 4. |

The OIDC client crate is not chosen yet; `openidconnect` is a candidate. A managed service, Microsoft Entra External ID, documents password, one-time code and passkey sign-in on Microsoft's hosted pages and would need perhaps 300-600 lines here; its price and limits are not checked.

**OIDC checks to keep from an earlier Entra integration:** the code flow with PKCE, with state and nonce in a signed 10-minute cookie; RS256 only; keys from the issuer's own list, refetched at most once a minute; issuer, audience, expiry and nonce checked; a transport that reaches one host over https, follows no redirects and caps size and time; settings that fail closed; logs with reason codes only; and one test per check that fails when the check is removed. Do not rely on an optional MFA claim from the provider; ask for a fresh sign-in where it matters.

## 4. What "Sign in with Claude" can and cannot do

It cannot sign a person in. Anthropic's terms say third-party developers may not "offer Claude.ai login into their own applications" or route requests through Free, Pro, Max or Ultra plan credentials "on behalf of their users", and "may not collect, store, or intermediate Claude.ai credentials or session tokens".

What exists is Claude Platform OAuth, a beta behind linked billing:

- It is a billing link. It gives no ID token, no person and no email; the token's scope is always `workspace:inference`.
- A hosted app can bill its model calls to a customer's Claude organization. The calls run under the app's own organization and limits.
- Only an Admin or Billing member of a directly billed Console organization can approve it. An organization that has only a Claude subscription cannot link.
- It needs a back end with its own identity provider and a test stage before review, so a desktop-only app cannot use it.

Pneuma calls no hosted model, so it has no use for this. Gemini and Copilot users can sign in with their Google or Microsoft account instead.

## 5. Rules from the first line, each a test

AGENTS.md states these rules. Each gets a test when the account service starts:

| Rule | Test |
|---|---|
| A caller never names their own identity | Put a DID in a cookie, header, form field, query and body for every route and MCP tool. Only the session's identity is used; no session gives 401. |
| No first-use binding | Enrolling a passkey, a one-time-code seed or a provider link for an existing account, without that account's fresh session or a one-time enrolment token, binds nothing. |
| A credential id is not a bearer token | A valid passkey credential id without a fresh signature from that passkey gives no session. |
| No session from an email alone | Knowing an email, verified or not, gives no session. |
| No service token forwarded without a caller check | Routes that use a service credential answer 401 or 403 first, and the upstream sees no call. Better: no endpoint that mints sessions for a named identity at all. |
| Roles never come from a writable record | Write role-like fields through every profile, sign-up and provider path; access does not change. Roles sit in one admin-only table, with an audit event. |
| No fallback to a privileged identity | An unknown provider user gets a new ordinary account after every check, or a refusal. No "default identity" setting exists. |
| Fail closed without locking out a configured admin | Make the store time out or fail: 503 with `Retry-After`, never 200 or 403. An admin listed in server config still gets in. "Not verified" is a refusal. |
| Escape every reflected value | Send `</script>`, quotes, backslashes, control characters and U+FF03 in every echoed parameter, `next` included. Output is escaped, `next` stays on the site, and nothing gives 500. |
| No owner-controlled bindings | A test fails if any route or MCP tool gains a wallet, credential-offer, DID-choice or delegated-binding entry. |

## 6. Decisions still to make

1. **Scope.** Decided on 2026-12-06: no account in the first build.
2. **First sign-in.** Default: password, a required one-time code and recovery codes; passkeys in release 2.
3. **Build or buy.** Default: our own Rust service. Compare Entra External ID's price and hosted pages before choosing.
4. **Outside sign-ins.** Default: Google, then Microsoft, after passkeys. ChatGPT waits on whether pneuma is open source. No Claude.
5. **Where the DID is born.** Default: the account service mints it, and vaults link by signed challenge. A device-minted DID would reach the server in a request, which the first rule forbids.

## Sources

Read on 2026-12-06 unless noted.

- Anthropic terms: https://code.claude.com/docs/en/legal-and-compliance
- Claude Platform OAuth: https://platform.claude.com/docs/en/manage-claude/oauth-apps/overview and its endpoints, linked-billing, set-up and test-and-publish pages (beta; beta header dated 2026-10-01).
- Sign in with ChatGPT: https://developers.openai.com/siwc/website (search summaries only).
- Google `sub`: https://developers.google.com/identity/openid-connect/openid-connect (search summaries only).
- Microsoft `oid` and `tid`: https://learn.microsoft.com/en-us/entra/identity-platform/id-token-claims-reference
- Entra External ID: https://learn.microsoft.com/en-us/entra/external-id/customers/concept-multifactor-authentication-customers (November 2026).
- NIST SP 800-63B-4: https://pages.nist.gov/800-63-4/sp800-63b.html (final, August 2025).
- OWASP Password Storage Cheat Sheet: https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
- MCP authorization and transports: https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization
- Passkeys in web views: https://github.com/tauri-apps/tauri/issues/7926, https://github.com/MicrosoftEdge/WebView2Feedback/issues/5663, https://developer.apple.com/documentation/authenticationservices/supporting-passkeys
- RFC 6238 (one-time codes) and RFC 8252 (OAuth for native apps).
- Crate versions: crates.io, checked 2026-12-06.
