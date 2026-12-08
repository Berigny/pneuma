# E31-T01 · Add Codex, Cursor and Gemini CLI capture

## Summary

**Role** engineer. **Target** hook adapters for Codex CLI, Cursor and Gemini CLI, each delivering to the one ingester. **Depends on** [E29-T99](../../epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md); inside this plan it is a root task (`no-deps-more-client-hooks`).

## Tasks

1. Refine the scope with the owner: which clients come first.
2. For each client, confirm its hook events on a scripted synthetic chat in a throwaway project, and record the client's version.
3. Add the adapter: Stop or response hooks by turn or generation id, with the transcript as witness where the client keeps one.
4. Give each client its own taint signals and its own tests.
5. Check that each client's hooks add no model output.

## Acceptance criteria

- [ ] RULE-31-01 and RULE-31-02. Each client's hooks deliver captures through the ingester, with its own tests on scripted synthetic chats.
- [ ] RULE-31-02. Each client has its own taint signals, and a case shows that a tainted turn stays tainted.
- [ ] A client whose hook events are not confirmed ships no adapter.

## Verification

Record the revision, each check run and its evidence in the Result.

Then, on the owner's Mac, from the repository root:

```sh
HENCE_AGENT=engineer hence task complete more-client-hooks development/epics/epic-31-more-clients-and-imports/epic-31-more-clients-and-imports.spl --agent engineer
```

## Notes

[Design 6, copy per client](../../../../docs/design.md#copy-per-client): Claude Code is documented, Codex confirmed in source, others unconfirmed.

Each adapter follows the plugin of [E26-T01](../../epic-26-capture-paths/tickets/E26-T01-claude-code-plugin.md), first tested on real clients in [E19-T01](../../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md), and the spool of [E23-T02](../../epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md).

Chats are scripted and synthetic, as [AGENTS.md](../../../../AGENTS.md#data) requires.

## Result

Pending. Scope to refine before starting.
