"""Check short quotations against one current synthetic read."""

from dataclasses import dataclass
import re


_WORD = r"[^\W_]+(?:[-'’][^\W_]+)*"
_PHRASE = rf"{_WORD}(?: {_WORD}){{0,7}}?"
_FIELD = rf"(?P<field>{_PHRASE})"
_DAY = r"(?P<day>-?[0-9]{1,18})"
_CLAUSE = r"(?P<value>[^.\r\n]+)"
_FLAGS = re.IGNORECASE
_QUESTIONS = (
    ("property", re.compile(rf"what (?:is|are|was|were) my {_FIELD}", _FLAGS)),
    ("location", re.compile(rf"where (?:do|did) i keep my {_FIELD}", _FLAGS)),
    ("work", re.compile(r"where (?:do|did) i work", _FLAGS)),
    ("home", re.compile(r"where (?:do|did) i live", _FLAGS)),
    ("employer", re.compile(r"who employs me", _FLAGS)),
)
_STATEMENTS = (
    ("property", re.compile(
        rf"my {_FIELD} (?P<verb>is|are|was|were|might be|may be) {_CLAUSE}", _FLAGS)),
    ("property", re.compile(
        rf"i correct my {_FIELD} from (?P<old>[^.\r\n]+?) to {_CLAUSE}", _FLAGS)),
    ("location", re.compile(
        rf"i (?P<verb>keep|kept) my {_FIELD} (?:at|in|on) {_CLAUSE}", _FLAGS)),
    ("work", re.compile(rf"i (?P<verb>work|worked) at {_CLAUSE}", _FLAGS)),
    ("home", re.compile(rf"i (?P<verb>live|lived) in {_CLAUSE}", _FLAGS)),
)
_DATE_FIRST = re.compile(rf"on day {_DAY}, (?P<body>.+)", _FLAGS)
_DATE_LAST = re.compile(rf"(?P<body>.+?),? on day {_DAY}", _FLAGS)
_PAST = re.compile(r"\b(?:was|were|did)\b", _FLAGS)
_WORDS = re.compile(_PHRASE)
_DATE_QUALIFIER = re.compile(r" (?:day|week|month|year) -?[0-9]+\b", _FLAGS)
_UNCERTAIN = frozenset("""
    after and apparently are as before but either except first formerly however
    if is later maybe might neither never no nor not now or perhaps possibly
    probably rather seems sometimes then uncertain unknown unless until used was
    were when whether would yet
""".split())
_QUALIFIERS = frozenset("""
    according allegedly although at because by during for from in on outside
    reportedly since supposedly through within without
""".split())
_TIME_WORDS = frozenset("""
    currently friday last monday next previously recently saturday sunday
    thursday today tomorrow tonight tuesday wednesday yesterday
""".split())
_PAST_VERBS = {"was", "were", "kept", "worked", "lived"}
_STATUSES = {"live", "withdrawn", "erased", "tainted"}
_UNBOUND_CHANGES = (
    "make that ", "i take that back", "scratch that", "actually ",
    "i was wrong", "that's wrong", "on second thought", "correction ",
)
_CONTRACTIONS = {
    "i'm": "i am", "i've": "i have", "i'd": "i had",
    "don't": "do not", "didn't": "did not", "wasn't": "was not",
    "haven't": "have not", "hadn't": "had not", "won't": "will not",
}
_PERSON = (
    r"\bi (?:(?:am|was|do|did|have|had|will|not|never|no longer"
    r"|still|currently|stopped|used to) )*"
)
_WORK = r"(?:work|worked|working)"
_RELATION_MENTIONS = {
    "home": re.compile(rf"\bmy home\b|{_PERSON}(?:live|lived|living|reside|resided|residing)\b"),
    "work": re.compile(
        rf"\bmy workplace\b|{_PERSON}(?:{_WORK}\b(?! (?:as|for)\b)|employed at\b)"
    ),
    "employer": re.compile(
        rf"\b(?:my employer|employs me|employed me)\b"
        rf"|{_PERSON}(?:{_WORK} for|employed by|an employee of)\b"
        rf"|{_PERSON}employed(?: any ?more)?$"
    ),
    "role": re.compile(
        rf"\bmy role\b|{_PERSON}(?:{_WORK}|serve|served|serving|act|acted|acting) as\b"
        rf"|{_PERSON}(?:hold|held|holding) the role of\b"
        r"|\bi (?:am|was) (?:not|no longer|never) (?:a|an|the)\b"
    ),
}


