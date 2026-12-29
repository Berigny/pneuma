"""Local providers and replayable synthetic comparison. Keep all archives outside git."""

from contextlib import contextmanager
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import checked_read
import generations


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def save(path, data):
    with path.open("x", encoding="utf8", newline="\n") as f:
        json.dump(data, f, ensure_ascii=False, sort_keys=True, indent=2)
        f.write("\n")


def load(path):
    return json.loads(path.read_text("utf8"))


@contextmanager
def provider(runtime, weights, *, context_size=1536, max_tokens=24):
    if type(max_tokens) is not int or not 1 <= max_tokens <= 64:
        raise ValueError("invalid trial output budget")
    allowed = {"PATH", "SYSTEMROOT", "WINDIR", "PATHEXT", "TEMP", "TMP", "TMPDIR",
               "HOME", "USERPROFILE", "LANG", "LC_ALL", "APPDATA", "LOCALAPPDATA"}
    env = {k: v for k, v in os.environ.items() if k.upper() in allowed}
    with subprocess.Popen(["node", HERE / "generate.mjs", runtime, weights, str(context_size), str(max_tokens)], env=env,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf8") as child:
        try:
            if child.stdout.readline().strip() != "ready":
                raise RuntimeError("provider unavailable")

            def generate(frame):
                child.stdin.write(json.dumps(frame) + "\n")
                child.stdin.flush()
                return json.loads(child.stdout.readline())["answer"]

            yield generate
            child.stdin.close()
            if child.wait(timeout=60) != 0:
                raise RuntimeError("provider did not exit cleanly")
        finally:
            if child.poll() is None:
                child.terminate()


def panels():
    import fresh_panel
    import independent_panel
    return {"prior": fresh_panel.histories(), "independent": independent_panel.histories()}


def source_check(cases, keys, histories, receipts):
    """Replay exact question order and cite the keyed original prompt at its actual ID."""
    idx = 0
    for (prompts, expected), ids in zip(histories, receipts, strict=True):
        if len(ids) != len(prompts) or len(set(ids)) != len(ids) or not all(type(i) is str and i for i in ids):
            raise ValueError("invalid receipts")
        for i in sorted(expected):
            key = expected[i]
            answer, at = key["answer"], key["citation"]
            citation = ids[at] if at is not None else None
            if (keys[idx] != dict(answer=answer, citation=citation)
                    or cases[idx]["question"] != prompts[i]):
                raise ValueError("changed key or question")
            assertion = cases[idx]["assertion"]
            if assertion:
                source = assertion["evidence"]
                if not (at is not None and 0 <= at < i and source["id"] == citation
                        and 0 <= source["start"] < source["end"] <= len(prompts[at])
                        and prompts[at][source["start"]:source["end"]] == source["quote"] == answer
                        and assertion["value"] == answer):
                    raise ValueError("unsupported direct answer")
            idx += 1
    if len(cases) != idx or len(keys) != idx:
        raise ValueError("incomplete cases")


def prepare(root, bridge):
    root.mkdir(exist_ok=False)
    for name, histories in panels().items():
        log = []
        report, cases, keys = checked_read.run(bridge, histories, receipts_log=log)
        for what, data in (("cases", cases), ("keys", keys), ("receipts", log), ("reads", report)):
            save(root / f"{name}-{what}.json", data)
        source_check(cases, keys, histories, log)
        print(name, report["early"]["counts"], report["early"]["opened"], flush=True)


def predict(root, alias, runtime, weights):
    # No access to the score keys in the generation loop.
    with provider(runtime, weights) as generate:
        for name in ("prior", "independent"):
            cases = load(root / f"{name}-cases.json")
            generations.predict(cases, generate, alias, root / f"{name}-{alias}.jsonl")
    binaries = [weights] if weights.is_file() else sorted(p for p in weights.rglob("*") if p.is_file())
    save(root / f"{alias}-files.json", dict(entry=digest(runtime),
         weights=[digest(f) for f in binaries]))


def rescore(root):
    results = {}
    for name, histories in panels().items():
        cases = load(root / f"{name}-cases.json")
        keys = load(root / f"{name}-keys.json")
        source_check(cases, keys, histories, load(root / f"{name}-receipts.json"))
        results[name] = {a: generations.score(cases, keys, a, root / f"{name}-{a}.jsonl")
                         for a in ("first", "second")}
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    modes = parser.add_subparsers(dest="mode", required=True)
    modes.add_parser("prepare").add_argument("bridge", type=Path)
    run = modes.add_parser("predict")
    run.add_argument("alias", choices=("first", "second"))
    run.add_argument("runtime", type=Path)
    run.add_argument("weights", type=Path)
    modes.add_parser("score")
    args = parser.parse_args()
    if args.mode == "prepare":
        prepare(args.folder, args.bridge)
    elif args.mode == "predict":
        predict(args.folder, args.alias, args.runtime, args.weights)
    else:
        print(json.dumps(rescore(args.folder), indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
