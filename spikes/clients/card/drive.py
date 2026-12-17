"""Run the restatement eval's scripted turns in headless Claude Code (E19-T04).

    python3 drive.py --claude ~/.local/bin/claude --out DIR --work DIR [--chats N]

For each chat of `turns.json`, in a throwaway project under --work, it starts
one headless Claude Code process with the probe server as its only MCP
server, runs `/mcp__card__capture-mode`, then the chat's turns one at a time,
each after the last one's result. Claude Code gets a clean environment and
the person's own settings files, and keeps no session on disk.

The probe writes its log to DIR/cards. The driver reads each turn's events
from Claude Code's output in memory and writes DIR/answers/<chat>.jsonl:
per turn, the sha256 and byte count of the answer shown, and of the text of
each `capture_answer` call. No text is written anywhere. compare.py reads
both folders. The procedure is the README's.

Standard library only. Exit 0 when every chat ran, 1 when one stopped, 2 on
a usage error.
"""

import hashlib
import json
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
PROBE = os.path.join(HERE, "probe.py")
TURNS = os.path.join(HERE, "turns.json")

SERVER = "card"
CAPTURE_TOOL = "mcp__%s__capture_answer" % SERVER
CAPTURE_MODE = "/mcp__%s__capture-mode" % SERVER


