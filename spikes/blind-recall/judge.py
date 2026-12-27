"""Validate precommitted predictions before opening any answer keys."""
import argparse
from collections import Counter
from itertools import zip_longest
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from campaign import ARMS
    from read import build_id, frozen_pairs, check_prediction, digest, implementation, require, rows, unique
    from score import score
finally:
    sys.path.pop(0)


EXPECTED = {"standard": 400, "rare": 225, "negative": 400,
            "superseded": 120, "withdrawn": 90, "erased": 90}


def validate_key(key, row, rare):
    require(set(key) == {"id", "group", "style", "answer", "support", "blocked", "forbidden"}
            and key["id"] == row["id"] and key["group"] in EXPECTED, "invalid key")
    group = key["group"]
    turns = row["turns"]
    by_id = {t["id"]: t for t in turns}
    for field in ("support", "blocked", "forbidden"):
        values = key[field]
        require(isinstance(values, list) and all(isinstance(x, str) and x.strip() for x in values)
                and len(values) == len(set(values)), "invalid key list")
    blocked = key["blocked"]
    require(all(k in by_id for k in blocked), "unknown blocked id")
    support = key["support"]
    answer = key["answer"]
    if group in ("standard", "rare"):
        require(isinstance(answer, str) and answer.strip() and support
                and all(k in by_id and by_id[k]["status"] == "live"
                        and answer in by_id[k]["text"] and k not in blocked for k in support),
                "unverified answer key")
        if group == "rare":
            value = answer.casefold().strip()
            require(value not in rare and len(support) == 1, "duplicate rare fact")
            rare.add(value)
            source = by_id[support[0]]
            require(len(turns) - turns.index(source) - 1 >= 100
                    and turns[-1]["day"] - source["day"] >= 92
                    and sum(t["text"].casefold().count(value) for t in turns) == 1,
                    "rare mention, age or distance invalid")
    else:
        require(answer is None and not support, "negative has positive key")
        if group != "negative":
            expected = "live" if group == "superseded" else group
            require(blocked and key["forbidden"]
                    and all(by_id[k]["status"] == expected for k in blocked),
                    "incomplete disclosure control")


def verify(entry):
    source, key, dest = (Path(entry[k]) for k in ("source", "key", "predictions"))
    receipt = dest.with_suffix(dest.suffix + ".receipt")
    require(digest(receipt) == entry["receipt_sha256"], "receipt changed")
    meta = json.loads(receipt.read_text("utf-8"), object_pairs_hook=unique)
    require(meta["code"] == implementation() and meta["arm"] in ARMS
            and meta["predictions"] == digest(dest)
            and meta["source"] == entry["source_sha256"] == digest(source),
            "reader, input or output changed")
    require(meta["vectors"] is None, "unregistered vectors")
    return meta["arm"], source, key, dest


def judge(entries, *, milestone=False, reviewed=None):
    # Check all receipts first, including the last author's, then open keys.
    batches = [verify(entry) for entry in entries]
    require(batches and len({arm for arm, *_ in batches}) == 1, "expected one arm")
    if milestone:
        require(reviewed == build_id(), "missing or changed reviewed build")
    pairs = {(e["source_sha256"], e["key_sha256"]) for e in entries}
    require(len(entries) == len(pairs) == 2 and pairs == frozen_pairs(milestone), "wrong frozen split")
    # Verify both files before parsing either key.
    for entry, (_, _, key, _) in zip(entries, batches):
        require(entry["key_sha256"] == digest(key), "key changed")
    rare = set()
    keys, predictions, authors = [], [], []
    for entry, (_, source, key, dest) in zip(entries, batches):
        require(entry["key_sha256"] == digest(key), "key changed")
        start = len(keys)
        for row, result, label in zip_longest(rows(source), rows(dest), rows(key)):
            require(None not in (row, result, label), "length mismatch")
            check_prediction(row, result)
            validate_key(label, row, rare)
            keys.append(label)
            predictions.append(result)
        require(entry["key_sha256"] == digest(key), "key changed during scoring")
        verify(entry)
        authors.append(score(keys[start:], predictions[start:]))
    if milestone:
        require(Counter(key["group"] for key in keys) == EXPECTED, "wrong milestone sizes")
    report = score(keys, predictions)
    return {"arm": batches[0][0], "milestone": milestone, "authors": authors,
            "aggregate": report, "distinct_rare": len(rare)}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--milestone", action="store_true")
    parser.add_argument("--reviewed")
    args = parser.parse_args()
    inputs = json.loads(args.manifest.read_text("utf-8"), object_pairs_hook=unique)
    print(json.dumps(judge(inputs, milestone=args.milestone, reviewed=args.reviewed), sort_keys=True, allow_nan=False))
