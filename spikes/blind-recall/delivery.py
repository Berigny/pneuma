"""Deliver a checked literal from one screened synthetic prompt cut."""

import chat_decision
import early_chat
import quantities
import field_links
import phrasing
import readings
import walk_trial


_ROW_FIELDS = {"id", "day", "status", "text"}
# Split catalogued components only. A suffix alone cannot tell us that
# "first name" describes an object called "first".
_PROPERTIES = {"sample paper weight": ("sample paper", "weight"), "press shape": ("press", "shape")}
_POSITIVE = {"assert", "confirm", "correct"}


def confirm(question: str, rows, allowed_ids, *, trial=None) -> dict | None:
    """Return a verified assertion or None. The caller authenticates the complete cut."""
    if not isinstance(question, str) or not isinstance(rows, (list, tuple)):
        return None
    if not isinstance(allowed_ids, (list, tuple, set, frozenset)):
        return None
    if any(not isinstance(row, dict) or not _ROW_FIELDS <= row.keys() for row in rows):
        return None
    if not all(isinstance(source, str) for source in allowed_ids):
        return None
    if not walk_trial._cut(rows, allowed_ids) or early_chat.objection(question, rows):
        return None

    # Preserve ordered citation preferences. An unordered permission set uses
    # the checked order of the rows.
    if isinstance(allowed_ids, (set, frozenset)):
        allowed_ids = [row["id"] for row in rows if row["id"] in allowed_ids]
    packet = chat_decision.decide(question, rows, allowed_ids, indexed=False, trial=trial)["packet"]
    if packet is None:
        return None
    source, value = packet
    if source not in allowed_ids:
        return None

    canonical = readings.choose(question, rows)
    topic = phrasing.ask(canonical)
    text = next(row["text"] for row in rows if row["id"] == source)
    report = phrasing.read(text)
    if topic is None or report is None or report["kind"] not in _POSITIVE:
        return None
    named = bool(readings._NAMED.search(canonical))
    if ((report["path"], report["field"]) != topic
            or bool(readings._NAMED.search(text)) != named
            or not walk_trial._literal(text, report)
            or report["value"] != value):
        return None

    path, field = topic
    entry = field_links._FIELDS.get(field)
    if entry and entry.attribute and entry.attribute not in field_links._UNCERTAIN:
        subject, attribute = entry.object, entry.attribute
    elif trial and trial.measures and quantities.measurement(field, value) and " " in field:
        subject, attribute = field.rsplit(" ", 1)
    else:
        subject, attribute = _PROPERTIES.get(field, (field, "value"))
    places = path[:-1] if named else path
    scope = [{"role": "place", "label": place} for place in places]
    if named:
        scope.append({"role": "subject", "label": path[-1]})
    start, end = report["span"]
    return {
        "subject": subject,
        "attribute": attribute,
        "field": field,
        "scope": scope,
        "value": value,
        "evidence": {"id": source, "start": start, "end": end, "quote": text[start:end]},
    }
