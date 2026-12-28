"""A single disposable, synthetic chat. No ordinary provider or user vault access."""

from contextlib import ExitStack
import json
from pathlib import Path
import sys

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import checked_read
import early_chat
import generations
import provider_trial
from scoped import Trial


HOLD = "Insufficient evidence."


def respond(question, assertion, mode, generate=None):
    """The model never supplies or chooses a citation."""
    if mode not in ("direct", "interpret"):
        raise ValueError("unknown reply mode")
    if assertion is None:
        return HOLD, []
    evidence = assertion["evidence"]
    reply = assertion["value"]
    if mode == "interpret":
        if generate is None:
            raise RuntimeError("interpretation unavailable")
        frame = generations.prose_prompt(question, assertion)
        reply = generations.release(generate(frame), assertion)
        # Only explicit quotation distinguishes a reported code from the
        # provider itself saying e.g. "Abstaining". Direct delivery stays literal.
        if reply is None or reply == assertion["value"]:
            return HOLD, []
    return reply, [dict(kind="prompt", id=evidence["id"], text=evidence["quote"],
                        start=evidence["start"], end=evidence["end"])]


class Session:
    def __init__(self, post, generate=None):
        self.post, self.generate = post, generate
        self.index, self.receipts = checked_read.Index(), []

    def turn(self, prompt, mode):
        if mode not in ("direct", "interpret") or (mode == "interpret" and self.generate is None):
            raise ValueError("mode unavailable")
        if not isinstance(prompt, str) or not 0 < len(prompt.strip()) <= 240 or "\n" in prompt or "\r" in prompt:
            raise ValueError("expected one short synthetic turn")
        prompt = prompt.strip()
        if prompt.endswith("?"):
            assertion, _, _, _ = checked_read.read(
                self.post, prompt, self.index, self.receipts, trial=Trial.COMBINED)
            reply, context = respond(prompt, assertion, mode, self.generate)
        else:
            reply, context = "Recorded.", []
        record, _ = checked_read.record(self.post, self.index, self.receipts, prompt, reply)
        return dict(reply=reply, provider=mode, providerLabel="Cited facts" if mode == "direct" else "Interpretation",
                    record=record, contextUsed=context, cited=bool(context))


def worker(bridge, runtime=None, weights=None):
    """One writer. A new session discards the previous throwaway vault."""
    active = session = None
    closed = set()
    with ExitStack() as resources, ExitStack() as vault:
        engine = None

        def generate(frame):
            nonlocal engine
            if engine is None:
                engine = resources.enter_context(provider_trial.provider(runtime, weights))
            return engine(frame)

        for line in sys.stdin:
            request = json.loads(line)
            token = request["session"]
            if not isinstance(token, str) or not token or token in closed:
                raise ValueError("invalid or retired session")
            if token != active or request.get("end"):
                if session:
                    session.post('/end-session', dict(session_id='synthetic'))
                    closed.add(active)
                    vault.close()
                    active = session = None
                if request.get("end"):
                    print(json.dumps(dict(ended=True)), flush=True)
                    continue
                active = token
                session = Session(vault.enter_context(early_chat.vault(bridge)), generate if runtime else None)
            result = session.turn(request["prompt"], request["mode"])
            print(json.dumps(result), flush=True)


if __name__ == "__main__":
    if len(sys.argv) not in (2, 4):
        raise SystemExit("Supply the trial bridge and optionally a local runtime and weights.")
    worker(*sys.argv[1:])
