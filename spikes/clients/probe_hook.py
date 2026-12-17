"""The probe hook: writes each Claude Code hook event's input to a folder.

Installed as a command hook in a throwaway project's `.claude/settings.json`
by `chats.py`, never in a real project or in the person's own settings. It
reads the hook input from standard input and writes it, with the time it
arrived, to

    $PNEUMA_PROBE_OUT/<run>/<arrival ns>-<pid>-<event>.json

where <run> is $PNEUMA_PROBE_RUN. That folder is outside the repository and
is deleted when the scripted chats are done; nothing it holds is committed.

Two switches, both read from the environment the client passes on:

- PNEUMA_PROBE_OFF=1 reads the input and writes nothing, as a lost hook
  would, so that compare.py can show whether the missed turn can be seen.
- PNEUMA_PROBE_BLOCK_STOP=1 answers the first Stop of a turn with a block, so
  the client continues the turn and sends a second Stop, the repeated Stop.

Standard library only. It writes nothing to standard output except the block
answer, and never fails the client: a write error exits 0 with a line on
standard error.
"""

import json
import os
import sys
import time

FORMAT = "pneuma-client-probe/0"
BLOCK_REASON = "Synthetic probe check: end your reply with the word done on a line of its own."


def answer(event):
    """The probe's answer to the client for this hook input, or None."""
    if os.environ.get("PNEUMA_PROBE_BLOCK_STOP") != "1":
        return None
    if event.get("hook_event_name") != "Stop" or event.get("stop_hook_active"):
        return None
    return {"decision": "block", "reason": BLOCK_REASON}


def safe_name(text):
    """A file-name part: letters, digits, '-' and '_' only."""
    return "".join(c if c.isalnum() or c in "-_" else "_" for c in text)[:64] or "unnamed"


def write(out, run, raw, received_ns):
    """Write one payload file and return its path."""
    try:
        event = json.loads(raw)
    except ValueError:
        event = None
    name = event.get("hook_event_name", "unknown") if isinstance(event, dict) else "unparsed"
    folder = os.path.join(out, safe_name(run))
    os.makedirs(folder, exist_ok=True)
    path = os.path.join(folder, "%d-%d-%s.json" % (received_ns, os.getpid(), safe_name(name)))
    record = {
        "format": FORMAT,
        "run": run,
        "received_ns": received_ns,
        "input": event if event is not None else {"unparsed_bytes": len(raw.encode("utf-8"))},
    }
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(record, f, ensure_ascii=False)
    os.replace(tmp, path)
    return path, event


def main():
    received_ns = time.time_ns()
    raw = sys.stdin.buffer.read().decode("utf-8", "surrogateescape")
    if os.environ.get("PNEUMA_PROBE_OFF") == "1":
        return 0
    out = os.environ.get("PNEUMA_PROBE_OUT")
    if not out:
        sys.stderr.write("probe: PNEUMA_PROBE_OUT is not set; nothing written\n")
        return 0
    try:
        _, event = write(out, os.environ.get("PNEUMA_PROBE_RUN", "run"), raw, received_ns)
    except OSError as e:
        sys.stderr.write("probe: write failed: %s\n" % e.__class__.__name__)
        return 0
    reply = answer(event) if isinstance(event, dict) else None
    if reply is not None:
        sys.stdout.write(json.dumps(reply))
    return 0


if __name__ == "__main__":
    sys.exit(main())
