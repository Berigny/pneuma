# E22-T01 · Check the Rust MCP library and protocol revisions

## Summary

**Role** engineer. **Target** `spikes/mcp-probe/`, a probe server outside the workspace, with its own lock file and tests that drive it over stdio. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-mcp-library-check`).

## Tasks

1. Write a probe server with `rmcp` 3.12.1 (`default-features = false`, with server, macros and transport-io), `tokio` 1.54.1 or later and `schemars` 1.2.3.
2. Run CI's msrv and deny commands against the probe's manifest with the repository's `deny.toml`, and check that `chrono` is not in its tree.
3. Add a tool that returns the 194-bit code from `spikes/vectors/round-trip.json`, and a tool that always refuses.
4. Write tests that drive the probe over stdio in each protocol revision from 2024-11-05 to 2026-07-28 that the library offers, at the most verbose log level.
5. Check that stdout holds only protocol messages, that the refusal comes back as a tool result, and that the code arrives as a decimal string equal to the vector's.

## Acceptance criteria

- [ ] RULE-22-01 and RULE-22-02. The probe passes in every revision.
- [ ] RULE-22-01. The msrv and deny commands pass on the probe, and `chrono` is not in its tree.
- [ ] RULE-22-02. Stdout holds only protocol messages at the most verbose log level.
- [ ] RULE-22-02. In each revision the refusal is a tool result and the code is a decimal string.

## Verification

On the owner's Mac, from the repository root:

```sh
M=spikes/mcp-probe/Cargo.toml
cargo +1.89.0 check --manifest-path "$M" --all-targets --locked
cargo +1.89.0 deny --manifest-path "$M" --locked check --config deny.toml
! cargo tree --manifest-path "$M" --locked -i chrono
cargo test --manifest-path "$M" --locked
```

Record the revisions the tests covered, by date, and the library's version. A revision in the range that the library does not offer is recorded as not run, with the reason. Then `HENCE_AGENT=engineer hence task complete mcp-library-check development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

The MCP server row of [foundation 11](../../../../docs/foundation.md#11-deferred) sets the library, its features and the three checks. "Codes and walks" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes) asks the 194-bit code to round-trip as a decimal string through MCP.

The vector is described in [the codes-and-walks spike](../../../../docs/spikes/codes-and-walks.md). [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account): the server runs over stdio with no login.

The probe stays outside the workspace, as `spikes/similarity/` does for F6.4. Its folder name is this plan's choice. The server that ships is [E24-T01](../../epic-24-mcp-server/tickets/E24-T01-mcp-crate-setup.md)'s.

## Result

Pending. Ticket verification not run.
