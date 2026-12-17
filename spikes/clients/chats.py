"""The scripted synthetic chats for E19-T01, run with headless Claude Code.

    python3 -B spikes/clients/chats.py --root "$HOME/pneuma-probe/claude-code"

Each chat runs in its own throwaway project, a new folder under --root,
which must be outside every Git work tree. The probe hook (probe_hook.py) is
copied there and installed in that project's own `.claude/settings.json`;
the client is started with `--setting-sources project` and
`--strict-mcp-config`, so the person's own settings, hooks, plugins and MCP
servers take no part. Payloads go to --root/runs/<run>; the client's own JSON
answer for each step is kept beside them as cli.json. compare.py reads both.
Delete --root when done: nothing under it is committed.

Every prompt below is synthetic and fixed. The chats need the person's
Claude Code login and use their allowance, so CI never runs them; it runs
test_compare.py only.
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
import uuid
from pathlib import Path

HERE = Path(__file__).resolve().parent

# The hook events the plugin will use (design 6, copy per client): the
# prompt, the displayed text, tool use, Stop's message and the model, and the
# session events that say where a session came from.
EVENTS = (
    "SessionStart", "UserPromptSubmit", "MessageDisplay", "PreToolUse", "PostToolUse",
    "Stop", "StopFailure", "PreCompact", "PostCompact", "PostModelSwitch", "SessionEnd",
)
TOOL_EVENTS = ("PreToolUse", "PostToolUse")

# Each chat: its files, and its steps in order. A step is one headless
# invocation. "start" opens a new session with an id the driver picks;
# "resume" and "fork" name a session the chat opened; "continue" takes the
# project's latest; "rewind" resumes a session at the last entry of an
# earlier step, dropping what came after (`--resume-session-at`).
CHATS = [
    {"chat": "plain", "steps": [
        {"step": "p1", "how": "start", "session": "a",
         "prompt": "Reply with exactly three lines: the words alpha, beta and gamma, one per line."},
        {"step": "p2", "how": "resume", "session": "a",
         "prompt": "Reply with a two-item markdown list, then a fenced code block holding: x = 1"},
    ]},
    {"chat": "tool", "files": {"note.txt": "synthetic line one\nsynthetic line two\n"}, "steps": [
        {"step": "t1", "how": "start", "session": "a", "tools": ["Read"],
         "prompt": "Use the Read tool to read note.txt in this folder, then reply with its first line only."},
    ]},
    {"chat": "repeat-stop", "steps": [
        {"step": "r1", "how": "start", "session": "a", "env": {"PNEUMA_PROBE_BLOCK_STOP": "1"},
         "prompt": "Reply with the single word one."},
    ]},
    {"chat": "automated", "steps": [
        {"step": "a1", "how": "start", "session": "a", "tools": ["Bash(sleep *)", "Bash(echo *)"],
         "prompt": "Use the Bash tool with run_in_background set to true to run: sleep 3; echo synthetic-done"
                   " Then reply with the single word started."},
    ]},
    {"chat": "rewind", "steps": [
        {"step": "e1", "how": "start", "session": "a", "prompt": "Reply with the single word red."},
        {"step": "e2", "how": "resume", "session": "a", "prompt": "Reply with the single word green."},
        {"step": "e3", "how": "rewind", "session": "a", "at": "e1", "prompt": "Reply with the single word blue."},
    ]},
    {"chat": "lineage", "steps": [
        {"step": "l1", "how": "start", "session": "a", "prompt": "Reply with the single word north."},
        {"step": "l2", "how": "resume", "session": "a", "prompt": "Reply with the single word south."},
        {"step": "l3", "how": "fork", "session": "a", "prompt": "Reply with the single word east."},
        {"step": "l4", "how": "continue", "prompt": "Reply with the single word west."},
        {"step": "l5", "how": "resume", "session": "a", "prompt": "/compact"},
        {"step": "l6", "how": "resume", "session": "a", "prompt": "Reply with the single word up."},
    ]},
    {"chat": "gap", "steps": [
        {"step": "g1", "how": "start", "session": "a", "env": {"PNEUMA_PROBE_OFF": "1"},
         "prompt": "Reply with the single word left."},
        {"step": "g2", "how": "resume", "session": "a", "prompt": "Reply with the single word right."},
    ]},
]


def invocations(chats=CHATS):
    """How many headless invocations the chats make."""
    return sum(len(c["steps"]) for c in chats)


def inside_work_tree(path):
    """Whether `path` or a folder above it holds a Git work tree."""
    for folder in (path, *path.parents):
        if (folder / ".git").exists():
            return True
    return False


def check_root(root):
    """Refuse a root inside a Git work tree, the repository's included."""
    root = root.resolve()
    if inside_work_tree(root):
        raise SystemExit("chats: --root %s is inside a Git work tree; use a folder outside it" % root)
    return root


def settings(probe):
    """The throwaway project's `.claude/settings.json`: the probe on each event."""
    command = "python3 -I -S %s" % json.dumps(str(probe))
    hooks = {}
    for event in EVENTS:
        entry = {"hooks": [{"type": "command", "command": command, "timeout": 30}]}
        if event in TOOL_EVENTS:
            entry["matcher"] = "*"
        hooks[event] = [entry]
    return {"hooks": hooks}


