"""Finite first-person wording proposals for the subject trials."""

import re
import unicodedata
from typing import Literal, TypedDict


class _Reading(TypedDict):
    path: tuple[str, ...]
    field: str
    kind: Literal["assert", "correct", "deny", "doubt", "confirm"]
    value: str | None
    old: str | None
    span: tuple[int, int] | None


def _pattern(text: str) -> re.Pattern[str]:
    return re.compile(text, re.IGNORECASE | re.DOTALL)


# Clause shapes are closed. Names and values are taken from the input.
_QUALIFIER = r"for|in|within|at"
_ATTRIBUTE = r"colou?r|code|name|number|label|size|shape|type"
_WHAT_IS = r"what\s+is|what['’]s"
_AFTER = rf"(?P<after>(?:\s+(?:{_QUALIFIER})\s+.+)?)"
_OWNED = rf"(?:my|the\s+(?P<attribute>{_ATTRIBUTE})\s+of\s+my)\s+"
_PREFIX = _pattern(rf"(?P<scope>(?:{_QUALIFIER})\s+[^,]+),\s*")
_SPLIT = _pattern(rf"\s+({_QUALIFIER})\s+")
_ASK_CURRENT = _pattern(r"\b(?:now|currently|right\s+now)\Z")
_QUESTIONS = (
    _pattern(rf"(?:{_WHAT_IS})\s+{_OWNED}(?P<item>.+)"),
    _pattern(rf"(?:what|which)\s+(?P<attribute>{_ATTRIBUTE})\s+is\s+my\s+(?P<item>.+)"),
    _pattern(
        rf"(?:what|which)\s+(?P<item>.+?)\s+do\s+i\s+(?:use|have|wear|keep){_AFTER}"
    ),
    _pattern(
        rf"(?:(?:can|could|would)\s+you\s+)?(?:tell|remind)\s+me\s+"
        rf"what\s+my\s+(?P<item>.+?)\s+is{_AFTER}"
    ),
)
_CORRECTIONS = (
    _pattern(
        r"i\s+(?:changed|corrected|updated)\s+my\s+(?P<item>.+?)"
        r"\s+from\s+(?P<old>.+?)\s+to\s+(?P<value>.+)"
    ),
    _pattern(r"my\s+(?P<item>.+?)\s+changed\s+from\s+(?P<old>.+?)\s+to\s+(?P<value>.+)"),
    _pattern(
        r"correction:\s*my\s+(?P<item>.+?)\s+was\s+(?P<old>.+?),"
        r"\s*(?:now\s+it\s+is|it\s+is\s+now|now)\s+(?P<value>.+)"
    ),
)
_OPEN_DOUBT = _pattern(
    rf"i(?:\s+(?:do\s+not\s+know|don['’]t\s+know|am\s+(?:not\s+sure|unsure))"
    rf"|['’]m\s+(?:not\s+sure|unsure))\s+what\s+my\s+(?P<item>.+?)\s+is{_AFTER}"
)
_PREFACE = _pattern(
    r"(?:(?P<confirm>i\s+(?:(?:now|can)\s+)?confirm(?:\s+that)?)|"
    r"(?P<deny>i\s+deny\s+that)|"
    r"(?P<doubt>i\s+(?:think|believe|suspect)(?:\s+that)?"
    r"|i(?:\s+am|['’]m)\s+(?:not\s+sure|unsure)\s+(?:if|whether)))"
    r"(?:\s*:\s*|\s+)"
)
_COPULA = _pattern(
    rf"{_OWNED}(?P<item>.+?)\s+"
    r"(?P<link>is\s+not|isn['’]t|(?:might|may|could)\s+be|is)\s+(?P<value>.+)"
)
_USE = _pattern(
    r"i\s+(?P<negative>(?:do\s+not|don['’]t)\s+)?use\s+"
    r"(?P<value>.+?)\s+as\s+my\s+(?P<item>.+)"
)
_PROBABLE = _pattern(r"(?:maybe|perhaps|possibly|probably|likely|apparently|presumably)\s+")
_DOUBT_TRAIL = _pattern(r",\s*i\s+(?:think|believe|suspect)\Z")
_CURRENT = _pattern(r"(?:now|currently)\s+")