def sha256_hex(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def inside(path, root):
    path, root = os.path.realpath(path), os.path.realpath(root)
    return path == root or path.startswith(root + os.sep)


def clean_env(claude):
    """A clean environment: the variables a terminal session needs to run
    Claude Code and nothing of the calling process's own."""
    env = {}
    for name in ("HOME", "USER", "LOGNAME", "LANG", "TMPDIR", "SHELL"):
        if name in os.environ:
            env[name] = os.environ[name]
    env["PATH"] = os.pathsep.join([os.path.dirname(claude), "/usr/bin", "/bin", "/usr/sbin", "/sbin"])
    env.setdefault("LANG", "en_US.UTF-8")
    return env


def command(claude, config):
    return [
        claude, "-p",
        "--input-format", "stream-json",
        "--output-format", "stream-json",
        "--verbose",
        "--no-session-persistence",
        "--strict-mcp-config",
        "--mcp-config", config,
        "--tools=",
        "--allowedTools", CAPTURE_TOOL,
    ]


def user_message(text):
    return json.dumps({"type": "user", "message": {"role": "user", "content": text}}) + "\n"


class Stopped(Exception):
    pass


def read_turn(proc, deadline):
    """The events of one turn, up to and including its result."""
    events = []
    while True:
        if time.monotonic() > deadline:
            raise Stopped("a turn ran past its time")
        line = proc.stdout.readline()
        if not line:
            raise Stopped("Claude Code ended before the turn's result")
        try:
            event = json.loads(line)
        except ValueError:
            continue
        events.append(event)
        if event.get("type") == "result":
            return events


def blocks_of(events):
    """The turn's assistant content blocks, in order."""
    out = []
    for e in events:
        if e.get("type") == "assistant":
            content = (e.get("message") or {}).get("content") or []
            out.extend(b for b in content if isinstance(b, dict))
    return out


def turn_record(chat, turn, events, session_id):
    """What the procedure counts for one turn, as hashes and counts."""
    blocks = blocks_of(events)
    before, after, calls, others, seen_call = [], [], [], 0, False
    for b in blocks:
        if b.get("type") == "text":
            (after if seen_call else before).append(b.get("text") or "")
        elif b.get("type") == "tool_use":
            if b.get("name") == CAPTURE_TOOL:
                seen_call = True
                args = b.get("input") if isinstance(b.get("input"), dict) else {}
                text = args.get("text") if isinstance(args.get("text"), str) else ""
                calls.append({
                    "text_sha256": sha256_hex(text),
                    "text_stripped_sha256": sha256_hex(text.strip()),
                    "text_bytes": len(text.encode("utf-8")),
                    "session_ok": session_id is not None and args.get("session_id") == session_id,
                })
            else:
                others += 1
    answer = "\n\n".join(before)
    result = events[-1] if events else {}
    return {
        "kind": "turn",
        "chat": chat,
        "turn": turn,
        "answer_sha256": sha256_hex(answer),
        "answer_stripped_sha256": sha256_hex(answer.strip()),
        "answer_bytes": len(answer.encode("utf-8")),
        "answer_empty": answer.strip() == "",
        "calls": calls,
        "text_after_call": any(t.strip() for t in after),
        "other_tool_calls": others,
        "result_error": bool(result.get("is_error")),
    }


def minted_session(cards, label):
    """The session id the probe minted for this chat's capture-mode."""
    found = None
    for name in sorted(os.listdir(cards)) if os.path.isdir(cards) else []:
        if not name.startswith(label + "-"):
            continue
        with open(os.path.join(cards, name), encoding="utf-8") as f:
            for line in f:
                e = json.loads(line)
                if e.get("event") == "capture_mode":
                    found = e.get("session_id")
    return found


def auth_failed(events):
    r = events[-1] if events else {}
    text = str(r.get("result", ""))
    return bool(r.get("is_error")) and ("Not logged in" in text or "authentication" in text.lower() or "api key" in text.lower())


def run_chat(claude, python, chat, work, out, turn_timeout):
    label = "cc-" + chat["id"]
    project = os.path.join(work, chat["id"])
    os.makedirs(project)
    config = os.path.join(work, chat["id"] + ".mcp.json")
    cards = os.path.join(out, "cards")
    with open(config, "w", encoding="utf-8") as f:
        json.dump({"mcpServers": {SERVER: {"command": python, "args": [PROBE, "--cards", cards, "--label", label]}}}, f)
    err = open(os.path.join(work, chat["id"] + ".stderr"), "w", encoding="utf-8")
    proc = subprocess.Popen(
        command(claude, config), cwd=project, env=clean_env(claude),
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, text=True, encoding="utf-8",
    )
    records, header = [], None
    try:
        proc.stdin.write(user_message(CAPTURE_MODE))
        proc.stdin.flush()
        events = read_turn(proc, time.monotonic() + turn_timeout)
        if auth_failed(events):
            raise Stopped("Claude Code is not logged in")
        init = next((e for e in events if e.get("type") == "system" and e.get("subtype") == "init"), {})
        sid = minted_session(cards, label)
        header = {
            "kind": "chat",
            "chat": chat["id"],
            "session_id": sid or "",
            "host": {"name": "claude-code", "version": str(init.get("claude_code_version", ""))},
            "host_session_sha256": sha256_hex(str(init.get("session_id", ""))) if init.get("session_id") else "",
            "capture_mode_listed": ("mcp__%s__capture-mode" % SERVER) in (init.get("slash_commands") or []),
            "capture_mode_reached_server": sid is not None,
            "capture_mode_calls": len([b for b in blocks_of(events) if b.get("name") == CAPTURE_TOOL]),
        }
        for k, text in enumerate(chat["turns"], start=1):
            proc.stdin.write(user_message(text))
            proc.stdin.flush()
            events = read_turn(proc, time.monotonic() + turn_timeout)
            records.append(turn_record(chat["id"], k, events, sid))
    finally:
        try:
            proc.stdin.close()
        except OSError:
            pass
        try:
            proc.wait(timeout=60)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
        err.close()
        if header is not None:
            # A chat cut short keeps the turns it ran.
            answers = os.path.join(out, "answers")
            os.makedirs(answers, mode=0o700, exist_ok=True)
            with open(os.path.join(answers, chat["id"] + ".jsonl"), "w", encoding="utf-8") as f:
                for r in [header] + records:
                    f.write(json.dumps(r, sort_keys=True) + "\n")
    return records


USAGE = "usage: drive.py --claude PATH --out DIR --work DIR [--chats N] [--turns FILE] [--python PATH] [--turn-timeout S]"


def main(argv):
    opts = {"--claude": None, "--out": None, "--work": None, "--chats": None, "--turns": TURNS,
            "--python": "/usr/bin/python3", "--turn-timeout": "300"}
    it = iter(argv)
    for a in it:
        if a in opts:
            opts[a] = next(it, None)
        else:
            sys.stderr.write("drive.py: unknown argument %r\n%s\n" % (a, USAGE))
            return 2
    if not opts["--claude"] or not opts["--out"] or not opts["--work"]:
        sys.stderr.write(USAGE + "\n")
        return 2
    claude = os.path.expanduser(opts["--claude"])
    out, work = os.path.expanduser(opts["--out"]), os.path.expanduser(opts["--work"])
    for path in (out, work):
        if inside(path, REPO):
            sys.stderr.write("drive.py: %s is inside the repository; use a folder outside it\n" % path)
            return 2
    if os.path.exists(work):
        sys.stderr.write("drive.py: --work must not exist yet; it is made and removed here\n")
        return 2
    with open(opts["--turns"], encoding="utf-8") as f:
        chats = json.load(f)["chats"]
    if opts["--chats"]:
        chats = chats[: int(opts["--chats"])]
    os.makedirs(work, mode=0o700)
    invocations, turns, status = 0, 0, 0
    try:
        for chat in chats:
            invocations += 1
            try:
                turns += len(run_chat(claude, opts["--python"], chat, work, out, float(opts["--turn-timeout"])))
            except Stopped as e:
                sys.stderr.write("drive.py: %s stopped: %s\n" % (chat["id"], e))
                status = 1
                if "not logged in" in str(e):
                    break
            sys.stderr.write("drive.py: %s done, %d turns so far\n" % (chat["id"], turns))
    finally:
        shutil.rmtree(work, ignore_errors=True)
    sys.stdout.write("headless invocations: %d\nturns run: %d\n" % (invocations, turns))
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