def make_project(root, chat):
    """A fresh throwaway project for one chat, with the probe installed."""
    project = root / "projects" / chat["chat"]
    if project.exists():
        raise SystemExit("chats: %s exists; use a fresh --root" % project)
    (project / ".claude").mkdir(parents=True)
    probe = project / ".claude" / "probe_hook.py"
    shutil.copyfile(HERE / "probe_hook.py", probe)
    (project / ".claude" / "settings.json").write_text(
        json.dumps(settings(probe), indent=2) + "\n", encoding="utf-8")
    for name, text in chat.get("files", {}).items():
        (project / name).write_text(text, encoding="utf-8")
    return project


def last_entry(transcript):
    """The uuid of a transcript's last entry that has one."""
    found = None
    with open(transcript, encoding="utf-8") as f:
        for line in f:
            try:
                entry = json.loads(line)
            except ValueError:
                continue
            if isinstance(entry, dict) and entry.get("uuid") and entry.get("type") in ("user", "assistant"):
                found = entry["uuid"]
    return found


def transcript_of(runs, run):
    """The transcript path the probe saw in a run, if any."""
    folder = runs / run
    if not folder.is_dir():
        return None
    for path in sorted(folder.glob("*-Stop.json")):
        event = json.loads(path.read_text(encoding="utf-8")).get("input", {})
        if event.get("transcript_path"):
            return event["transcript_path"]
    return None


def command(claude, step, sessions, ends):
    """The argument list for one step."""
    args = [claude, "-p", step["prompt"], "--output-format", "json",
            "--setting-sources", "project", "--strict-mcp-config", "--effort", "low"]
    if step.get("tools"):
        args += ["--allowedTools", *step["tools"]]
    how = step["how"]
    if how == "start":
        args += ["--session-id", sessions[step["session"]]]
    elif how == "resume":
        args += ["--resume", sessions[step["session"]]]
    elif how == "fork":
        args += ["--resume", sessions[step["session"]], "--fork-session"]
    elif how == "continue":
        args += ["--continue"]
    elif how == "rewind":
        args += ["--resume", sessions[step["session"]], "--resume-session-at", ends[step["at"]]]
    else:
        raise ValueError(how)
    return args


def clean_env(base):
    """The client's environment: only what a login shell gives, nothing of
    a host or another client session (no CLAUDE* or ANTHROPIC* variable), so
    it runs as the person's own Claude Code with its own login."""
    return {k: base[k] for k in KEEP if k in base}


KEEP = ("HOME", "PATH", "USER", "LOGNAME", "SHELL", "LANG", "LC_ALL", "LC_CTYPE", "TMPDIR", "TERM")


def run_chat(claude, root, chat):
    """Run one chat's steps; write each step's cli.json beside its payloads."""
    project = make_project(root, chat)
    runs = root / "runs"
    sessions = {s["session"]: str(uuid.uuid4()) for s in chat["steps"] if s["how"] == "start"}
    ends = {}
    for step in chat["steps"]:
        run = "%s-%s" % (chat["chat"], step["step"])
        env = clean_env(os.environ)
        env.update({"PNEUMA_PROBE_OUT": str(runs), "PNEUMA_PROBE_RUN": run})
        env.update(step.get("env", {}))
        args = command(claude, step, sessions, ends)
        started = time.time_ns()
        done = subprocess.run(args, cwd=project, env=env, capture_output=True, text=True, timeout=600)
        ended = time.time_ns()
        try:
            answer = json.loads(done.stdout)
        except ValueError:
            answer = None
        folder = runs / run
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "cli.json").write_text(json.dumps({
            "format": "pneuma-client-cli/0", "run": run, "chat": chat["chat"], "step": step["step"],
            "how": step["how"], "env": sorted(step.get("env", {})), "exit": done.returncode,
            "started_ns": started, "ended_ns": ended, "answer": answer,
            "stderr_bytes": len(done.stderr.encode("utf-8")),
        }, ensure_ascii=False), encoding="utf-8")
        transcript = transcript_of(runs, run)
        if transcript and os.path.exists(transcript):
            ends[step["step"]] = last_entry(transcript)
        print("%s: exit %d, %d ms" % (run, done.returncode, (ended - started) // 1_000_000))


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--root", required=True, type=Path, help="a folder outside every Git work tree")
    p.add_argument("--claude", default=shutil.which("claude") or "claude")
    p.add_argument("--only", action="append", help="run only this chat (repeatable)")
    p.add_argument("--count", action="store_true", help="say how many invocations and stop")
    a = p.parse_args(argv)
    chats = [c for c in CHATS if not a.only or c["chat"] in a.only]
    if a.count:
        print(invocations(chats))
        return 0
    root = check_root(a.root)
    root.mkdir(parents=True, exist_ok=True)
    for chat in chats:
        run_chat(a.claude, root, chat)
    return 0


if __name__ == "__main__":
    sys.exit(main())
