"""Measure reach in the experimental paired vault on public development data only."""
import argparse
from collections import Counter
import re
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from baselines import pack
    from read import cost, digest, public, require, rows
finally:
    sys.path.pop(0)


def focus(question, turns):
    """Only order terms from the question. No answer key or synonym table."""
    def words(text):
        return re.findall(r"[^\W_]+", text.casefold())

    counts = Counter(word for text in turns for word in set(words(text)))
    order = list(dict.fromkeys(w for w in words(question) if counts[w]))
    order.sort(key=counts.get)
    return [question, " ".join(order[:3]) or question, " ".join(order[:1]) or question]


def observe(row, binary):
    live, total, budget = public(row)
    ids = list(live)
    queries = focus(row["question"], live.values())
    values = [str(len(queries)), *queries, *live.values()]
    require(not any("\0" in value for value in values), "invalid separator")
    raw = subprocess.check_output([str(binary)], input="\0".join(values).encode("utf-8"))
    return package(row, ids, live, total, budget, raw)


def package(row, ids, live, total, budget, raw):
    samples = [json.loads(line) for line in raw.splitlines()]
    require(len(samples) == 3, "incomplete comparison")
    arms = {}
    for name, positions in zip(("full", "three", "one"), samples):
        require(isinstance(positions, list) and len(positions) == len(set(positions)) <= 20
                and all(type(p) is int and 0 <= p < len(ids) for p in positions),
                "invalid prompt position")
        candidates = [ids[p] for p in positions]
        returned = pack(candidates, row["turns"], budget)
        arms[name] = dict(candidates=candidates, returned=returned,
                          returned_tokens=cost(returned, live), full_tokens=total)
    return dict(id=row["id"], arms=arms)


def measure(root, directory, binary):
    frozen = json.loads(Path(__file__).with_name("frozen.json").read_text("utf-8"))
    directory.mkdir(parents=True, exist_ok=False)
    output = directory / "positions.jsonl"
    before = digest(binary)
    with output.open("x", encoding="utf-8", newline="\n") as stream:
        for author, hashes in frozen.items():
            source = root / author / "dev.jsonl"
            require(digest(source) == hashes["dev.jsonl"], "wrong development input")
            for row in rows(source):
                stream.write(json.dumps(observe(row, binary), sort_keys=True) + "\n")
            require(digest(source) == hashes["dev.jsonl"], "input changed")
    require(digest(binary) == before, "reader changed")
    print("reader", before, "positions", digest(output), flush=True)


def summarize(root, directory):
    # A separate invocation after all positions have been committed to disk.
    frozen = json.loads(Path(__file__).with_name("frozen.json").read_text("utf-8"))
    decisions = {r["id"]: r for r in rows(directory / "positions.jsonl")}
    result = {}
    for author, hashes in frozen.items():
        path = root / author / "dev.key.jsonl"
        require(digest(path) == hashes["dev.key.jsonl"], "wrong development key")
        for key in rows(path):
            arms = decisions.pop(key["id"])["arms"]
            for name, prediction in arms.items():
                group = result.setdefault(name, {}).setdefault(
                    key["group"], dict(rows=0, top20=0, packed=0, blocked=0))
                group["rows"] += 1
                group["top20"] += bool(set(key["support"]).intersection(prediction["candidates"]))
                group["packed"] += bool(set(key["support"]).intersection(prediction["returned"]))
                group["blocked"] += bool(set(key["blocked"]).intersection(prediction["returned"]))
    require(not decisions, "unmatched positions")
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--binary", type=Path, help="Omit to summarize a completed run")
    options = parser.parse_args()
    if options.binary:
        measure(options.root, options.directory, options.binary.resolve())
    else:
        summarize(options.root, options.directory)
