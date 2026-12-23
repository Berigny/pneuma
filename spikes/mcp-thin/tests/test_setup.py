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
import shutil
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
        # A sync that a hook started may still run as the test ends.
        self.tmp = Path(tempfile.mkdtemp(prefix="pneuma setup test ")).resolve()
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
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


class Shared(Case):
    """One memory for several projects, clients and devices (E24-T09)."""

    def setUp(self):
        super().setUp()
        self.other = self.tmp / "other project"
        self.memory = self.home / "memories" / "main"

    def add(self, project, client, *more, home=None):
        with mock.patch.object(setup, "self_check"):
            return quiet("--home", home or self.home, "install", project, "--client", client,
                         "--binary", BUILT, *more)

    def argv(self, project, client):
        with mock.patch.object(self, "project", project):
            return self.written(client)

    def say(self, project, client, text):
        """A scripted chat left open at its reply, through a real shell."""
        command, _ = self.argv(project, client)
        for payload in setup.script(client, self.tmp, text)[:2]:
            setup.run_hook(command, payload)

    def recall(self, project, client, query):
        with setup.Session(self.argv(project, client)[1]) as session:
            return self.texts(session, query)

    def texts(self, session, query):
        hits = session.call("recall", query=query)["hits"]
        return [session.call("get", record=h["record"])["parts"][0]["text"] for h in hits]

    def origin(self):
        repo = self.tmp / "a private repository"
        subprocess.run(["git", "init", "-q", "--bare", str(repo)], check=True)
        return repo

    def test_projects_and_clients_share_one_memory_while_their_chats_are_open(self):
        with mock.patch.object(setup, "build", return_value=BUILT):
            code, out, err = quiet("--home", self.home, "install", self.project, "--shared")
        self.assertEqual(code, 0, err)
        self.assertIn("The chat may stay open", out)
        self.assertIn(str(self.project), out.split("1. ")[1].splitlines()[0])
        self.assertEqual(self.add(self.other, "codex", "--shared")[0], 0)
        with setup.Session(self.argv(self.project, "claude-code")[1]) as first:
            first.call("verify")
            self.say(self.project, "claude-code", "The synthetic awning is purple.")
            with setup.Session(self.argv(self.other, "codex")[1]) as second:
                self.assertEqual(self.texts(second, "awning"), ["The synthetic awning is purple."])
                self.say(self.other, "codex", "The synthetic funnel is yellow.")
                self.assertEqual(self.texts(first, "funnel"), ["The synthetic funnel is yellow."])
                self.assertTrue(second.call("verify")["report"]["passed"])
        self.assertTrue((self.memory / "vault" / "store" / "log.db").is_file())

    def test_an_update_keeps_the_shared_memory_and_another_name_is_another_memory(self):
        self.assertEqual(self.add(self.project, "claude-code", "--shared")[0], 0)
        before = tree(self.project)
        self.assertEqual(self.add(self.project, "claude-code")[0], 0)
        self.assertEqual(tree(self.project), before)
        self.assertEqual(self.add(self.other, "claude-code", "--memory", "work")[0], 0)
        self.say(self.project, "claude-code", "The synthetic awning is purple.")
        self.assertEqual(self.recall(self.other, "claude-code", "awning"), [])
        self.assertEqual(len(self.recall(self.project, "claude-code", "awning")), 1)
        for name in ("../out", "", "A b", "x" * 33):
            code, _, _ = self.add(self.other, "claude-code", "--memory", name, "--shared")
            self.assertEqual(code, 1 if name else 0, name)

    def test_a_shared_memory_is_erased_only_when_no_other_project_uses_it(self):
        self.add(self.project, "claude-code", "--shared")
        self.add(self.other, "claude-code", "--shared")
        self.say(self.project, "claude-code", "The synthetic awning is purple.")
        self.recall(self.other, "claude-code", "awning")
        before = tree(self.tmp)
        code, _, err = self.uninstall("--erase-records", "--yes")
        self.assertEqual(code, 1)
        self.assertIn("other project", err)
        self.assertEqual(tree(self.tmp), before)
        self.assertEqual(self.uninstall()[0], 0)
        self.assertEqual(len(self.recall(self.other, "claude-code", "awning")), 1)
        self.assertEqual(quiet("--home", self.home, "uninstall", self.other, "--erase-records", "--yes")[0], 0)
        self.assertFalse(self.memory.exists())

    def test_two_devices_share_a_memory_through_git(self):
        repo, windows = self.origin(), self.tmp / "second device"
        code, out, err = self.add(self.project, "claude-code", "--git", repo)
        self.assertEqual(code, 0, err)
        first = setup.codes(self.memory / "vault")["this"]
        self.assertIn(f"--join {first}", out)
        keys = json.loads((self.memory / "vault.share" / "device").read_text(encoding="utf-8"))
        self.assertFalse([k for k in keys.values() if k in out])
        # With no code, or a wrong one, the second device is refused, and
        # its project is left.
        for more in (["--git", repo], ["--join", first], ["--git", repo, "--join", "0000-0000-0000"]):
            self.assertEqual(self.add(self.other, "codex", *more, home=windows)[0], 1, more)
        self.assertFalse(self.other.exists())
        code, out, err = self.add(self.other, "codex", "--git", repo, "--join", first, home=windows)
        self.assertEqual(code, 0, err)
        second = setup.codes(windows / "memories" / "main" / "vault")["this"]
        self.assertIn(f"setup.py approve {second}", out)
        self.assertEqual(quiet("--home", windows, "sync")[0], 1)
        self.assertIn(f"{second} (waiting)", quiet("--home", windows, "status")[1])
        self.assertEqual(quiet("--home", windows, "approve", second)[0], 1)
        self.assertEqual(quiet("--home", self.home, "approve", second.lower())[0], 0)
        self.assertEqual(quiet("--home", self.home, "devices")[0], 0)
        self.say(self.project, "claude-code", "The synthetic awning is purple.")
        for home in (self.home, windows):
            self.assertEqual(quiet("--home", home, "sync")[0], 0)
            self.assertIn("last sync finished", quiet("--home", home, "status")[1])
        self.assertEqual(self.recall(self.other, "codex", "awning"), ["The synthetic awning is purple."])
        self.assertIn(f"{second} (approved)", quiet("--home", windows, "status")[1])
        self.assertEqual(quiet("--home", windows, "remove", first)[0], 1)
        self.assertEqual(quiet("--home", self.home, "remove", second)[0], 0)
        self.assertEqual(quiet("--home", windows, "sync")[0], 1)
        self.assertIn(f"{second} (removed)", quiet("--home", windows, "status")[1])
        # Erasing one device's records says what is left, and takes git's
        # read-only files too.
        code, out, err = self.uninstall("--erase-records", "--yes")
        self.assertEqual(code, 0, err)
        self.assertIn("other devices still hold their copies", out)
        self.assertFalse(self.home.exists())
        self.assertEqual(len(self.recall(self.other, "codex", "awning")), 1)

    def test_this_projects_own_repository_is_refused(self):
        for a, b in (("https://github.com/x/y", "git@github.com:X/y.git"),
                     ("ssh://git@github.com/x/y.git", "https://token@github.com/x/y/")):
            self.assertTrue(setup.same_repository(a, b), (a, b))
        self.assertFalse(setup.same_repository("https://github.com/x/y", "https://github.com/x/y2"))
        code, _, err = self.add(self.project, "claude-code", "--git", setup.ROOT)
        self.assertEqual(code, 1)
        self.assertIn("pneuma's own repository", err)
        self.assertFalse(self.project.exists())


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
