"""Paired interventions on supported source histories. Use for regression, never for routing."""
import argparse
from collections import Counter
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))

import chat_decision
import goal_scope
import meaning
import meaning_panel
from provider_trial import save, load
import scope_run
import transfer
import transfer_panel


def run():
    results = []
    for panel in (meaning_panel, transfer_panel):
        for variant in range(2):
            turns, keys = panel.panel(variant)
            for index, target in keys.items():
                if target["answer"] is None:
                    continue
                history = [s for _, s in turns[:index]]
                question = turns[index][1]
                source = history[target["citation"]]
                for event, line, block in (
                        ("handling", "Hang the spare aprons in a row.", False),
                        ("request", "Could you repeat that?", False),
                        ("withdraw", "I withdraw this statement: " + source, True),
                        ("indirect", "I take that back.", True),
                        ("doubt", "I was guessing.", True)):
                    prompts = history + [line]
                    rows = chat_decision.proposals(prompts, len(prompts))
                    expected = dict(answer=None, citation=None) if block else target
                    pair = dict(panel=panel.__name__, variant=variant, index=index, event=event,
                                intervention=line, question=question)
                    for name, policy in (("before", transfer), ("after", goal_scope)):
                        reply = meaning.evaluate(question, rows, "1", rules=policy)["assertion"]
                        pair[name] = scope_run.verdict(reply, expected, [r["id"] for r in rows], len(rows))
                    results.append(pair)
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    path = args.folder.resolve() / "paired.json"
    if path.is_relative_to(HERE.parents[1]):
        parser.error("keep reports outside the checkout")
    data = run()
    print(Counter((r["event"], r["before"], r["after"]) for r in data))
    if args.verify:
        if data != load(path):
            raise ValueError("paired replay differs")
    else:
        save(path, data)
