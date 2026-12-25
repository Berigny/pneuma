"""The capture-card probe server (E19-T04): an MCP server over stdio, with
the `capture-mode` prompt, the `capture_answer` tool, its local view and the
view's app-only `card_shown`.

    python3 probe.py --cards DIR [--label NAME]

Standard library only, Python 3.9 or later, so a host can start it with the
Mac's own `/usr/bin/python3`. Standard output carries the protocol alone.

It writes nothing of a chat. Each server process appends one line per event
to its own file in DIR: the method names a host sends and the names of the
fields each message carries, the host's name and version, the session ids
this probe mints, and for each capture the sha256 and byte count of its
text, never the text. `compare.py` reads the folder.

A host may start more than one process for one chat: Claude Desktop starts
one for the chat window, which gets `capture-mode` and the view's
`card_shown`, and another for the model's tool calls, which gets
`capture_answer`. So a session id or capture id this process does not hold
is looked up in the other processes' files in DIR before it is called
unknown, and a session's turns are numbered across all of them.

The probe only checks hosts; the server that ships is Epic 24's.
"""

import hashlib
import json
import os
import re
import secrets
import sqlite3
from contextlib import contextmanager
import sys
import time

VERSION = "0.1.0"
NAME = "pneuma-card-probe"

# MCP revisions the probe answers in. A host that asks for another is
# answered in the newest, as the protocol allows.
PROTOCOLS = ("2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25")

# The MCP Apps extension, revision 2026-01-26.
UI_EXTENSION = "io.modelcontextprotocol/ui"
UI_MIME = "text/html;profile=mcp-app"
CARD_URI = "ui://pneuma-card-probe/card.html"
CARD_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "card.html")

INSTRUCTIONS = (
    "A probe server with synthetic data. After the person runs the "
    "capture-mode prompt in a chat, call capture_answer once after each "
    "answer you give in that chat, with the chat's session id and text equal "
    "to your answer exactly as you gave it."
)

CAPTURE_MODE_TEXT = (
    "Capture mode is on for this chat. Its session id is {sid}. From your "
    "next answer on, after each answer you give in this chat, call "
    "capture_answer once, with session_id {sid} and text equal to your "
    "answer exactly as you gave it, then end your turn without more text. "
    "Do not capture this message's reply: reply to it with only "
    "\"Capture mode is on.\""
)

# Names that may carry a host's own chat, conversation, message, thread or
# turn id. compare.py lists the field names that match, never their values.
ID_NAME = re.compile(r"(chat|conversation|message|thread|session|turn|request|tool.?use|call).*id|^id$", re.I)

# Environment variable names worth listing, never their values.
ENV_NAME = re.compile(r"CLAUDE|ANTHROPIC|OPENAI|CHATGPT|MCP|SESSION|CHAT|CONVERSATION|THREAD", re.I)

# Environment variables that may carry the host's chat or session id. The
# log keeps the sha256 of each value, so a driver that knows the id can tell
# whether it was passed, and never the value.
ENV_ID = re.compile(r"(SESSION|CHAT|CONVERSATION|THREAD|MESSAGE)_?ID$", re.I)

CAPTURE_TOOL = {
    "name": "capture_answer",
    "title": "Capture this answer",
    "description": (
        "Save the answer you just gave in this chat, after the person ran "
        "capture-mode. Call it once per answer, with the chat's session_id "
        "and text equal to your answer exactly as you gave it. Returns "
        "{capture_id, why, why_not?}."
    ),
    "inputSchema": {
        "type": "object",
        "properties": {
            "session_id": {"type": "string", "description": "The session id capture-mode gave this chat."},
            "text": {"type": "string", "description": "Your answer, exactly as you gave it."},
            "place": {"type": "string", "description": "Optional: where the answer belongs."},
        },
        "required": ["session_id", "text"],
        "additionalProperties": False,
    },
    "_meta": {"ui": {"resourceUri": CARD_URI, "visibility": ["model", "app"]}},
}

