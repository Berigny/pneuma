# E35-T01 · Compare building and buying the account service

## Summary

**Role** engineer. **Target** a comparison of an own Rust service with a managed identity service, put to the owner. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-build-or-buy`).

## Tasks

1. Record which hosted part comes first, and where sharing and remote MCP go, as the owner decides.
2. Compare an own Rust service with a managed identity service (auth.md section 3) on price, limits and hosted pages.
3. Check, for each option, how every account rule of AGENTS.md would be held and tested.
4. Put the comparison and the first sign-in, auth.md section 6 items 2 and 3, to the owner, and record the choice in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-35-01. An own Rust service is compared with a managed identity service on price, limits and hosted pages, and the comparison is put to the owner.
- [ ] RULE-35-01. The comparison shows how each option holds and tests every account rule.
- [ ] The owner's choice is recorded, so a reviewer can assert `account-service-approved`.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete build-or-buy development/epics/epic-35-accounts-release-one/epic-35-accounts-release-one.spl --agent engineer
```

## Notes

[auth.md, section 3](../../../../docs/auth.md#3-the-account-service-when-it-comes) and [section 6](../../../../docs/auth.md#6-decisions-still-to-make). The own service is estimated at 2,350 to 3,800 lines before tests.

[decisions.md, 2026-12-06](../../../../docs/decisions.md#2026-12-06) names sync, sharing and remote MCP as the hosted parts that bring sign-in.

## Result

Pending. Scope to refine before starting.
