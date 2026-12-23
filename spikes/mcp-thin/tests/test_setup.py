"""Tests of the trial's one-command setup (E24-T08), on macOS and Windows.

    python3 -B -m unittest discover -s spikes/mcp-thin/tests -p 'test_*.py' -v

Every folder is a throwaway one and every chat is scripted. The end-to-end
tests use the debug build, which setUpModule makes.
"""

import contextlib
import importlib.util
import io
import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SPIKE = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("trial_setup", SPIKE / "setup.py")
setup = importlib.util.module_from_spec(spec)
spec.loader.exec_module(setup)

BUILT = None


def setUpModule():
    global BUILT
    BUILT = setup.build(release=False)


def quiet(*argv, stdin=None):
    """main's exit code, and what it printed."""
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        with mock.patch.object(sys, "stdin", stdin or io.StringIO()):
            code = setup.main([str(a) for a in argv])
    return code, out.getvalue(), err.getvalue()


def tree(folder):
    """Every file under a folder with its bytes, and every folder."""
    folder = Path(folder)
    return {
        p.relative_to(folder).as_posix(): p.read_bytes() if p.is_file() else None
        for p in sorted(folder.rglob("*"))
    }


class Case(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="pneuma setup test ")
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name).resolve()
        # Both names hold a space, as Application Support does.
        self.home = self.tmp / "private folder"
        self.project = self.tmp / "my project"

    def install(self, client="claude-code", check=False, project=None):
        """Install, with the scripted chat left out unless check is set."""
        patch = contextlib.nullcontext() if check else mock.patch.object(setup, "self_check")
        with patch:
            return quiet("--home", self.home, "install", project or self.project,
                         "--client", client, "--binary", BUILT)

    def uninstall(self, *more, stdin=None):
        return quiet("--home", self.home, "uninstall", self.project, *more, stdin=stdin)

    def put(self, name, text):
        path = self.project / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode())
        return path

    def value(self, name):
        return json.loads((self.project / name).read_text(encoding="utf-8"))

    def records(self, client="claude-code"):
        return setup.folder_of(self.home, self.project, client)

    def written(self, client):
        """The hook and server commands the project's own files hold."""
        _, hooks, server = setup.CLIENTS[client]
        found = [h["command"] for e in setup.EVENTS for g in self.value(hooks)["hooks"][e] for h in g["hooks"]]
        self.assertEqual(len(found), 3)
        self.assertEqual(len(set(found)), 1)
        if client == "codex":
            text = (self.project / server).read_text(encoding="utf-8")
            setup.check_toml(text, server)
            row = dict(line.split(" = ", 1) for line in text.splitlines() if " = " in line)
            return found[0], [json.loads(row["command"]), *json.loads(row["args"])]
        entry = self.value(server)["mcpServers"]["pneuma"]
        return found[0], [entry["command"], *entry["args"]]


class EndToEnd(Case):
    def works(self, client):
        code, out, err = self.install(client, check=True)
        self.assertEqual(code, 0, err)
        self.assertIn("captured, recalled in a second session and checked", out)
        # The scripted chat ran in a throwaway vault, not in this one.
        self.assertFalse((self.records(client) / "vault").exists())
        setup.exercise(client, *self.written(client))
        self.assertTrue((self.records(client) / "vault" / "store" / "log.db").is_file())
        # The records outlast an uninstall, and a second install finds them.
        kept = self.records(client) / "vault" / "store" / "log.db"
        self.assertEqual(self.uninstall()[0], 0)
        self.assertTrue(kept.is_file())
        self.assertEqual(self.install(client)[0], 0)
        with setup.Session(self.written(client)[1]) as session:
            self.assertEqual(len(session.call("recall", query="inspection Tuesday")["hits"]), 1)

    def test_claude_code_captures_and_recalls_through_the_installed_commands(self):
        self.works("claude-code")

    def test_codex_captures_and_recalls_through_the_installed_commands(self):
        self.works("codex")

    def test_records_a_chat_still_holds_are_not_erased(self):
        self.assertEqual(self.install()[0], 0)
        command, argv = self.written("claude-code")
        setup.exercise("claude-code", command, argv)
        project = tree(self.project)
        with setup.Session(argv) as session:
            session.call("verify")
            code, _, err = self.uninstall("--erase-records", "--yes")
            self.assertEqual(code, 1)
            self.assertIn("A chat still holds these records", err)
            self.assertEqual(tree(self.project), project)
            self.assertTrue(session.call("verify")["report"]["passed"])
        code, out, err = self.uninstall("--erase-records", "--yes")
        self.assertEqual(code, 0, err)
        self.assertFalse(self.home.exists())
        self.assertEqual(tree(self.project), {})

    def test_a_build_that_fails_its_scripted_chat_leaves_the_project_alone(self):
        self.put("notes.txt", "mine")
        before = tree(self.project)
        with mock.patch.object(setup, "exercise", side_effect=setup.Refused("planted")):
            code, _, err = self.install(check=True)
        self.assertEqual((code, err), (1, "setup: planted\n"))
        self.assertEqual(tree(self.project), before)
        self.assertEqual(setup.states(self.home), [])


