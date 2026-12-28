"""A disposable directory of ordered prompt and reply receipts."""

from dataclasses import dataclass


def _identifier(value):
    return type(value) is str and bool(value)


def _field(value):
    return type(value) is str and bool(value.strip())


def _row(row, identifiers):
    if not isinstance(row, tuple) or len(row) != 3:
        raise ValueError("each directory row must be a triple")
    prompt, reply, field = row
    if not _identifier(prompt) or not _identifier(reply):
        raise ValueError("both receipt IDs must be nonempty strings")
    if prompt == reply or prompt in identifiers or reply in identifiers:
        raise ValueError("receipt IDs must be unique across both columns")
    if field is not None and not _field(field):
        raise ValueError("an exclusion field must be a nonempty string or None")
    return prompt, reply, field


def _check_receipts(receipts, expected):
    if not isinstance(receipts, list) or len(receipts) != len(expected):
        raise ValueError("receipt cut is missing or has a different length")
    for actual, pair in zip(receipts, expected, strict=True):
        if (
            type(actual) is not tuple
            or len(actual) != 2
            or not _identifier(actual[0])
            or not _identifier(actual[1])
            or actual != pair
        ):
            raise ValueError("receipt cut is malformed or differs in order or identity")


@dataclass(frozen=True, slots=True, init=False)
class Directory:
    """Select IDs only at the exact receipt cut the caller supplies."""

    _rows: tuple[tuple[str, str, str | None], ...]
    _receipts: tuple[tuple[str, str], ...]
    _identifiers: frozenset[str]
    _fields: tuple[str, ...]

    def __init__(self, rows):
        if not isinstance(rows, list):
            raise ValueError("directory rows must be an ordered list")
        entries = []
        receipts = []
        identifiers = set()
        fields = {}
        for item in rows:
            prompt, reply, field = _row(item, identifiers)
            entries.append((prompt, reply, field))
            receipts.append((prompt, reply))
            identifiers.update((prompt, reply))
            if field is not None:
                fields.setdefault(field)
        object.__setattr__(self, "_rows", tuple(entries))
        object.__setattr__(self, "_receipts", tuple(receipts))
        object.__setattr__(self, "_identifiers", frozenset(identifiers))
        object.__setattr__(self, "_fields", tuple(fields))

    def select(self, wanted, receipts, separate):
        """Return prompt IDs in order after checking the complete cut."""
        _check_receipts(receipts, self._receipts)
        if not isinstance(wanted, tuple) or not all(_field(field) for field in wanted):
            raise ValueError("wanted fields must be a tuple of nonempty strings")
        if not wanted or not self._fields:
            return tuple(prompt for prompt, _ in self._receipts)
        if not callable(separate):
            raise ValueError("separation requires a predicate")

        requested = tuple(dict.fromkeys(wanted))
        excluded = set()
        for offered in self._fields:
            # Evaluate each distinct field pair once, even when one reading
            # is already sufficient to keep the row.
            checks = [separate(field, offered) is True for field in requested]
            if offered not in requested and all(checks):
                excluded.add(offered)
        return tuple(prompt for prompt, _, field in self._rows if field not in excluded)

    def append(self, prompt_id, reply_id, field_or_None):
        """Return a new snapshot containing one additional validated pair."""
        row = _row((prompt_id, reply_id, field_or_None), self._identifiers)
        fields = self._fields
        if field_or_None is not None and field_or_None not in fields:
            fields += (field_or_None,)
        newer = object.__new__(Directory)
        object.__setattr__(newer, "_rows", self._rows + (row,))
        object.__setattr__(newer, "_receipts", self._receipts + ((prompt_id, reply_id),))
        object.__setattr__(newer, "_identifiers", self._identifiers.union((prompt_id, reply_id)))
        object.__setattr__(newer, "_fields", fields)
        return newer
