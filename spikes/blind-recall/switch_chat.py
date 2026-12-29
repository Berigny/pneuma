"""Synthetic chat worker. Accept the registered script only, never its scoring keys."""
from contextlib import ExitStack
import hashlib
import json
from pathlib import Path
import sys
from time import perf_counter

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import cited_chat
import early_chat
import neutral
import provider_trial


ARMS = ("checked", "recent", "ordinary", "full")
MODES = "abca"
SYSTEM = ("Answer from the supplied memory only. Use the latest explicit correction. "
          "Prior assistant replies are not evidence. If missing, withdrawn or conflicting, "
          "reply UNKNOWN. Otherwise reply with only the exact value, without punctuation.")


def fingerprint(mode, text):
    return hashlib.sha256((mode + "\n" + text).encode()).hexdigest()


def verified(post, pairs, boundary):
    ids = [p for p, _ in pairs]
    body = dict(receipts=pairs, selected=ids)
    if 0 < boundary < len(pairs):
        body["restart_after"] = pairs[boundary - 1][1]
    return early_chat.verified_rows(post("/trial/read", body), ids, len(ids))


def controls(post, pairs, rows, question):
    history = post("/recall", dict(query="", limit=2 * len(pairs) + 1))["records"][::-1]
    order = [(record, kind) for prompt, reply in pairs for record, kind in
             ((prompt, "prompt"), (reply, "turn"))]
    if ([(r["id"], r["kind"]) for r in history] != order
            or [r["text"] for r in history[::2]] != [r["text"] for r in rows]):
        raise ValueError("incomplete control transcript")
    hits = post("/recall", dict(query=question, limit=6))["records"]
    originals = {r["id"]: (r["kind"], r["text"]) for r in history}
    if len(hits) > 6 or any(originals.get(r["id"]) != (r["kind"], r["text"]) for r in hits):
        raise ValueError("unexpected retrieval result")

    return control_text(history, hits), [r["id"] for r in hits]


def transcript(records):
    return "\n".join(("User: " if r["kind"] == "prompt" else "Assistant: ") + r["text"]
                     for r in records)


def control_text(history, hits):
    recent = transcript(history[-12:])
    ordinary = recent + "\nRetrieved:\n" + transcript(hits)
    return dict(recent=recent, ordinary=ordinary, full=transcript(history))


def checked_text(assertion):
    return json.dumps(assertion, ensure_ascii=False, sort_keys=True) if assertion else ""


def frame(context, question):
    return dict(system=SYSTEM, user=f"Memory:\n{context}\nQuestion: {question}\nAnswer:")


def measure(generate, contexts, question, offset):
    order = ARMS[offset:] + ARMS[:offset]
    runs = []
    for arm in order:
        context = contexts[arm]
        request = frame(context, question)
        start = perf_counter()
        answer = generate(request)
        runs.append(dict(arm=arm, context=context, bytes=len(context.encode()), answer=answer,
                         ms=round((perf_counter() - start) * 1000, 2)))
    return runs


def display(assertion, runs, live):
    reply, context = cited_chat.respond("", assertion, "direct")
    if live and assertion:
        answer, = (r["answer"].strip() for r in runs if r["arm"] == "checked")
        if answer == f'"{reply}"':
            answer = answer[1:-1]
        if answer != reply:
            return "No verified answer.", []
        return answer, context
    return reply, context


def turn(post, pairs, boundary, mode, prompt, generate, offset, *, live=False, interpretation=False,
         meanings=False):
    probe = None
    reply, context = "Recorded.", []
    if prompt.endswith("?"):
        start = perf_counter()
        rows = verified(post, pairs, boundary)
        if meanings:
            if live or interpretation:
                raise ValueError("choose one trial")
            import meaning
            import speech
            rules = None
            if meanings == "transfer":
                import transfer as rules
            question = meaning.frame(prompt, meaning.choices((rules or speech).read(rows)))
            before = perf_counter()
            raw = generate(question)
            proposal = dict(frame=question, raw=raw, ms=round((perf_counter() - before) * 1000, 2))
            comparison = meaning.evaluate(prompt, rows, raw, rules=rules)
            baseline, assertion = comparison["baseline"], comparison["assertion"]
        elif interpretation:
            import interpret
            comparison = interpret.evaluate(prompt, rows)
            baseline, assertion = comparison["baseline"], comparison["assertion"]
        else:
            baseline, assertion = neutral.compare(prompt, rows)
        elapsed = (perf_counter() - start) * 1000
        contexts, hits = controls(post, pairs, rows, prompt)
        contexts["checked"] = checked_text(assertion)
        probe = dict(assertion=assertion, baseline=baseline, hits=hits, readMs=round(elapsed, 2),
                     runs=measure(generate, contexts, prompt, offset))
        if interpretation or meanings:
            probe["comparison"] = comparison
        if meanings:
            probe["proposal"] = proposal
        reply, context = display(assertion, probe["runs"], live)
    record = post("/record-turn", dict(session_id="synthetic", turn_id=f"pair-{len(pairs)}",
                                       model=mode, prompt=prompt, reply=reply))
    if record.get("written") != "new":
        raise ValueError("unconfirmed turn")
    pairs.append([record["prompt_id"], record["reply_id"]])
    return dict(reply=reply, provider=mode, providerLabel="Model " + mode.upper() + " · cited trial",
                record=record, contextUsed=context, cited=bool(context)), probe


def worker(bridge, scratch, manifest):
    spec = provider_trial.load(scratch / "stage.json")
    engines = provider_trial.load(manifest)
    pairs = spec["pairs"]
    boundary = len(pairs)
    mode = session = None
    offset = spec["offset"]
    with early_chat.vault(bridge, scratch=scratch) as post, ExitStack() as stack:
        verified(post, pairs, boundary)
        with (scratch / spec["output"]).open("x", encoding="utf8") as log:
            for expected in spec["digests"]:
                data = json.loads(sys.stdin.readline())
                prompt = data["prompt"]
                if (data.get("end") or not data["session"] or session and data["session"] != session
                        or fingerprint(data["mode"], prompt) != expected):
                    raise ValueError("off script")
                session = data["session"]
                if mode != data["mode"]:
                    stack.close()
                    mode = data["mode"]
                    runtime, weights = engines[mode]
                    generate = stack.enter_context(provider_trial.provider(runtime, weights, context_size=4096))
                result, probe = turn(post, pairs, boundary, mode, prompt, generate, offset,
                                     live=spec["live"], interpretation=spec.get("interpretation", False),
                                     meanings=spec.get("meanings", False))
                if probe:
                    offset = (offset + 1) % len(ARMS)
                print(json.dumps(dict(mode=mode, prompt=prompt, result=result, probe=probe)),
                      file=log, flush=True)
                print(json.dumps(result), flush=True)
        verified(post, pairs, boundary)
        post("/end-session", dict(session_id="synthetic"))


if __name__ == "__main__":
    worker(*map(Path, sys.argv[1:]))
