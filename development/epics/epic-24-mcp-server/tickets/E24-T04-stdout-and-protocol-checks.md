# E24-T04 · Check stdout, refusals and protocol revisions

## Summary

**Role** engineer. **Target** the stdout canary, the refusal tests and the protocol-revision tests, run in CI. **Depends on** [E24-T02](E24-T02-read-tools.md) and [E24-T03](E24-T03-write-tools.md).

## Tasks

1. Add the canary: run every tool at the most verbose log level and fail if stdout holds anything but protocol messages.
2. Plant a write to stdout in a test build and check that the canary fails.
3. Check that a refusal from each tool is a tool result.
4. Run the read and write tests in every protocol revision from 2024-11-05 to 2026-07-28 that the library offers, and check that codes stay strings.
5. Add the canary and the revision tests to CI.

## Acceptance criteria

- [ ] RULE-24-02, RULE-24-03 and RULE-24-04. Canary, refusals and revisions checked.
- [ ] RULE-24-02. The planted write to stdout fails the canary.
- [ ] RULE-24-04. A revision in the range that the library does not offer is recorded with the reason.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-mcp
cargo mutants -p pneuma-mcp
```

Record the CI run on GitHub Actions in the Result. Then `HENCE_AGENT=engineer hence task complete stdout-and-protocol-checks development/epics/epic-24-mcp-server/epic-24-mcp-server.spl --agent engineer`.

## Notes

The MCP server row of [foundation 11](../../../../docs/foundation.md#11-deferred) sets the three checks. E22-T01 ran them on a probe ([E22-T01](../../epic-22-security-and-platform/tickets/E22-T01-mcp-library-check.md)).

MVP (a), a decision recalled in another client, runs on the real app in [E29-T02](../../epic-29-first-slice-acceptance/tickets/E29-T02-cross-client-checks.md).

## Result

Pending. Ticket verification not run.
