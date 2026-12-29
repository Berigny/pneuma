"""Separate, seeded orders for each synthetic history. The provider sees no keys."""
import argparse
from hashlib import sha256
from pathlib import Path
import sys
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import domain_check
import domain_generation as gen
from provider_trial import digest, load, provider, save

PANEL = "2d0b18afe33ad3c03f0d0c62bc6ad4c65ee3c3f8f14e0e98cbee9f7ab5ac48cc"
SEEDS = {"calibration": (307,), "evaluation": (419, 503, 613)}
SYSTEM = ("Choose the one evidence line that answers the request. Return only its number. "
          "Return 0 if missing, ambiguous, withdrawn or conflicting. A completed change must "
          "match a previous value. Do not return any other text.")


def order(lines, seed, index):
    """Shuffle original positions then restore chronological order within each claim."""
    entries = domain_check.read("trial", lines)
    if not entries or None in entries:
        # An opaque statement may interact with any claim. Keep the history intact.
        return list(range(len(lines)))
    by_key = {}
    for i, entry in enumerate(entries):
        by_key.setdefault(entry.key, []).append(i)
    positions = sorted(range(len(lines)),
                       key=lambda i: sha256(f"{seed}/{index}/{i}".encode()).digest())
    return [by_key[entries[i].key].pop(0) for i in positions]


def panel(split):
    if digest(HERE / "source_panel.py") != PANEL:
        raise ValueError("unexpected panel")
    import source_panel
    return list(source_panel.cases(split).values())


def requests():
    for split, seeds in SEEDS.items():
        for index, task in enumerate(panel(split)):
            for seed in seeds:
                indices = order(task["lines"], seed, index)
                lines = [task["lines"][j] for j in indices]
                user = gen.frame(task["job"], lines, task["question"])["user"]
                yield dict(split=split, index=index, seed=seed, indices=indices,
                           frame=dict(system=SYSTEM, user=user))


def run(root, manifest, alias):
    if root.is_relative_to(HERE.parents[1]):
        raise ValueError("external archives only")
    folder = root / alias
    folder.mkdir(parents=True, exist_ok=True)
    adapter, weights = map(Path, load(manifest)[alias])
    ident = gen.fingerprint(adapter, weights)
    ident.update(panel=PANEL, script=digest(Path(__file__)))
    file = folder / "identity.json"
    if not file.exists():
        save(file, ident)
    if load(file) != ident:
        raise ValueError("runtime changed")
    with provider(adapter, weights, **gen.SETTINGS) as generate:
        for i, row in enumerate(requests()):
            path = folder / f"{i:03d}.json"
            if path.exists():
                seen = load(path)
                if any(seen[k] != v for k, v in row.items()) or seen["alias"] != alias:
                    raise ValueError("changed input")
                continue
            before = perf_counter_ns()
            raw = generate(row["frame"])
            save(path, dict(row, alias=alias, raw=raw, elapsed_ns=perf_counter_ns()-before))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("alias", choices=("b", "d", "e", "f"))
    args = parser.parse_args()
    run(args.root.resolve(), args.manifest, args.alias)
