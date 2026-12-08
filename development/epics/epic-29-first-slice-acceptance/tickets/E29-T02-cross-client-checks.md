# E29-T02 · Check recall across real clients and hook output

## Summary

**Role** engineer. **Target** a scripted synthetic Claude Code session and a Claude Desktop chat on the owner's Mac, with the plugin and the MCP server of the app's build. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md), [E24-T99](../../epic-24-mcp-server/tickets/E24-T99-finalise.md), [E25-T99](../../epic-25-keys-and-signing/tickets/E25-T99-finalise.md), [E26-T99](../../epic-26-capture-paths/tickets/E26-T99-finalise.md), [E27-T99](../../epic-27-viewer/tickets/E27-T99-finalise.md) and [E28-T99](../../epic-28-similarity-runtime/tickets/E28-T99-finalise.md); inside this plan it is a root task (`no-deps-cross-client-checks`).

## Tasks

1. Make a throwaway project, opt it in, and run a scripted synthetic Claude Code session that records a decision.
2. In Claude Desktop, call recall through the app's MCP server, and check that the decision comes back as a verified hit.
3. Check, for every hook event the plugin uses, that the hook adds nothing to the model's context or output.
4. Record the client versions, the macOS version, the record id of the decision and each result.

## Acceptance criteria

- [ ] RULE-29-02. Only scripted synthetic chats in throwaway projects are used, and nothing from them is committed.
- [ ] RULE-29-01. MVP (a): a decision captured in Claude Code is recalled verified in Claude Desktop, and the result is recorded.
- [ ] RULE-29-01. MVP (h): hooks add no model output, and the result is recorded.

## Verification

Record the Claude Code and Claude Desktop versions, the macOS version, the app's revision, the record id of the decision and the `why` recall gave for it.

On the owner's Mac, from the repository root, once the results are recorded:

```sh
HENCE_AGENT=engineer hence task complete cross-client-checks development/epics/epic-29-first-slice-acceptance/epic-29-first-slice-acceptance.spl --agent engineer
```

## Notes

MVP (a) and (h) in [design 10](../../../../docs/design.md#mvp-checks). [Foundation 8.2](../../../../docs/foundation.md#82-mvp-checks) shows (a) only with two synthetic clients in [E15-T03](../../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md), and defers (h) because it needs a client.

The hooks are those of the Claude Code plugin in [E26-T01](../../epic-26-capture-paths/tickets/E26-T01-claude-code-plugin.md), first tested on real clients in [E19-T01](../../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md).

Chats are scripted and synthetic, as [AGENTS.md](../../../../AGENTS.md#data) requires.

## Result

Pending. Ticket verification not run.
