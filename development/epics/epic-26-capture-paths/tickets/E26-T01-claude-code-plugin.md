# E26-T01 · Ship the Claude Code plugin

## Summary

**Role** engineer. **Target** a Claude Code plugin whose hooks deliver to the ingester, opted in per project. **Depends on** [E23-T99](../../epic-23-app-and-ingester/tickets/E23-T99-finalise.md) and [E19-T99](../../epic-19-client-tests/tickets/E19-T99-finalise.md); inside this plan it is a root task (`no-deps-claude-code-plugin`).

## Tasks

1. Build the plugin's hooks for the prompt, the displayed text, tool use, Stop's message and the model, as E19-T01 tested them.
2. Deliver each event to the ingester, or to the spool while it is down. Hooks opt in per project.
3. Pass per-client taint signals into the taint sources, and record the list in a rule version.
4. Make each hook print nothing on stdout and never block, so it adds nothing the model reads.
5. Run a scripted synthetic session end to end on the Mac, with a tool call, a rewind and an automated prompt.
6. If E19-T05 does not choose this path, record it in the Result as not shipped, citing the test's outcome, and complete the task with that Result.

## Acceptance criteria

- [ ] RULE-26-02 and RULE-26-04. No model output, taint signals passed.
- [ ] RULE-26-01. The plugin ships on E19-T01's recorded pass and the owner's choice at E19-T05.
- [ ] RULE-26-02. A test fails if any hook writes to stdout or blocks.
- [ ] RULE-26-04. A changed taint-signal list is a new rule version.

## Verification

On the owner's Mac, from the repository root:

```sh
claude --version
cargo test --locked -p pneuma-app
cargo test --locked -p pneuma-capture
```

Run the scripted session of E19-T01 with the plugin in place of the probe, and record each turn's grade and witness from the vault, by id. Then `HENCE_AGENT=engineer hence task complete claude-code-plugin development/epics/epic-26-capture-paths/epic-26-capture-paths.spl --agent engineer`.

## Notes

[Copy per client](../../../../docs/design.md#copy-per-client) in design 6 sets what the plugin delivers. MVP (h) and (l) are in [design 10](../../../../docs/design.md#mvp-checks).

Turn close, siblings and automated prompts are F8's ([E14-T01](../../epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md), [E14-T02](../../epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md)), and taint sources [E14-T03](../../epic-14-capture-and-verified-use/tickets/E14-T03-taint-sources.md)'s.

MVP (h) on the real app is run again in [E29-T02](../../epic-29-first-slice-acceptance/tickets/E29-T02-cross-client-checks.md).

## Result

Pending. Ticket verification not run.
