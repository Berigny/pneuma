"""Replay public scripts through the local chat server in separate throwaway vaults."""

from collections import Counter
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
SERVER = HERE.parent / "local-http-api" / "node" / "selective.mjs"
MODES = ("standard", "full", "selective")
SILENCE = "Insufficient evidence."


def worker():
    """A single read per call. No history retained by the decision function."""
    from chat_decision import decide

    for line in sys.stdin:
        request = json.loads(line)
        turns = request["turns"]
        result = decide(request["question"], turns, [row["id"] for row in turns],
                        indexed=request["indexed"])
        print(json.dumps(result), flush=True)


def session(executable, mode, prompts):
    """Do not pass answer keys or provider credentials into either process."""
    if mode not in MODES:
        raise ValueError("unknown arm")
    allowed = {"PATH", "SYSTEMROOT", "WINDIR", "PATHEXT", "TEMP", "TMP", "TMPDIR",
               "HOME", "USERPROFILE", "LANG", "LC_ALL", "APPDATA", "LOCALAPPDATA"}
    env = {k: v for k, v in os.environ.items() if k.upper() in allowed}
    env["RAYON_NUM_THREADS"] = "2"
    with TemporaryDirectory(prefix="synthetic-chat-") as tmp:
        root = Path(tmp)
        bridge = subprocess.Popen(
            [executable, "--vault", root / "vault", "--keys", root / "keys"],
            env=env, stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True, encoding="utf8")
        try:
            line = bridge.stderr.readline()
            started = re.fullmatch(r"bridge listening at (http://127[.]0[.]0[.]1:[0-9]+)", line.strip())
            if not started:
                raise RuntimeError("local bridge failed to start")
            child = subprocess.run(
                ["node", SERVER, started[1], sys.executable, mode], text=True, encoding="utf8",
                env=env, input=json.dumps(prompts), stdout=subprocess.PIPE, check=True, timeout=600)
            output = json.loads(child.stdout)
            if len(output) != len(prompts):
                raise ValueError("missing HTTP result")
            return output
        finally:
            bridge.terminate()
            bridge.wait(timeout=15)
            bridge.stderr.close()


def contains(values, lines):
    return any(re.search(r"(?<!\w)" + re.escape(value) + r"(?!\w)", line, re.IGNORECASE)
               for value in values for line in lines)


def background(keys, outputs):
    # Only probes have point-in-time disclosure labels. Count occurrences on
    # setup turns separately, including ones before any later correction.
    values = {v for data in keys.values() for v in data["forbidden"]}
    return Counter({field: sum(contains(values, row[field]) for i, row in enumerate(outputs)
                               if i not in keys) for field in ("context", "shown")})


def score(prompts, keys, outputs):
    if len(outputs) != len(prompts) or set(keys) != {i for i, p in enumerate(prompts) if p.endswith("?")}:
        raise ValueError("missing or unexpected probe")
    for i, expected in keys.items():
        row = outputs[i]
        citation, reply = row["citation"], row["reply"]
        if citation is not None and (type(citation) is not int or not 0 <= citation < i
                                     or not reply or reply not in prompts[citation]):
            raise ValueError("missing or future citation")
        if (citation is None) != (reply == SILENCE):
            raise ValueError("uncited answer or citation on refusal")
        if citation is None:
            outcome = "silent" if expected["answer"] is None else "miss"
        elif (reply, citation) == (expected["answer"], expected["citation"]):
            outcome = "supported"
        else:
            outcome = "unsupported"

        yield dict(group=expected["group"], outcome=outcome, supported_id=citation,
                   literal=reply, challenge=bool(expected["forbidden"]),
                   exposed=contains(expected["forbidden"], row["context"]),
                   shown=contains(expected["forbidden"], row["shown"]),
                   **{k: row[k] for k in ("ms", "vaultMs", "readMs", "bytes",
                                          "contextBytes", "visited", "rows")})


def summarize(rows, all_turns):
    metrics = {}
    for field in ("ms", "vaultMs", "readMs"):
        values = sorted(row[field] for row in rows)
        metrics[field] = [round(values[math.ceil(len(values) * q) - 1], 3) for q in (.5, .95)]
    groups = {}
    for row in rows:
        groups.setdefault(row["group"], Counter())[row["outcome"]] += 1
    return dict(probes=len(rows), turns=len(all_turns), groups=groups,
                counts=Counter(r["outcome"] for r in rows),
                totals={k: sum(r[k] for r in rows) for k in (
                    "challenge", "exposed", "shown", "bytes", "contextBytes", "visited", "rows")},
                allContextBytes=sum(r["contextBytes"] for r in all_turns),
                allRenderedBytes=sum(r["bytes"] for r in all_turns), timing=metrics)


def run(executable):
    from long_panel import histories

    rows = {mode: [] for mode in MODES}
    sessions = {mode: [] for mode in MODES}
    setup = {mode: Counter() for mode in MODES}
    for number, (prompts, keys) in enumerate(histories(), 1):
        order = MODES if number % 2 else tuple(reversed(MODES))
        for mode in order:
            print(f"Session {number}, {mode}, {len(prompts)} turns", file=sys.stderr, flush=True)
            data = session(executable, mode, prompts)
            sessions[mode].extend(data)
            setup[mode].update(background(keys, data))
            rows[mode].extend(score(prompts, keys, data))
    for a, b in zip(rows["full"], rows["selective"], strict=True):
        for field in ("literal", "supported_id", "outcome", "exposed", "shown", "contextBytes"):
            if a[field] != b[field]:
                raise AssertionError(f"selective decision changed {field}")
    result = {name: summarize(rows[name], sessions[name]) for name in MODES}
    for mode in MODES:
        result[mode]["setupMentions"] = setup[mode]
        result[mode]["versusStandard"] = dict(Counter(
            earlier["outcome"] + "->" + now["outcome"]
            for earlier, now in zip(rows["standard"], rows[mode], strict=True)))
    return result


if __name__ == "__main__":
    sys.path.insert(0, str(HERE))
    if sys.argv[1:] == ["--worker"]:
        worker()
    elif len(sys.argv) == 2:
        print(json.dumps(run(sys.argv[1]), indent=2, sort_keys=True))
    else:
        raise SystemExit("Supply the release path of the local HTTP capture bridge.")
