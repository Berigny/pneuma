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

- [x] One command installs the trial for a project, for Claude Code or Codex, on macOS and Windows, and the hook and server commands it writes capture a scripted chat and recall it in a second session.
- [x] Installing twice leaves one set of entries. Uninstalling restores the project's settings and keeps the person's other hooks, servers and settings. Settings that cannot be read are refused and left untouched.
- [x] Uninstalling keeps the records unless asked, and erases nothing while a chat still holds the vault.
- [x] A project inside the repository, or the home folder itself, is refused.

## Verification

```sh
python3 -B -m unittest discover -s spikes/mcp-thin/tests -p 'test_*.py' -v
```

## Result

**Closed on 2026-12-24 at `71c65be`**, a later merge commit on main that holds this work. The ticket was built and merged on 2026-12-23 in pull request 59, at merge commit `f140d82`. The line below, "Not started.", was never updated then, and is left as it was. CI run [51524839614](https://github.com/Berigny/pneuma/actions/runs/51524839614), main's push run at `71c65be`, passed in every job that ran, the macOS job among them; the nightly timings job was skipped. Its `macos` and `windows` jobs each ran the setup's 24 Python tests. The record cites ten of them by name, each from both jobs' reports, in 22 citations: a scripted chat captured and recalled in a second session through the installed commands, for each client; one set of entries after a second install; the person's own entries kept, and Codex's settings back byte for byte; settings that cannot be read refused untouched; records kept by an uninstall and erased only when asked; nothing erased while a chat holds the vault; and the repository and the home folder refused. The files are pinned as they stood at `71c65be`, after [E24-T09](E24-T09-shared-memory.md) had added to the setup and its tests. Hence 0.7.0 recorded the completion in the plan.

Not verified. The tests hand the command a debug build, which the setup's own build step makes with its release setting off, so the command's build of the locked release never ran in CI. No live chat in either client ran in CI: every chat there is scripted and sent by the tests. The Codex chat the [trial's page](../../../../docs/spikes/mcp-thin.md#one-command-setup) reports from 2026-12-23 was seen by hand on a Mac and supports nothing here, and the page says Claude Code on Windows has not been tried in a live chat. The clients' own approvals, which the setup never answers, were not exercised.

Not started.

## Record

```record
trace = "ticket-walk/0"
subject = "task:trial-setup"
context = "epic-24"
goal = "One command sets up the thin trial for a project on a Mac or on Windows, and one removes it."
commit = "71c65bef9a25cae31cdba18a6c8545920a76285e"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "setup-connects"
says = "One command installs the trial for a project, for Claude Code or Codex, on macOS and Windows, and the hook and server commands it writes capture a scripted chat and recall it in a second session."
artifacts = [{ path = "spikes/mcp-thin/setup.py", sha256 = "6358639dd6719062cf527f9c026bc377547dc94e878405857be08dedb7cad181" }, { path = "spikes/mcp-thin/tests/test_setup.py", sha256 = "60d3e7e87c567c9c69e7258247b46a1ad3d309ce569018cc55c8d808e6b4c875" }, { path = "docs/spikes/mcp-thin.md", section = "One-command setup", sha256 = "65c1d023d66e5d35938d6f7e69de2b5f60640e0b819c6e764c6453d3b9d45665" }]
captured = [
  { run = "51524839614", job = "macos", test = "test_setup.EndToEnd.test_claude_code_captures_and_recalls_through_the_installed_commands", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.EndToEnd.test_claude_code_captures_and_recalls_through_the_installed_commands", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.EndToEnd.test_codex_captures_and_recalls_through_the_installed_commands", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.EndToEnd.test_codex_captures_and_recalls_through_the_installed_commands", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" }
]

[[claim]]
id = "setup-restores"
says = "Installing twice leaves one set of entries, uninstalling restores the project's settings and keeps the person's other entries, and settings that cannot be read are refused untouched."
artifacts = [{ path = "spikes/mcp-thin/setup.py", sha256 = "6358639dd6719062cf527f9c026bc377547dc94e878405857be08dedb7cad181" }, { path = "spikes/mcp-thin/tests/test_setup.py", sha256 = "60d3e7e87c567c9c69e7258247b46a1ad3d309ce569018cc55c8d808e6b4c875" }]
captured = [
  { run = "51524839614", job = "macos", test = "test_setup.Settings.test_installing_twice_leaves_one_set_of_entries", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Settings.test_installing_twice_leaves_one_set_of_entries", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Settings.test_the_persons_own_entries_are_kept", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Settings.test_the_persons_own_entries_are_kept", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Settings.test_codex_settings_come_back_byte_for_byte", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Settings.test_codex_settings_come_back_byte_for_byte", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Settings.test_settings_that_cannot_be_read_are_refused_untouched", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Settings.test_settings_that_cannot_be_read_are_refused_untouched", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" }
]

[[claim]]
id = "setup-keeps-records"
says = "Uninstalling keeps the records unless asked, and erases nothing while a chat still holds the vault."
artifacts = [{ path = "spikes/mcp-thin/setup.py", sha256 = "6358639dd6719062cf527f9c026bc377547dc94e878405857be08dedb7cad181" }, { path = "spikes/mcp-thin/tests/test_setup.py", sha256 = "60d3e7e87c567c9c69e7258247b46a1ad3d309ce569018cc55c8d808e6b4c875" }]
captured = [
  { run = "51524839614", job = "macos", test = "test_setup.EndToEnd.test_claude_code_captures_and_recalls_through_the_installed_commands", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.EndToEnd.test_claude_code_captures_and_recalls_through_the_installed_commands", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Records.test_kept_records_can_be_erased_later", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Records.test_kept_records_can_be_erased_later", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Records.test_erasing_asks_first_and_takes_only_this_projects_records", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Records.test_erasing_asks_first_and_takes_only_this_projects_records", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.EndToEnd.test_records_a_chat_still_holds_are_not_erased", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.EndToEnd.test_records_a_chat_still_holds_are_not_erased", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" }
]

[[claim]]
id = "setup-refuses"
says = "A project inside the repository, or the home folder itself, is refused."
artifacts = [{ path = "spikes/mcp-thin/setup.py", sha256 = "6358639dd6719062cf527f9c026bc377547dc94e878405857be08dedb7cad181" }, { path = "spikes/mcp-thin/tests/test_setup.py", sha256 = "60d3e7e87c567c9c69e7258247b46a1ad3d309ce569018cc55c8d808e6b4c875" }]
captured = [
  { run = "51524839614", job = "macos", test = "test_setup.Refusals.test_the_repository_and_the_home_folder_are_refused", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Refusals.test_the_repository_and_the_home_folder_are_refused", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" }
]
```
