"""Question-only interpretations and checked selection on one synthetic cut."""

import re
import unicodedata

import lens_rules
import phrasing
from live_chain import select


_OPTIONS = ("badge colour", "badge code")
_BINDING_FIELD = "badge detail"
_RELATIONS = {
    "colour": "badge colour",
    "color": "badge colour",
    "badge colour": "badge colour",
    "badge color": "badge colour",
    "code": "badge code",
    "badge code": "badge code",
}
_DETAIL = re.compile(r"\bbadge\s+detail\b", re.I)
_BADGE_HUE = re.compile(r"\bbadge\s+hue\b", re.I)
_HUE_QUESTION = re.compile(
    r"\b(?:which|what)\s+hue\s+is\s+my\s+badge\b|"
    r"\b(?:what\s+is|what['’]s)\s+the\s+hue\s+of\s+my\s+badge\b",
    re.I,
)
_NAMED = re.compile(r"(?<!\S)for(?=\s)", re.I)
_POSITIVE = {"assert", "confirm", "correct"}
_STATUSES = ("live", "withdrawn", "erased", "tainted")


def _rewrite(question, pattern, replacements, fields, path=None):
    # A phrase that occurs inside a scope label cannot rewrite the field.
    for match in pattern.finditer(question):
        options = tuple(
            question[:match.start()] + name + question[match.end():]
            for name in replacements
        )
        readings = tuple(phrasing.ask(option) for option in options)
        if any(reading is None for reading in readings):
            continue
        if tuple(reading[1] for reading in readings) != fields:
            continue
        expected = readings[0][0] if path is None else path
        if all(reading[0] == expected for reading in readings):
            return options
    return ()


def propose(question: str) -> tuple[str, ...]:
    """Return up to four question interpretations, independent of the history."""
    if not isinstance(question, str):
        return ()
    topic = phrasing.ask(question)
    if topic is None:
        return _rewrite(
            question, _HUE_QUESTION, ("What is my badge colour",), ("badge colour",)
        )
    path, field = topic
    if field == _BINDING_FIELD:
        return _rewrite(question, _DETAIL, _OPTIONS, _OPTIONS, path)
    if field == "badge hue":
        return _rewrite(question, _BADGE_HUE, ("badge colour",), ("badge colour",), path)
    return (question,)


def _relation(value):
    if value is None:
        return None
    label = unicodedata.normalize("NFC", " ".join(value.lower().split()))
    return _RELATIONS.get(label)


def _omits(shorter, longer):
    """A proper ordered subsequence, including a missing middle qualifier."""
    remaining = iter(longer)
    return len(shorter) < len(longer) and all(label in remaining for label in shorter)


def _literal(text, report):
    value, span = report["value"], report["span"]
    if span is None:
        return value is None and report["kind"] == "doubt"
    start, end = span
    if not (0 <= start < end <= len(text) and text[start:end] == value):
        return False
    return report["kind"] != "correct" or bool(report["old"] and report["old"] in text)


def _binding_rows(turns, path, named):
    """Collect checked binding rows at one cut and flag unresolved attachments."""
    if not isinstance(turns, (list, tuple)):
        return None
    rows = []
    doubtful = False
    seen = set()
    day = 0
    for turn in turns:
        if not isinstance(turn, dict):
            return None
        key, at, status = (turn.get(name) for name in ("id", "day", "status"))
        if (not isinstance(key, str) or not key.strip() or key in seen
                or type(at) is not int or at < max(1, day) or status not in _STATUSES):
            return None
        seen.add(key)
        day = at
        if status != "live":
            # This fixture has one scope. The unavailable text is opaque.
            doubtful = True
            continue
        text = turn.get("text")
        if not isinstance(text, str):
            return None
        report = phrasing.read(text)
        if report is None or report["field"] != _BINDING_FIELD:
            continue
        other = report["path"]
        if other != path:
            doubtful |= _omits(other, path) or _omits(path, other)
            continue
        if bool(_NAMED.search(text)) != named or not _literal(text, report):
            doubtful = True
            continue
        rows.append((key, report["kind"], report["value"], report["old"]))
    return rows, doubtful


def _settle(rows):
    """Use complete live evidence, with witnessed earlier replacement links."""
    prior = set()
    replaced = set()
    for _, kind, value, old in rows:
        if kind == "correct":
            if old not in prior:
                return None, False
            replaced.add(old)
        if kind in _POSITIVE:
            if value in replaced:
                return None, False
            prior.add(value)
    winner = select(rows, [row[0] for row in rows])
    if winner is None:
        return None, False
    value = next(value for key, _, value, _ in rows if key == winner)
    field = _relation(value)
    if field is None:
        return None, False
    for _, kind, denied, _ in rows:
        if kind == "deny" and _relation(denied) in (None, field):
            return None, False
    transition = any(kind == "correct" and new == value for _, kind, new, _ in rows)
    return field, transition


def _evaluate(options, turns):
    """Retain the real constraint and adaptation traces for local checks."""
    path = phrasing.ask(options[0])[0]
    named = bool(_NAMED.search(options[0]))
    found = _binding_rows(turns, path, named)
    if found is None:
        return ()
    rows, doubtful = found
    settled, transition = _settle(rows)
    support = {_relation(value) for _, kind, value, _ in rows if kind in _POSITIVE}
    results = []
    for question in options:
        _, field = phrasing.ask(question)
        supported = field in support
        replacing = transition and settled == field and not doubtful
        levels = []
        for depth in range(len(path) + 1):
            leaf = depth == len(path)
            anchored = supported if leaf else bool(support)
            levels.append({
                "key": f"interpretation-{depth}",
                "source": anchored,
                "identity": anchored,
                "relation": anchored,
                "doubt": leaf and (doubtful or (supported and settled != field)),
                "replacement": leaf and replacing,
                "observed": leaf and replacing,
            })
        results.append((question, lens_rules.evaluate(levels, transition=replacing)))
    return tuple(results)


def choose(question: str, turns) -> str | None:
    """Select a question interpretation. The answer checker handles release."""
    options = propose(question)
    if len(options) < 2:
        return options[0] if options else None
    allowed = [q for q, result in _evaluate(options, turns) if result["allowed"]]
    return allowed[0] if len(allowed) == 1 else None