@dataclass(frozen=True)
class _Turn:
    identifier: str
    day: int
    text: str | None


@dataclass(frozen=True)
class _Assertion:
    turn: _Turn
    topic: tuple[str, str]
    kind: str
    span: tuple[int, int] | None
    old: str | None = None

    @property
    def value(self):
        if self.span is None:
            return None
        start, end = self.span
        return self.turn.text[start:end]


def _words(text):
    words = text.casefold().split()
    return " ".join("colour" if word == "color" else word for word in words)


def _has_qualifier(text):
    words = text.casefold().replace("’", "'").replace("-", " ").split()
    return bool(_DATE_QUALIFIER.search(text)) or any(
        word.endswith("n't") or word in _UNCERTAIN or word in _QUALIFIERS or word in _TIME_WORDS
        for word in words
    )


def _topic(kind, match):
    field = _words(match.groupdict().get("field") or "")
    if _has_qualifier(field):
        return None
    if kind == "property" and field in {"employer", "role"}:
        return (field, "")
    return (kind, field)


def _date_clause(text):
    return _DATE_FIRST.fullmatch(text) or _DATE_LAST.fullmatch(text)


def _question(text):
    if not isinstance(text, str) or not text.strip().endswith("?"):
        return None
    text = " ".join(text.strip()[:-1].split())
    dated = _date_clause(text)
    day = int(dated["day"]) if dated else None
    body = dated["body"] if dated else text
    for kind, pattern in _QUESTIONS:
        if match := pattern.fullmatch(body):
            topic = _topic(kind, match)
            if topic is not None and (day is not None or not _PAST.search(body)):
                return topic, day
    return None


def _history(rows, day_requested):
    if not isinstance(rows, list):
        return None
    turns = {}
    previous_day = None
    for row in rows:
        if not isinstance(row, dict):
            return None
        day = row.get("day")
        if type(day) is not int or (previous_day is not None and day < previous_day):
            return None
        previous_day = day
        if day_requested is not None and day != day_requested:
            continue
        identifier, status = row.get("id"), row.get("status")
        if (not isinstance(identifier, str) or not identifier or identifier in turns
                or not isinstance(status, str) or status not in _STATUSES):
            return None
        # Unavailable input supplies a gap position only.
        text = row.get("text") if status == "live" else None
        if status == "live" and not isinstance(text, str):
            return None
        turns[identifier] = _Turn(identifier, day, text)
    return turns


def _short_value(text):
    return bool(_WORDS.fullmatch(text)) and not _has_qualifier(text)


def _assertion(turn):
    assert turn.text is not None
    text = turn.text.strip().removesuffix(".").rstrip()
    tagged = _date_clause(text)
    body = tagged["body"] if tagged else text
    source_start = len(turn.text) - len(turn.text.lstrip()) + (tagged.start("body") if tagged else 0)
    for kind, pattern in _STATEMENTS:
        if not (match := pattern.fullmatch(body)) or (topic := _topic(kind, match)) is None:
            continue
        raw = match["value"]
        value = raw.strip()
        value_start = source_start + match.start("value")
        span = (value_start + len(raw) - len(raw.lstrip()), value_start + len(raw.rstrip()))
        old = match.groupdict().get("old")
        verb = (match.groupdict().get("verb") or "").lower()
        if value.casefold().startswith(("not ", "no longer ")):
            return _Assertion(turn, topic, "denial", None)
        if (not _short_value(value) or verb in {"might be", "may be"}
                or (old is not None and not _short_value(old))):
            return _Assertion(turn, topic, "doubt", None)
        if tagged:
            if int(tagged["day"]) == turn.day and old is None:
                return _Assertion(turn, topic, "dated", span)
            return _Assertion(turn, topic, "doubt", None)
        if verb in _PAST_VERBS:
            return _Assertion(turn, topic, "doubt", None)
        return _Assertion(turn, topic, "replacement" if old is not None else "present", span, old)
    return None


def _mentions(text, topic, *, check_unbound=False):
    kind, field = topic
    words = _words(" ".join(re.findall(_WORD, text.replace("’", "'"))))
    if check_unbound and words.startswith(_UNBOUND_CHANGES):
        return True
    if field:
        return f" my {field} " in f" {words} "
    expanded = " ".join(_CONTRACTIONS.get(word, word) for word in words.split())
    return bool(_RELATION_MENTIONS[kind].search(expanded))


