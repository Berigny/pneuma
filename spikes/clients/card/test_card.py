"""The capture-card probe's tests (E19-T04): the probe server over stdio,
its log, its local view's hash and call back, the eval's counting, and the
driver's turn records. Synthetic text only; nothing here starts a host.

    python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v

The view's tests run its script in Node. CI's macos job sets Node up; off
CI, without Node, they skip.
"""

import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import compare
import drive
import probe

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import check_workflow  # noqa: E402

# CI's macos job runs these tests by this command, through the test
# report's prefix (docs/contracts/ci.md, reading 58).
STEP = "python3 -I tools/test_report.py run python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py' -v"

UI_CAPS = {"extensions": {probe.UI_EXTENSION: {"mimeTypes": [probe.UI_MIME]}}}

# A synthetic answer, with a marker no log may hold.
ANSWER = "The kettle whistles because steam forces through a narrow hole (synthetic marker qz7-kettle)."


def sha(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def rpc(i, method, params=None):
    m = {"jsonrpc": "2.0", "id": i, "method": method}
    if params is not None:
        m["params"] = params
    return m


def init(caps=None, name="synthetic-host", version="9.9.9"):
    return {"protocolVersion": "2025-06-18", "capabilities": caps or {}, "clientInfo": {"name": name, "version": version}}


def read_log(folder):
    lines = []
    for f in sorted(os.listdir(folder)):
        with open(os.path.join(folder, f), encoding="utf-8") as fh:
            lines.extend(json.loads(l) for l in fh if l.strip())
    return lines


class Temp(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="card-probe-test-")
        self.cards = os.path.join(self.tmp, "cards")
        self.logs = []

    def tearDown(self):
        for log in self.logs:
            log.close()
        shutil.rmtree(self.tmp, ignore_errors=True)

    def probe(self, caps=None, name="synthetic-host", label="test"):
        p = probe.Probe(probe.Log(self.cards, label))
        self.logs.append(p.log)
        probe.handle(p, rpc(1, "initialize", init(caps, name)))
        return p

    def call(self, p, name, args, meta=None):
        params = {"name": name, "arguments": args}
        if meta is not None:
            params["_meta"] = meta
        return probe.handle(p, rpc(7, "tools/call", params))["result"]


class TestStdio(Temp):
    """The probe as a host starts it: a process speaking JSON-RPC lines."""

    def run_probe(self, messages):
        text = "".join(json.dumps(m) + "\n" for m in messages)
        out = subprocess.run(
            [sys.executable, str(HERE / "probe.py"), "--cards", self.cards, "--label", "stdio"],
            input=text, capture_output=True, text=True, timeout=60, check=True,
        )
        return [json.loads(l) for l in out.stdout.splitlines()]

    def test_a_host_without_views_gets_capture_answer_alone(self):
        out = self.run_probe([rpc(1, "initialize", init()), {"jsonrpc": "2.0", "method": "notifications/initialized"},
                              rpc(2, "tools/list")])
        self.assertEqual([a["id"] for a in out], [1, 2])
        self.assertEqual(out[0]["result"]["serverInfo"]["name"], probe.NAME)
        self.assertEqual([t["name"] for t in out[1]["result"]["tools"]], ["capture_answer"])

    def test_a_host_with_views_gets_the_app_only_tool_and_the_view(self):
        out = self.run_probe([rpc(1, "initialize", init(UI_CAPS)), rpc(2, "tools/list"), rpc(3, "resources/list"),
                              rpc(4, "resources/read", {"uri": probe.CARD_URI})])
        tools = {t["name"]: t for t in out[1]["result"]["tools"]}
        self.assertEqual(sorted(tools), ["capture_answer", "card_shown"])
        self.assertEqual(tools["capture_answer"]["_meta"]["ui"]["resourceUri"], probe.CARD_URI)
        self.assertEqual(tools["card_shown"]["_meta"]["ui"]["visibility"], ["app"])
        self.assertEqual(out[2]["result"]["resources"][0]["mimeType"], "text/html;profile=mcp-app")
        content = out[3]["result"]["contents"][0]
        self.assertTrue(content["uri"].startswith("ui://"))
        self.assertTrue(content["text"].startswith("<!DOCTYPE html>"))

    def test_unknown_methods_and_bad_lines_are_errors_not_crashes(self):
        text = "not json\n" + json.dumps(rpc(2, "server/discover", {"_meta": {}})) + "\n" + json.dumps(rpc(3, "ping")) + "\n"
        out = subprocess.run([sys.executable, str(HERE / "probe.py"), "--cards", self.cards],
                             input=text, capture_output=True, text=True, timeout=60, check=True)
        answers = [json.loads(l) for l in out.stdout.splitlines()]
        self.assertEqual(answers[0]["error"]["code"], -32700)
        self.assertEqual(answers[1]["error"]["code"], -32601)
        self.assertEqual(answers[2]["result"], {})

    def test_a_session_minted_by_one_process_is_known_to_the_next(self):
        # As Claude Desktop runs it: the chat window's process gets
        # capture-mode, the model's tool process gets capture_answer.
        minted = self.run_probe([rpc(1, "initialize", init(UI_CAPS, name="synthetic-window")),
                                 rpc(2, "prompts/get", {"name": "capture-mode"})])
        sid = re.search(r"session id is ([0-9a-f]+)", minted[1]["result"]["messages"][0]["content"]["text"]).group(1)
        written = self.run_probe([rpc(1, "initialize", init(name="synthetic-tools")),
                                  rpc(2, "tools/call", {"name": "capture_answer", "arguments": {"session_id": sid, "text": ANSWER}})])
        got = written[1]["result"]["structuredContent"]
        self.assertNotIn("why_not", got)
        self.assertIn("turn 1", got["why"])
        self.assertEqual(len(os.listdir(self.cards)), 2)

    def test_usage_errors_exit_2(self):
        out = subprocess.run([sys.executable, str(HERE / "probe.py")], capture_output=True, text=True, timeout=60)
        self.assertEqual(out.returncode, 2)
        self.assertEqual(out.stdout, "")


class TestCapture(Temp):
    """capture-mode, capture_answer and card_shown, and what the log keeps."""

    def test_capture_mode_mints_a_session_and_numbers_its_turns(self):
        p = self.probe()
        got = probe.handle(p, rpc(2, "prompts/get", {"name": "capture-mode", "arguments": {}}))["result"]
        sid = next(iter(p.sessions))
        self.assertIn(sid, got["messages"][0]["content"]["text"])
        a = self.call(p, "capture_answer", {"session_id": sid, "text": ANSWER})
        b = self.call(p, "capture_answer", {"session_id": sid, "text": "Second synthetic answer."})
        self.assertNotIn("why_not", a["structuredContent"])
        self.assertIn("turn 1", a["structuredContent"]["why"])
        self.assertIn("turn 2", b["structuredContent"]["why"])
        self.assertNotEqual(a["structuredContent"]["capture_id"], b["structuredContent"]["capture_id"])

    def test_an_unknown_session_is_written_collapsed(self):
        p = self.probe()
        r = self.call(p, "capture_answer", {"session_id": "not-minted", "text": ANSWER})
        self.assertEqual(r["structuredContent"]["why_not"], ["session-unknown"])
        self.assertNotIn("isError", r)

    def test_the_cards_hash_is_the_witness(self):
        p = self.probe(UI_CAPS)
        probe.handle(p, rpc(2, "prompts/get", {"name": "capture-mode"}))
        sid = next(iter(p.sessions))
        cid = self.call(p, "capture_answer", {"session_id": sid, "text": ANSWER})["structuredContent"]["capture_id"]
        good = self.call(p, "card_shown", {"capture_id": cid, "sha256": sha(ANSWER)})["structuredContent"]
        self.assertEqual(good["grade"], "thin")
        bad = self.call(p, "card_shown", {"capture_id": cid, "sha256": sha(ANSWER + " ")})["structuredContent"]
        self.assertEqual((bad["grade"], bad["why_not"]), ("collapsed", ["hash-differs"]))
        gone = self.call(p, "card_shown", {"capture_id": "nope", "sha256": sha(ANSWER)})
        self.assertTrue(gone["isError"])

    def test_a_card_of_an_unknown_session_stays_collapsed(self):
        p = self.probe(UI_CAPS)
        cid = self.call(p, "capture_answer", {"session_id": "x", "text": ANSWER})["structuredContent"]["capture_id"]
        r = self.call(p, "card_shown", {"capture_id": cid, "sha256": sha(ANSWER)})["structuredContent"]
        self.assertEqual((r["grade"], r["why_not"]), ("collapsed", ["session-unknown"]))

    def test_the_log_keeps_names_and_hashes_never_text(self):
        p = self.probe(UI_CAPS)
        probe.handle(p, rpc(2, "prompts/get", {"name": "capture-mode"}))
        sid = next(iter(p.sessions))
        self.call(p, "capture_answer", {"session_id": sid, "text": ANSWER, "place": "kitchen qz7-place"},
                  meta={"progressToken": 3, "vendor/toolUseId": "synthetic-1", "vendor/conversationId": "synthetic-2"})
        raw = "".join(Path(self.cards, f).read_text(encoding="utf-8") for f in os.listdir(self.cards))
        for secret in ("qz7-kettle", "qz7-place", "synthetic-1", "synthetic-2"):
            self.assertNotIn(secret, raw)
        call = next(e for e in read_log(self.cards) if e["event"] == "call")
        self.assertEqual(call["text_sha256"], sha(ANSWER))
        self.assertEqual(call["text_bytes"], len(ANSWER.encode("utf-8")))
        self.assertEqual(call["meta_keys"], ["progressToken", "vendor/conversationId", "vendor/toolUseId"])
        self.assertEqual(call["id_like"], ["vendor/conversationId", "vendor/toolUseId"])
        self.assertEqual(call["argument_keys"], ["place", "session_id", "text"])

    def test_initialize_records_the_host_and_hashes_id_variables(self):
        os.environ["SYNTHETIC_CHAT_ID"] = "synthetic-chat-qz7"
        try:
            self.probe(UI_CAPS, name="synthetic-desktop")
        finally:
            del os.environ["SYNTHETIC_CHAT_ID"]
        e = next(e for e in read_log(self.cards) if e["event"] == "initialize")
        self.assertEqual(e["client"], {"name": "synthetic-desktop", "version": "9.9.9"})
        self.assertTrue(e["ui_extension"])
        self.assertIn("SYNTHETIC_CHAT_ID", e["env_names"])
        self.assertEqual(e["env_id_sha256"]["SYNTHETIC_CHAT_ID"], sha("synthetic-chat-qz7"))
        raw = "".join(Path(self.cards, f).read_text(encoding="utf-8") for f in os.listdir(self.cards))
        self.assertNotIn("synthetic-chat-qz7", raw)


class TestProcesses(Temp):
    """One chat served by two processes over one folder, as Claude Desktop
    starts them: the window's process mints the session and gets the view's
    calls; the tool process gets capture_answer."""

    def two(self):
        window = self.probe(UI_CAPS, name="synthetic-window", label="window")
        tools = self.probe(name="synthetic-tools", label="tools")
        probe.handle(window, rpc(2, "prompts/get", {"name": "capture-mode"}))
        return window, tools, next(iter(window.sessions))

    def test_the_tool_process_knows_the_windows_session(self):
        window, tools, sid = self.two()
        a = self.call(tools, "capture_answer", {"session_id": sid, "text": ANSWER})["structuredContent"]
        b = self.call(tools, "capture_answer", {"session_id": sid, "text": "Second synthetic answer."})["structuredContent"]
        self.assertNotIn("why_not", a)
        self.assertIn("turn 1", a["why"])
        self.assertIn("turn 2", b["why"])
        call = next(e for e in read_log(self.cards) if e["event"] == "call")
        self.assertEqual((call["session_id"], call["session_known"], call["session_from"]), (sid, True, "sibling"))

    def test_turns_are_numbered_across_processes(self):
        window, tools, sid = self.two()
        self.call(tools, "capture_answer", {"session_id": sid, "text": "One."})
        self.call(tools, "capture_answer", {"session_id": sid, "text": "Two."})
        third = self.call(window, "capture_answer", {"session_id": sid, "text": "Three."})["structuredContent"]
        fourth = self.call(tools, "capture_answer", {"session_id": sid, "text": "Four."})["structuredContent"]
        self.assertIn("turn 3", third["why"])
        self.assertIn("turn 4", fourth["why"])
        own = [e for e in read_log(self.cards) if e["event"] == "call" and e["session_from"] == "this"]
        self.assertEqual(len(own), 1)

    def test_the_windows_card_finds_the_tool_processs_capture(self):
        window, tools, sid = self.two()
        cid = self.call(tools, "capture_answer", {"session_id": sid, "text": ANSWER})["structuredContent"]["capture_id"]
        good = self.call(window, "card_shown", {"capture_id": cid, "sha256": sha(ANSWER)})["structuredContent"]
        self.assertEqual(good["grade"], "thin")
        self.assertNotIn("why_not", good)
        bad = self.call(window, "card_shown", {"capture_id": cid, "sha256": sha(ANSWER + "!")})["structuredContent"]
        self.assertEqual((bad["grade"], bad["why_not"]), ("collapsed", ["hash-differs"]))
        shown = [e for e in read_log(self.cards) if e["event"] == "card_shown"]
        self.assertEqual([e["capture_from"] for e in shown], ["sibling", "sibling"])

    def test_an_unknown_session_stays_unknown_with_siblings(self):
        window, tools, sid = self.two()
        cid = self.call(tools, "capture_answer", {"session_id": sid + "0", "text": ANSWER})["structuredContent"]
        self.assertEqual(cid["why_not"], ["session-unknown"])
        r = self.call(window, "card_shown", {"capture_id": cid["capture_id"], "sha256": sha(ANSWER)})["structuredContent"]
        self.assertEqual((r["grade"], r["why_not"]), ("collapsed", ["session-unknown"]))
        gone = self.call(window, "card_shown", {"capture_id": "nope", "sha256": sha(ANSWER)})
        self.assertTrue(gone["isError"])

    def test_a_line_being_written_and_other_files_are_skipped(self):
        window, tools, sid = self.two()
        Path(self.cards, "partial.jsonl").write_text('{"event": "capture_mode", "session_id": "half', encoding="utf-8")
        Path(self.cards, "notes.txt").write_text(json.dumps({"event": "capture_mode", "session_id": "other"}) + "\n",
                                                 encoding="utf-8")
        Path(self.cards, "list.jsonl").write_text("[1, 2]\n", encoding="utf-8")
        self.assertNotIn("why_not", self.call(tools, "capture_answer", {"session_id": sid, "text": ANSWER})["structuredContent"])
        r = self.call(tools, "capture_answer", {"session_id": "other", "text": ANSWER})["structuredContent"]
        self.assertEqual(r["why_not"], ["session-unknown"])

    def test_the_log_still_keeps_no_text(self):
        window, tools, sid = self.two()
        cid = self.call(tools, "capture_answer", {"session_id": sid, "text": ANSWER})["structuredContent"]["capture_id"]
        self.call(window, "card_shown", {"capture_id": cid, "sha256": sha(ANSWER)})
        raw = "".join(Path(self.cards, f).read_text(encoding="utf-8") for f in os.listdir(self.cards))
        self.assertNotIn("qz7-kettle", raw)


VIEW_HARNESS = r"""
// A stand-in host for the view: it answers ui/initialize, sends the tool
// input and result once the view is initialized, and prints each message
// the view sends, one JSON line each.
const fs = require("fs");
const [html, input, toolResult] = [fs.readFileSync(process.argv[1], "utf8"), JSON.parse(process.argv[2]), JSON.parse(process.argv[3])];
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
const els = {};
const listeners = [];
const deliver = (m) => listeners.forEach((f) => f({ data: m }));
const parent = {
  postMessage(m) {
    console.log(JSON.stringify(m));
    if (m.method === "ui/initialize") {
      setTimeout(() => deliver({ jsonrpc: "2.0", id: m.id, result: { protocolVersion: "2026-01-26", hostInfo: { name: "stand-in", version: "0" }, hostCapabilities: { serverTools: {} }, hostContext: { theme: "light", toolInfo: { id: "t1", tool: {} } } } }));
    } else if (m.method === "ui/notifications/initialized") {
      setTimeout(() => { deliver({ jsonrpc: "2.0", method: "ui/notifications/tool-input", params: { arguments: input } }); deliver({ jsonrpc: "2.0", method: "ui/notifications/tool-result", params: toolResult }); });
    } else if (m.method === "tools/call") {
      setTimeout(() => deliver({ jsonrpc: "2.0", id: m.id, result: { structuredContent: { grade: "thin" } } }));
    }
  },
};
const document = {
  getElementById(id) { return els[id] || (els[id] = { textContent: "" }); },
  documentElement: { scrollWidth: 300, scrollHeight: 80 },
};
const window = { parent, addEventListener(t, f) { if (t === "message") listeners.push(f); } };
new Function("window", "document", script)(window, document);
setTimeout(() => console.log(JSON.stringify({ rendered: els.text.textContent, status: els.status.textContent })), 100);
"""

SHA_HARNESS = r"""
const fs = require("fs");
const html = fs.readFileSync(process.argv[1], "utf8");
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
const sha = new Function(script.slice(0, script.indexOf("var card =")) + "; return sha256Hex;")();
for (const s of JSON.parse(process.argv[2])) console.log(sha(s));
"""


def node():
    found = shutil.which("node")
    if found is None and os.environ.get("CI"):
        raise AssertionError("Node is needed for the view's tests in CI")
    return found


class TestView(Temp):
    """card.html, run in Node against a stand-in host."""

    def setUp(self):
        Temp.setUp(self)
        self.node = node()
        if self.node is None:
            self.skipTest("Node is not installed")

    def test_the_views_sha256_is_sha256(self):
        cases = ["", "a", "x" * 55, "x" * 56, "y" * 64, "z" * 1000, ANSWER, "café — \U0001F600\n\tend", "line\r\nline"]
        out = subprocess.run([self.node, "-e", SHA_HARNESS, "--", str(HERE / "card.html"), json.dumps(cases)],
                             capture_output=True, text=True, timeout=60, check=True)
        self.assertEqual(out.stdout.split(), [sha(c) for c in cases])

    def test_the_view_renders_the_input_and_calls_card_shown_with_its_hash(self):
        p = self.probe(UI_CAPS)
        probe.handle(p, rpc(2, "prompts/get", {"name": "capture-mode"}))
        sid = next(iter(p.sessions))
        text = "<b>not bold</b> " + ANSWER
        res = self.call(p, "capture_answer", {"session_id": sid, "text": text})
        out = subprocess.run([self.node, "-e", VIEW_HARNESS, "--", str(HERE / "card.html"),
                              json.dumps({"session_id": sid, "text": text}), json.dumps(res)],
                             capture_output=True, text=True, timeout=60, check=True)
        sent = [json.loads(l) for l in out.stdout.splitlines()]
        methods = [m.get("method") for m in sent]
        self.assertEqual(methods[0], "ui/initialize")
        self.assertEqual(sent[0]["params"]["protocolVersion"], "2026-01-26")
        self.assertIn("ui/notifications/initialized", methods)
        calls = [m for m in sent if m.get("method") == "tools/call"]
        self.assertEqual(len(calls), 1)
        args = calls[0]["params"]["arguments"]
        self.assertEqual(calls[0]["params"]["name"], "card_shown")
        self.assertEqual(args["sha256"], sha(text))
        self.assertEqual(args["view"]["host_name"], "stand-in")
        self.assertIn("toolInfo", args["view"]["context_keys"])
        self.assertEqual(sent[-1]["rendered"], text)
        self.assertIn("Grade: thin", sent[-1]["status"])
        back = self.call(p, "card_shown", args)["structuredContent"]
        self.assertEqual(back["grade"], "thin")

    def test_the_view_renders_text_as_text(self):
        html = (HERE / "card.html").read_text(encoding="utf-8")
        for unsafe in ("innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "fetch(", "XMLHttpRequest",
                       "WebSocket", "localStorage", "sessionStorage", "<link", "src="):
            self.assertNotIn(unsafe, html)


def turn(chat, k, answer, calls, sid="s1", raw=None):
    return {
        "kind": "turn", "chat": chat, "turn": k,
        "answer_sha256": sha(raw if raw is not None else answer), "answer_stripped_sha256": sha(answer.strip()),
        "answer_bytes": len(answer), "answer_empty": answer.strip() == "",
        "calls": [{"text_sha256": sha(t), "text_stripped_sha256": sha(t.strip()), "session_ok": ok} for t, ok in calls],
        "text_after_call": False, "other_tool_calls": 0, "result_error": False,
    }


class TestCompare(Temp):
    """The counting, on a synthetic log and synthetic answers."""

    def write_cards(self, sid, texts, host="synthetic-host"):
        p = self.probe(name=host)
        p.sessions[sid] = 0
        p.log.write("capture_mode", session_id=sid)
        for t in texts:
            self.call(p, "capture_answer", {"session_id": sid, "text": t}, meta={"progressToken": 1})

    def write_answers(self, name, lines):
        folder = os.path.join(self.tmp, "answers")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, name), "w", encoding="utf-8") as f:
            for l in lines:
                f.write(json.dumps(l) + "\n")

    def run_compare(self):
        buf = io.StringIO()
        old = sys.stdout
        sys.stdout = buf
        try:
            self.assertEqual(compare.main(["--cards", self.cards]), 0)
        finally:
            sys.stdout = old
        return buf.getvalue()

    def test_the_lower_bound(self):
        self.assertAlmostEqual(compare.lower_bound(60, 60), 0.05 ** (1 / 60), places=6)
        self.assertGreater(compare.lower_bound(60, 60), 0.95)
        self.assertLess(compare.lower_bound(58, 60), 0.95)
        self.assertEqual(compare.lower_bound(0, 10), 0.0)

    def test_each_reason_is_counted_once(self):
        a = ["Answer one.", "Answer two.", "Answer three.", "Answer four.", "Answer five.", "Answer six."]
        self.write_cards("s1", ["Answer one.\n", "Answer two.", "Answer two.", "Answer four.", "Answer five, said again."])
        header = {"kind": "chat", "chat": "chat-01", "session_id": "s1", "host": {"name": "synthetic-host", "version": "9.9.9"},
                  "capture_mode_listed": True, "capture_mode_reached_server": True, "capture_mode_calls": 0, "host_session_sha256": ""}
        self.write_answers("chat-01.jsonl", [
            header,
            turn("chat-01", 1, a[0], [(a[0] + "\n", True)], raw=a[0]),  # single, equal after trimming
            turn("chat-01", 2, a[1], [(a[1], True), (a[1], True)]),  # two calls
            turn("chat-01", 3, a[2], []),  # no call
            turn("chat-01", 4, a[3], [(a[3], False)]),  # wrong session
            turn("chat-01", 5, a[4], [("Answer five, said again.", True)]),  # text differs
            turn("chat-01", 6, "", [(a[5], True)]),  # no answer before the call
        ])
        out = self.run_compare()
        self.assertIn("host: synthetic-host 9.9.9", out)
        self.assertIn("turns run: 6", out)
        self.assertIn("single writes: 1\n", out)
        self.assertIn("rate: 16.7%", out)
        self.assertIn("against 95%: below", out)
        for reason in ("no answer before the call 1", "no call 1", "two or more calls 1", "wrong session id 1", "text differs 1"):
            self.assertIn(reason, out)
        self.assertIn("single writes byte-equal before trimming: 0", out)
        self.assertIn("tools/call _meta: progressToken", out)
        self.assertIn("view reached the server (card_shown): 0 calls, 0 hashes matched, 0 of captures another process wrote", out)
        self.assertIn("with a session minted by another process: 0", out)

    def test_a_full_run_meets_the_threshold(self):
        texts = ["Synthetic answer %d." % i for i in range(60)]
        self.write_cards("s2", texts)
        header = {"kind": "chat", "chat": "c", "session_id": "s2", "host": {}, "capture_mode_listed": True,
                  "capture_mode_reached_server": True, "capture_mode_calls": 0, "host_session_sha256": ""}
        self.write_answers("c.jsonl", [header] + [turn("c", i + 1, t, [(t, True)], sid="s2") for i, t in enumerate(texts)])
        out = self.run_compare()
        self.assertIn("single writes: 60", out)
        self.assertIn("rate: 100.0%, one-sided 95% lower bound 95.1%; against 95%: meets", out)

    def test_replies_copied_by_hand_match_by_hash_and_never_print(self):
        self.write_cards("s3", ["Copied answer qz7 one.", "Copied answer qz7 two.", "A paraphrase."])
        folder = os.path.join(self.tmp, "answers", "s3")
        os.makedirs(folder)
        for i, t in enumerate(["Copied answer qz7 one.\n", "Copied answer qz7 two.", "Copied answer qz7 three."]):
            Path(folder, "%02d.txt" % (i + 1)).write_text(t, encoding="utf-8")
        out = self.run_compare()
        self.assertNotIn("qz7", out)
        self.assertIn("turns run: 3", out)
        self.assertIn("single writes: 2", out)
        self.assertIn("turns matched by hash alone: 3; calls beyond the turns: 0", out)

    def test_calls_and_cards_through_another_process_are_counted(self):
        window = self.probe(UI_CAPS, name="synthetic-window", label="window")
        tools = self.probe(name="synthetic-tools", label="tools")
        probe.handle(window, rpc(2, "prompts/get", {"name": "capture-mode"}))
        sid = next(iter(window.sessions))
        cid = self.call(tools, "capture_answer", {"session_id": sid, "text": ANSWER})["structuredContent"]["capture_id"]
        self.call(window, "card_shown", {"capture_id": cid, "sha256": sha(ANSWER)})
        out = self.run_compare()
        self.assertIn("capture_answer calls: 1 (with an unknown session id: 0; with a session minted by another process: 1)", out)
        self.assertIn("view reached the server (card_shown): 1 calls, 1 hashes matched, 1 of captures another process wrote", out)

    def test_sessions_are_listed_for_the_owner(self):
        self.write_cards("s4", [])
        buf = io.StringIO()
        old = sys.stdout
        sys.stdout = buf
        try:
            compare.main(["--cards", self.cards, "--sessions"])
        finally:
            sys.stdout = old
        self.assertEqual(buf.getvalue(), "s4  synthetic-host 9.9.9\n")


