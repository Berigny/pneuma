#!/usr/bin/env python3
"""Set up the thin trial for one project, on a Mac or on Windows (E24-T08).

    python3 spikes/mcp-thin/setup.py install PROJECT [--client claude-code|codex]
    python3 spikes/mcp-thin/setup.py uninstall PROJECT [--client ...] [--erase-records]
    python3 spikes/mcp-thin/setup.py status

With --shared, a project uses a memory that others use too: every project
and client installed with it reads and writes one memory, and open chats take
turns with it. With --git URL that memory is shared with other devices too,
through a git repository that holds only sealed and signed entries (E24-T09):

    python3 spikes/mcp-thin/setup.py install PROJECT --git URL      the first device
    python3 spikes/mcp-thin/setup.py install PROJECT --git URL --join CODE    another
    python3 spikes/mcp-thin/setup.py approve CODE    on the first, to let it in
    python3 spikes/mcp-thin/setup.py devices | remove CODE | sync

install builds the server, copies it to a private folder outside the
repository, gives the project and client a vault of their own there, writes
the capture hooks and the server into the project's own settings, and runs a
scripted chat through the build in a throwaway vault. uninstall removes those
entries and keeps the records unless told to erase them.

Use it in a throwaway project with scripted or trial chats only
(docs/spikes/mcp-thin.md). Standard library only, Python 3.9 or later.
"""

import argparse
import hashlib
import json
import os
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import uuid
from pathlib import Path

SPIKE = Path(__file__).resolve().parent
ROOT = SPIKE.parents[1]
WINDOWS = os.name == "nt"
PROGRAM = "pneuma-mcp-thin"
SERVER = "pneuma"
EVENTS = ("UserPromptSubmit", "Stop", "SessionEnd")
# Each client: the server's name for it, and the files its project settings
# live in, the hooks' first and the server's second.
CLIENTS = {
    "claude-code": ("claude-code", Path(".claude/settings.local.json"), Path(".mcp.json")),
    "codex": ("codex-cli", Path(".codex/hooks.json"), Path(".codex/config.toml")),
}
START = "# pneuma trial: start (written by spikes/mcp-thin/setup.py)"
END = "# pneuma trial: end"
STATE = "project.json"
MEMORY = "memory.json"


class Refused(Exception):
    """A reason to stop, shown to the person as it is."""


# --- Where things live ------------------------------------------------------


def default_home():
    """The trial's private folder: the binary, and each project's vault."""
    if WINDOWS:
        base = os.environ.get("LOCALAPPDATA")
        if not base:
            raise Refused("LOCALAPPDATA is not set, so there is no private folder to use. Pass --home.")
        return Path(base) / "Pneuma" / "ProjectTrial"
    if sys.platform == "darwin":
        return Path.home() / "Library" / "Application Support" / "Pneuma" / "ProjectTrial"
    base = os.environ.get("XDG_DATA_HOME")
    return (Path(base) if base else Path.home() / ".local" / "share") / "pneuma" / "project-trial"


def in_repository(path):
    """Whether a path lies in a checkout of this repository, any one."""
    return any((p / "spikes" / "mcp-thin" / "Cargo.toml").is_file() for p in (path, *path.parents))


def check_project(path):
    """The project's folder, resolved, or a refusal."""
    project = Path(path).expanduser().resolve()
    if project.exists() and not project.is_dir():
        raise Refused(f"{project} is not a folder.")
    if in_repository(project):
        raise Refused("The project lies in the pneuma repository. Choose a throwaway folder outside it.")
    home = Path.home().resolve()
    if project == home or project in home.parents:
        raise Refused("That would capture every chat under your home folder. Choose a throwaway project folder.")
    return project


def folder_of(home, project, client):
    """The private folder of one project and client."""
    key = os.path.normcase(str(project)) + "\0" + client
    name = re.sub(r"[^A-Za-z0-9]+", "-", project.name).strip("-")[:32] or "project"
    return home / "projects" / f"{name}-{client}-{hashlib.sha256(key.encode()).hexdigest()[:12]}"


def memory_of(home, name):
    """The private folder of a memory that projects share."""
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,31}", name):
        raise Refused("A memory's name takes lowercase letters, digits and hyphens, 32 at most.")
    return home / "memories" / name


def records_of(home, folder, state):
    """The folder that holds a project's records: a shared memory's or its own."""
    return memory_of(home, state["memory"]) if state.get("memory") else folder


