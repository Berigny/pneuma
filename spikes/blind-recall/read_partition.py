"""Select rows for inspection at one disposable synthetic read cut."""

from collections.abc import Mapping
from dataclasses import dataclass
from types import MappingProxyType

import phrasing


_STATUSES = frozenset(("live", "withdrawn", "erased", "tainted"))


def _checked_turns(turns):
    if not isinstance(turns, (list, tuple)):
        raise ValueError("turns must be a list or tuple")
    seen = set()
    previous_day = 0
    for row in turns:
        if not isinstance(row, Mapping):
            raise ValueError("each turn must be a mapping")
        identifier, day, status = row.get("id"), row.get("day"), row.get("status")
        if not isinstance(identifier, str) or not identifier.strip() or identifier in seen:
            raise ValueError("turn IDs must be unique nonempty strings")
        if type(day) is not int or day < 1 or previous_day > day:
            raise ValueError("days must be positive integers in nondecreasing order")
        if not isinstance(status, str) or status not in _STATUSES:
            raise ValueError("invalid turn status")

        text = None
        if status == "live":
            text = row.get("text")
            if not isinstance(text, str):
                raise ValueError("live text must be a string")
        seen.add(identifier)
        previous_day = day
        yield identifier, text


def _question_field(question):
    if not isinstance(question, str):
        raise ValueError("question must be a string")
    parsed = phrasing.ask(question)
    return None if parsed is None else parsed[1]


def _row_field(text, *, collect=None, identifier=None):
    # An unavailable turn or an earlier question cannot prove a field exclusion.
    if text is None or text.rstrip().endswith("?"):
        return None
    parsed = phrasing.read(text)
    if collect is not None and parsed is not None:
        collect[identifier] = parsed
    return None if parsed is None else parsed["field"]


def scan(turns, question):
    """Inspect each row in input order and retain all possible objections."""
    wanted = _question_field(question)
    kept = []
    for identifier, text in _checked_turns(turns):
        if wanted is None or _row_field(text) in (None, wanted):
            kept.append(identifier)
    return tuple(kept)


@dataclass(frozen=True, slots=True, init=False)
class View:
    """Copy only the IDs and field postings needed for one fixed cut."""

    _ids: tuple[str, ...]
    _unclassified: tuple[int, ...]
    _fields: Mapping[str, tuple[int, ...]]

    def __init__(self, turns, *, collect=None):
        # Optionally pass the fresh parses back to the same read. The
        # directory itself still owns no text, values or mutable rows.
        ids = []
        unclassified = []
        fields = {}
        for offset, (identifier, text) in enumerate(_checked_turns(turns)):
            ids.append(identifier)
            field = _row_field(text, collect=collect, identifier=identifier)
            if field is None:
                unclassified.append(offset)
            else:
                fields.setdefault(field, []).append(offset)
        object.__setattr__(self, "_ids", tuple(ids))
        object.__setattr__(self, "_unclassified", tuple(unclassified))
        object.__setattr__(self, "_fields", MappingProxyType({
            field: tuple(offsets) for field, offsets in fields.items()
        }))

    def lookup(self, question):
        """Keep the requested field and every unclassified row in input order."""
        wanted = _question_field(question)
        if wanted is None:
            return self._ids
        matching = self._fields.get(wanted, ())
        positions = sorted(self._unclassified + matching)
        return tuple(self._ids[offset] for offset in positions)
