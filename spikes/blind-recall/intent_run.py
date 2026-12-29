"""Run the frozen E76 histories through the E75 synthetic browser and rescore all arms."""
import argparse
from collections import Counter
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import chat_decision
import crossover
import interpret
import provider_trial
import scope_run
import switch_panel


ROUTES = ("baseline", "prior", "expanded", "assertion")
PANEL = "b89b35665db0a2efad1d9428479245529b089d71f8251ac6cdaca9cf49af1526"


def outcomes(trial, key, ids, pos):
    return {k: scope_run.verdict(trial[k], key, ids, pos) for k in ROUTES}


def verify(log, panel, variant, modes):
    report = crossover.score(log, variant, panel=panel, modes=modes)
    _, keys = panel(variant)
    ids, rows = [], []
    for pos, entry in enumerate(log):
        if pos in keys:
            saved = entry["probe"]["comparison"]
            replay = interpret.evaluate(entry["prompt"], rows)
            if any(saved[name] != replay[name] for name in (*ROUTES, "readings", "skipped", "reports")):
                raise ValueError("changed decision or source")
            if any(entry["probe"][name] != saved[name] for name in ("baseline", "assertion")):
                raise ValueError("display and interpretation differ")
            for name, assertion in ((k, saved[k]) for k in ROUTES if saved[k]):
                proof = assertion["evidence"]
                source = rows[ids.index(proof["id"])]["text"]
                if not (0 <= proof["start"] < proof["end"] <= len(source)
                        and source[proof["start"]:proof["end"]] == proof["quote"] == assertion["value"]):
                    raise ValueError(f"bad span on {name}")
            result = outcomes(replay, keys[pos], ids, pos)
            for name in ("prior", "expanded"):
                report["counts"].setdefault(name, Counter())[result[name]] += 1
            probe, = (p for p in report["probes"] if p["position"] == pos)
            probe["outcomes"].update({name: result[name] for name in ("prior", "expanded")})
        ids.append(entry["result"]["record"]["prompt_id"])
        rows.append(dict(id=ids[-1], status="live", text=entry["prompt"], day=pos+1))
    return report


def development():
    panels = scope_run.panels()
    for alt, name in enumerate(("standard", "varied")):
        turns, keys = switch_panel.panel(alt)
        panels[name] = [([t for _, t in turns], keys)]
    scores = {}
    for label, histories in panels.items():
        results = []
        for prompts, keys in histories:
            for i, key in keys.items():
                rows = chat_decision.proposals(prompts, i)
                trial = interpret.evaluate(prompts[i], rows)
                result = outcomes(trial, key, [r["id"] for r in rows], i)
                results.append(dict(group=key["group"], decisions=result,
                                    **{k: trial[k] for k in ("reports", "scanNs", "buildNs", "lookupNs")}))
        scores[label] = results
    return scores


def original(directory):
    sys.path.insert(0, str(HERE.parent / "assistant-eval"))
    try:
        import rare_audit
    finally:
        sys.path.pop(0)
    rare_audit.report(directory)
    entries = [r for tag in rare_audit.RUNS for r in rare_audit.rare(directory, tag)]
    return dict(probes=len(entries), targets=len({r[0] for r in entries}),
                hits=sum(r[-1]["hit"] for r in entries), empty=sum(r[-1]["empty"] for r in entries))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--bridge", type=Path)
    parser.add_argument("--manifest", type=Path)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--score", action="store_true")
    action.add_argument("--development", action="store_true")
    args = parser.parse_args()
    folder = args.archive.resolve()
    if args.development:
        if folder.is_relative_to(HERE.parents[1]):
            parser.error("keep measurements outside the checkout")
        provider_trial.save(folder / "development.json", development())
        return
    if not args.score and (not args.bridge or not args.manifest or folder.is_relative_to(HERE.parents[1])):
        parser.error("supply bridge, manifest and an archive outside the checkout")
    historical = original(folder / "original")
    if historical != dict(probes=200, targets=12, hits=82, empty=118):
        raise ValueError("changed historical comparison")
    if provider_trial.digest(HERE / "intent_panel.py") != PANEL:
        raise ValueError("changed independent script")
    import intent_panel
    for variant, (name, modes) in enumerate((("first", "abca"), ("second", "bcab"))):
        path = folder / name
        if args.score:
            log = sum((provider_trial.load(path / f"stage-{n}.json") for n in range(2)), [])
        else:
            path.mkdir()
            log = crossover.run(args.bridge.resolve(), args.manifest.resolve(), path,
                                intent_panel.panel(variant)[0], interpretation=True, modes=modes)
        report = verify(log, intent_panel.panel, variant, modes)
        if args.score:
            if report != provider_trial.load(path / "score.json"):
                raise ValueError("changed score")
        else:
            provider_trial.save(path / "score.json", report)
        print(name, report["counts"], flush=True)


if __name__ == "__main__":
    main()
