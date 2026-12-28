"""Narrow additions for the synthetic reader. Never supply an answer from a screening hint."""

from enum import Enum
import re

import phrasing
import quantities
import readings
import relevance


class Trial(Enum):
    QUANTITIES = (True, False)
    SUBJECTS = (False, True)
    COMBINED = (True, True)

    @property
    def measures(self):
        return self.value[0]

    @property
    def subjects(self):
        return self.value[1]


# "Old" is normally a temporal warning. Resolve only a full, separately
# named positive with the adjective inside an explicit proper place name.
# This exception can exclude a distractor. It can never create a source.
_PLACE = re.compile(
    r"My (?P<field>[a-z]+(?: [a-z]+){1,4}) for (?P<name>[A-Z][a-z]+) "
    r"in (?P<place>Old [A-Z][a-z]+(?: [A-Z][a-z]+)?) is (?P<value>[^.!?\r\n]+)\."
)


def _label(value):
    # Normalise for conservative comparison only, never for quotation.
    return " ".join(value.casefold().split())


def _other_place(text, path, protected, measures):
    match = _PLACE.fullmatch(text)
    if not match or len(path) != 2:
        return False
    field, name, place, value = match.groups()
    other = (place.casefold(), name.casefold())
    if (other[-1] == path[-1] or other[-1] == path[0] or other[0] == path[-1]
            or not set(relevance._words(name)).isdisjoint(protected)
            or not set(relevance._words(place)).isdisjoint(protected)
            or _label(value) in protected):
        return False
    # Check every other token under the ordinary grammar. Never alter
    # the stored prompt or parse the place as a source for the answer.
    for part in (field, name, place[4:], value):
        if phrasing._phrase(part) is None or relevance._has_caution(part):
            return False
    if set(field.split()) & {"alias", "identity", "instead", "key", "name", "nickname", "replacement"}:
        return False
    quantity = quantities.measurement(field, value)
    if quantity is not None:
        return measures and quantity
    return (field.split()[-1] in {"colour", "color", "material", "shape", "texture", "finish",
                                   "fabric", "mesh", "weave", "hardness", "size"}
            and bool(re.fullmatch(r"[A-Z][a-z]+", value)))


def _separate_property(field, report, values, label):
    # An object's explicit colour cannot supply its physical measurement.
    # Different objects require two distinct known families, never spelling.
    obj, _, attr = field.rpartition(" ")
    other, _, offered = report["field"].rpartition(" ")
    families = relevance._PROPERTY_OBJECTS
    independent = obj in families and other in families and families[obj] != families[other]
    if not obj or (obj != other and not independent) or _label(label) in values:
        return False
    if attr == "colour":
        return quantities.measurement(report["field"], label) is True
    return (offered == "colour" and bool(re.fullmatch("[A-Z][a-z]+", label))
            and all(quantities.measurement(field, v) is True for v in values))


def screened(canonical, turns, trial):
    """Narrow the cut only after the original source checks and reading choice."""
    path, field = phrasing.ask(canonical)
    named = bool(readings._NAMED.search(canonical))
    if not trial.subjects:
        return turns
    reports = [phrasing.read(row["text"]) for row in turns]
    values = {_label(v) for report in reports if report
              and (report["path"], report["field"]) == (path, field)
              for v in (report["value"], report["old"]) if v}
    if not values:
        return turns
    protected = values | set(path) | {field}
    for part in (*path, field):
        protected.update(relevance._words(part))
    keep = []
    for row, report in zip(turns, reports, strict=True):
        text = row["text"]
        if named and report is None and _other_place(text, path, protected, trial.measures):
            continue
        if (trial.measures and report and report["kind"] == "assert"
                and report["path"] == path and bool(readings._NAMED.search(text)) == named
                and not relevance._has_caution(text)
                and _separate_property(field, report, values, report["value"])):
            continue
        keep.append(row)
    return keep
