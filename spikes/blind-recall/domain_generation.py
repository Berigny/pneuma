"""Matched local inference on sealed synthetic tasks. No targets in the generation frame."""
import argparse
import json
from pathlib import Path
import sys
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

from provider_trial import digest, load, save, provider

PANEL = "9bb2efaefc73b05080f9e31c0a17740df95106cc24f5b6715b93be4a47b3b118"
JOBS = ("capture", "interpretation", "correction", "retrieval")
MODES = ("b", "d", "e")
SPLITS = ("calibration", "evaluation")
DOMAINS = dict(V="visual", W="wording", S="sound", M="motion", N="measurement", A="action")
SETTINGS = dict(context_size=4096, max_tokens=12)


def samples(split):
    if digest(HERE / "domain_panel.py") != PANEL:
        raise ValueError("unexpected task set")
    import domain_panel
    cases = domain_panel.cases(split)
    if len(cases) != 32 or any(sum(c["job"] == j for c in cases.values()) != 8 for j in JOBS):
        raise ValueError("unbalanced tasks")
    return cases


def frame(job, lines, question):
    system = ("Pick the single evidence line answering the request and classify its property. "
              "Use V for visual appearance, W for wording, S for sound, M for motion, "
              "N for a measured quantity, A for an action or command. "
              "A name or the fact that a source is text does not determine the property. "
              "Reply with just the line number and letter, for example 2V. "
              "Reply 0 if ambiguous, conflicting, unverified, withdrawn or missing. "
              "A correction requires an observed change from a matching earlier value.")
    body = "\n".join(f"{i}. {line}" for i, line in enumerate(lines, 1))
    return dict(system=system, user=f"Task: {job}\nEvidence:\n{body}\nRequest: {question}\nAnswer:")


def prompt(case):
    return frame(case["job"], case["lines"], case["question"])


def fingerprint(adapter, weights):
    files = sorted(p for p in weights.rglob("*") if p.is_file()) if weights.is_dir() else [weights]
    if not files:
        raise ValueError("empty model")
    return dict(adapter=digest(adapter), weights={str(p.relative_to(weights.parent)): digest(p) for p in files},
                settings=SETTINGS, worker=digest(HERE / "generate.mjs"),
                generator=digest(Path(__file__)), panel=PANEL)


def run(root, manifest, alias):
    if root.is_relative_to(HERE.parents[1]):
        raise ValueError("use an external archive")
    path = root / alias
    path.mkdir(exist_ok=True, parents=True)
    adapter, weights = map(Path, load(manifest)[alias])
    identity = fingerprint(adapter, weights)
    if (path / "identity.json").exists():
        if load(path / "identity.json") != identity:
            raise ValueError("different runtime")
    else:
        save(path / "identity.json", identity)
    with provider(adapter, weights, **SETTINGS) as generate:
        for split in SPLITS:
            batch = path / split
            batch.mkdir(exist_ok=True)
            for i, case in enumerate(samples(split).values()):
                request = prompt(case)
                output = batch / f"{i:02d}.json"
                if output.exists():
                    if load(output)["frame"] != request:
                        raise ValueError("different input")
                    continue
                before = perf_counter_ns()
                text = generate(request)
                save(output, dict(frame=request, raw=text, elapsed_ns=perf_counter_ns()-before,
                                  provider=alias, split=split, index=i))
            print(alias, split, "32 generated", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("alias", choices=MODES)
    args = parser.parse_args()
    run(args.root.resolve(), args.manifest, args.alias)
