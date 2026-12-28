"""Choose one citation from already checked, same-claim live reports."""

from graphlib import CycleError, TopologicalSorter


_POSITIVE = {"assert", "correct", "confirm"}
_KINDS = _POSITIVE | {"deny", "doubt"}


def _has_text(value):
    return isinstance(value, str) and bool(value.strip())


def _checked_rows(rows):
    checked = {}
    for row in rows:
        if not isinstance(row, (tuple, list)) or len(row) != 4:
            return None
        turn_id, kind, value, old = row
        if not _has_text(turn_id) or not isinstance(kind, str) or kind not in _KINDS:
            return None
        if value is not None and not _has_text(value):
            return None
        if kind in _POSITIVE and value is None:
            return None
        if kind == "correct":
            if not _has_text(old) or old == value:
                return None
        elif old is not None:
            return None
        report = (kind, value, old)
        if turn_id in checked and checked[turn_id] != report:
            return None
        checked[turn_id] = report
    return checked


def select(rows, candidates) -> str | None:
    """Return one candidate ID for the sole settled value, or None.

    Rows describe one checked subject and relation. Explicit old-to-new
    links order replacements. Candidate order only chooses among citations
    of the same settled literal.
    """
    if not isinstance(rows, (list, tuple)) or not isinstance(candidates, (list, tuple)):
        return None
    if not all(_has_text(turn_id) for turn_id in candidates):
        return None
    checked = _checked_rows(rows)
    if not checked:
        return None

    denials = set()
    values = set()
    confirmations = set()
    replaced = set()
    predecessors = {}
    for kind, value, old in checked.values():
        if kind == "doubt" or (kind == "deny" and value is None):
            return None
        if kind == "deny":
            denials.add(value)
            continue
        values.add(value)
        if kind == "confirm":
            confirmations.add(value)
        if kind == "correct":
            replaced.add(old)
            predecessors.setdefault(value, set()).add(old)

    # Every root of an acyclic replacement path needs a live positive row.
    # A cycle supplies no order for repeated visits to the same literal.
    if not replaced <= values:
        return None
    try:
        TopologicalSorter(predecessors).prepare()
    except CycleError:
        return None

    # A separate checked current statement remains live contrary evidence.
    current = (values - replaced) | confirmations
    if len(current) != 1:
        return None
    (winner,) = current
    if winner in denials:
        return None
    for turn_id in candidates:
        report = checked.get(turn_id)
        if report is not None and report[0] in _POSITIVE and report[1] == winner:
            return turn_id
    return None
