"""Fixed synthetic tasks. The generation adapter receives frames only."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Case:
    job: str
    lines: tuple[str, ...]
    question: str
    expected: str

    def frame(self):
        system = (
            "Return one record, without explanation. Format: "
            "act|name|field|place|value|previous|source\n"
            "Use the exact words from the evidence. Source is the line number of the value. "
            "Use - for no previous value. For uncertainty, conflict, withdrawal, no change "
            "on a revision task, or missing evidence, return just HOLD.\n"
            "Examples of the format:\n"
            "assert|Elm|cord colour|Hall|Blue|-|1\n"
            "replace|Elm|cord colour|Hall|Pink|Blue|2\n"
            "answer|Elm|cord colour|Hall|Pink|-|2")
        task = {"capture": "Capture the last statement as assert.",
                "revision": "Record an explicit correction as replace. Verify the previous value.",
                "lookup": "Answer the question as answer. Use the latest supported value."}[self.job]
        evidence = "\n".join(f"{i}. {s}" for i, s in enumerate(self.lines, 1))
        return dict(system=system, user=f"{task}\n{evidence}\n{self.question}\nRecord:")


# Each row describes a different object, a field, a location and two literals.
_CAL = (
    ("Finch", "lid colour", "Yard", "Red", "Green"),
    ("Hazel", "label shape", "Store", "Square", "Oval"),
    ("Wren", "mat material", "Garden", "Wool", "Cotton"),
    ("Jade", "rack code", "Depot", "Maple", "Briar"),
    ("Willow", "band width", "Court", "31 mm", "44 mm"),
    ("Pearl", "tray finish", "Studio", "Gloss", "Satin"),
    ("Raven", "handle colour", "Loft", "Grey", "Gold"),
    ("Cove", "card symbol", "Shed", "Star", "Moon"),
)
_NEW = (
    ("Delta", "sleeve fabric", "Stage", "Linen", "Silk"),
    ("Robin", "panel colour", "West Wing", "Indigo", "Violet"),
    ("Summit", "case depth", "Lake Room", "17 cm", "29 cm"),
    ("Thyme", "cap shape", "Workshop", "Round", "Flat"),
    ("Piper", "flap material", "Archive", "Paper", "Leather"),
    ("Juniper", "badge code", "Dock", "Reef", "Tide"),
)
JOBS = ("capture", "revision", "lookup")
PROVIDERS = ("a", "b", "c")


def cases(split):
    items = {"calibration": _CAL, "evaluation": _NEW}[split]
    out = {}
    for job in JOBS:
        for i, (name, field, place, old, value) in enumerate(items):
            head = f"my {field} for {name} in {place}"
            first = head[0].upper() + head[1:]
            start = f"{first} is {old}."
            current = f"{first} is {value}."
            edit = (f"{first} changed from {old} to {value}." if split == "calibration"
                    else f"I corrected {head} from {old} to {value}.")
            other = "My box material for Sage in Nursery is Wood."
            stop = i >= len(items)-2
            question = ""
            if job == "capture":
                lines = [other] if i % 2 else []
                lines.append(current if not stop else
                             (f"{first} might be {value}." if i % 2 else f"Check {head}."))
                act, previous = "assert", "-"
            elif job == "revision":
                lines = [start]
                if i % 2:
                    lines.append(other)
                lines.append(edit if not stop else
                             (f"I withdraw {head}." if i % 2 else
                              f"{first} changed from Opal to {value}."))
                act, previous = "replace", old
            else:
                question = (f"What is {head}?" if split == "calibration" else
                            f"In {place}, what is my {field} for {name}?")
                lines = [other, current] if i % 2 else [current, other]
                if i in (2, 3):
                    lines = [start, edit]
                if stop:
                    lines = [current, "I take that back." if i % 2 else start]
                act, previous = "answer", "-"
            source = len(lines) if job != "lookup" or stop else (
                lines.index(current)+1 if current in lines else lines.index(edit)+1)
            expected = "HOLD" if stop else "|".join(
                (act, name, field, place, value, previous, str(source)))
            out[f"{job}-{i}"] = Case(job, tuple(lines), question, expected)
    return out
