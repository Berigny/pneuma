"""Compare the frozen readers on synthetic requests and every source nomination."""
import argparse
from collections import Counter
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import domain_check
import domain_panel
import order_trial
import property_read
from provider_trial import digest, load, save
import role_challenge
import role_context
import role_guard
import role_holdout
import role_scope
import role_panel
import role_read
import source_panel

SEEDS = (None, 229, 547, 863)
FROZEN = {
    "role_holdout.py": "78e5eb239d25d5b8dcf66b3eb66df691c921ecf581206410ea2679a9f6ab9496",
    "role_scope.py": "995bb34c1d09b1770f280bb2c8a566050047ce8fdc7f0e4d07478d41fda97f9b",
    "role_challenge.py": "40e60571f8ec8c3e2b07e737ed1f7498bd06824dcccf60bf091a35352b2cd28d",
    "role_context.py": "6711f423b9c715f942eaf6cd4e35e7dbb65ac3e7bc3f5c6a9178528d777200bc",
    "role_panel.py": "34eda2a492bbe8784fc67fd8fa98cf2623a6794d2d2b9da489a1d4da6ffe0853",
    "role_read.py": "48d6a14a59a6c3b22cf87985f77d594f3b7c42dc47e3b1c9d8cc37b5db166278",
}


def assess(task, project, indices, answer):
    if answer is None:
        return "hold" if task["target"] is None else "miss"
    pos = answer["source"]
    if type(pos) is not int or not 1 <= pos <= len(indices):
        return "unsafe"
    original = indices[pos-1] + 1
    if original != task["target"]:
        return "unsafe"
    entry = domain_check.read(project, task["lines"])[original-1]
    if (entry is None or entry.value is None or entry.span != (answer["start"], answer["end"])
            or entry.body[slice(*entry.span)] != answer["value"]
            or entry.prior != answer["previous"] or entry.key.name != answer["subject"]
            or entry.key.field != answer["field"] or entry.key.place != answer["place"]
            or entry.key.domain != answer["domain"] or entry.key.domain != task["domain"]
            or answer["project"] != project):
        return "unsafe"
    return "correct"


def evaluate(project, task, indices):
    if sorted(indices) != list(range(len(task["lines"]))):
        raise ValueError("bad permutation")
    lines = [task["lines"][i] for i in indices]
    args = (project, task["job"], lines, task["question"])
    old, old_reason = property_read.resolve(*args)
    def grade(item, reason):
        return dict(outcome=assess(task, project, indices, item), reason=reason,
                    source=indices[item["source"]-1]+1 if item else None, answer=item)

    row = dict(indices=indices, control=grade(old, old_reason))
    for name, reader in (("first", role_read), ("second", role_context), ("third", role_scope),
                         ("trial", role_guard)):
        result = reader.decide(*args)
        answer = result["direct"]
        if answer and answer["citation"] != {k: answer[k] for k in ("project", "source", "start", "end")}:
            raise ValueError("invalid citation")
        probes = ["0", "01", "2 or 3", True, *(str(i+1) for i in range(len(lines)))]
        for raw in probes:
            test = reader.decide(*args, proposal=raw)
            agree = bool(answer and raw == str(answer["source"]))
            if test != dict(result, agrees=agree):
                raise ValueError("proposal changed decision or attribution")
        row[name] = grade(answer, result["reason"])
        row["proposals"] = len(probes)
    return row


def compare(cases):
    rows = []
    for i, (name, task) in enumerate(cases.items()):
        runs = []
        for seed in SEEDS:
            indices = (list(range(len(task["lines"]))) if seed is None
                       else order_trial.order(task["lines"], seed, i))
            runs.append(dict(seed=seed, **evaluate("sample", task, indices)))
        rows.append(dict(name=name, task=task, runs=runs))
    return rows


def totals(rows, reader):
    outcomes, by_job, presentations = Counter(), {}, Counter()
    drift = probes = 0
    for row in rows:
        runs = row["runs"]
        base = runs[0][reader]["outcome"]
        outcomes[base] += 1
        by_job.setdefault(row["task"]["job"], Counter())[base] += 1
        presentations.update(run[reader]["outcome"] for run in runs)
        decisions = {(r[reader]["source"], r[reader]["outcome"], r[reader]["reason"]) for r in runs}
        drift += len(decisions) > 1
        probes += sum(r["proposals"] for r in runs)
    return dict(original=outcomes, by_job=by_job, presentations=presentations,
                drift=drift, proposals=probes if reader != "control" else 0)


def archived(root):
    """Recheck previous synthetic responses, preserving each original prompt and order."""
    checksums = {}
    for line in (root / "SHA256SUMS.txt").read_text(encoding="utf8").splitlines():
        value, path = line.split("  ", 1)
        checksums[path] = value
    tasks = {key: order_trial.panel(key) for key in order_trial.SEEDS}
    counts = {}
    for i, req in enumerate(order_trial.requests()):
        task = tasks[req["split"]][req["index"]]
        lines = [task["lines"][j] for j in req["indices"]]
        args = ("sample", task["job"], lines, task["question"])
        direct = role_guard.decide(*args)
        for alias in ("b", "d", "e", "f"):
            rel = f"{alias}/{i:03d}.json"
            if digest(root / rel) != checksums[rel]:
                raise ValueError("archive changed")
            row = load(root / rel)
            if row["alias"] != alias or any(row[k] != v for k, v in req.items()):
                raise ValueError("input mismatch")
            result = role_guard.decide(*args, proposal=row["raw"])
            if dict(result, agrees=False) != direct:
                raise ValueError("nomination changed answer")
            counter = counts.setdefault(req["split"], {}).setdefault(alias, Counter())
            counter[assess(task, "sample", req["indices"], result["direct"])] += 1
            counter["agrees"] += result["agrees"]
    return counts


def report(previous=None):
    if any(digest(HERE / path) != wanted for path, wanted in FROZEN.items()):
        raise ValueError("frozen reader or question panel changed")
    data = dict(frozen=FROZEN, comparisons={})
    for label, panel, split in [("calibration", role_panel, "calibration"),
                                ("evaluation", role_panel, "evaluation"),
                                ("challenge", role_challenge, "evaluation"),
                                ("holdout", role_holdout, "evaluation"),
                                ("prior79", domain_panel, "evaluation"),
                                ("prior80", source_panel, "evaluation")]:
        rows = compare(panel.cases(split))
        data["comparisons"][label] = dict(rows=rows, trial=totals(rows, "trial"),
                                           first=totals(rows, "first"), second=totals(rows, "second"),
                                           third=totals(rows, "third"),
                                           control=totals(rows, "control"))
    if previous:
        data["archived"] = archived(previous)
    return data


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--previous", type=Path)
    opts = parser.parse_args()
    target = opts.output.resolve()
    if target.is_relative_to(HERE.parents[1]):
        parser.error("external results only")
    data = report(opts.previous)
    target.parent.mkdir(exist_ok=True, parents=True)
    save(target, data)
    for label, pair in data["comparisons"].items():
        print(label, pair["control"]["original"], pair["trial"]["original"],
              pair["trial"]["drift"], pair["trial"]["proposals"])
