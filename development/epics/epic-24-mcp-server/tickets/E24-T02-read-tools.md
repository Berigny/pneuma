# E24-T02 · Serve the read tools

## Summary

**Role** engineer. **Target** `recall`, `get`, the brief, `lineage`, `history`, `places`, `session` and `verify` as tools in the server crate. **Depends on** [E24-T01](E24-T01-mcp-crate-setup.md).

## Tasks

1. Serve each read tool by calling its library call, and pass the result through unchanged.
2. Write each tool's schema with `schemars`, with every code typed as a string.
3. Return refusals as tool results with their `why_not` codes.
4. Test each tool over stdio on a synthetic vault, against its library call's result.
5. Test the 194-bit code of `spikes/vectors/round-trip.json` through the server.

## Acceptance criteria

- [ ] RULE-24-04 and RULE-24-05. Library calls only, codes as strings.
- [ ] RULE-24-05. Each tool's result equals its library call's result for the same input.
- [ ] RULE-24-04. The 194-bit code round-trips as a decimal string.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo test --locked -p pneuma-mcp
cargo mutants -p pneuma-mcp
```

Then `HENCE_AGENT=engineer hence task complete read-tools development/epics/epic-24-mcp-server/epic-24-mcp-server.spl --agent engineer`.

## Notes

[Recall](../../../../docs/design.md#7-recall) in design 7 sets the query and the tools. The library calls are F9's and F10.3's ([E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md) to [E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md), [E16-T03](../../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md)).

"Codes and walks" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes): the 194-bit code round-trips as a decimal string through MCP.

## Result

Pending. Ticket verification not run.