class Settings(Case):
    HOOKS = {
        "permissions": {"allow": ["Bash(ls)"]},
        "hooks": {
            "Stop": [{"hooks": [{"type": "command", "command": "echo mine"}]}],
            "PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "echo é"}]}],
        },
    }
    SERVERS = {"mcpServers": {"other": {"command": "other", "args": []}}, "note": 1}
    TOML = 'model = "mine"\n\n[mcp_servers.other]\ncommand = "other"'

    def test_a_new_project_gets_the_entries_and_loses_every_one(self):
        for client in setup.CLIENTS:
            with self.subTest(client=client):
                self.assertEqual(self.install(client)[0], 0)
                self.assertEqual(
                    {n for n, b in tree(self.project).items() if b is not None},
                    {f.as_posix() for f in setup.CLIENTS[client][1:]},
                )
                self.assertEqual(self.uninstall()[0], 0)
                self.assertEqual(tree(self.project), {})

    def test_installing_twice_leaves_one_set_of_entries(self):
        for client in setup.CLIENTS:
            with self.subTest(client=client):
                self.assertEqual(self.install(client)[0], 0)
                once = tree(self.project)
                self.assertEqual(self.install(client)[0], 0)
                self.assertEqual(tree(self.project), once)
                self.assertEqual(self.uninstall()[0], 0)
                self.assertEqual(tree(self.project), {})

    def test_the_persons_own_entries_are_kept(self):
        self.put(".claude/settings.local.json", json.dumps(self.HOOKS))
        self.put(".mcp.json", json.dumps(self.SERVERS))
        self.assertEqual(self.install()[0], 0)
        now = self.value(".claude/settings.local.json")
        self.assertEqual(now["permissions"], self.HOOKS["permissions"])
        self.assertEqual(now["hooks"]["Stop"][0], self.HOOKS["hooks"]["Stop"][0])
        self.assertEqual(now["hooks"]["PreToolUse"], self.HOOKS["hooks"]["PreToolUse"])
        self.assertEqual(set(self.value(".mcp.json")["mcpServers"]), {"other", "pneuma"})
        # An edit made while the trial was set up is kept as well.
        now["model"] = "later"
        self.put(".claude/settings.local.json", json.dumps(now))
        self.assertEqual(self.uninstall()[0], 0)
        self.assertEqual(self.value(".claude/settings.local.json"), dict(self.HOOKS, model="later"))
        self.assertEqual(self.value(".mcp.json"), self.SERVERS)

    def test_codex_settings_come_back_byte_for_byte(self):
        self.put(".codex/hooks.json", json.dumps({"hooks": self.HOOKS["hooks"]}))
        for text in (self.TOML + "\n", self.TOML.replace("\n", "\r\n") + "\r\n", "# é\n"):
            with self.subTest(text=text):
                path = self.put(".codex/config.toml", text)
                self.assertEqual(self.install("codex")[0], 0)
                self.assertTrue(path.read_bytes().startswith(text.encode()))
                self.assertEqual(self.uninstall()[0], 0)
                self.assertEqual(path.read_bytes(), text.encode())
                self.assertEqual(self.value(".codex/hooks.json"), {"hooks": self.HOOKS["hooks"]})

    def test_empty_settings_the_person_had_are_not_removed(self):
        self.put(".mcp.json", "{}\n")
        self.put(".claude/keep.txt", "mine")
        before = tree(self.project)
        self.assertEqual(self.install()[0], 0)
        self.assertEqual(self.uninstall()[0], 0)
        self.assertEqual(tree(self.project), before)

    def test_settings_that_cannot_be_read_are_refused_untouched(self):
        cases = [
            ("claude-code", ".claude/settings.local.json", "{ // a comment\n}"),
            ("claude-code", ".claude/settings.local.json", "[]"),
            ("claude-code", ".claude/settings.local.json", '{"hooks": []}'),
            ("claude-code", ".mcp.json", '{"mcpServers": []}'),
            ("claude-code", ".mcp.json", '{"mcpServers": {"pneuma": {"command": "/by/hand"}}}'),
            ("claude-code", ".claude/settings.local.json", json.dumps({"hooks": {"Stop": [
                {"hooks": [{"type": "command", "command": "/by/hand/pneuma-mcp-thin hook --vault /v"}]}]}})),
            ("codex", ".codex/hooks.json", "nonsense"),
            ("codex", ".codex/config.toml", '[mcp_servers.pneuma]\ncommand = "/by/hand"\n'),
            ("codex", ".codex/config.toml", setup.START + "\n"),
        ]
        if sys.version_info >= (3, 11):
            cases.append(("codex", ".codex/config.toml", "mcp_servers = {}\n"))
        for client, name, text in cases:
            with self.subTest(name=name, text=text):
                path = self.put(name, text)
                before = tree(self.project)
                with mock.patch.object(setup, "build", side_effect=AssertionError("built")):
                    code, _, err = self.install(client)
                self.assertEqual(code, 1)
                self.assertTrue(err.startswith("setup: "), err)
                self.assertEqual(tree(self.project), before)
                path.unlink()

    def test_two_clients_in_one_project_come_off_apart(self):
        self.assertEqual(self.install("claude-code")[0], 0)
        self.assertEqual(self.install("codex")[0], 0)
        self.assertNotEqual(self.records("codex"), self.records("claude-code"))
        self.assertEqual(self.uninstall("--client", "codex")[0], 0)
        self.assertFalse((self.project / ".codex").exists())
        self.assertEqual(len(self.written("claude-code")[1]), 5)
        self.assertEqual(self.uninstall()[0], 0)
        self.assertEqual(tree(self.project), {})


