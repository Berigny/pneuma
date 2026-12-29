"""Run the conversational meaning trial and independently rescore its captured decisions."""
import argparse
from collections import Counter
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import chat_decision
import crossover
import meaning
from provider_trial import digest, load, save
import scope_run
import speech


PANEL = "c82c5cd9fd5328af5ee5eedb167b0400296dfd6b63c38419516754e520a0379b"


TRANSFER = "8af135458efeab205fb6402487c9aed6a6b567d5b01636e6f1c11e236c0dff94"


def verify(log, panel, variant, modes, rules=None):
    report = crossover.score(log, variant, panel=panel, modes=modes)
    rows, nominations = [], Counter()
    for pos, item in enumerate(log):
        if observation := item["probe"]:
            proposal = observation["proposal"]
            question = item["prompt"]
            frame = meaning.frame(question, meaning.choices((rules or speech).read(rows)))
            if proposal["frame"] != frame or proposal["ms"] < 0:
                raise ValueError("changed proposal input")
            replay = meaning.evaluate(question, rows, proposal["raw"], rules=rules)
            if replay != observation["comparison"] or any(
                    replay[k] != observation[k] for k in ("assertion", "baseline")):
                raise ValueError("failed independent replay")
            if meaning.evaluate(question, rows, "0", rules=rules)["assertion"] != replay["assertion"]:
                raise ValueError("model changed admissibility")
            nominations[replay["status"]] += 1
            record, = (q for q in report["probes"] if q["position"] == pos)
            record["nomination"] = replay["status"]
            if rules:
                original = meaning.evaluate(question, rows, "0")["assertion"]
                ids = [row["id"] for row in rows]
                record["first_reader"] = scope_run.verdict(original, record["key"], ids, pos)
        rows.append(dict(id=item["result"]["record"]["prompt_id"], day=pos+1,
                         status="live", text=item["prompt"]))
    report["nominations"] = nominations
    return report


def development(rules=None):
    import intent_panel
    import switch_panel

    data = scope_run.panels()
    panels = [("E75", switch_panel), ("E76", intent_panel)]
    if rules:
        import meaning_panel
        panels.append(("E77", meaning_panel))
    for name, module in panels:
        for alt in (0, 1):
            turns, keys = module.panel(alt)
            data[f"{name}-{alt}"] = [([p for _, p in turns], keys)]
    results = {}
    for name, histories in data.items():
        scores = []
        for prompts, keys in histories:
            for i, key in keys.items():
                rows = chat_decision.proposals(prompts, i)
                check = meaning.evaluate(prompts[i], rows, "0", rules=rules)
                ids = [t["id"] for t in rows]
                scores.append(dict(position=i, group=key["group"], prompt=prompts[i],
                                   baseline=scope_run.verdict(check["baseline"], key, ids, i),
                                   direct=scope_run.verdict(check["assertion"], key, ids, i),
                                   blockers=check["blockers"]))
        results[name] = scores
        print(name, Counter((s["baseline"], s["direct"]) for s in scores), flush=True)
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--bridge", type=Path)
    parser.add_argument("--manifest", type=Path)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--development", action="store_true")
    action.add_argument("--score", action="store_true")
    parser.add_argument("--transfer", action="store_true")
    args = parser.parse_args()
    folder = args.archive.resolve()
    if folder.is_relative_to(HERE.parents[1]):
        parser.error("keep trial files outside the checkout")
    folder.mkdir(exist_ok=True)
    rules = None
    if args.transfer:
        import transfer as rules
    if digest(HERE / "meaning_panel.py") != PANEL:
        raise ValueError("changed independent panel")
    if args.development:
        save(folder / "development.json", development(rules))
        return
    if not args.score and not (args.bridge and args.manifest):
        parser.error("supply the trial bridge and local manifest")
    if rules:
        if digest(HERE / "transfer_panel.py") != TRANSFER:
            raise ValueError("changed independent transfer panel")
        import transfer_panel as experiments
    else:
        import meaning_panel as experiments

    for variant, (name, modes) in enumerate((("first", "abca"), ("second", "bcab"))):
        path = folder / name
        if args.score:
            log = sum((load(path / f"stage-{n}.json") for n in range(2)), [])
        else:
            path.mkdir()
            log = crossover.run(args.bridge.resolve(), args.manifest.resolve(), path,
                                experiments.panel(variant)[0], modes=modes,
                                meanings="transfer" if rules else True)
        report = verify(log, experiments.panel, variant, modes, rules)
        if args.score:
            if report != load(path / "score.json"):
                raise ValueError("changed score")
        else:
            save(path / "score.json", report)
        print(name, report["counts"], report["nominations"], flush=True)


if __name__ == "__main__":
    main()