def _scan(turns, topic):
    """Inspect the complete relevant cut, independently of candidate order."""
    relevant = []
    gap = False
    for turn in turns.values():
        if turn.text is None:
            gap = True
            continue
        assertion = _assertion(turn)
        if assertion is not None:
            if assertion.topic == topic or (
                assertion.kind == "doubt" and _mentions(turn.text, topic)
            ):
                relevant.append(assertion)
        elif _mentions(turn.text, topic, check_unbound=True):
            relevant.append(_Assertion(turn, topic, "doubt", None))
    return relevant, gap


def _project(turns, topic):
    """Build a disposable table of complete assertions for this read."""
    by_topic = {}
    uncertain = []
    gap = False
    for turn in turns.values():
        if turn.text is None:
            gap = True
            continue
        assertion = _assertion(turn)
        if assertion is not None:
            by_topic.setdefault(assertion.topic, []).append(assertion)
        if assertion is None or assertion.kind == "doubt":
            uncertain.append((turn, assertion))
    relevant = by_topic.get(topic, [])
    for turn, assertion in uncertain:
        if (assertion is None or assertion.topic != topic) and _mentions(turn.text, topic, check_unbound=True):
            relevant.append(assertion or _Assertion(turn, topic, "doubt", None))
    order = {identifier: i for i, identifier in enumerate(turns)}
    relevant.sort(key=lambda assertion: order[assertion.turn.identifier])
    return relevant, gap


def _resolve(assertions, day):
    active = []
    past = []
    disputed = False
    for assertion in assertions:
        if assertion.kind == "dated" and day is None:
            past.append(assertion)
        elif assertion.kind in {"present", "dated"}:
            active.append(assertion)
        elif (assertion.kind == "replacement" and day is None and not disputed
              and len(active) == 1 and active[0].value == assertion.old):
            active = [assertion]
        else:
            disputed = True
    if len(active) != 1 or disputed:
        return None
    current = active[0]
    if any(report.turn.day >= current.turn.day and report.value != current.value
           for report in past):
        return None
    return current


def _result(reason, levels=None, answer=None, identifier=None):
    return {
        "answer": answer,
        "citations": [] if identifier is None else [identifier],
        "reason": reason,
        "levels": [0, 0, 0, 0] if levels is None else levels,
    }


def _levels(turn, assertion, topic, day, winner, gap):
    # Time, witness, identity and unresolved doubt are measured separately.
    if turn is None:
        return [0, 0, 0, 0]
    witness = 1 if turn.text is None else (3 if turn.text.strip() else 2)
    identity = 0
    temporal = 0
    resolution = 0
    if assertion is not None:
        identity = 3 if assertion.topic == topic and assertion.value is not None else (
            2 if assertion.topic == topic else 1
        )
        allowed = {"present", "replacement"} if day is None else {"present", "dated"}
        temporal = 3 if assertion.kind in allowed else (2 if assertion.kind == "doubt" else 1)
        if identity >= 2:
            if winner == assertion and not gap:
                resolution = 3
            else:
                resolution = 2 if winner is not None and not gap else 1
    else:
        temporal = 2
    return [temporal, witness, identity, resolution]


def decide(question, turns, candidates, *, projected=False):
    """Return a quoted value only when the complete read supports one proposal."""
    parsed = _question(question)
    if parsed is None:
        return _result("unsupported-question")
    topic, day = parsed
    history = _history(turns, day)
    if (history is None or not isinstance(candidates, list)
            or any(not isinstance(identifier, str) for identifier in candidates)):
        return _result("invalid-input")
    read = _project if projected else _scan
    assertions, gap = read(history, topic)
    winner = _resolve(assertions, day)
    if not candidates:
        return _result("no-candidate")
    if winner is not None and not gap and winner.turn.identifier in candidates:
        levels = _levels(winner.turn, winner, topic, day, winner, gap)
        if levels == [3, 3, 3, 3] and winner.span is not None:
            return _result("supported-current" if day is None else "supported-dated",
                           levels, winner.value, winner.turn.identifier)
    turn = history.get(candidates[0])
    assertion = _assertion(turn) if turn is not None and turn.text is not None else None
    levels = _levels(turn, assertion, topic, day, winner, gap)
    if gap:
        reason = "incomplete-history"
    elif winner is None:
        reason = "unresolved-assertion" if assertions else "no-support"
    else:
        reason = "support-outside-candidates"
    return _result(reason, levels)
