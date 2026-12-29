"""Optional model choice among literal proposals, including unsupported alternatives."""
import re

import speech


def choices(case):
    # Do not supply resolution, a score or an expected answer. Include rival
    # values and doubtful claims. The subsequent check owns admissibility.
    rows = []
    for i, line in enumerate(case.lines, 1):
        act = speech.classify(dict(id=str(i), text=line))
        if not act.claim or not act.value:
            continue
        found = speech._REPORT.fullmatch(line)
        if not found:
            continue
        role = {"capture": "assert", "revision": "replace", "lookup": "answer"}[case.job]
        previous = act.old if role == "replace" else None
        rows.append("|".join((role, found["name"], found["field"], found["place"],
                              act.value, previous or "-", str(i))))
    return rows


def frame(case, mode):
    plain = case.frame()
    if mode == "free":
        return plain
    if mode != "choice":
        raise ValueError("unknown format")
    options = "\n".join(f"{i}. {row}" for i, row in enumerate(choices(case), 1))
    return dict(system="Pick the one correct record. Reply with its number only. "
                "Answer 0 for a conflict, withdrawal, uncertainty, unverified change or no match.",
                user=plain["user"].removesuffix("Record:")+"\nOptions:\n"+options+"\nNumber:")


def expand(case, mode, raw):
    if mode == "free":
        return raw
    if mode != "choice":
        raise ValueError("unknown format")
    number = raw.strip()
    if number == "0":
        return "HOLD"
    records = choices(case)
    if re.fullmatch(r"[1-9][0-9]{0,3}", number) and int(number) <= len(records):
        return records[int(number)-1]
    return ""