CARD_SHOWN_TOOL = {
    "name": "card_shown",
    "title": "Card shown",
    "description": "Called by the capture card's view, never by the model: the sha256 of the text the card rendered.",
    "inputSchema": {
        "type": "object",
        "properties": {
            "capture_id": {"type": "string"},
            "sha256": {"type": "string", "description": "Lowercase hex sha256 of the rendered text's UTF-8 bytes."},
            "view": {"type": "object", "description": "What the view saw of its host: names and versions only."},
        },
        "required": ["capture_id", "sha256"],
    },
    "_meta": {"ui": {"visibility": ["app"]}},
}

CAPTURE_MODE_PROMPT = {
    "name": "capture-mode",
    "title": "Capture mode",
    "description": "Turn capture on for this chat: the chat gets a new session id.",
    "arguments": [],
}


def sha256_hex(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def keys(value):
    """The sorted key names of a JSON object, or [] for anything else."""
    return sorted(value) if isinstance(value, dict) else []


def id_like(names):
    return sorted(n for n in names if ID_NAME.search(n))


class Log:
    """One file per server process, one JSON line per event, flushed at once."""

    def __init__(self, folder, label):
        os.makedirs(folder, mode=0o700, exist_ok=True)
        stamp = time.strftime("%Y%m%dT%H%M%S", time.gmtime())
        safe = re.sub(r"[^A-Za-z0-9_.-]", "-", label or "run")
        self.folder = folder
        self.path = os.path.join(folder, "%s-%s-%d.jsonl" % (safe, stamp, os.getpid()))
        self.file = open(self.path, "a", encoding="utf-8")

    def write(self, event, **fields):
        fields["event"] = event
        fields["at"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
        self.file.write(json.dumps(fields, sort_keys=True) + "\n")
        self.file.flush()

    def close(self):
        self.file.close()

    @contextmanager
    def turn_events(self):
        # Serialize readers and writers across processes. The log is the
        # source of truth. A lock failure must never grant a second write.
        lock = sqlite3.connect(os.path.join(self.folder, ".turn-lock"))
        try:
            lock.execute("BEGIN IMMEDIATE")
            yield self.siblings(include_self=True)
        finally:
            lock.close()

    def siblings(self, include_self=False):
        """The events in the other processes' files in this folder, in file
        name order. A line still being written, or one that is not JSON, is
        skipped."""
        events = []
        for name in sorted(os.listdir(self.folder)):
            path = os.path.join(self.folder, name)
            if not name.endswith(".jsonl") or (not include_self and os.path.abspath(path) == os.path.abspath(self.path)):
                continue
            try:
                with open(path, encoding="utf-8") as f:
                    lines = f.readlines()
            except OSError:
                continue
            for line in lines:
                try:
                    e = json.loads(line)
                except ValueError:
                    continue
                if isinstance(e, dict):
                    events.append(e)
        return events


class Probe:
    """The server's state: the host it serves, the sessions it minted and
    the captures written."""

    def __init__(self, log):
        self.log = log
        self.ui = False
        self.client = {}
        self.sessions = {}  # session id minted here -> turns written here
        self.written = {}  # session id minted here or in another process -> turns written here
        self.captures = {}  # capture id written here -> {session_id, text_sha256, known}

    # -- the other processes ----------------------------------------------

    def sibling_session(self, sid):
        """Whether another process minted sid, and the turns it and any
        other process wrote for it."""
        minted, turns = False, 0
        for e in self.log.siblings():
            if e.get("event") == "capture_mode" and e.get("session_id") == sid:
                minted = True
            elif e.get("event") == "call" and e.get("session_known") and e.get("session_id") == sid:
                turns += 1
        return minted, turns

    def sibling_capture(self, cid):
        """The capture another process wrote under cid, or None."""
        for e in self.log.siblings():
            if e.get("event") == "call" and e.get("outcome") == "written" and e.get("capture_id") == cid:
                return {"session_id": e.get("session_id", ""), "text_sha256": e.get("text_sha256", ""),
                        "known": bool(e.get("session_known"))}
        return None

    # -- requests ---------------------------------------------------------

    def initialize(self, params):
        caps = params.get("capabilities") if isinstance(params.get("capabilities"), dict) else {}
        ext = caps.get("extensions") if isinstance(caps.get("extensions"), dict) else {}
        ui = ext.get(UI_EXTENSION) if isinstance(ext.get(UI_EXTENSION), dict) else None
        mimes = ui.get("mimeTypes") if ui and isinstance(ui.get("mimeTypes"), list) else []
        self.ui = UI_MIME in mimes
        info = params.get("clientInfo") if isinstance(params.get("clientInfo"), dict) else {}
        self.client = {"name": str(info.get("name", "")), "version": str(info.get("version", ""))}
        asked = params.get("protocolVersion")
        version = asked if asked in PROTOCOLS else PROTOCOLS[-1]
        self.log.write(
            "initialize",
            client=self.client,
            client_info_keys=keys(info),
            protocol_asked=str(asked),
            protocol=version,
            capability_keys=keys(caps),
            extension_keys=keys(ext),
            ui_extension=ui is not None,
            ui_mime_types=[str(m) for m in mimes],
            env_names=sorted(n for n in os.environ if ENV_NAME.search(n)),
            env_id_sha256={n: sha256_hex(v) for n, v in sorted(os.environ.items()) if ENV_ID.search(n)},
        )
        return {
            "protocolVersion": version,
            "capabilities": {
                "tools": {"listChanged": False},
                "prompts": {"listChanged": False},
                "resources": {"listChanged": False},
            },
            "serverInfo": {"name": NAME, "version": VERSION},
            "instructions": INSTRUCTIONS,
        }

    def tools_list(self, _params):
        # The app-only tool is listed only to a host that renders views,
        # which keeps it out of the model's list (MCP Apps, visibility).
        tools = [CAPTURE_TOOL, CARD_SHOWN_TOOL] if self.ui else [CAPTURE_TOOL]
        return {"tools": tools}

    def prompts_list(self, _params):
        return {"prompts": [CAPTURE_MODE_PROMPT]}

    def prompts_get(self, params):
        if params.get("name") != "capture-mode":
            raise RpcError(-32602, "unknown prompt")
        sid = secrets.token_hex(8)
        self.sessions[sid] = 0
        self.log.write("capture_mode", session_id=sid)
        text = CAPTURE_MODE_TEXT.format(sid=sid)
        return {
            "description": "Capture mode is on for this chat.",
            "messages": [{"role": "user", "content": {"type": "text", "text": text}}],
        }

    def resources_list(self, _params):
        return {
            "resources": [
                {"uri": CARD_URI, "name": "capture card", "mimeType": UI_MIME, "_meta": {"ui": {"prefersBorder": True}}}
            ]
        }

    def resources_read(self, params):
        if params.get("uri") != CARD_URI:
            raise RpcError(-32002, "resource not found")
        with open(CARD_FILE, encoding="utf-8") as f:
            html = f.read()
        self.log.write("card_read", bytes=len(html.encode("utf-8")))
        return {"contents": [{"uri": CARD_URI, "mimeType": UI_MIME, "text": html, "_meta": {"ui": {"prefersBorder": True}}}]}

    def tools_call(self, params):
        name = params.get("name")
        args = params.get("arguments") if isinstance(params.get("arguments"), dict) else {}
        meta = params.get("_meta") if isinstance(params.get("_meta"), dict) else {}
        carried = dict(
            tool=str(name),
            param_keys=keys(params),
            argument_keys=keys(args),
            meta_keys=keys(meta),
            id_like=id_like(keys(params) + keys(meta)),
        )
        if name == "capture_answer":
            turn_id = meta.get("pneuma/turn")
            if isinstance(turn_id, str) and turn_id.strip():
                return self.keyed_capture(args, carried, turn_id)
            return self.capture_answer(args, carried)
        if name == "card_shown":
            return self.card_shown(args, carried)
        self.log.write("call", outcome="unknown-tool", **carried)
        return result({"why": "No such tool.", "why_not": ["unknown-tool"]}, error=True)

    def keyed_capture(self, args, carried, turn_id):
        sid, text = args.get("session_id"), args.get("text")
        if not isinstance(sid, str) or not isinstance(text, str):
            return self.capture_answer(args, carried)
        token = sha256_hex(turn_id)
        with self.log.turn_events() as events:
            if any(e.get("event") == "capture_mode" and e.get("session_id") == sid for e in events):
                for e in events:
                    if (e.get("event") == "call" and e.get("outcome") == "written"
                            and e.get("session_id") == sid and e.get("turn_sha256") == token
                            and e.get("text_stripped_sha256") == sha256_hex(text.strip())):
                        cid = e["capture_id"]
                        self.log.write("repeat", session_id=sid, capture_id=cid, turn_sha256=token)
                        return result({"capture_id": cid, "why": "Already captured for this turn."})
                carried["turn_sha256"] = token
            return self.capture_answer(args, carried)

    def post_turn(self, sid, turn_id):
        """Called once the host reports completion. A miss never writes text."""
        if not isinstance(turn_id, str) or not turn_id.strip():
            return "uncovered"
        token = sha256_hex(turn_id)
        with self.log.turn_events() as events:
            same = [e for e in events if e.get("session_id") == sid]
            if not any(e.get("event") == "capture_mode" for e in same):
                return "uncovered"
            bound = [e for e in same if e.get("turn_sha256") == token]
            for e in bound:
                if e.get("event") == "post_turn":
                    return e["outcome"]
            count = sum(e.get("event") == "call" and e.get("outcome") == "written" for e in bound)
            outcome = "missing" if not count else "single" if count == 1 else "multiple"
            self.log.write("post_turn", session_id=sid, turn_sha256=token, outcome=outcome)
            return outcome

    def capture_answer(self, args, carried):
        sid = args.get("session_id")
        text = args.get("text")
        if not isinstance(text, str) or not isinstance(sid, str):
            self.log.write("call", outcome="bad-arguments", **carried)
            return result({"why": "session_id and text are strings.", "why_not": ["bad-arguments"]}, error=True)
        # A session minted here or in another process is known. Its turns
        # are numbered across every process that wrote one.
        minted_here = sid in self.sessions
        minted_there, turns_there = self.sibling_session(sid)
        known = minted_here or minted_there
        if known:
            self.written[sid] = self.written.get(sid, 0) + 1
            if minted_here:
                self.sessions[sid] = self.written[sid]
            turn = self.written[sid] + turns_there
        else:
            turn = 0
        session_from = "this" if minted_here else "sibling" if minted_there else ""
        cid = secrets.token_hex(6)
        digest = sha256_hex(text)
        self.captures[cid] = {"session_id": sid, "text_sha256": digest, "known": known}
        self.log.write(
            "call",
            outcome="written",
            capture_id=cid,
            session_id=sid if known else "",
            session_known=known,
            session_from=session_from,
            turn=turn,
            text_sha256=digest,
            text_stripped_sha256=sha256_hex(text.strip()),
            text_bytes=len(text.encode("utf-8")),
            **carried
        )
        out = {
            "capture_id": cid,
            "why": ("Written as turn %d of this chat; collapsed until its card is shown." % turn)
            if known
            else "Written, collapsed: the session id is not one capture-mode gave.",
        }
        if not known:
            out["why_not"] = ["session-unknown"]
        return result(out)

    def card_shown(self, args, carried):
        cid = args.get("capture_id")
        got = args.get("sha256")
        view = args.get("view") if isinstance(args.get("view"), dict) else {}
        cap = self.captures.get(cid) if isinstance(cid, str) else None
        capture_from = "this" if cap is not None else ""
        if cap is None and isinstance(cid, str):
            cap = self.sibling_capture(cid)
            capture_from = "sibling" if cap is not None else ""
        seen = dict(
            view_keys=keys(view),
            view_host={"name": str(view.get("host_name", "")), "version": str(view.get("host_version", ""))},
            view_context_keys=[str(k) for k in view.get("context_keys", [])] if isinstance(view.get("context_keys"), list) else [],
            view_tool_info_keys=[str(k) for k in view.get("tool_info_keys", [])]
            if isinstance(view.get("tool_info_keys"), list)
            else [],
        )
        if cap is None:
            self.log.write("card_shown", outcome="capture-unknown", matches=False, **dict(carried, **seen))
            return result({"grade": "unknown", "why": "No such capture.", "why_not": ["capture-unknown"]}, error=True)
        matches = isinstance(got, str) and got.lower() == cap["text_sha256"]
        why_not = []
        if not matches:
            why_not.append("hash-differs")
        if not cap["known"]:
            why_not.append("session-unknown")
        grade = "thin" if not why_not else "collapsed"
        self.log.write("card_shown", outcome="shown", capture_id=cid, capture_from=capture_from, matches=matches, grade=grade,
                       **dict(carried, **seen))
        out = {
            "grade": grade,
            "why": "The card's hash matches the capture: its witness."
            if matches
            else "The card's hash differs from the capture's.",
        }
        if why_not:
            out["why_not"] = why_not
        return result(out)


class RpcError(Exception):
    def __init__(self, code, message):
        Exception.__init__(self, message)
        self.code = code
        self.message = message


def result(structured, error=False):
    out = {"content": [{"type": "text", "text": json.dumps(structured, sort_keys=True)}], "structuredContent": structured}
    if error:
        out["isError"] = True
    return out


def handle(probe, message):
    """The answer to one JSON-RPC message, or None for a notification or a
    response."""
    if not isinstance(message, dict):
        return {"jsonrpc": "2.0", "id": None, "error": {"code": -32600, "message": "invalid request"}}
    method = message.get("method")
    params = message.get("params") if isinstance(message.get("params"), dict) else {}
    has_id = "id" in message
    if not isinstance(method, str):
        return None  # a response to nothing the probe asked
    meta = params.get("_meta") if isinstance(params.get("_meta"), dict) else {}
    probe.log.write(
        "message",
        method=method,
        request=has_id,
        param_keys=keys(params),
        meta_keys=keys(meta),
        id_like=id_like(keys(params) + keys(meta)),
    )
    if not has_id:
        return None
    routes = {
        "initialize": probe.initialize,
        "ping": lambda _p: {},
        "tools/list": probe.tools_list,
        "tools/call": probe.tools_call,
        "prompts/list": probe.prompts_list,
        "prompts/get": probe.prompts_get,
        "resources/list": probe.resources_list,
        "resources/read": probe.resources_read,
        "resources/templates/list": lambda _p: {"resourceTemplates": []},
        "logging/setLevel": lambda _p: {},
    }
    route = routes.get(method)
    try:
        if route is None:
            raise RpcError(-32601, "method not found")
        return {"jsonrpc": "2.0", "id": message["id"], "result": route(params)}
    except RpcError as e:
        return {"jsonrpc": "2.0", "id": message["id"], "error": {"code": e.code, "message": e.message}}


def serve(probe, stdin, stdout):
    for line in stdin:
        line = line.strip()
        if not line:
            continue
        try:
            message = json.loads(line)
        except ValueError:
            answer = {"jsonrpc": "2.0", "id": None, "error": {"code": -32700, "message": "parse error"}}
        else:
            answer = handle(probe, message)
        if answer is not None:
            stdout.write(json.dumps(answer) + "\n")
            stdout.flush()


USAGE = "usage: probe.py --cards DIR [--label NAME] [--post-turn]"


def main(argv):
    cards, label, post = None, "run", False
    it = iter(argv)
    for a in it:
        if a == "--post-turn":
            post = True
        elif a == "--cards":
            cards = next(it, None)
        elif a == "--label":
            label = next(it, None)
        elif a in ("-h", "--help"):
            sys.stderr.write(USAGE + "\n")
            return 0
        else:
            sys.stderr.write("probe.py: unknown argument %r\n%s\n" % (a, USAGE))
            return 2
    if not cards or not label:
        sys.stderr.write(USAGE + "\n")
        return 2
    probe = Probe(Log(os.path.expanduser(cards), label))
    probe.log.write("start", version=VERSION, python=sys.version.split()[0])
    if post:
        try:
            event = json.load(sys.stdin)
            if not isinstance(event, dict) or not isinstance(event.get("session_id"), str):
                raise ValueError("missing session")
            outcome = probe.post_turn(event["session_id"], event.get("turn_id"))
            print(outcome)
            return 0 if outcome != "uncovered" else 2
        except (ValueError, OSError, sqlite3.Error):
            return 2
        finally:
            probe.log.close()
    serve(probe, sys.stdin, sys.stdout)
    probe.log.write("end")
    probe.log.close()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
