"""Compare what the probe hook caught: displayed text against Stop's message.

    python3 -B spikes/clients/compare.py --runs "$HOME/pneuma-probe/claude-code"

--runs is the folder chats.py wrote, or its runs/ folder. For each scripted
turn it reports, per Stop, whether the text the MessageDisplay hook showed
equals Stop's `last_assistant_message` byte for byte, raw and after the
witness normalisation (foundation section 12, question 8: CRLF and CR become
LF, runs of U+0020 become one, then U+0020 and LF are trimmed at both ends),
and the same for the text the client wrote as its answer; and how long each
hook took. It also lists each hook event's field names, and from the
transcript the client names, counts that show missed turns, rewinds and
copied history.

It writes ids, counts, byte counts, enum values, field names and the first
differing byte offset. It never writes a prompt, a reply, a tool's input or
output, or any other text from a chat. Standard library only.
"""

import argparse
import json
import os
import sys
from pathlib import Path

PROBE = "pneuma-client-probe/0"
CLI = "pneuma-client-cli/0"
# A Stop that arrives later than this after the displayed text's last flush
# fails the latency check: turn close would wait on it.
LATENCY_BOUND_MS = 2000


# --- normalisation, as crates/pneuma-match/src/norm.rs ------------------

def normalise(text, norm="witness"):
    """The compare or witness normalisation of `text` (a str)."""
    if norm not in ("compare", "witness"):
        raise ValueError(norm)
    out = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c == "\r":
            if i + 1 < n and text[i + 1] == "\n":
                i += 1
            out.append("\n")
        elif c == " " and out and out[-1] == " ":
            pass
        else:
            out.append(c)
        i += 1
    s = "".join(out)
    if norm == "witness":
        s = s.strip(" \n")
    return s


def first_diff(a, b):
    """The first byte offset where `a` and `b` (bytes) differ, or None."""
    for i, (x, y) in enumerate(zip(a, b)):
        if x != y:
            return i
    if len(a) != len(b):
        return min(len(a), len(b))
    return None


def verdict(a, b):
    """'equal', or 'differ@<offset>', for two texts compared as UTF-8."""
    at = first_diff(a.encode("utf-8"), b.encode("utf-8"))
    return "equal" if at is None else "differ@%d" % at


# --- reading the runs ---------------------------------------------------

def load_run(folder):
    """The probe's events in arrival order, and the step's cli.json if any."""
    events, cli = [], None
    for path in sorted(folder.glob("*.json")):
        try:
            record = json.loads(path.read_text(encoding="utf-8"))
        except ValueError:
            continue
        if record.get("format") == PROBE:
            events.append(record)
        elif record.get("format") == CLI:
            cli = record
    events.sort(key=lambda r: r["received_ns"])
    return events, cli


def runs_folder(path):
    path = Path(path)
    return path / "runs" if (path / "runs").is_dir() else path


def kind(record):
    return record["input"].get("hook_event_name", "unknown")


def displays(events):
    """Each displayed message: its text from the MessageDisplay deltas in
    index order, its ids, when its last flush arrived, and whether every
    index from 0 to the final one arrived exactly once."""
    out = {}
    for r in events:
        e = r["input"]
        if kind(r) != "MessageDisplay":
            continue
        m = out.setdefault(e.get("message_id"), {
            "message_id": e.get("message_id"), "turn_id": e.get("turn_id"),
            "prompt_id": e.get("prompt_id"), "parts": {}, "final_ns": None, "last": None})
        m["parts"].setdefault(e.get("index"), []).append(e.get("delta", ""))
        if e.get("final"):
            m["final_ns"] = r["received_ns"]
            m["last"] = e.get("index")
    for m in out.values():
        idx = m["parts"]
        m["whole"] = (m["last"] is not None and sorted(idx) == list(range(m["last"] + 1))
                      and all(len(v) == 1 for v in idx.values()))
        m["text"] = "".join(idx[k][0] for k in sorted(idx, key=lambda k: -1 if k is None else k))
    return out