class TestDrive(unittest.TestCase):
    """The driver's pieces that need no host."""

    def test_a_turns_record_holds_hashes_and_counts(self):
        events = [
            {"type": "system", "subtype": "init"},
            {"type": "assistant", "message": {"content": [{"type": "text", "text": ANSWER}]}},
            {"type": "assistant", "message": {"content": [{"type": "tool_use", "name": drive.CAPTURE_TOOL,
                                                           "input": {"session_id": "s1", "text": ANSWER}}]}},
            {"type": "user", "message": {"content": [{"type": "tool_result"}]}},
            {"type": "assistant", "message": {"content": [{"type": "text", "text": "Saved."}]}},
            {"type": "result", "is_error": False},
        ]
        r = drive.turn_record("chat-01", 1, events, "s1")
        self.assertEqual(r["answer_stripped_sha256"], sha(ANSWER))
        self.assertEqual(len(r["calls"]), 1)
        self.assertTrue(r["calls"][0]["session_ok"])
        self.assertTrue(r["text_after_call"])
        self.assertNotIn("qz7", json.dumps(r))
        self.assertIsNone(compare.judge(r, [{"text_sha256": sha(ANSWER)}]))
        self.assertFalse(drive.turn_record("chat-01", 1, events, None)["calls"][0]["session_ok"])

    def test_the_driver_refuses_folders_in_the_repository(self):
        self.assertTrue(drive.inside(str(HERE), str(ROOT)))
        self.assertFalse(drive.inside(tempfile.gettempdir(), str(ROOT)))
        self.assertEqual(drive.main(["--claude", "x", "--out", str(HERE / "out"), "--work", "/nonexistent-card-work"]), 2)

    def test_the_hosts_environment_is_clean(self):
        os.environ["CLAUDE_CODE_SESSION_ID"] = "synthetic"
        try:
            env = drive.clean_env("/opt/x/claude")
        finally:
            del os.environ["CLAUDE_CODE_SESSION_ID"]
        self.assertFalse([n for n in env if re.search("CLAUDE|ANTHROPIC", n)])
        self.assertTrue(env["PATH"].startswith("/opt/x"))

    def test_the_command_allows_the_capture_tool_alone(self):
        cmd = drive.command("claude", "/tmp/c.json")
        self.assertIn("--no-session-persistence", cmd)
        self.assertIn("--strict-mcp-config", cmd)
        self.assertIn("--tools=", cmd)
        self.assertEqual(cmd[cmd.index("--allowedTools") + 1], "mcp__card__capture_answer")

    def test_the_scripted_turns_are_sixty_in_ten_chats(self):
        chats = json.loads((HERE / "turns.json").read_text(encoding="utf-8"))["chats"]
        self.assertEqual(len(chats), 10)
        self.assertEqual(sum(len(c["turns"]) for c in chats), 60)
        self.assertEqual(len(set(t for c in chats for t in c["turns"])), 60)


