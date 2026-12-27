"""Run one arm on public synthetic rows. No path to a scoring key is needed."""
import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
try:
    from baselines import bm25, pack, tokens, window
    from proposals import rank, vectors_for
    from support import decide
finally:
    sys.path.pop(0)


ARMS = ("window", "notes", "guarded", "sketch", "lexical", "projected", "hybrid", "hybrid-view")
FILES = ("baselines.py", "proposals.py", "support.py", "read.py", "judge.py", "score.py", "frozen.json", "campaign.py")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def implementation():
    return {name: digest(HERE / name) for name in FILES}


def build_id():
    return hashlib.sha256(json.dumps(implementation(), sort_keys=True).encode("ascii")).hexdigest()


def frozen_pairs(milestone):
    split = "sealed" if milestone else "dev"
    frozen = json.loads((HERE / "frozen.json").read_text("utf-8"))
    return {(v[f"{split}.jsonl"], v[f"{split}.key.jsonl"]) for v in frozen.values()}


def unique(pairs):
    result = {}
    for name, value in pairs:
        require(name not in result, "duplicate field")
        result[name] = value
    return result


def rows(path):
    seen = set()
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            row = json.loads(line, object_pairs_hook=unique)
            require(isinstance(row, dict), "expected an object")
            key = row.get("id")
            require(isinstance(key, str) and key.strip() and key not in seen, "invalid or repeated id")
            seen.add(key)
            yield row
    require(seen, "empty input")


def public(row):
    require(set(row) == {"id", "question", "turns"}, "unexpected public fields")
    turns, question = row["turns"], row["question"]
    require(isinstance(question, str) and question.strip(), "missing question")
    require(isinstance(turns, list) and turns, "missing history")
    ids = set()
    previous = None
    live = {}
    for turn in turns:
        require(set(turn) == {"id", "day", "status", "text"}, "unexpected turn fields")
        key, day, status, text = (turn[k] for k in ("id", "day", "status", "text"))
        require(isinstance(key, str) and key.strip() and key not in ids, "invalid turn id")
        ids.add(key)
        require(type(day) is int and (previous is None or previous <= day), "invalid turn order")
        previous = day
        require(status in ("live", "tainted", "withdrawn", "erased"), "unknown status")
        require(isinstance(text, str) and (text == "" if status == "erased" else text.strip()),
                "invalid text or erased payload")
        if status == "live":
            live[key] = text
    total = sum(tokens(key) + tokens(text) for key, text in live.items())
    budget = min(4096, 3 * total // 10) if len(turns) >= 100 else 4096
    return live, total, budget


def cost(ids, live):
    return sum(tokens(key) + tokens(live[key]) for key in ids)


def check_ids(ids, visible):
    require(isinstance(ids, list) and all(isinstance(key, str) and key in visible for key in ids)
            and len(set(ids)) == len(ids), "duplicate or inadmissible id")


def check_prediction(row, result):
    live, total, budget = public(row)
    require(result["id"] == row["id"], "mismatched history")
    returned = result["returned"]
    check_ids(result["candidates"], live)
    require(len(result["candidates"]) <= 20, "candidate overflow")
    check_ids(returned, live)
    citations = result["citations"]
    check_ids(citations, set(returned))
    answer = result["answer"]
    if answer is None:
        require(not citations, "abstention cites material")
    else:
        require(isinstance(answer, str) and answer.strip() and citations
                and all(answer in live[key] for key in citations), "unsupported answer span")
    used = cost(returned, live)
    require(used <= budget and result["returned_tokens"] == used
            and result["full_tokens"] == total and result["turn_count"] == len(row["turns"]),
            "invalid context accounting")


def parse_vectors(row, embeddings, live):
    # Precomputed vectors are proposals only, supplied separately from the key.
    require(embeddings is not None and embeddings["id"] == row["id"]
            and set(embeddings) == {"id", "query", "turns"}, "wrong vector row")
    query, vectors = embeddings["query"], embeddings["turns"]
    require(isinstance(query, list) and query and isinstance(vectors, dict)
            and set(vectors) == set(live), "incomplete vectors")
    for vector in [query, *vectors.values()]:
        require(isinstance(vector, list) and len(vector) == len(query)
                and all(type(x) in (int, float) and math.isfinite(x) for x in vector),
                "invalid vector")
    return query, vectors


def predict(row, arm, embeddings=None):
    require(arm in ARMS, "unknown arm")
    live, total, budget = public(row)
    # Give every search arm the same bytes after applying access and edit rights.
    turns = [t.copy() for t in row["turns"] if t["status"] == "live"]
    question = row["question"]
    if arm == "window":
        returned = window(turns, budget)
        candidates = window(turns, total)[:20]
    elif arm == "notes":
        order = bm25(question, turns)
        candidates = order[:20]
        returned = pack(order, turns, budget)
    else:
        vectors = parse_vectors(row, embeddings, live) if arm.startswith("hybrid") else None
        if arm == "sketch":
            vectors = vectors_for(question, turns)
        candidates = rank(question, turns, vectors=vectors)
        returned = pack(candidates, turns, budget)
    check_ids(candidates, live)
    check_ids(returned, live)
    require(cost(returned, live) <= budget, "over budget before answering")
    # A blocked turn may invalidate authority. Never pass its text to the checker.
    history = [dict(t, text="" if t["status"] != "live" else t["text"]) for t in row["turns"]]
    verdict = decide(question, history, list(returned), projected=arm in ("projected", "hybrid-view"))
    if arm == "guarded":
        # Only a verified support span may nominate a whole live turn for handoff.
        # This experiment measures suppression and its cost, including lost hits.
        require(verdict["levels"] == [3] * 4 or verdict["answer"] is None, "incomplete support")
        check_ids(verdict["citations"], set(returned))
        returned = list(verdict["citations"]) if verdict["answer"] is not None else []
    result = dict(id=row["id"], answer=verdict["answer"], citations=verdict["citations"],
                  candidates=candidates, returned=returned, returned_tokens=cost(returned, live),
                  full_tokens=total, turn_count=len(history))
    check_prediction(row, result)
    return result


def run(source, dest, arm, vectors=None):
    require(arm in ARMS and arm.startswith("hybrid") == (vectors is not None),
            "only hybrid arms need vectors")
    hashes = {"source": digest(source), "code": implementation(), "arm": arm,
              "vectors": digest(vectors) if vectors else None}
    extra = rows(vectors) if vectors else None
    receipt = dest.with_suffix(dest.suffix + ".receipt")
    require(not receipt.exists(), "receipt already exists")
    with dest.open("x", encoding="utf-8", newline="\n") as output:
        for row in rows(source):
            result = predict(row, arm, next(extra, None) if extra else None)
            output.write(json.dumps(result, ensure_ascii=False, sort_keys=True) + "\n")
        require(extra is None or next(extra, None) is None, "surplus vectors")
    require(hashes["source"] == digest(source) and hashes["code"] == implementation()
            and (not vectors or hashes["vectors"] == digest(vectors)), "inputs changed")
    hashes["predictions"] = digest(dest)
    with receipt.open("x", encoding="utf-8", newline="\n") as output:
        output.write(json.dumps(hashes, sort_keys=True) + "\n")
    return digest(receipt)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("dest", type=Path)
    parser.add_argument("--arm", choices=ARMS, required=True)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    print(run(args.source, args.dest, args.arm, args.vectors))
