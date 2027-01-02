"""Competing readings of shared names. Synthetic checked references only.

A positive relationship witness can distinguish siblings. An absent,
blocked or disputed source on its rival can never supply that witness.
"""
from collections import Counter
from itertools import combinations
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from recursive_reader import registry, level, lens_rules
    from test_recursive_reader import FINDINGS
finally:
    sys.path.pop(0)


def rival_pairs(histories):
    for history in histories:
        labels, paths = registry(history["subjects"])
        fields = {key: {} for key in paths}
        for row in history["claims"]:
            fields[row["subject"]].setdefault(row["attribute"], []).append(row["state"])
        for a, b in combinations(sorted(paths), 2):
            if set(labels[a]).isdisjoint(labels[b]):
                continue
            for prop in sorted(set(fields[a]) & set(fields[b])):
                yield {k: (paths[k], fields[k][prop]) for k in (a, b)}


def compete(pair, *, link=None, objections=()):
    """The optional link is an independent, exclusive full-path witness.

    Test the two possibilities in isolation. Keep the question unresolved
    if its reference is absent, even if one branch alone has usable facts.
    """
    walks = {}
    for key, (path, states) in pair.items():
        levels = [level(k, doubt=k in objections, identity=link is None or
                        path[:i] == link[:i]) for i, k in enumerate(path, 1)]
        terminal = levels[-1]
        terminal["source"] = "live" in states
        terminal["doubt"] |= states.count("live") > 1 or any(
            s not in ("live", "superseded") for s in states)
        walks[key] = lens_rules.evaluate(levels)
    usable = [k for k in pair if walks[k]["allowed"]]
    winner = usable[0] if len(usable) == 1 and pair[usable[0]][0] == link else None
    return winner, walks


def simulate(panel):
    results = Counter()
    for pair in rival_pairs(panel):
        winner, unbound = compete(pair)
        assert winner is None
        results["shared"] += 1
        results["only_one_usable"] += sum(r["allowed"] for r in unbound.values()) == 1
        for key, (path, states) in pair.items():
            expected = key if states.count("live") == 1 and set(states) <= {
                "live", "superseded"} else None
            winner, walks = compete(pair, link=path)
            assert winner == expected
            assert all(not w["allowed"] for k, w in walks.items() if k != key)
            results["identified" if winner else "withheld"] += 1
            assert compete(pair, link=path[:-1])[0] is None
            assert compete(pair, link=path + ("extra",))[0] is None
            for k in path:
                assert compete(pair, link=path, objections=(k,))[0] is None
                results["blocked"] += 1
    return results


class SharedNames(unittest.TestCase):
    def test_checked_scope_and_sibling_ambiguity(self):
        panel = json.loads((FINDINGS / "09-fresh-histories.json").read_text(encoding="utf-8"))
        results = simulate(panel)
        self.assertEqual(Counter(shared=12, only_one_usable=6, identified=18,
                                 withheld=6, blocked=56), results)