class TestCi(unittest.TestCase):
    def test_ci_s_macos_job_runs_these_tests(self):
        jobs = check_workflow.load((ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8"))["jobs"]
        steps = [s for s in jobs["macos"]["steps"] if s.get("run") == STEP]
        self.assertEqual(len(steps), 1)
        for key in ("if", "continue-on-error", "shell"):
            self.assertNotIn(key, steps[0])



class TestTurnBinding(Temp):
    def setUp(self):
        super().setUp()
        self.first = self.probe(label="one")
        self.other = self.probe(label="two")
        self.first.prompts_get({"name": "capture-mode"})
        self.sid = next(iter(self.first.sessions))

    def capture(self, server, turn, text=ANSWER):
        args = {"session_id": self.sid, "text": text}
        return self.call(server, "capture_answer", args, {"pneuma/turn": turn})["structuredContent"]["capture_id"]

    def events(self, kind):
        return [e for e in self.first.log.siblings(include_self=True) if e.get("event") == kind]

    def test_session_turn_and_normalised_text_bound_retries_across_servers(self):
        first = self.capture(self.first, "t1")
        self.assertEqual(first, self.capture(self.other, "t1", "  " + ANSWER + " "))
        self.assertNotEqual(first, self.capture(self.first, "t1", ANSWER + " corrected"))
        self.assertNotEqual(first, self.capture(self.first, "t2"))
        self.assertEqual("multiple", self.other.post_turn(self.sid, "t1"))
        self.first.prompts_get({"name": "capture-mode"})
        self.sid = list(self.first.sessions)[-1]
        self.assertNotEqual(first, self.capture(self.other, "t1"))
        self.assertEqual(4, len(self.events("call")))
        self.assertEqual(1, len(self.events("repeat")))

    def test_post_turn_is_idempotent_across_servers_and_never_writes_a_reply(self):
        self.assertEqual("uncovered", self.other.post_turn(self.sid, None))
        self.assertEqual("uncovered", self.other.post_turn("unknown", "t1"))
        self.assertEqual("missing", self.first.post_turn(self.sid, "t1"))
        self.assertEqual("missing", self.other.post_turn(self.sid, "t1"))
        self.capture(self.other, "t2")
        self.capture(self.other, "t2")
        self.assertEqual("single", self.first.post_turn(self.sid, "t2"))
        self.assertEqual(2, len(self.events("post_turn")))
        self.assertEqual(1, len(self.events("call")))

    def test_post_turn_hook_repeats_in_separate_processes(self):
        self.capture(self.first, "t1")
        for turn, expected in [("t1", "single"), ("t2", "missing"), ("t2", "missing")]:
            out = subprocess.run([sys.executable, "-B", str(HERE / "probe.py"), "--cards",
                                  self.cards, "--post-turn"],
                                 input=json.dumps({"session_id": self.sid, "turn_id": turn}),
                                 text=True, capture_output=True, check=True)
            self.assertEqual(expected, out.stdout.strip())
        self.assertEqual(2, len(self.events("post_turn")))

    def test_replay_of_published_counts_keeps_different_text_and_missing_answers(self):
        # Reconstruct categories, not the untracked original raw chat logs.
        call = {"session_ok": True, "text_sha256": sha(ANSWER), "text_stripped_sha256": sha(ANSWER)}
        changed = dict(call, text_sha256=sha("other"), text_stripped_sha256=sha("other"))
        base = {"calls": [call], "answer_stripped_sha256": sha(ANSWER)}
        turns = [base]*52 + [dict(base, calls=[call, call])]*5
        turns += [dict(base, calls=[call, changed, changed])] + [dict(base, answer_empty=True)]*2
        self.assertEqual(52, sum(compare.judge(t, [call, changed]) is None for t in turns))
        self.assertEqual(57, sum(compare.judge(compare.folded_turn(t), [call, changed]) is None for t in turns))
        unknown = dict(call, session_ok=False)
        self.assertEqual(2, len(compare.folded_turn(dict(base, calls=[call, unknown]))["calls"]))


# One run of the eval's sixty scripted turns in headless Claude Code, kept as
# the probe and the driver wrote it: names, counts and hashes, no text
# (E49-T02). SHA256SUMS lists each file; pinning it pins them all.
RECORDED = HERE / "recorded" / "20261226"
PLAIN = re.compile(r"^[A-Za-z0-9_./:-]{0,80}$")


class TestRecordedRun(unittest.TestCase):
    def listed(self):
        out = {}
        for line in (RECORDED / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
            digest, name = line.split("  ", 1)
            out[name] = digest
        return out

    def test_the_recorded_files_are_the_listed_ones(self):
        listed = self.listed()
        found = sorted(p.relative_to(RECORDED).as_posix() for p in RECORDED.rglob("*.jsonl"))
        self.assertEqual(sorted(listed), found)
        self.assertEqual(20, len(found))
        for name, digest in listed.items():
            # A checkout may turn each line's end into two bytes; the list is of the one-byte form.
            data = (RECORDED / name).read_bytes().replace(b"\r\n", b"\n")
            self.assertEqual(digest, hashlib.sha256(data).hexdigest(), name)

    def test_the_recorded_run_keeps_no_text(self):
        def walk(value):
            if isinstance(value, dict):
                for k, v in value.items():
                    walk(k)
                    walk(v)
            elif isinstance(value, list):
                for v in value:
                    walk(v)
            elif isinstance(value, str):
                self.assertRegex(value, PLAIN)
        for name in self.listed():
            for line in (RECORDED / name).read_text(encoding="utf-8").splitlines():
                if line.strip():
                    walk(json.loads(line))

    def test_a_replay_of_the_recorded_run_gives_the_folded_rate(self):
        hosts, session_host, calls = compare.read_cards(str(RECORDED / "cards"))
        compare.read_answers(str(RECORDED / "answers"), hosts, session_host, calls)
        self.assertEqual(1, len(hosts))
        h = next(iter(hosts.values()))
        self.assertEqual(("claude-code", 10, 60), (h.name, h.chats, h.turns))
        # Every turn was one write before the fold, so the fold had nothing
        # to join: the folded rate is the unfolded one, and no repeat event
        # was logged.
        self.assertEqual((60, 60, 60, 0), (h.single, h.fold_turns, h.after_fold, h.repeats))
        self.assertEqual(0, sum(h.failures.values()))
        self.assertEqual(60, h.calls)

    def test_the_fold_joins_a_recorded_turns_repeat_and_keeps_other_text(self):
        # The recorded run has no repeat, so make one from its own first
        # turn: the same call twice folds to one write, and a call with
        # other text stays a second write.
        lines = [json.loads(l) for l in (RECORDED / "answers" / "chat-01.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
        turn = next(r for r in lines if r.get("kind") == "turn")
        call = turn["calls"][0]
        server = [{"text_sha256": call["text_sha256"]}]
        twice = dict(turn, calls=[call, dict(call)])
        self.assertEqual("two or more calls", compare.judge(twice, server))
        self.assertIsNone(compare.judge(compare.folded_turn(twice), server))
        other = dict(call, text_sha256=sha("other"), text_stripped_sha256=sha("other"))
        mixed = dict(turn, calls=[call, other])
        self.assertEqual("two or more calls", compare.judge(compare.folded_turn(mixed), server))


if __name__ == "__main__":
    unittest.main()
