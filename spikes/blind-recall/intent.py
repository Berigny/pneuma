"""Earlier speech acts and current meaning are separate decisions, in the E76 trial."""
from collections import defaultdict
from dataclasses import dataclass
import re

import checked_read
import delivery
import early_chat
import neutral
import phrasing
import readings
import relevance
from scoped import Trial
import walk_trial


# Slots are copied from an earlier report, never from arbitrary query suffixes.
_ANCHOR = re.compile(r"My ([a-z]+(?: [a-z]+){0,4}) for ([A-Z][a-z]+) in "
                     r"([A-Z][a-z]+(?: [A-Z][a-z]+){0,2}) is [^?.!]+\.")
_ATTRIBUTES = {"size", "depth", "width", "height", "length", "material", "capacity",
               "shape", "code", "label", "number", "colour", "finish", "weight"}


@dataclass(frozen=True)
class Reading:
    canonical: str
    historical: bool = False


def requests(text):
    """A None reading can establish a request, never a particular answer."""
    match = _ANCHOR.fullmatch(text)
    if not match or relevance._has_caution(text):
        return
    field, name, place = match.groups()
    report = phrasing.read(text)
    if (not report or report["kind"] != "assert" or report["field"] != field
            or report["path"] != (place.lower(), name.lower())):
        return
    scope = f"{name} in {place}"
    label = f"{field} for {scope}"
    canonical = f"What is my {label}?"
    now, then = Reading(canonical), Reading(canonical, True)
    for previous in neutral.forms(text):
        yield previous, then
    for template in ("Remind me of my {}?", "Can you recall my {}?",
                     "What do you have for my {}?", "Can you give me my {}?",
                     "What is the {}?", "What's the {}?"):
        yield template.format(label), now
    for template in ("What was my {}?", "What did I say my {} was?",
                     "Which {} did I give you?", "What did I put down as my {}?"):
        yield template.format(label), then
    obj, _, attr = field.rpartition(" ")
    if obj and attr in _ATTRIBUTES:
        for question in (f"What {attr} is the {obj} for {scope}?",
                         f"Which {attr} is the {obj} for {scope}?",
                         f"What is the {attr} of the {obj} for {scope}?"):
            yield question, now
        yield f"What {attr} did I give the {obj} for {scope}?", then
    if attr == "choice" and obj:
        yield f"Which {obj} did we settle on for {scope}?", then
        yield f"What {obj} did we choose for {scope}?", then
    if field in ("task step", "work step", "project stage", "current step"):
        # This can be a request for a physical location or for progress.
        yield f"Where did we leave {scope}?", None
        yield f"Where did we leave off with {scope}?", None
        yield f"What step are we on for {scope}?", now
    yield f"What do you remember about {scope}?", None
    yield f"What do we know about {scope}?", None


def prepare(rows):
    """Require the whole live ordered cut before considering any exclusions."""
    if not walk_trial._cut(rows, [row["id"] for row in rows]):
        raise ValueError("incomplete or unavailable prompt cut")
    forms, keep, skipped = defaultdict(set), [], []
    for row in rows:
        text = row["text"]
        if text.endswith("?") and text in forms:
            skipped.append(row["id"])
            continue
        keep.append(row)
        if not text.endswith("?"):
            for request, reading in requests(text):
                forms[request].add(reading)
    return keep, forms, skipped


def checked(question, rows):
    if early_chat.objection(question, rows):
        return None
    retained = checked_read.exhaustive(question, rows)
    return delivery.confirm(question, retained, [r["id"] for r in retained], trial=Trial.COMBINED)


def proposals(question, forms):
    """Canonical readings take priority. Never turn a general request into a fact lookup."""
    options = readings.propose(question)
    if options:
        return tuple(Reading(q) for q in options)
    entries = forms.get(question, ())
    if None in entries:
        return ()
    return tuple(sorted(entries, key=lambda item: (item.canonical, item.historical)))