# Reserve words that could otherwise swallow a second reading, speech
# attribution, a negation, or time as part of a field, label or value.
_RESERVED = frozenset("""
    and or either neither versus if unless whether but except
    not no maybe perhaps probably possibly unsure only sure likely apparently presumably
    allegedly supposedly reportedly uncertain unknown unclear undecided unconfirmed
    known certain settled never almost nearly
    is are was were be been am may might could would should
    i you my your his her their our she he they we it
    says say said told hears heard reports report reported claims claimed wrote written
    suggests suggested according per estimated approximately roughly
    believe believes think thinks thought suspect confirm confirmed deny denied
    used changed corrected updated meant guess appears seems
    for in within at from to on as of by about
    before after since until during between around last next earlier later
    old former previously formerly current currently now today yesterday tomorrow
    day days week weeks month months year years period periods ago originally
    please what when which where who how why
""".split())
_CALENDAR_NAMES = frozenset("""
    monday tuesday wednesday thursday friday saturday sunday
    january february march april may june july august september october november december
""".split())


_DATE = re.compile(r"\b[0-9]{4}-[0-9]{1,2}(?:-[0-9]{1,2})?\b")


def _normalize(text: str) -> str:
    return unicodedata.normalize("NFC", " ".join(text.split()).lower())


def _phrase(text: str) -> str | None:
    normalized = _normalize(text)
    words = normalized.split()
    if not words or _DATE.search(normalized):
        return None
    if _CALENDAR_NAMES.intersection(words) and any(word.isdecimal() for word in words):
        return None
    for word in words:
        if word in _RESERVED:
            return None
        for part in re.split(r"[-'’]", word):
            if not part or not part[0].isalnum():
                return None
            if not all(c.isalnum() or unicodedata.category(c).startswith("M") for c in part):
                return None
    return normalized


def _qualifiers(parts: list[str]) -> tuple[tuple[str, ...], str | None] | None:
    """Read a postfix chain, inner context first, with one named subject."""
    contexts = []
    subject = None
    for marker, raw in zip(parts[::2], parts[1::2]):
        label = _phrase(raw)
        if (
            label is None
            or not any(char.isalpha() for char in label)
            or _CALENDAR_NAMES.intersection(label.split())
        ):
            return None
        if marker.lower() == "for":
            if subject is not None:
                return None
            subject = label
        else:
            contexts.append(label)
    return tuple(reversed(contexts)), subject


def _surface(
    text: str, *, question: bool
) -> tuple[str, int, tuple[str, ...], str | None] | None:
    if not isinstance(text, str):
        return None
    start = len(text) - len(text.lstrip())
    cut = text[start:].rstrip()
    punctuation = "?" if question else ".!"
    if cut and cut[-1] in punctuation:
        cut = cut[:-1].rstrip()

    contexts: list[str] = []
    subject = None
    while match := _PREFIX.match(cut):
        # The space puts a leading qualifier in the same position as a postfix.
        found = _qualifiers(_SPLIT.split(" " + match["scope"])[1:])
        if found is None:
            return None
        outer, named = found
        if named is not None:
            if subject is not None:
                return None
            subject = named
        contexts.extend(outer)
        start += match.end()
        cut = cut[match.end():]
    return cut, start, tuple(contexts), subject


