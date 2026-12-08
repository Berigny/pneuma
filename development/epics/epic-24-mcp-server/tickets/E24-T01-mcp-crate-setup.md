# E24-T01 · Add the MCP server crate

## Summary

**Role** engineer. **Target** a server crate in the workspace (proposed: `pneuma-mcp`), started by the app over stdio. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E22-T99](../../epic-22-security-and-platform/tickets/E22-T99-finalise.md); inside this plan it is a root task (`no-deps-mcp-crate-setup`).

## Tasks

1. Add the server crate with `rmcp` 3.12.1 (`default-features = false`; server, macros and transport-io), `tokio` 1.54.1 or later and `schemars` 1.2.3, as E22-T01 probed them.
2. Add the crate to the dependency rules the `deps` guard checks, so it may call the foundation's libraries and nothing writes the vault but the ingester.
3. Run the server over stdio with no login, started by the app binary.
4. Deny `print_stdout`, and send every log line to stderr or a file.
5. Open no local port.

## Acceptance criteria

- [ ] RULE-24-01. Stdio with no login.
- [ ] RULE-24-01. No local port is opened.
- [ ] The msrv and deny jobs pass with the three dependencies, and `chrono` is not in the tree.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo +1.89.0 check --workspace --all-targets --locked
cargo +1.89.0 deny --locked check
! cargo tree --locked -i chrono
cargo run --locked -p pneuma-scan -- deps
cargo test --locked -p pneuma-mcp
```

Record the CI run on GitHub Actions in the Result. Then `HENCE_AGENT=engineer hence task complete mcp-crate-setup development/epics/epic-24-mcp-server/epic-24-mcp-server.spl --agent engineer`.

## Notes

The MCP server row of [foundation 11](../../../../docs/foundation.md#11-deferred), and [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account): stdio with no login, as the MCP specification advises for that transport.

The library and features follow [E22-T01](../../epic-22-security-and-platform/tickets/E22-T01-mcp-library-check.md). The crate name is this plan's proposal.

If a later change opens a local port, it must check `Origin`, bind 127.0.0.1 and require a per-launch secret (RULE-24-01).

## Result

Pending. Ticket verification not run.