class Records(Case):
    def test_erasing_asks_first_and_takes_only_this_projects_records(self):
        other = self.tmp / "other"
        self.assertEqual(self.install()[0], 0)
        self.assertEqual(self.install(project=other)[0], 0)
        (self.records() / "vault").mkdir()

        class Typed(io.StringIO):
            def isatty(self):
                return True

        for stdin in (None, Typed("yes\n"), io.StringIO("erase\n")):
            code, _, err = self.uninstall("--erase-records", stdin=stdin)
            self.assertEqual((code, err), (1, "setup: Nothing was changed.\n"))
            self.assertTrue((self.records() / "vault").is_dir())
            self.assertTrue((self.project / ".mcp.json").is_file())
        self.assertEqual(self.uninstall("--erase-records", stdin=Typed("erase\n"))[0], 0)
        self.assertFalse(self.records().exists())
        self.assertTrue(setup.folder_of(self.home, other, "claude-code").is_dir())
        self.assertTrue((other / ".mcp.json").is_file())

    def test_kept_records_can_be_erased_later(self):
        self.assertEqual(self.install()[0], 0)
        self.assertEqual(self.uninstall()[0], 0)
        self.assertIn("not connected, records kept", quiet("--home", self.home, "status")[1])
        self.assertEqual(self.uninstall()[0], 1)
        self.assertEqual(self.uninstall("--erase-records", "--yes")[0], 0)
        self.assertFalse(self.home.exists())
        self.assertIn("not set up for any project", quiet("--home", self.home, "status")[1])

    def test_a_folder_this_setup_did_not_make_is_never_erased(self):
        folder = self.home / "projects" / "stranger"
        folder.mkdir(parents=True)
        for wrong in (folder, self.project, self.home):
            with self.assertRaises(setup.Refused):
                setup.erase(self.home, wrong)
        self.assertTrue(folder.is_dir())

    def test_a_deleted_project_can_still_be_uninstalled(self):
        self.assertEqual(self.install()[0], 0)
        for name, data in tree(self.project).items():
            if data is not None:
                (self.project / name).unlink()
        (self.project / ".claude").rmdir()
        self.project.rmdir()
        self.assertEqual(self.uninstall()[0], 0)
        self.assertFalse(self.project.exists())

    def test_the_private_folder_is_the_persons_alone(self):
        self.assertEqual(self.install()[0], 0)
        if setup.WINDOWS:
            acl = subprocess.run(["icacls", str(self.home)], capture_output=True, text=True, check=True).stdout
            self.assertEqual(acl.count(":("), 1, acl)
        else:
            self.assertEqual(stat.S_IMODE(os.stat(self.home).st_mode), 0o700)
        self.assertTrue((self.home / "bin" / "NOTICE").is_file())


class Refusals(Case):
    def test_the_repository_and_the_home_folder_are_refused(self):
        # Stand-ins for both, so a guard that broke would write only here.
        person = self.tmp / "people" / "person"
        checkout = self.tmp / "checkout"
        (checkout / "spikes" / "mcp-thin").mkdir(parents=True)
        (checkout / "spikes" / "mcp-thin" / "Cargo.toml").touch()
        person.mkdir(parents=True)
        before = tree(self.tmp)
        with mock.patch.object(setup.Path, "home", return_value=person):
            for project in (checkout, checkout / "new", person, person.parent):
                with self.subTest(project=project):
                    code, _, err = self.install(project=project)
                    self.assertEqual(code, 1)
                    self.assertRegex(err, "pneuma repository|home folder")
                    self.assertEqual(tree(self.tmp), before)
        # The checkout these tests run from is one.
        self.assertTrue(setup.in_repository(SPIKE / "new"))
        code, _, err = quiet("--home", checkout / "private", "install", self.project, "--binary", BUILT)
        self.assertEqual(code, 1)
        self.assertIn("pneuma repository", err)
        self.assertFalse(self.project.exists())

    def test_a_project_never_set_up_is_said_to_be_so(self):
        code, _, err = self.uninstall()
        self.assertEqual(code, 1)
        self.assertIn("not set up", err)

    def test_without_rust_the_reason_is_plain(self):
        with mock.patch.object(setup.shutil, "which", return_value=None):
            with mock.patch.object(setup.Path, "home", return_value=self.tmp):
                with self.assertRaisesRegex(setup.Refused, "rustup.rs"):
                    setup.build()


if __name__ == "__main__":
    unittest.main()
