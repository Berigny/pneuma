# E24-T08 · One command to set up the trial on a Mac or on Windows

## Summary

**Role** engineer. **Target** `spikes/mcp-thin/setup.py`, one command that builds the [thin MCP trial](../../../../docs/spikes/mcp-thin.md), connects it to one project for Claude Code or Codex, checks itself and uninstalls. **Depends on** [E24-T06](E24-T06-code-tab-hooks.md).

**Origin** On 2026-12-23 the owner asked for a one-command Mac setup that builds the trial, connects it to a project they choose and can uninstall itself, "and one for Windows too I can test with Codex". It is for the owner's own demos. It is not a download for other people, which is [Epic 51](../../epic-51-first-users-sooner/README.md)'s and [Epic 23](../../epic-23-app-and-ingester/README.md)'s.

This ticket extends E24-T06 independently of the production server, as [E24-T07](E24-T07-desktop-memory.md) does. It changes no crate, no record format and no server code.

## Tasks

1. Build the server from the locked release and keep it outside the repository, in a folder of the person's own.
2. Give each project and client its own vault, and write only the trial's own entries into the project's hook and server settings.
3. Uninstall those entries, leaving everything else in the files as it was. Keep the records unless the person asks for them to be erased.
4. Run a scripted chat through the installed build in a throwaway vault at the end of each install, and stop with the reason if it fails.
5. Run the same tests on macOS and on Windows in CI, with the hook commands run as each client runs them.

## Acceptance criteria

- [ ] One command installs the trial for a project, for Claude Code or Codex, on macOS and Windows, and the hook and server commands it writes capture a scripted chat and recall it in a second session.
- [ ] Installing twice leaves one set of entries. Uninstalling restores the project's settings and keeps the person's other hooks, servers and settings. Settings that cannot be read are refused and left untouched.
- [ ] Uninstalling keeps the records unless asked, and erases nothing while a chat still holds the vault.
- [ ] A project inside the repository, or the home folder itself, is refused.

## Verification

```sh
python3 -B -m unittest discover -s spikes/mcp-thin/tests -p 'test_*.py' -v
```

## Result

Not started.

## Record

```record
trace = "ticket-walk/0"
subject = "task:trial-setup"
context = "epic-24"
goal = "One command sets up the thin trial for a project on a Mac or on Windows, and one removes it."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "setup-connects"
says = "One command installs the trial for a project, for Claude Code or Codex, on macOS and Windows, and the hook and server commands it writes capture a scripted chat and recall it in a second session."
artifacts = [{ path = "spikes/mcp-thin/setup.py" }, { path = "spikes/mcp-thin/tests/test_setup.py" }, { path = "docs/spikes/mcp-thin.md", section = "One-command setup" }]

[[claim]]
id = "setup-restores"
says = "Installing twice leaves one set of entries, uninstalling restores the project's settings and keeps the person's other entries, and settings that cannot be read are refused untouched."
artifacts = [{ path = "spikes/mcp-thin/setup.py" }, { path = "spikes/mcp-thin/tests/test_setup.py" }]

[[claim]]
id = "setup-keeps-records"
says = "Uninstalling keeps the records unless asked, and erases nothing while a chat still holds the vault."
artifacts = [{ path = "spikes/mcp-thin/setup.py" }, { path = "spikes/mcp-thin/tests/test_setup.py" }]

[[claim]]
id = "setup-refuses"
says = "A project inside the repository, or the home folder itself, is refused."
artifacts = [{ path = "spikes/mcp-thin/setup.py" }, { path = "spikes/mcp-thin/tests/test_setup.py" }]
```
