# Epic 36 · Passkeys and outside sign-ins

**Status** Outline. Starts after acceptance of [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md). Scope to refine before starting.

Add passkeys as release 2, then Google and Microsoft sign-in, and ChatGPT sign-in only if its conditions hold. Scope to refine before starting.

**Exit check** Passkeys and the Google and Microsoft sign-ins pass the account rules' tests and the kept OIDC checks.

**Entry** Accept [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md), and assert `epic-35-handoff-accepted` in this plan. E36-T01 is the root task inside it, and E36-T02 and E36-T03 follow in order. E36-T04 is a stretch task after E36-T99.

**Handoff** Provide passkeys, Google sign-in and Microsoft sign-in, each with the account rules' tests and the kept OIDC checks, and the ticket Results at the checked revision.

## Demo

Sign in with a passkey, then with Google, and show both map to one DID.

1. A synthetic test account enrols a passkey from its own fresh session, first as a second factor, then signs in with it without a password.
2. The same account adds Google sign-in from a signed-in session and a fresh sign-in, never by matching an email.
3. The link table shows the account row and Google's issuer and `sub` mapped to one DID.
4. Removing any kept OIDC check makes its test fail.

## Reuse from earlier work

| Earlier work | What Epic 36 reuses |
|---|---|
| [Epic 35](../epic-35-accounts-release-one/README.md) ([E35-T02](../epic-35-accounts-release-one/tickets/E35-T02-account-service.md) and [E35-T03](../epic-35-accounts-release-one/tickets/E35-T03-desktop-link-and-sessions.md)) | The account service, its link table and the desktop link, which each new method joins. |
| [E35-T04](../epic-35-accounts-release-one/tickets/E35-T04-account-rule-tests.md) | The ten rule tests, which each new method must also pass. |

## Planning artifacts

- [Contract](epic-36.contract.yaml)
- [Hence SPL plan](epic-36-passkeys-and-outside-sign-ins.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E36-T01 · Add passkeys](tickets/E36-T01-passkeys.md) | engineer | [E35-T99](../epic-35-accounts-release-one/tickets/E35-T99-finalise.md) | Outline |
| [E36-T02 · Add Google sign-in](tickets/E36-T02-google-sign-in.md) | engineer | [E36-T01](tickets/E36-T01-passkeys.md) | Outline |
| [E36-T03 · Add Microsoft sign-in](tickets/E36-T03-microsoft-sign-in.md) | engineer | [E36-T02](tickets/E36-T02-google-sign-in.md) | Outline |
| [E36-T99 · Finalise and hand off](tickets/E36-T99-finalise.md) | reviewer | [E36-T03](tickets/E36-T03-microsoft-sign-in.md) | Outline |

## Stretch

- [E36-T04 · Add ChatGPT sign-in](tickets/E36-T04-chatgpt-sign-in.md) runs after [E36-T99](tickets/E36-T99-finalise.md), once the owner selects it and a reviewer asserts `stretch-chatgpt-sign-in-selected`. It needs pneuma to be open source or admitted to the trial.
