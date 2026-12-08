# Epic 35 · Accounts, release 1

**Status** Outline. Starts after acceptance of [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), once the owner chooses the first hosted part. Scope to refine before starting.

Build release 1 of the account service: passwords, one-time codes and recovery codes, a random DID, the desktop link and AGENTS.md's account rules as tests. Scope to refine before starting.

**Exit check** Release 1 of the account service passes every account rule's test, and a vault links to its DID by signed challenge.

**Entry** Accept [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md), and assert `epic-29-handoff-accepted` in this plan. E35-T01 is the root task inside it. E35-T02 also waits for `account-service-approved`, which a reviewer asserts once the owner's choice from E35-T01 is recorded.

**Handoff** Provide release 1 of the account service with a test for each of auth.md section 5's rules, the desktop link and vault linking by signed challenge, and the ticket Results at the checked revision to Epics 36 and 38. Continue with [Epic 36](../epic-36-passkeys-and-outside-sign-ins/README.md) and [Epic 38](../epic-38-sync-sharing-and-remote-mcp/README.md) after review.

## Demo

Sign in through the system browser and link a vault by signed challenge, then run the ten rule tests.

1. Against a test deployment with synthetic accounts, the desktop app opens sign-in in the system browser and gets its tokens by OAuth with PKCE and a loopback redirect.
2. The test account signs in with a password and a one-time code. Its DID was minted at random at sign-up.
3. The vault signs a server challenge with its keychain key and links to that DID.
4. The ten tests of auth.md section 5 run, and each fails when its rule is removed.

## Reuse from earlier work

| Earlier work | What Epic 35 reuses |
|---|---|
| [E25-T01](../epic-25-keys-and-signing/tickets/E25-T01-keychain-store.md) | The vault key in the macOS keychain, which signs the server challenge that links a vault to its DID. |
| [E29-T03](../epic-29-first-slice-acceptance/tickets/E29-T03-app-no-network.md) | The no-network check of the first build, which the desktop link must not weaken while no hosted part is in use. |

## Planning artifacts

- [Contract](epic-35.contract.yaml)
- [Hence SPL plan](epic-35-accounts-release-one.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E35-T01 · Compare building and buying the account service](tickets/E35-T01-build-or-buy.md) | engineer | [E29-T99](../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md) | Outline |
| [E35-T02 · Build release 1 of the account service](tickets/E35-T02-account-service.md) | engineer | [E35-T01](tickets/E35-T01-build-or-buy.md) | Outline |
| [E35-T03 · Link the desktop app and its vault](tickets/E35-T03-desktop-link-and-sessions.md) | engineer | [E35-T02](tickets/E35-T02-account-service.md) | Outline |
| [E35-T04 · Test every account rule](tickets/E35-T04-account-rule-tests.md) | engineer | [E35-T03](tickets/E35-T03-desktop-link-and-sessions.md) | Outline |
| [E35-T99 · Finalise and hand off](tickets/E35-T99-finalise.md) | reviewer | [E35-T04](tickets/E35-T04-account-rule-tests.md) | Outline |
