"""Current-authority trial over ordered, text-free scope events."""

from collections.abc import Iterable, Mapping, Set


_LOSSES = frozenset(("lost", "withdrawn", "tainted", "gap"))
_SOURCES = frozenset(("live", "confirmed"))
_STATES = _LOSSES | _SOURCES


def _nonempty_string(value):
    return isinstance(value, str) and bool(value)


def permits(events, scope, source_id, *, broad=False):
    """Check a single source at the supplied cut of the event stream.

    A confirmation already has its own checked witness and binds only its
    own ID. Scope keys come from the caller's independent scope check.
    """
    if not _nonempty_string(scope) or not _nonempty_string(source_id) or type(broad) is not bool:
        return False
    if not isinstance(events, Iterable) or isinstance(events, (Mapping, Set, str, bytes)):
        return False

    seen = set()
    candidate = None
    last_loss = -1
    for position, event in enumerate(events):
        if not isinstance(event, tuple) or len(event) != 3:
            return False
        event_id, boundary, state = event
        if (
            not _nonempty_string(event_id)
            or event_id in seen
            or (boundary is not None and not _nonempty_string(boundary))
            or not isinstance(state, str)
            or state not in _STATES
        ):
            return False
        seen.add(event_id)

        if state in _LOSSES and (broad or boundary is None or boundary == scope):
            last_loss = position
        if event_id == source_id and boundary == scope and state in _SOURCES:
            candidate = (position, state)

    if candidate is None:
        return False
    position, state = candidate
    return last_loss < 0 or (state == "confirmed" and position > last_loss)
