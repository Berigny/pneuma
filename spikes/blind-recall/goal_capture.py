"""Paired local inference. Never give a model the answer key, credentials or a prior output."""
import argparse
from pathlib import Path
import sys
import tempfile
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import early_chat
import goal_panel
import goal_options
from provider_trial import digest, load, provider, save
import switch_chat


def archive(root):
    path = root.resolve()
    if path.is_relative_to(HERE.parents[1]):
        raise ValueError("use an external archive")
    path.mkdir(exist_ok=True)
    return path


def capture(bridge, alias, batch):
    pairs = []
    with tempfile.TemporaryDirectory(prefix="synthetic-goals-") as scratch:
        with early_chat.vault(bridge, scratch=scratch) as post:
            for i, item in enumerate(batch):
                frame = item["frame"]
                receipt = post("/record-turn", dict(session_id="synthetic", turn_id=f"pair-{i}",
                               model=alias, prompt=frame["system"]+"\n"+frame["user"],
                               reply=item["raw"]))
                if receipt.get("written") != "new" or not receipt.get("reply_grade"):
                    raise ValueError("missing record")
                item["receipt"] = receipt
                pairs.append([receipt["prompt_id"], receipt["reply_id"]])
        with early_chat.vault(bridge, scratch=scratch) as post:
            history = post("/recall", dict(query="", limit=2*len(pairs)+1))["records"][::-1]
            rows = switch_chat.verified(post, pairs, 0)
            if len(history) != len(pairs)*2 or len(rows) != len(pairs):
                raise ValueError("incomplete read")
            for i, item in enumerate(batch):
                p, r = history[2*i:2*i+2]
                expected = item["frame"]["system"]+"\n"+item["frame"]["user"]
                if ([p["id"], r["id"]] != pairs[i] or (p["kind"], r["kind"]) != ("prompt", "turn")
                        or rows[i]["text"] != expected or p["text"] != expected or r["text"] != item["raw"]):
                    raise ValueError("cold read differs")
                item["cold"] = [p, r]


def run(root, split, bridge, manifest, mode):
    engines = load(manifest)
    samples = goal_panel.cases(split)
    folder = archive(root) / split
    if split == "evaluation":
        import goal_select
        goal_select.check_freeze(root, mode, goal_select.identity(manifest))
    folder.mkdir(exist_ok=True)
    for alias in goal_panel.PROVIDERS:
        out = folder / alias
        out.mkdir(exist_ok=True)
        paths = [out / f"{key}.json" for key in samples]
        if not all(p.exists() for p in paths):
            with provider(*engines[alias], context_size=4096, max_tokens=64) as generate:
                for (key, sample), path in zip(samples.items(), paths, strict=True):
                    if path.exists():
                        continue
                    frame = goal_options.frame(sample, mode)
                    before = perf_counter_ns()
                    raw = generate(frame)
                    save(path, dict(key=key, provider=alias, frame=frame, raw=raw,
                                    elapsed_ns=perf_counter_ns()-before))
                    print(split, alias, key, flush=True)
        items = [load(path) for path in paths]
        if any((item["key"], item["provider"], item["frame"]) != (k, alias, goal_options.frame(c, mode))
               for item, (k, c) in zip(items, samples.items(), strict=True)):
            raise ValueError("mismatched input")
        recorded = folder / (alias+".json")
        if not recorded.exists():
            capture(bridge, alias, items)
            save(recorded, dict(items=items, panel=digest(HERE / "goal_panel.py"),
                                bridge=digest(bridge)))
        print("reopened", alias, len(items), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("split", choices=("calibration", "evaluation"))
    parser.add_argument("bridge", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument('--mode', choices=('free', 'choice'), default='free')
    args = parser.parse_args()
    run(args.archive.resolve(), args.split, args.bridge.resolve(), args.manifest.resolve(), args.mode)
