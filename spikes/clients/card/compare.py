"""Count the restatement eval and what each host passed (E19-T04).

    python3 -B compare.py --cards DIR [--answers DIR] [--sessions]

Reads the probe's log (--cards) and the answers (--answers, by default the
folder `answers` beside --cards), and prints, per host: the turns run, the
single writes, the rate against 95% with its one-sided 95% lower bound,
whether the view reached the server, and the names of the fields each
message carried. It prints counts, names and versions, never text. The
procedure is the README's.

Answers come in two forms:

- `<chat>.jsonl` from drive.py: a chat line, then one line per turn with the
  hashes of the answer shown and of each capture_answer call in that turn.
- `<session id>/<NN>.txt` written by hand for a host with no driver: each
  reply, copied with the host's copy button, one file per turn in order.
  compare.py hashes them and never prints them.

Standard library only. Exit 0, or 2 on a usage error.
"""

import hashlib
import json
import math
import os
import sys

THRESHOLD = 0.95

REASONS = (
    "no answer before the call",
    "no call",
    "two or more calls",
    "wrong session id",
    "text differs",
    "call not in the server's log",
)


def sha256_hex(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def lower_bound(single, turns, alpha=0.05):
    """The one-sided Clopper-Pearson lower bound on the rate: the p at which
    `single` or more of `turns` has probability alpha."""
    if turns == 0 or single == 0:
        return 0.0

    def tail(p):
        return sum(math.comb(turns, k) * p ** k * (1 - p) ** (turns - k) for k in range(single, turns + 1))

    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if tail(mid) < alpha:
            lo = mid
        else:
            hi = mid
    return lo


class Host:
    def __init__(self, name, version):
        self.name, self.version = name, version
        self.processes = 0
        self.protocols = set()
        self.methods = set()
        self.init_param_keys = set()
        self.capability_keys = set()
        self.extension_keys = set()
        self.client_info_keys = set()
        self.ui = set()
        self.env_names = set()
        self.env_id = {}  # env name -> set of value hashes
        self.call_param_keys = set()
        self.call_meta_keys = set()
        self.call_id_like = set()
        self.sessions = set()
        self.calls = 0
        self.unknown_session_calls = 0
        self.sibling_session_calls = 0
        self.card_reads = 0
        self.card_shown = 0
        self.card_matches = 0
        self.sibling_cards = 0
        self.view_context_keys = set()
        self.view_tool_info_keys = set()
        self.view_hosts = set()
        # turns
        self.turns = 0
        self.single = 0
        self.repeats = self.after_fold = self.fold_turns = 0
        self.raw_equal = 0
        self.failures = dict((r, 0) for r in REASONS)
        self.text_after_call = 0
        self.other_tool_calls = 0
        self.by_hash = 0
        self.extra_calls = 0
        self.chats = 0
        self.capture_mode_listed = 0
        self.capture_mode_reached = 0
        self.capture_mode_calls = 0
        self.host_session_passed = 0
        self.host_session_checked = 0


def read_cards(folder):
    """Hosts by (name, version); sessions and calls by session id."""
    hosts, session_host, calls = {}, {}, {}
    for name in sorted(os.listdir(folder)):
        if not name.endswith(".jsonl"):
            continue
        events = []
        with open(os.path.join(folder, name), encoding="utf-8") as f:
            for line in f:
                line = line.strip()
                if line:
                    events.append(json.loads(line))
        init = next((e for e in events if e.get("event") == "initialize"), None)
        client = (init or {}).get("client") or {}
        key = (client.get("name") or "unknown", client.get("version") or "")
        h = hosts.setdefault(key, Host(*key))
        h.processes += 1
        if init:
            h.protocols.add(init.get("protocol_asked", ""))
            h.capability_keys.update(init.get("capability_keys", []))
            h.extension_keys.update(init.get("extension_keys", []))
            h.client_info_keys.update(init.get("client_info_keys", []))
            h.ui.add(bool(init.get("ui_extension")))
            h.env_names.update(init.get("env_names", []))
            for n, v in (init.get("env_id_sha256") or {}).items():
                h.env_id.setdefault(n, set()).add(v)
        for e in events:
            ev = e.get("event")
            if ev == "message":
                h.methods.add(e.get("method", ""))
                if e.get("method") == "initialize":
                    h.init_param_keys.update(e.get("param_keys", []))
            elif ev == "capture_mode":
                h.sessions.add(e["session_id"])
                session_host[e["session_id"]] = key
            elif ev == "card_read":
                h.card_reads += 1
            elif ev == "call" and e.get("tool") == "capture_answer":
                h.calls += 1
                h.call_param_keys.update(e.get("param_keys", []))
                h.call_meta_keys.update(e.get("meta_keys", []))
                h.call_id_like.update(e.get("id_like", []))
                if e.get("session_known"):
                    calls.setdefault(e["session_id"], []).append(e)
                    h.sibling_session_calls += 1 if e.get("session_from") == "sibling" else 0
                else:
                    h.unknown_session_calls += 1
            elif ev == "repeat":
                h.repeats += 1
            elif ev == "card_shown":
                h.card_shown += 1
                h.card_matches += 1 if e.get("matches") else 0
                h.sibling_cards += 1 if e.get("capture_from") == "sibling" else 0
                h.view_context_keys.update(e.get("view_context_keys", []))
                h.view_tool_info_keys.update(e.get("view_tool_info_keys", []))
                vh = e.get("view_host") or {}
                if vh.get("name"):
                    h.view_hosts.add("%s %s" % (vh.get("name"), vh.get("version", "")))
    return hosts, session_host, calls


def judge(turn, server_calls):
    """The reason a driver's turn is not a single write, or None."""
    if turn.get("answer_empty"):
        return "no answer before the call"
    cs = turn.get("calls", [])
    if not cs:
        return "no call"
    if len(cs) > 1:
        return "two or more calls"
    c = cs[0]
    if not c.get("session_ok"):
        return "wrong session id"
    if c.get("text_stripped_sha256") != turn.get("answer_stripped_sha256"):
        return "text differs"
    if c.get("text_sha256") not in set(s.get("text_sha256") for s in server_calls):
        return "call not in the server's log"
    return None


def folded_turn(turn):
    """Only driver-delimited calls in one turn, retaining first text hashes."""
    kept, seen = [], set()
    for call in turn.get("calls", []):
        digest = call.get("text_stripped_sha256")
        if digest and call.get("session_ok"):
            if digest in seen:
                continue
            seen.add(digest)
        kept.append(call)
    return dict(turn, calls=kept)


def read_answers(folder, hosts, session_host, calls):
    if not folder or not os.path.isdir(folder):
        return
    for name in sorted(os.listdir(folder)):
        path = os.path.join(folder, name)
        if name.endswith(".jsonl"):
            lines = []
            with open(path, encoding="utf-8") as f:
                for line in f:
                    if line.strip():
                        lines.append(json.loads(line))
            header = next((r for r in lines if r.get("kind") == "chat"), None)
            if header is None:
                continue
            sid = header.get("session_id") or ""
            hk = session_host.get(sid)
            if hk is None:
                hv = header.get("host") or {}
                hk = (hv.get("name") or "unknown", hv.get("version") or "")
                hosts.setdefault(hk, Host(*hk))
            h = hosts[hk]
            h.chats += 1
            h.capture_mode_listed += 1 if header.get("capture_mode_listed") else 0
            h.capture_mode_reached += 1 if header.get("capture_mode_reached_server") else 0
            h.capture_mode_calls += int(header.get("capture_mode_calls", 0))
            if header.get("host_session_sha256"):
                h.host_session_checked += 1
                if any(header["host_session_sha256"] in v for v in h.env_id.values()):
                    h.host_session_passed += 1
            server_calls = calls.get(sid, [])
            for t in (r for r in lines if r.get("kind") == "turn"):
                h.turns += 1
                h.text_after_call += 1 if t.get("text_after_call") else 0
                h.other_tool_calls += int(t.get("other_tool_calls", 0))
                h.fold_turns += 1
                if judge(folded_turn(t), server_calls) is None:
                    h.after_fold += 1
                why = judge(t, server_calls)
                if why is None:
                    h.single += 1
                    if t["calls"][0].get("text_sha256") == t.get("answer_sha256"):
                        h.raw_equal += 1
                else:
                    h.failures[why] += 1
        elif os.path.isdir(path) and name in session_host:
            # Replies copied by hand for one session: matched by hash.
            h = hosts[session_host[name]]
            h.chats += 1
            server_calls = calls.get(name, [])
            texts = []
            for f in sorted(os.listdir(path)):
                if f.endswith(".txt"):
                    with open(os.path.join(path, f), encoding="utf-8") as fh:
                        texts.append(fh.read())
            matched = 0
            for text in texts:
                h.turns += 1
                h.by_hash += 1
                hits = [c for c in server_calls if c.get("text_stripped_sha256") == sha256_hex(text.strip())]
                if len(hits) == 1:
                    matched += 1
                    if hits[0].get("text_sha256") == sha256_hex(text):
                        h.raw_equal += 1
                elif not hits:
                    h.failures["no call" if not server_calls else "text differs"] += 1
                else:
                    h.failures["two or more calls"] += 1
            extra = max(0, len(server_calls) - len(texts))
            h.extra_calls += extra
            h.single += max(0, matched - extra)
            h.failures["two or more calls"] += min(extra, matched)


def names(values):
    return ", ".join(sorted(v for v in values if v)) or "none"


def report(hosts):
    out = []
    for key in sorted(hosts):
        h = hosts[key]
        out.append("host: %s %s" % (h.name, h.version))
        out.append("  server processes: %d" % h.processes)
        out.append("  protocol asked: %s" % names(h.protocols))
        out.append("  methods sent: %s" % names(h.methods))
        out.append("  initialize params: %s" % names(h.init_param_keys))
        out.append("  clientInfo fields: %s" % names(h.client_info_keys))
        out.append("  capabilities: %s" % names(h.capability_keys))
        out.append("  extensions: %s" % names(h.extension_keys))
        out.append("  ui extension declared: %s" % ("yes" if True in h.ui else "no"))
        out.append("  environment names: %s" % names(h.env_names))
        out.append("  environment id names: %s" % names(h.env_id))
        if h.host_session_checked:
            out.append("  host's session id in the environment: %d of %d chats" % (h.host_session_passed, h.host_session_checked))
        out.append("  capture-mode: listed in %d of %d chats, reached the server in %d, sessions minted %d, captures of its own reply %d"
                   % (h.capture_mode_listed, h.chats, h.capture_mode_reached, len(h.sessions), h.capture_mode_calls))
        out.append("  capture_answer calls: %d (with an unknown session id: %d; with a session minted by another process: %d)"
                   % (h.calls, h.unknown_session_calls, h.sibling_session_calls))
        out.append("  tools/call params: %s" % names(h.call_param_keys))
        out.append("  tools/call _meta: %s" % names(h.call_meta_keys))
        out.append("  id-like names in calls: %s" % names(h.call_id_like))
        out.append("  view resource read: %d times" % h.card_reads)
        out.append("  view reached the server (card_shown): %d calls, %d hashes matched, %d of captures another process wrote"
                   % (h.card_shown, h.card_matches, h.sibling_cards))
        if h.card_shown:
            out.append("  view's host: %s; host context fields: %s; toolInfo fields: %s"
                       % (names(h.view_hosts), names(h.view_context_keys), names(h.view_tool_info_keys)))
        if h.turns:
            rate = h.single / h.turns
            lb = lower_bound(h.single, h.turns)
            out.append("  turns run: %d" % h.turns)
            out.append("  single writes: %d" % h.single)
            if h.fold_turns:
                out.append("  after folding, pre-call only: %d/%d; live repeats folded: %d" %
                           (h.after_fold, h.fold_turns, h.repeats))
            out.append("  rate: %.1f%%, one-sided 95%% lower bound %.1f%%; against 95%%: %s"
                       % (100 * rate, 100 * lb, "meets" if rate >= THRESHOLD else "below"))
            out.append("  not single: " + "; ".join("%s %d" % (r, h.failures[r]) for r in REASONS))
            out.append("  single writes byte-equal before trimming: %d" % h.raw_equal)
            out.append("  turns with text after the call: %d; other tool calls: %d" % (h.text_after_call, h.other_tool_calls))
            if h.by_hash:
                out.append("  turns matched by hash alone: %d; calls beyond the turns: %d" % (h.by_hash, h.extra_calls))
        else:
            out.append("  turns run: 0")
    return "\n".join(out) + "\n"


def sessions(hosts):
    out = []
    for key in sorted(hosts):
        for sid in sorted(hosts[key].sessions):
            out.append("%s  %s %s" % (sid, key[0], key[1]))
    return "\n".join(out) + "\n"


USAGE = "usage: compare.py --cards DIR [--answers DIR] [--sessions]"


def main(argv):
    cards, answers, list_sessions = None, None, False
    it = iter(argv)
    for a in it:
        if a == "--cards":
            cards = next(it, None)
        elif a == "--answers":
            answers = next(it, None)
        elif a == "--sessions":
            list_sessions = True
        else:
            sys.stderr.write("compare.py: unknown argument %r\n%s\n" % (a, USAGE))
            return 2
    if not cards or not os.path.isdir(os.path.expanduser(cards)):
        sys.stderr.write(USAGE + "\n")
        return 2
    cards = os.path.expanduser(cards)
    if answers is None:
        answers = os.path.join(os.path.dirname(os.path.abspath(cards)), "answers")
    hosts, session_host, calls = read_cards(cards)
    if list_sessions:
        sys.stdout.write(sessions(hosts))
        return 0
    read_answers(os.path.expanduser(answers), hosts, session_host, calls)
    sys.stdout.write(report(hosts))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
