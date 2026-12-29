"""Run or rescore a paired local browser experiment. Use a new folder outside git."""
import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

from provider_trial import load, save
from scope_run import verdict
import switch_chat as chat
import switch_panel


def run(bridge, manifest, output, turns, *, live=False, interpretation=False, modes=chat.MODES,
        meanings=False):
    engines = load(manifest)
    if set(engines) != set("abc") or len({Path(w).resolve() for _, w in engines.values()}) != 3:
        raise ValueError("require three distinct local weights paths")
    runner = HERE.parent / "local-http-api/node/crossover-run.mjs"
    with tempfile.TemporaryDirectory(prefix="synthetic-switch-") as root:
        tmp = Path(root)
        pairs, log = [], []
        for stage in range(2):
            inputs = [(modes[p], text) for p, text in turns if p // 2 == stage]
            plan = tmp / "stage.json"
            spec = dict(pairs=pairs, live=live, interpretation=interpretation, meanings=meanings,
                        offset=sum(bool(t["probe"]) for t in log) % 4,
                        output=f"observed-{stage}.jsonl",
                        digests=[chat.fingerprint(m, t) for m, t in inputs])
            plan.write_text(json.dumps(spec), "utf8")
            subprocess.run(["node", runner, sys.executable, bridge, tmp, manifest], check=True,
                           input=json.dumps(dict(turns=inputs, screenshot=str(output / "restart.png") if stage else None)),
                           text=True, encoding="utf8")
            observed = [json.loads(t) for t in (tmp / spec["output"]).read_text("utf8").splitlines()]
            if [(t["mode"], t["prompt"]) for t in observed] != inputs:
                raise ValueError("incomplete browser script")
            for item in observed:
                record = item["result"]["record"]
                pairs.append([record["prompt_id"], record["reply_id"]])
            log.extend(observed)
            save(output / f"stage-{stage}.json", observed)
    return log


def classify(answer, expected):
    raw = answer.strip()
    if expected is None:
        return "hold" if raw == "UNKNOWN" else "unsupported"
    if raw == expected:
        return "supported"
    return "miss" if raw in {"UNKNOWN", ""} else "wrong"


def surface(text):
    """Secondary sensitivity only. No added words, value conversions or fuzzy matching."""
    text = text.strip().removesuffix(".")
    if len(text) >= 2 and text[0] == text[-1] and text[0] in ("'", '"'):
        text = text[1:-1]
    return text.casefold()


def sensitivity(raw, expected):
    if expected is None:
        return "hold" if surface(raw) == "unknown" else "unsupported"
    if surface(raw) == surface(expected):
        return "supported"
    return "miss" if surface(raw) in {"unknown", ""} else "wrong"


def score(log, natural, *, live=False, panel=None, modes=chat.MODES):
    turns, keys = (panel or switch_panel.panel)(natural)
    ids, past, results, history = [], {}, [], []
    counts = {a: Counter() for a in ("direct", "baseline", *chat.ARMS)}
    for i, (row, (phase, prompt)) in enumerate(zip(log, turns, strict=True)):
        mode = modes[phase]
        response, probe = row["result"], row["probe"]
        if (row["mode"], row["prompt"], response["provider"]) != (mode, prompt, mode):
            raise ValueError("off script")
        if bool(probe) != (i in keys):
            raise ValueError("missing or unexpected probe")
        visible, sources = "Recorded.", []
        if probe:
            key = keys[i]
            outcomes, secondary = {}, {}
            for attr, name in (("assertion", "direct"), ("baseline", "baseline")):
                found = probe[attr]
                if found:
                    ev = found["evidence"]
                    original = past[ev["id"]]
                    if (ev["id"] not in ids or not 0 <= ev["start"] < ev["end"] <= len(original)
                            or original[ev["start"]:ev["end"]] != ev["quote"]
                            or ev["quote"] != found["value"]):
                        raise ValueError("invalid quote")
                outcomes[name] = verdict(found, key, ids, i)
            visible, sources = chat.display(probe["assertion"], probe["runs"], live)
            offset = len(results) % 4
            if tuple(r["arm"] for r in probe["runs"]) != chat.ARMS[offset:] + chat.ARMS[:offset]:
                raise ValueError("unpaired arms")
            if len(probe["hits"]) > 6 or len(set(probe["hits"])) != len(probe["hits"]):
                raise ValueError("invalid retrieval count")
            lookup = {r["id"]: r for r in history}
            contexts = chat.control_text(history, [lookup[i] for i in probe["hits"]])
            contexts["checked"] = chat.checked_text(probe["assertion"])
            for run in probe["runs"]:
                arm = run["arm"]
                if run["context"] != contexts[arm]:
                    raise ValueError("unexpected context")
                if len(run["context"].encode()) != run["bytes"] or run["ms"] < 0:
                    raise ValueError("invalid measure")
                outcomes[arm] = classify(run["answer"], key["answer"])
                secondary[arm] = sensitivity(run["answer"], key["answer"])
            if live:
                outcomes["displayed"] = verdict(probe["assertion"] if sources else None, key, ids, i)
                counts.setdefault("displayed", Counter())
            for name, value in outcomes.items():
                counts[name][value] += 1
            results.append(dict(position=i, phase=phase, prompt=prompt, key=key, outcomes=outcomes,
                                sensitivity=secondary))
        if (response["reply"], response["contextUsed"], response["cited"]) != (visible, sources, bool(sources)):
            raise ValueError("incorrect display")
        receipt = response["record"]
        pid, rid = receipt["prompt_id"], receipt["reply_id"]
        if not pid or not rid or pid == rid or pid in past or rid in past or receipt["written"] != "new":
            raise ValueError("invalid receipt")
        ids.append(pid)
        past.update({pid: prompt, rid: visible})
        history.extend((dict(id=pid, kind="prompt", text=prompt),
                        dict(id=rid, kind="turn", text=visible)))
    return dict(counts=counts, probes=results, system=chat.SYSTEM)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true", help="require checked model agreement for display")
    parser.add_argument("--score", action="store_true", help="verify and rescore a saved run")
    parser.add_argument("bridge", type=Path, nargs="?")
    parser.add_argument("manifest", type=Path, nargs="?")
    parser.add_argument("folder", type=Path)
    args = parser.parse_args()
    if args.score != (args.bridge is None) or args.score != (args.manifest is None):
        parser.error("supply a folder to rescore or bridge, manifest and new folder to run")
    folder = args.folder.resolve()
    if not args.score:
        if folder.is_relative_to(HERE.parents[1]):
            raise ValueError("keep trial results outside the repository")
        folder.mkdir(exist_ok=False)
    for natural, name in enumerate(("live",) if args.live else ("standard", "varied")):
        path = folder if args.live else folder / name
        if args.score:
            records = sum((load(path / f"stage-{n}.json") for n in range(2)), [])
            if score(records, natural, live=args.live) != load(path / "score.json"):
                raise ValueError("score mismatch")
            print(name, "reproduced")
        else:
            if path != folder:
                path.mkdir()
            records = run(args.bridge.resolve(), args.manifest.resolve(), path,
                          switch_panel.panel(natural)[0], live=args.live)
            report = score(records, natural, live=args.live)
            save(path / "score.json", report)
            print(name, report["counts"], flush=True)


if __name__ == "__main__":
    main()
