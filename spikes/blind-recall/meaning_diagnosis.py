"""After scoring only. Locate losses without changing a choice, a reply or a score."""
import argparse
from collections import Counter
from dataclasses import asdict
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import claim_scope
import meaning
import meaning_run
from provider_trial import digest, load, save
import scope_run
import speech
import transfer


def explain(rows, q, probe, rules):
    source = q["key"]["citation"]
    result = dict(position=q["position"], outcome=q["outcomes"]["direct"])
    if source is None:
        return result
    acts = (rules or speech).read(rows)
    target = acts[source].claim
    choice = meaning.nominate(probe["proposal"]["raw"], meaning.choices(acts))
    # An answer key is used only to identify the intended claim after the
    # run. Neither the candidate list nor the checker sees the gold value.
    represented = bool(target and target in meaning.choices(acts))
    result.update(represented=represented, nominated=bool(choice and choice == target),
                  matched=bool(target and probe["comparison"]["match"] == [asdict(target)]))
    if not represented:
        return result
    question = q["prompt"]
    past = bool(re.search(r"\b(?:was|were|did|had)\b", question, re.I)
                and "leave off" not in question.lower())
    found, blocks = claim_scope.check(acts, target, historical=past,
                                       impact=rules.affects if rules else claim_scope.affects)
    ids = [r["id"] for r in rows]
    result.update(given_target=scope_run.verdict(found, q["key"], ids, len(rows)),
                  affected=[ids.index(id_) for id_ in blocks])
    return result


def diagnosis(path, rules):
    if path.is_relative_to(HERE.parents[1]):
        raise ValueError("keep results outside the checkout")
    if rules:
        if digest(HERE / "transfer_panel.py") != meaning_run.TRANSFER:
            raise ValueError("changed transfer scripts")
        import transfer_panel as module
    else:
        if digest(HERE / "meaning_panel.py") != meaning_run.PANEL:
            raise ValueError("changed first scripts")
        import meaning_panel as module
    details = {}
    for variant, (name, modes) in enumerate((("first", "abca"), ("second", "bcab"))):
        folder = path / name
        log = load(folder / "stage-0.json") + load(folder / "stage-1.json")
        score = meaning_run.verify(log, module.panel, variant, modes, rules)
        if score != load(folder / "score.json"):
            raise ValueError("scores must reproduce before diagnosis")
        probes = {q["position"]: q for q in score["probes"]}
        rows, checks = [], []
        for i, entry in enumerate(log):
            if i in probes:
                checks.append(explain(rows, probes[i], entry["probe"], rules))
            rows.append(dict(id=entry["result"]["record"]["prompt_id"], day=i+1,
                             status="live", text=entry["prompt"]))
        print(name, Counter((c["represented"], c["matched"], c.get("given_target"))
                            for c in checks if "represented" in c),
              "target nominated", sum(c.get("nominated", False) for c in checks))
        details[name] = checks
    save(path / "diagnosis.json", details)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--transfer", action="store_true")
    args = parser.parse_args()
    diagnosis(args.archive.resolve(), transfer if args.transfer else None)