def make_private(home):
    """The private folder, open to the person alone."""
    home.mkdir(parents=True, exist_ok=True)
    if not WINDOWS:
        os.chmod(home, 0o700)
        return
    row = subprocess.run(["whoami", "/user", "/fo", "csv", "/nh"], capture_output=True, text=True, check=True)
    sid = re.search(r"S-1-[0-9-]+", row.stdout)
    if not sid:
        raise Refused("Windows did not say who is signed in, so the folder cannot be made private.")
    # Reset first: entries that came from a folder above can stand as the
    # folder's own, and dropping what is inherited then leaves them.
    for change in (["/reset"], ["/inheritance:r", "/grant:r", f"*{sid.group()}:(OI)(CI)F"]):
        done = subprocess.run(["icacls", str(home), *change], capture_output=True, text=True)
        if done.returncode:
            raise Refused(f"The folder could not be made private: {done.stderr.strip() or done.stdout.strip()}")


# --- Files ------------------------------------------------------------------


def write_whole(path, text):
    """Write a file through a temporary one beside it, keeping its mode."""
    path = path.resolve()
    path.parent.mkdir(parents=True, exist_ok=True)
    mode = stat.S_IMODE(path.stat().st_mode) if path.exists() else None
    handle, tmp = tempfile.mkstemp(prefix=".pneuma-", dir=path.parent)
    try:
        with os.fdopen(handle, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        if mode is not None:
            os.chmod(tmp, mode)
        os.replace(tmp, path)
    except BaseException:
        os.unlink(tmp)
        raise


def read_text(path):
    try:
        with open(path, encoding="utf-8", newline="") as f:
            return f.read()
    except FileNotFoundError:
        return None
    except (OSError, UnicodeDecodeError) as e:
        raise Refused(f"{path} cannot be read ({type(e).__name__}). Nothing was changed.") from None


def read_object(path):
    """A settings file's JSON object, {} when it is absent or blank."""
    text = read_text(path)
    if text is None or not text.strip():
        return {}
    try:
        value = json.loads(text)
    except ValueError:
        value = None
    if not isinstance(value, dict):
        raise Refused(f"{path} is not a JSON object. Nothing was changed.")
    return value


def as_json(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


# --- The entries ------------------------------------------------------------


def server_argv(binary, vault, client, shared=False):
    return [str(binary), "--vault", str(vault), "--client", CLIENTS[client][0]] + ["--shared"] * shared


def hook_command(binary, vault, client):
    """The hook's command line, for the shell the client runs it in.

    On Windows that is cmd.exe or a POSIX shell, so paths take forward
    slashes and quotes, which both read alike.
    """
    argv = [str(binary), "hook"]
    if client == "codex":
        argv += ["--client", CLIENTS[client][0]]
    argv += ["--vault", str(vault)]
    if not WINDOWS:
        return " ".join(shlex.quote(a) for a in argv)
    if any(c in a for a in argv for c in '"%$`'):
        raise Refused("A folder's name holds a character that Windows shells change. Pass another --home.")
    return " ".join(f'"{a}"' if "\\" in a or " " in a else a for a in argv).replace("\\", "/")


def is_trial_hook(handler):
    command = handler.get("command") if isinstance(handler, dict) else None
    return isinstance(command, str) and PROGRAM in command and " hook" in command


def is_ours(text, home):
    """Whether a command runs a binary of this private folder."""
    place = os.path.normcase(str(home / "bin")).replace("\\", "/")
    return place in os.path.normcase(text).replace("\\", "/")


def without_hooks(settings, home, path):
    """The settings with this trial's hooks taken out. Another trial's
    hooks would capture each turn twice, so they are refused."""
    out = dict(settings)
    hooks = out.get("hooks", {})
    if not isinstance(hooks, dict) or not all(isinstance(g, list) for g in hooks.values()):
        raise Refused(f"The hooks in {path} have a shape this setup does not know. Nothing was changed.")
    kept = {}
    for event, groups in hooks.items():
        left = []
        for group in groups:
            handlers = group.get("hooks") if isinstance(group, dict) else None
            if not isinstance(handlers, list):
                left.append(group)
                continue
            rest = []
            for h in handlers:
                if is_trial_hook(h) and is_ours(h["command"], home):
                    continue
                if is_trial_hook(h):
                    raise Refused(
                        f"{path} already has hooks of a trial set up by hand. "
                        "Use a new folder, or remove those hooks first. Nothing was changed."
                    )
                rest.append(h)
            if rest or not handlers:
                left.append(dict(group, hooks=rest))
        if left or not groups:
            kept[event] = left
    if kept or ("hooks" in settings and not hooks):
        out["hooks"] = kept
    else:
        out.pop("hooks", None)
    return out


def with_hooks(settings, command):
    out = dict(settings)
    hooks = dict(out.get("hooks", {}))
    for event in EVENTS:
        hooks[event] = list(hooks.get(event, [])) + [{"hooks": [{"type": "command", "command": command}]}]
    out["hooks"] = hooks
    return out


def without_server(settings, home, path):
    out = dict(settings)
    servers = out.get("mcpServers", {})
    if not isinstance(servers, dict):
        raise Refused(f"The servers in {path} have a shape this setup does not know. Nothing was changed.")
    mine = servers.get(SERVER)
    if mine is None:
        return out
    command = mine.get("command") if isinstance(mine, dict) else None
    if not isinstance(command, str) or not is_ours(command, home):
        raise Refused(
            f"{path} already has another server named {SERVER}. "
            "Use a new folder, or remove that server first. Nothing was changed."
        )
    left = {k: v for k, v in servers.items() if k != SERVER}
    if left:
        out["mcpServers"] = left
    else:
        out.pop("mcpServers")
    return out


def with_server(settings, argv):
    out = dict(settings)
    entry = {"command": argv[0], "args": argv[1:]}
    out["mcpServers"] = dict(out.get("mcpServers", {}), **{SERVER: entry})
    return out


def check_toml(text, path):
    try:
        import tomllib
    except ImportError:  # before Python 3.11
        return
    try:
        tomllib.loads(text)
    except tomllib.TOMLDecodeError:
        raise Refused(f"{path} cannot be read as TOML with the server added. Nothing was changed.") from None


def without_block(text, path):
    """config.toml with this trial's marked block taken out."""
    text = text or ""
    if text.count(START) != text.count(END) or text.count(START) > 1:
        raise Refused(f"The trial's marks in {path} are not a pair. Nothing was changed.")
    if START in text:
        head, rest = text.split(START, 1)
        if END not in rest:
            raise Refused(f"The trial's marks in {path} are not a pair. Nothing was changed.")
        tail = rest.split(END, 1)[1]
        text = head + tail[1 if tail.startswith("\n") else 0:]
    if re.search(r'(?m)^\s*\[\s*mcp_servers\s*\.\s*["\']?' + SERVER + r'["\']?\s*[\].]', text):
        raise Refused(
            f"{path} already has another server named {SERVER}. "
            "Use a new folder, or remove that server first. Nothing was changed."
        )
    return text


def with_block(text, argv):
    q = lambda v: json.dumps(v, ensure_ascii=False)
    gap = "" if not text or text.endswith("\n") else "\n"
    return (
        f"{text}{gap}{START}\n[mcp_servers.{SERVER}]\ncommand = {q(argv[0])}\n"
        f"args = [{', '.join(q(a) for a in argv[1:])}]\n{END}\n"
    )


def edits(project, client, home, binary=None, vault=None, shared=False):
    """Each settings file's new text, None for one with nothing left in it.

    Everything is read and checked before anything is written. With no
    binary, the entries are only taken out.
    """
    _, hooks_file, server_file = CLIENTS[client]
    hooks_path, server_path = project / hooks_file, project / server_file
    hooks = without_hooks(read_object(hooks_path), home, hooks_path)
    if binary:
        hooks = with_hooks(hooks, hook_command(binary, vault, client))
    out = {hooks_file: as_json(hooks) if hooks else None}
    if client == "codex":
        before = read_text(server_path)
        text = without_block(before, server_path)
        if binary:
            text = with_block(text, server_argv(binary, vault, client, shared))
        if before != text:
            check_toml(text, server_path)
        out[server_file] = text or None
    else:
        servers = without_server(read_object(server_path), home, server_path)
        if binary:
            servers = with_server(servers, server_argv(binary, vault, client, shared))
        out[server_file] = as_json(servers) if servers else None
    return out


def same(path, text):
    """Whether a file already says this, so its layout can be left alone."""
    now = read_text(path)
    if now is None or path.suffix != ".json":
        return now == text
    return read_object(path) == (json.loads(text) if text else {})


def apply(project, new, created):
    """Write the new texts. created lists what this setup made, so a file
    or folder that was the person's is never removed; the list as it now
    stands is returned."""
    made = list(created)
    for name, text in new.items():
        path = project / name
        if same(path, text):
            continue
        if text is None:
            if name.as_posix() in made:
                path.unlink(missing_ok=True)
            elif path.exists():
                write_whole(path, "{}\n" if path.suffix == ".json" else "")
            continue
        for p in (path.parent, path):
            rel = p.relative_to(project).as_posix()
            if rel != "." and not p.exists() and rel not in made:
                made.append(rel)
        write_whole(path, text)
    for rel in sorted(made, key=len, reverse=True):
        p = project / rel
        if p.is_dir() and not any(p.iterdir()):
            p.rmdir()
    return [m for m in made if (project / m).exists()]


# --- The build --------------------------------------------------------------


def build(release=True):
    """The server, built from the locked release in this checkout."""
    cargo = shutil.which("cargo")
    if not cargo:
        found = Path.home() / ".cargo" / "bin" / ("cargo.exe" if WINDOWS else "cargo")
        cargo = str(found) if found.is_file() else None
    if not cargo:
        raise Refused(
            "Rust is needed to build the trial. Install it from https://rustup.rs"
            + (" with the Visual Studio C++ build tools" if WINDOWS else "")
            + ", open a new terminal and run this again."
        )
    argv = [cargo, "build", "--locked", "--manifest-path", str(SPIKE / "Cargo.toml")]
    if release:
        argv.append("--release")
    # From the repository, so rust-toolchain.toml chooses the release.
    if subprocess.run(argv, cwd=ROOT).returncode:
        raise Refused("The build failed. The lines above say why. Nothing was changed.")
    name = PROGRAM + (".exe" if WINDOWS else "")
    target = os.environ.get("CARGO_TARGET_DIR")
    target = (ROOT / target) if target else SPIKE / "target"
    return target / ("release" if release else "debug") / name


def place_binary(home, built):
    """Copy the build into the private folder under its hash, so a chat
    that still runs an older one keeps it."""
    data = Path(built).read_bytes()
    folder = home / "bin"
    folder.mkdir(parents=True, exist_ok=True)
    to = folder / f"{PROGRAM}-{hashlib.sha256(data).hexdigest()[:16]}{'.exe' if WINDOWS else ''}"
    if not to.is_file() or to.read_bytes() != data:
        tmp = folder / f".{uuid.uuid4().hex}{to.suffix}"
        shutil.copyfile(built, tmp)
        os.chmod(tmp, 0o700)
        os.replace(tmp, to)
    for name in ("NOTICE", "LICENSE"):
        shutil.copyfile(ROOT / name, folder / name)
    return to


# --- The projects -----------------------------------------------------------


def read_state(folder):
    try:
        state = json.loads((folder / STATE).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    return state if isinstance(state, dict) and {"project", "client", "connected"} <= set(state) else None


def write_state(folder, **state):
    write_whole(folder / STATE, as_json(state))


def states(home):
    """Every project's folder and state, connected or not."""
    try:
        folders = sorted(p for p in (home / "projects").iterdir() if p.is_dir())
    except FileNotFoundError:
        return []
    return [(f, s) for f in folders for s in [read_state(f)] if s]


def tidy(home):
    """Remove builds no connected project uses, and folders left empty."""
    used = {s.get("binary") for _, s in states(home) if s["connected"]}
    folder = home / "bin"
    for p in list(folder.iterdir()) if folder.is_dir() else []:
        if p.name not in used and (not used or p.name.startswith(PROGRAM)):
            try:
                p.unlink()
            except OSError:
                pass  # A chat still runs it. The next run removes it.
    for p in (folder, home / "projects", home / "memories", home):
        if p.is_dir() and not any(p.iterdir()):
            p.rmdir()


# --- A scripted chat --------------------------------------------------------


def run_hook(command, payload):
    """Run a hook's command line as the client does, through a shell."""
    if WINDOWS:
        shell = f'{os.environ.get("COMSPEC", "cmd.exe")} /C "{command}"'
    else:
        shell = ["/bin/sh", "-c", command]
    done = subprocess.run(shell, input=json.dumps(payload).encode(), capture_output=True, timeout=30)
    if done.returncode or done.stdout:
        raise Refused(f"A capture hook failed: {done.stderr.decode(errors='replace').strip() or done.returncode}")


class Session:
    """One MCP client session with the server, over stdio."""

    def __init__(self, argv):
        self.seq = 0
        self.process = subprocess.Popen(
            argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            text=True, encoding="utf-8",
        )

    def __enter__(self):
        try:
            self.ask("initialize", protocolVersion="2025-06-18", capabilities={},
                     clientInfo={"name": "pneuma-setup", "version": "0"})
            self.send({"jsonrpc": "2.0", "method": "notifications/initialized"})
        except BaseException:
            self.__exit__()
            raise
        return self

    def __exit__(self, *_):
        try:
            self.process.stdin.close()
        except OSError:
            pass
        try:
            self.process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.process.stdout.close()
        self.process.stderr.close()

    def send(self, message):
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()

    def ask(self, method, **params):
        self.seq += 1
        try:
            self.send({"jsonrpc": "2.0", "id": self.seq, "method": method, "params": params})
            while True:
                line = self.process.stdout.readline()
                if not line:
                    break
                reply = json.loads(line)
                if reply.get("id") == self.seq:
                    return reply["result"]
        except OSError:
            pass
        raise Refused(f"The server stopped: {self.process.stderr.read().strip()[-400:] or 'no reason given'}")

    def call(self, tool, **arguments):
        result = self.ask("tools/call", name=tool, arguments=arguments)
        if result.get("isError"):
            raise Refused(f"The server refused {tool}.")
        return result["structuredContent"]


def script(client, folder, answer):
    """The three hook payloads of one scripted turn, with a transcript in
    the client's own form."""
    session, turn = uuid.uuid4().hex, uuid.uuid4().hex
    if client == "codex":
        rows = [
            {"type": "session_meta", "payload": {"id": session}},
            {"type": "turn_context", "payload": {"turn_id": turn}},
            {"type": "response_item", "payload": {
                "type": "message", "role": "assistant", "phase": "final_answer",
                "content": [{"type": "output_text", "text": answer}]}},
        ]
    else:
        rows = [
            {"type": "user", "promptId": turn, "message": {"role": "user", "content": "scripted"}},
            {"type": "assistant", "message": {
                "id": "m1", "role": "assistant", "model": "scripted", "stop_reason": "end_turn",
                "content": [{"type": "text", "text": answer}]}},
        ]
    transcript = Path(folder) / f"{session}.jsonl"
    transcript.write_text("\n".join(map(json.dumps, rows)) + "\n", encoding="utf-8")
    base = {"session_id": session, "transcript_path": str(transcript), "cwd": str(folder)}
    ids = {"turn_id" if client == "codex" else "prompt_id": turn}
    return [
        dict(base, hook_event_name="UserPromptSubmit", prompt="Which day is the inspection?", **ids),
        dict(base, hook_event_name="Stop", stop_hook_active=False, last_assistant_message=answer, **ids),
        dict(base, hook_event_name="SessionEnd", reason="other"),
    ]


def exercise(client, command, argv):
    """Capture one scripted turn with a hook command, then recall it with a
    server command from a second session, and verify the vault."""
    word = "lighthouse" + uuid.uuid4().hex[:12]
    answer = f"The {word} inspection is on Tuesday."
    with tempfile.TemporaryDirectory(prefix="pneuma-setup-") as tmp:
        for payload in script(client, tmp, answer):
            run_hook(command, payload)
        with Session(argv) as first:
            first.call("verify")
        with Session(argv) as second:
            hits = second.call("recall", query=word)["hits"]
            if len(hits) != 1:
                raise Refused(f"The scripted chat came back from recall {len(hits)} times, not once.")
            parts = second.call("get", record=hits[0]["record"])["parts"]
            if not any(p["text"] == answer for p in parts):
                raise Refused("Recall gave back other words than the scripted chat's.")
            if not second.call("verify")["report"]["passed"]:
                raise Refused("The scripted chat's vault did not pass its check.")


def self_check(client, binary, shared=False):
    """exercise, in a throwaway vault."""
    with tempfile.TemporaryDirectory(prefix="pneuma check ") as tmp:
        vault = Path(tmp).resolve() / "vault"
        exercise(client, hook_command(binary, vault, client), server_argv(binary, vault, client, shared))


# --- A memory shared through git --------------------------------------------


def address(url):
    """A repository's address: a folder's in full, since git runs elsewhere."""
    path = Path(url).expanduser()
    return str(path.resolve()) if path.is_dir() else url


def same_repository(a, b):
    """Whether two addresses name one repository, by https, ssh or path."""
    def plain(url):
        url = re.sub(r"^[a-z+]+://", "", url.strip().lower()).rsplit("@", 1)[-1]
        return re.sub(r"(\.git)?/*$", "", url.replace(":", "/", 1))

    return plain(a) == plain(b)


def check_address(url):
    """Refuse this project's own repository, which other people read."""
    git = shutil.which("git")
    if not git:
        raise Refused("git is needed to share a memory between devices. Install it and run this again.")
    here = subprocess.run([git, "-C", str(ROOT), "remote", "get-url", "origin"], capture_output=True, text=True)
    if in_repository(Path(url)) or (not here.returncode and same_repository(url, here.stdout)):
        raise Refused("That is pneuma's own repository. Use a private repository of your own. Nothing was changed.")


def share(binary, vault, url, join):
    """Share the vault's memory through a repository. git may ask to sign in."""
    argv = [str(binary), "share", "--vault", str(vault), "--url", url]
    if join:
        argv += ["--join", join]
    if subprocess.run(argv).returncode:
        raise Refused("The memory was not shared. The lines above say why. The project was not changed.")


def sharing(vault):
    """The sharing folder of a vault, or none."""
    folder = vault.with_name(vault.name + ".share")
    return folder if folder.is_dir() else None


def codes(vault):
    """The codes of this device and the first one, and whether it is in."""
    try:
        return json.loads((sharing(vault) / "codes.json").read_text(encoding="utf-8"))
    except (OSError, ValueError, TypeError):
        return {}


def devices(home, name, command, code=None):
    """Run a command on one shared memory, with a connected project's build."""
    vault = memory_of(home, name) / "vault"
    if not sharing(vault):
        raise Refused(f"The memory {name} is not shared through a repository.")
    builds = [home / "bin" / s["binary"] for _, s in states(home) if s["connected"] and s.get("memory") == name]
    if not builds:
        raise Refused(f"No project uses the memory {name}. Install one with --shared first.")
    argv = [str(builds[0]), command, "--vault", str(vault)] + (["--code", code] if code else [])
    if subprocess.run(argv).returncode:
        raise Refused("That did not finish. The line above says why.")


# --- The commands -----------------------------------------------------------

NEXT = {
    "claude-code": (
        "Open that folder in Claude Code and approve the project's pneuma server when asked.",
        "Chat with made-up text, then close the chat. Only one open chat can hold the memory at a time.",
        "In a new chat, ask it to use pneuma recall with words from the earlier reply.",
    ),
    "codex": (
        "If you installed the earlier Pneuma plugin, remove it: codex plugin remove pneuma@pneuma-local",
        "Open that folder in Codex and say you trust it.",
        "Approve the three pneuma hooks: type /hooks in the CLI, or open Settings, then Hooks, in the app.",
        "Chat with made-up text, then close the chat. Only one open chat can hold the memory at a time.",
        "In a new chat, ask it to use pneuma recall with words from the earlier reply. Allow the tool when asked.",
    ),
}


# What replaces the step about closing the chat, when chats take turns.
TURNS = "Chat with made-up text. The chat may stay open: open chats take turns with the memory."


def install(project, client, home, binary=None, memory=None, url=None, join=None):
    project = check_project(project)
    if in_repository(home):
        raise Refused("The trial's private folder lies in the pneuma repository. Pass another --home.")
    folder = folder_of(home, project, client)
    before = read_state(folder) or {}
    if not memory and before.get("connected"):
        memory = before.get("memory")  # An update keeps the memory it has.
    records = memory_of(home, memory) if memory else folder
    vault = records / "vault"
    if url:
        url = address(url)
        check_address(url)
    # Refuse settings that cannot be taken before a build is spent on them.
    edits(project, client, home)
    built = Path(binary).resolve() if binary else build()
    if not built.is_file():
        raise Refused(f"There is no build at {built}.")
    make_private(home)
    placed = place_binary(home, built)
    try:
        self_check(client, placed, shared=bool(memory))
        new = edits(project, client, home, placed, vault, shared=bool(memory))
        state = {"project": str(project), "client": client, "binary": placed.name}
        if memory:
            state["memory"] = memory
            write_whole(records / MEMORY, as_json({"memory": memory}))
        if url:
            share(placed, vault, url, join)
        # Said to be connected before the project is touched, so a run cut
        # short can still be uninstalled.
        write_state(folder, connected=True, created=before.get("created", []), **state)
        project.mkdir(parents=True, exist_ok=True)
        created = apply(project, new, before.get("created", []))
        write_state(folder, connected=True, created=created, **state)
    finally:
        tidy(home)
    print(f"\nThe trial is set up for {project}.")
    print("A scripted chat was captured, recalled in a second session and checked.\n")
    for i, step in enumerate(NEXT[client], 1):
        step = TURNS if memory and step.startswith("Chat with") else step
        print(f"  {i}. {step.replace('that folder', str(project))}")
    print(f"\nRecords are kept on this computer, in {records}")
    if memory and (folder / "vault").is_dir():
        print(f"This project's earlier records are not in it. They stay in {folder}")
    if memory:
        print(f"Every project installed with --shared reads and writes this memory ({memory}).")
    if sharing(vault):
        mine = codes(vault)
        named = "" if memory == "main" else f" --memory {memory}"
        print("\nIt is shared with your other devices through git, sealed and signed.")
        if mine.get("state") == "first":
            print("This is its first device. To add another, run install there with the same --git and:")
            print(f"  --join {mine['this']}")
            print("It shows a code of its own, which you approve here.")
        elif mine.get("state") == "waiting":
            print("This device waits to be let in. On the first device, run:")
            print(f"  setup.py approve {mine['this']}{named}")
            print("Until then it sends and receives nothing, and what you chat before that stays here.")
        elif mine.get("state") == "removed":
            print("This device was removed from it, so it sends and receives nothing more.")
        else:
            print("Entries go out within seconds and come in twice a minute while a chat is open.")
    print()
    print("Don't commit " + " or ".join(str(f) for f in CLIENTS[client][1:]) + ": they name folders on this computer.")
    return folder


def held(folder):
    """Whether a chat still holds the vault, or a sync of it runs."""
    return taken(folder / "vault" / "store" / "LOCK") or taken(folder / "vault.share" / "lock")


def taken(path):
    """Whether a lock file is locked: flock on Unix and LockFileEx on Windows
    (crates/pneuma-store/src/sqlite/lease.rs)."""
    try:
        lock = open(path, "r+b")
    except FileNotFoundError:
        return False
    with lock:
        try:
            if WINDOWS:
                import msvcrt

                msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
                lock.seek(0)
                msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)
            else:
                import fcntl

                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            return True
    return False


def erase(home, folder):
    ours = {home / "projects": STATE, home / "memories": MEMORY}.get(folder.parent)
    if not ours or folder.is_symlink() or not (folder / ours).is_file():
        raise Refused(f"{folder} is not a folder this setup made. It was not erased.")
    if WINDOWS:
        # git marks its objects read-only, which Windows will not remove.
        for p in folder.rglob("*"):
            if p.is_file() and not p.is_symlink():
                os.chmod(p, stat.S_IWRITE)
    shutil.rmtree(folder)


def uninstall(project, client, home, erase_records=False, yes=False):
    project = Path(project).expanduser().resolve()
    chosen = [client] if client else list(CLIENTS)
    found = [(f, s) for c in chosen for f in [folder_of(home, project, c)] for s in [read_state(f)] if s]
    if not erase_records:
        found = [(f, s) for f, s in found if s["connected"]]
    if not found:
        raise Refused(f"The trial is not set up for {project}. Nothing was changed.")
    places = {f: records_of(home, f, s) for f, s in found}
    shared = sorted({p for f, p in places.items() if p != f})
    if erase_records:
        for f, s in states(home):
            if s["connected"] and f not in places and records_of(home, f, s) in shared:
                raise Refused(
                    f"{s['project']} ({s['client']}) uses the same memory. Uninstall it first. Nothing was changed."
                )
        for folder in {*places, *shared}:
            # A chat that just ended may still be sending its last reply.
            for _ in range(50):
                if not taken(folder / "vault.share" / "lock"):
                    break
                time.sleep(0.2)
            if held(folder):
                raise Refused("A chat still holds these records. Close it and run this again. Nothing was changed.")
        remote = [m for m in shared if sharing(m / "vault")]
        if not yes:
            print("This erases the trial's records for good:")
            for folder in sorted({*places, *shared}):
                print(f"  {folder}")
            print("A backup of this computer may still hold copies.")
            if remote:
                print("Your other devices keep theirs, and the git repository keeps its sealed entries.")
            if shared:
                print("Close every chat that uses this memory first.")
            if not sys.stdin.isatty() or input("Type erase to go on: ").strip() != "erase":
                raise Refused("Nothing was changed.")
    plans = [(f, s, edits(project, s["client"], home) if s["connected"] else {}) for f, s in found]
    for folder, state, new in plans:
        created = state.get("created", [])
        if project.is_dir():
            created = apply(project, new, created)
        if erase_records:
            erase(home, folder)
            print(f"Removed the trial for {state['client']} from {project} and erased its records.")
        else:
            write_state(folder, **dict(state, connected=False, created=created))
            print(f"Removed the trial for {state['client']} from {project}.")
            print(f"Its records are kept in {places[folder]}")
            print("Install again to use them, or uninstall with --erase-records to erase them.")
    if erase_records:
        for folder in shared:
            if folder.exists():
                erase(home, folder)
        if remote:
            print("Your other devices still hold their copies, and the git repository its sealed entries.")
            print("Any device that is in can read them. Delete that repository, or its branch, too.")
    tidy(home)


def status(home):
    rows = states(home)
    if not rows:
        print("The trial is not set up for any project.")
    for folder, state in rows:
        what = "connected" if state["connected"] else "not connected, records kept"
        records = records_of(home, folder, state)
        print(f"{state['project']} ({state['client']}): {what}\n  records: {records}")
        if state.get("memory"):
            print(f"  shared memory: {state['memory']}")
        there = sharing(records / "vault")
        if there:
            try:
                last = json.loads((there / "last.json").read_text(encoding="utf-8"))
            except (OSError, ValueError):
                last = {"why_not": "not synced yet"}
            print(f"  shared through git: {last.get('why_not') or 'last sync finished'}")
            mine = codes(records / "vault")
            if mine:
                print(f"  this device: {mine['this']} ({mine['state']})")


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Set up the pneuma trial for one throwaway project. Use scripted or trial chats only.")
    parser.add_argument("--home", type=Path, help="the trial's private folder, instead of the usual one")
    commands = parser.add_subparsers(dest="command", required=True)
    one = commands.add_parser("install", help="build the trial and connect it to a project")
    one.add_argument("project", help="a throwaway project's folder, made if it is absent")
    one.add_argument("--client", choices=CLIENTS, default="claude-code", help="default: claude-code")
    one.add_argument("--binary", type=Path, help="use this build instead of building one")
    one.add_argument("--shared", action="store_true",
                     help="use one memory with every project and client installed this way; open chats take turns")
    one.add_argument("--memory", metavar="NAME", help="which shared memory, when you keep several (default: main)")
    one.add_argument("--git", metavar="URL", help="share that memory with your other devices through this repository")
    one.add_argument("--join", metavar="CODE", help="join the memory that repository holds: the first device's code")
    two = commands.add_parser("uninstall", help="disconnect a project, keeping its records")
    two.add_argument("project")
    two.add_argument("--client", choices=CLIENTS, help="default: each one set up")
    two.add_argument("--erase-records", action="store_true", help="erase the records too")
    two.add_argument("--yes", action="store_true", help="erase without asking")
    commands.add_parser("status", help="list the projects set up")
    for name, does in (
        ("sync", "sync a memory shared through git now"),
        ("devices", "list the devices of a memory shared through git"),
        ("approve", "let in the device that shows this code; on the first device only"),
        ("remove", "put a device out; on the first device only"),
    ):
        more = commands.add_parser(name, help=does)
        if name in ("approve", "remove"):
            more.add_argument("code")
        more.add_argument("--memory", metavar="NAME", default="main", help="default: main")
    args = parser.parse_args(argv)
    try:
        home = (args.home.expanduser() if args.home else default_home()).resolve()
        if args.command == "install":
            if args.join and not args.git:
                raise Refused("--join goes with --git. Nothing was changed.")
            memory = args.memory or ("main" if args.shared or args.git else None)
            install(args.project, args.client, home, args.binary, memory, args.git, args.join)
        elif args.command in ("sync", "devices", "approve", "remove"):
            devices(home, args.memory, args.command, getattr(args, "code", None))
        elif args.command == "uninstall":
            uninstall(args.project, args.client, home, args.erase_records, args.yes)
        else:
            status(home)
    except Refused as why:
        print(f"setup: {why}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
