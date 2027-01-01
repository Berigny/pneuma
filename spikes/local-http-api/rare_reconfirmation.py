"""Build the synthetic owner-reconfirmation control for the original rare probes.

The local driver supplies each slot and value as a fresh human declaration.
The rows are inputs for that control, never evidence of unsolicited recovery.
"""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import sys


sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assistant-eval"))
from rare_audit import RUNS, index, rare, read, require  # noqa: E402


KEY = re.compile(r"[a-z][a-z0-9-]{0,31}")


def _checked_facts(directory: Path, tag: str) -> tuple[dict, dict]:
    # Verify the bytes used for the declarations as well as those rare() audits.
    raw, run = read(directory / f"trial-{tag}.jsonl", "pneuma-assistant-eval-run/0")
    require(sha256(raw).hexdigest() == RUNS[tag], f"{tag} changed trial")
    raw, person = read(directory / f"plain-{tag}.jsonl", "pneuma-assistant-eval-person/0")
    expected = run[0]["person"]
    require(
        len(raw) == expected["bytes"] and sha256(raw).hexdigest() == expected["sha256"],
        f"{tag} changed script",
    )
    return index(person, "fact", "id"), index(person, "probe", "id")


def panel(directory: Path) -> list[dict[str, str]]:
    rows = []
    slots = {}
    labels = set()
    targets = set()
    for tag in RUNS:
        facts, questions = _checked_facts(directory, tag)
        for target, (_, _, state), _, result in rare(directory, tag):
            fact = facts[target[1]]
            slot = fact["slot"]
            key = "-".join(slot.lower().split())
            require(KEY.fullmatch(key), "invalid declaration key")
            require(slots.setdefault(key, slot) == slot, "declaration key collision")
            # A label identifies an occurrence, even when its fact is repeated.
            identity = f"rare-reconfirmation/0/{tag}/{result['probe']}"
            label = sha256(identity.encode("ascii")).hexdigest()
            require(label not in labels, "duplicate rare occurrence")
            labels.add(label)
            targets.add(target)
            rows.append({
                "label": label, "key": key, "value": fact["value"], "state": state,
                "question": questions[result["probe"]]["text"],
                "target": sha256("/".join(target).encode("ascii")).hexdigest(),
            })
    require(len(rows) == 200 and len(targets) == 12, "wrong historical panel")
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    print(json.dumps(panel(parser.parse_args().directory)))