def _target(
    match: re.Match[str], contexts: tuple[str, ...], subject: str | None
) -> tuple[tuple[str, ...], str] | None:
    groups = match.groupdict()
    head = match["item"] + (groups.get("after") or "")
    raw_field, *parts = _SPLIT.split(head)
    field = _phrase(re.sub(r"^current\s+", "", raw_field, flags=re.IGNORECASE))
    suffix = _qualifiers(parts)
    if field is None or not any(c.isalpha() for c in field) or suffix is None:
        return None
    if any(word.endswith(("'s", "’s")) for word in field.split()):
        return None
    inner, named = suffix
    if (contexts and inner) or (subject is not None and named is not None):
        return None
    path = contexts + inner
    name = subject if subject is not None else named
    if name is not None:
        path += (name,)
    if len(path) > 7:
        return None
    attribute = groups.get("attribute")
    if attribute is not None:
        field += " " + attribute.lower()
    field = " ".join("colour" if word == "color" else word for word in field.split())
    return path, field


def ask(text: str) -> tuple[tuple[str, ...], str] | None:
    """Propose the explicit scope and field of a supported question."""
    found = _surface(text, question=True)
    if found is None:
        return None
    cut, _, contexts, subject = found
    cut = _ASK_CURRENT.sub("", cut).rstrip()
    for pattern in _QUESTIONS:
        if match := pattern.fullmatch(cut):
            return _target(match, contexts, subject)
    return None


def _result(
    text: str,
    target: tuple[tuple[str, ...], str] | None,
    kind: Literal["assert", "correct", "deny", "doubt", "confirm"],
    span: tuple[int, int] | None = None,
    old: str | None = None,
) -> _Reading | None:
    if target is None:
        return None
    value = None
    if span is not None:
        lo, hi = span
        raw = text[lo:hi]
        lo += len(raw) - len(raw.lstrip())
        hi -= len(raw) - len(raw.rstrip())
        span = (lo, hi)
        value = text[lo:hi]
        if _phrase(value) is None:
            return None
    path, field = target
    return {"path": path, "field": field, "kind": kind, "value": value, "old": old, "span": span}


def read(text: str) -> _Reading | None:
    """Propose a literal span and distinguish assertion, correction, denial and doubt."""
    found = _surface(text, question=False)
    if found is None:
        return None
    cut, start, contexts, subject = found

    for pattern in _CORRECTIONS:
        if match := pattern.fullmatch(cut):
            old = match["old"].strip()
            if _phrase(old) is None or old == match["value"].strip():
                return None
            lo, hi = match.span("value")
            return _result(text, _target(match, contexts, subject), "correct",
                           (start + lo, start + hi), old)
    if match := _OPEN_DOUBT.fullmatch(cut):
        return _result(text, _target(match, contexts, subject), "doubt")

    kind: Literal["assert", "deny", "doubt", "confirm"] = "assert"
    lead = _PREFACE.match(cut)
    if lead is not None:
        if lead["deny"] is not None:
            kind = "deny"
        elif lead["doubt"] is not None:
            kind = "doubt"
        else:
            kind = "confirm"
        cut = cut[lead.end():]
        start += lead.end()

    match = _COPULA.fullmatch(cut) or _USE.fullmatch(cut)
    if match is None:
        return None
    groups = match.groupdict()
    link = _normalize(groups.get("link") or "is")
    if groups.get("negative") is not None:
        link = "is not"
    if link != "is":
        if kind != "assert" and kind != "doubt":
            return None
        if link in ("is not", "isn't", "isn’t"):
            if kind != "assert":
                return None
            kind = "deny"
        else:
            kind = "doubt"

    lo, hi = match.span("value")
    raw = match["value"]
    probable = _PROBABLE.match(raw)
    trailing = _DOUBT_TRAIL.search(raw)
    if probable or trailing:
        if kind not in ("assert", "doubt"):
            return None
        kind = "doubt"
        if probable:
            lo += probable.end()
        if trailing:
            hi = match.start("value") + trailing.start()
    elif kind in ("assert", "confirm") and (current := _CURRENT.match(raw)):
        lo += current.end()
    return _result(text, _target(match, contexts, subject), kind, (start + lo, start + hi))