def ms(a_ns, b_ns):
    """b - a in whole milliseconds, as a decimal string."""
    return str((b_ns - a_ns) // 1_000_000)


def turn_rows(run, events, cli):
    """One row per Stop (or StopFailure), keyed by its prompt id."""
    shown = displays(events)
    rows = []
    for r in events:
        if kind(r) not in ("Stop", "StopFailure"):
            continue
        e = r["input"]
        earlier = [m for m in shown.values()
                   if m["final_ns"] is not None and m["final_ns"] <= r["received_ns"]
                   and m["prompt_id"] == e.get("prompt_id")]
        stop = e.get("last_assistant_message")
        row = {"run": run, "event": kind(r), "session": e.get("session_id"),
               "prompt": e.get("prompt_id") or "not-given",
               "stop_active": str(bool(e.get("stop_hook_active"))).lower()}
        if stop is None:
            row["stop_bytes"] = "not-given"
        else:
            row["stop_bytes"] = str(len(stop.encode("utf-8")))
        if not earlier:
            row["display"] = "none"
        else:
            m = max(earlier, key=lambda m: m["final_ns"])
            row.update({"display": m["message_id"], "display_whole": str(m["whole"]).lower(),
                        "display_bytes": str(len(m["text"].encode("utf-8"))),
                        "after_display_ms": ms(m["final_ns"], r["received_ns"])})
            if stop is not None:
                row["raw"] = verdict(m["text"], stop)
                row["witness"] = verdict(normalise(m["text"]), normalise(stop))
        if cli is not None:
            row["before_exit_ms"] = ms(r["received_ns"], cli["ended_ns"])
        rows.append(row)
    return rows


def answer_row(run, events, cli):
    """The client's own answer (its JSON `result`) against the last Stop."""
    if cli is None or not isinstance(cli.get("answer"), dict):
        return None
    result = cli["answer"].get("result")
    stops = [r for r in events if kind(r) in ("Stop", "StopFailure")]
    row = {"run": run, "exit": str(cli.get("exit")), "how": cli.get("how", ""),
           "session": cli["answer"].get("session_id", "not-given"),
           "is_error": str(bool(cli["answer"].get("is_error"))).lower()}
    if result is None or not stops:
        row["answer"] = "not-compared"
        return row
    stop = stops[-1]["input"].get("last_assistant_message")
    row["answer_bytes"] = str(len(result.encode("utf-8")))
    if stop is None:
        row["answer"] = "not-compared"
    else:
        row["raw"] = verdict(result, stop)
        row["witness"] = verdict(normalise(result), normalise(stop))
    return row


def fields(all_events):
    """Each hook event's field names, over every run: top level, and one
    level into objects as `outer.inner`."""
    out = {}
    for r in all_events:
        names = out.setdefault(kind(r), set())
        for k, v in r["input"].items():
            names.add(k)
            if isinstance(v, dict):
                names.update("%s.%s" % (k, j) for j in v)
    return out


def values(all_events, event, field):
    """The values an enum-like field took on one event, with counts. Only
    for fields whose values come from a fixed set the client defines."""
    out = {}
    for r in all_events:
        if kind(r) == event:
            v = r["input"].get(field, "not-given")
            out[str(v)] = out.get(str(v), 0) + 1
    return out


# --- the transcript -----------------------------------------------------

def read_jsonl(path):
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if isinstance(e, dict):
                out.append(e)
    return out


def is_prompt(e):
    """A transcript entry for a prompt: a user entry with a prompt id that
    is not a tool result or a meta entry."""
    if e.get("type") != "user" or not e.get("promptId") or e.get("isMeta"):
        return False
    content = (e.get("message") or {}).get("content")
    if isinstance(content, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in content):
        return False
    return True


def index_range(values):
    """A counter's range as "first..last" and the numbers missing inside it."""
    index = sorted(values - {None})
    gaps = [i for i in range(index[0], index[-1] + 1) if i not in index] if index else []
    return ("%s..%s" % (index[0], index[-1]) if index else "not-given"), len(gaps)


def transcript_counts(entries, session, captured, elsewhere=None):
    """Counts from one transcript: its prompts, those the probe did not
    catch, gaps in the client's prompt and turn counters, turn numbers that
    two prompts share, prompts that share a parent entry, entries with two
    or more children (a rewind or an edit branches there), entries carrying
    another session's id, entries whose uuid is also in another transcript
    (copied history; `elsewhere` maps a uuid to the other sessions holding
    it), and field names that name a parent or a fork."""
    prompts = [e for e in entries if is_prompt(e)]
    ids = []
    for e in prompts:
        if e["promptId"] not in ids:
            ids.append(e["promptId"])
    prompt_index, index_gaps = index_range({(e.get("turnPosition") or {}).get("promptIndex") for e in prompts})
    turns = {}
    for e in prompts:
        turns.setdefault((e.get("turnPosition") or {}).get("turnIndex"), set()).add(e["promptId"])
    turn_index, turn_gaps = index_range(set(turns))
    children = {}
    for e in entries:
        if e.get("uuid") and e.get("parentUuid"):
            children[e["parentUuid"]] = children.get(e["parentUuid"], 0) + 1
    elsewhere = elsewhere or {}
    shared = [e for e in entries if e.get("uuid") in elsewhere]
    parents = {}
    for e in prompts:
        parents.setdefault(e.get("parentUuid"), set()).add(e["promptId"])
    lineage = set()
    for e in entries:
        for k in e:
            low = k.lower()
            if "parent" in low and k != "parentUuid" or "fork" in low or "logical" in low:
                lineage.add(k)
    return {
        "prompts": len(ids),
        "missed": sum(1 for i in ids if i not in captured),
        "prompt_index": prompt_index,
        "index_gaps": index_gaps,
        "turn_index": turn_index,
        "turn_gaps": turn_gaps,
        "turn_repeats": sum(1 for k, v in turns.items() if k is not None and len(v) > 1),
        "sharing_parent": sum(len(v) for v in parents.values() if len(v) > 1),
        "branch_points": sum(1 for n in children.values() if n > 1),
        "other_session_entries": sum(1 for e in entries if e.get("sessionId") not in (None, session)),
        "shared_entries": len(shared),
        "shared_with": ",".join(sorted({s for e in shared for s in elsewhere[e["uuid"]]})) or "none",
        "lineage_fields": ",".join(sorted(lineage)) or "none",
        "origin_fields": ",".join(sorted({k for e in prompts for k in e
                                          if k in ("promptSource", "turnOrigin", "userType", "entrypoint")})) or "none",
        "model_field": "message.model" if any(isinstance(e.get("message"), dict) and "model" in e["message"]
                                              for e in entries if e.get("type") == "assistant") else "not-given",
    }


def origin_values(entries):
    """The prompt-origin values on the transcript's prompts, with counts."""
    out = {}
    for e in entries:
        if is_prompt(e):
            key = "%s/%s" % (e.get("promptSource", "not-given"), e.get("turnOrigin", "not-given"))
            out[key] = out.get(key, 0) + 1
    return out


# --- report -------------------------------------------------------------

def line(tag, row):
    return tag + " " + " ".join("%s=%s" % (k, v) for k, v in row.items())


def report(runs, read_transcripts=True):
    """The report's lines."""
    out = ["client-probe compare/0"]
    everything = []
    latency_ok, latency_seen = True, False
    transcripts = {}
    for folder in sorted(p for p in runs.iterdir() if p.is_dir()):
        events, cli = load_run(folder)
        everything += events
        run = folder.name
        counts = {}
        for r in events:
            counts[kind(r)] = counts.get(kind(r), 0) + 1
        out.append(line("run", {"run": run, "events": len(events),
                                **{k: counts[k] for k in sorted(counts)}}))
        for row in turn_rows(run, events, cli):
            out.append(line("stop", row))
            if row["event"] == "Stop" and "after_display_ms" in row:
                latency_seen = True
                if int(row["after_display_ms"]) > LATENCY_BOUND_MS or int(row.get("before_exit_ms", "0")) < 0:
                    latency_ok = False
        a = answer_row(run, events, cli)
        if a is not None:
            out.append(line("answer", a))
        for r in events:
            path = r["input"].get("transcript_path")
            if path:
                transcripts.setdefault((r["input"].get("session_id"), path), set())
    captured = {}
    for r in everything:
        if kind(r) == "UserPromptSubmit" and r["input"].get("prompt_id"):
            captured.setdefault(r["input"].get("session_id"), set()).add(r["input"]["prompt_id"])
    for name, names in sorted(fields(everything).items()):
        out.append("fields %s %s" % (name, ",".join(sorted(names))))
    for event, field in (("SessionStart", "source"), ("UserPromptSubmit", "source"),
                         ("SessionStart", "model"), ("SessionEnd", "reason"),
                         ("PreCompact", "trigger"), ("StopFailure", "error")):
        v = values(everything, event, field)
        if v:
            shown = v if field != "model" else {("given" if k != "not-given" else k): n for k, n in v.items()}
            out.append("values %s.%s %s" % (event, field, " ".join("%s=%d" % kv for kv in sorted(shown.items()))))
    if read_transcripts:
        read = {}
        for (session, path) in sorted(transcripts):
            if os.path.exists(path):
                read[(session, path)] = read_jsonl(path)
        holders = {}
        for (session, _), entries in read.items():
            for e in entries:
                if e.get("uuid"):
                    holders.setdefault(e["uuid"], set()).add(session)
        for (session, path) in sorted(transcripts):
            if (session, path) not in read:
                out.append(line("transcript", {"session": session, "file": "absent"}))
                continue
            entries = read[(session, path)]
            elsewhere = {u: h - {session} for u, h in holders.items() if h - {session}}
            c = transcript_counts(entries, session, captured.get(session, set()), elsewhere)
            out.append(line("transcript", {"session": session, **c}))
            o = origin_values(entries)
            out.append("origins %s %s" % (session, " ".join("%s=%d" % kv for kv in sorted(o.items())) or "none"))
    out.append("latency %s bound_ms=%d" % (("pass" if latency_ok else "fail") if latency_seen else "not-run",
                                          LATENCY_BOUND_MS))
    return out


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--runs", required=True, help="the folder chats.py wrote, or its runs/ folder")
    p.add_argument("--no-transcripts", action="store_true", help="do not read the transcripts the hooks name")
    a = p.parse_args(argv)
    runs = runs_folder(a.runs)
    if not runs.is_dir():
        sys.stderr.write("compare: %s is not a folder\n" % runs)
        return 2
    for text in report(runs, not a.no_transcripts):
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
