"""Exercise the installed Windows trial with two ephemeral app-server threads.

Run from the repository after install.ps1. Only synthetic fixtures reach the
trial vault. No model turn, network service or real transcript is needed.
"""
import argparse
import json
import os
from pathlib import Path
import queue
import shutil
import subprocess
import tempfile
import threading
import time
import uuid

ROOT = Path(__file__).resolve().parents[2]
TRIAL = Path(os.environ["LOCALAPPDATA"]) / "Pneuma" / "DesktopTrial"
TOOLS = {"capture_answer", "recall", "get", "verify", "why", "reconcile", "handover"}
SKILLS = {"recall", "remember", "investigate", "reconcile", "handover"}


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


def seed(project, session, answer):
    # Independent scripted transcript and Stop payload. No host data.
    transcript = project / "fixture.jsonl"
    rows = [
        {"type": "session_meta", "payload": {"id": session}},
        {"type": "turn_context", "payload": {"turn_id": "one"}},
        {"type": "response_item", "payload": {
            "type": "message", "role": "assistant", "phase": "final_answer",
            "content": [{"type": "output_text", "text": answer}],
        }},
    ]
    transcript.write_text("\n".join(map(json.dumps, rows)), encoding="utf-8")
    digest = (TRIAL / "active.sha256").read_text(encoding="ascii")
    require(len(digest) == 64 and all(c in "0123456789ABCDEF" for c in digest), "release")
    for event in ["UserPromptSubmit", "Stop", "SessionEnd"]:
        payload = dict(hook_event_name=event, session_id=session, turn_id="one",
                       prompt="Which day is the lighthouse inspection?",
                       last_assistant_message=answer, transcript_path=str(transcript))
        subprocess.run([TRIAL / f"pneuma-{digest}.exe", "hook", "--client", "codex-cli",
                        "--vault", TRIAL / "trial-v1"], input=json.dumps(payload).encode(),
                       check=True, timeout=10)


class Harness:
    def __init__(self, process):
        self.process = process
        self.seq = 0
        self.messages = queue.Queue()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        try:
            for line in self.process.stdout:
                self.messages.put(json.loads(line))
        finally:
            self.messages.put(None)

    def rpc(self, method, **params):
        self.seq += 1
        request = dict(jsonrpc="2.0", method=method, params=params)
        if method != "initialized":
            request["id"] = self.seq
        self.process.stdin.write(json.dumps(request) + "\n")
        self.process.stdin.flush()
        deadline = time.monotonic() + 30
        while "id" in request:
            reply = self.messages.get(timeout=max(0, deadline - time.monotonic()))
            require(reply, "app server disconnected")
            if reply.get("id") == self.seq and "method" not in reply:
                require("result" in reply, "app server refused " + method)
                return reply["result"]

    def connect(self, project):
        self.rpc("initialize", clientInfo=dict(name="pneuma_trial", version="0.1.0"),
                 capabilities=dict(experimentalApi=True))
        self.rpc("initialized")
        skills = self.rpc("skills/list", cwds=[str(project)], forceReload=True)
        names = {s["name"] for row in skills["data"] for s in row["skills"]}
        require({"pneuma:" + name for name in SKILLS} <= names, "missing skills")
        thread = self.rpc("thread/start", ephemeral=True, cwd=str(project))
        self.thread = thread["thread"]["id"]
        status = self.rpc("mcpServerStatus/list", threadId=self.thread, serverName="pneuma")
        require(any(set(s["tools"]) == TOOLS for s in status["data"]), "missing tools")

    def call(self, name, **args):
        result = self.rpc("mcpServer/tool/call", threadId=self.thread,
                          server="pneuma", tool=name, arguments=args)
        require(not result.get("isError"), "tool refused " + name)
        return result.get("structuredContent") or json.loads(result["content"][0]["text"])


def exercise(exe, project, env):
    session = uuid.uuid4().hex
    answer = f"Lighthouse inspection {session} is scheduled for Tuesday."
    seed(project, session, answer)
    for step in range(2):
        with subprocess.Popen([exe, "app-server"], cwd=project, env=env, text=True,
                              encoding="utf-8", stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE) as process:
            try:
                host = Harness(process)
                host.connect(project)
                report = host.call("verify")
                require(report["report"]["passed"], "vault integrity")
                if step == 0:
                    good = report["spool"]["records"][-1]
                    saved = host.call("capture_answer", session_id="manual-" + session,
                                      text=f"Lighthouse inspection {session} is on Friday.")
                    require(saved["grade"] == "collapsed", "unwitnessed save promoted")
                    other = saved["capture_id"]
                    ref = host.call("handover", record=good)
                    require(ref["reference"]["purpose"] == "context-only", "wrong purpose")
                else:
                    check = host.call("handover", record=good, expected_pin=ref["pin"])
                    require(check["rechecked"] and check["reference"] == ref["reference"],
                            "reference changed on reopen")
                    result = host.call("recall", query=session)
                    require([h["record"] for h in result["hits"]] == [good], "wrong recall")
                    quote = host.call("get", record=good)
                    require(any(p["text"] == answer for p in quote["parts"]), "wrong quote")
                    why = host.call("why", record=good)
                    require("eligible" in why["rules"], "no rule explanation")
                    pair = host.call("reconcile", left=good, right=other)
                    require(pair["selected_for_recall"] == good and pair["overturns"],
                            "competing evidence was not checked")
                    require(host.call("verify")["report"]["passed"], "final integrity")
                    print("Five skills, seven tools, two app-server sessions, integrity passed.")
                    print("Recall query", session)
                    print("Witnessed", good)
                    print("Manual", other)
            finally:
                process.stdin.close()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.terminate()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--codex", default=shutil.which("codex.exe"))
    exe = parser.parse_args().codex
    if not exe:
        parser.error("supply --codex with the native executable path")
    with tempfile.TemporaryDirectory(prefix="pneuma-script-") as tmp:
        project = Path(tmp).resolve()
        home = project / "profile"
        home.mkdir()
        env = dict(os.environ, CODEX_HOME=str(home))
        for args in (["marketplace", "add", ROOT], ["add", "pneuma@pneuma-local"]):
            subprocess.run([exe, "plugin", *args], cwd=project, env=env, check=True, timeout=30)
        exercise(exe, project, env)


if __name__ == "__main__":
    main()
