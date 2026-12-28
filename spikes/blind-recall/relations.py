"""Checked field separation for the synthetic early-selection trial."""

from typing import NamedTuple

import lens_rules


class _Field(NamedTuple):
    object: str
    attribute: str


# Only these object spellings and definite attributes can supply a checked
# field here. An empty attribute names a holder itself.
_VOCABULARY = {
    "badge": ("colour", "code"),
    "tag": ("colour", "code"),
    "badge holder": ("", "colour"),
    "tag holder": ("", "colour"),
    "cap": ("colour",),
    "paper": ("colour", "weight", "thickness"),
    "ink": ("colour",),
    "mug": ("colour", "capacity"),
    "bicycle frame": ("colour",),
    "bicycle bell": ("colour", "tone"),
}
_UNCERTAIN = ("appearance", "hue", "shade", "finish", "pigmentation")
_FIELDS = {
    f"{object_name} {attribute}".rstrip(): _Field(object_name, attribute)
    for object_name, attributes in _VOCABULARY.items()
    for attribute in (*attributes, *_UNCERTAIN)
}

# The relation tables are direct and symmetric. A shared neighbour or
# possible alias does not transfer a separation to a new pair.
_OBJECTS = {
    frozenset(("badge", "cap")),
    frozenset(("bicycle frame", "bicycle bell")),
}
_ATTACHMENTS = {
    frozenset(("badge", "badge holder")),
    frozenset(("badge", "tag holder")),
    frozenset(("tag", "tag holder")),
}
_ATTRIBUTES = {
    "paper": {
        frozenset(("colour", "weight")),
        frozenset(("colour", "thickness")),
    },
    "mug": {frozenset(("colour", "capacity"))},
}
_POSSIBLE_ALIASES = {
    frozenset(("badge", "tag")),
    frozenset(("badge holder", "tag holder")),
}


def _basis(wanted: _Field, offered: _Field) -> str | None:
    if wanted.object == offered.object:
        pair = frozenset((wanted.attribute, offered.attribute))
        if pair in _ATTRIBUTES.get(wanted.object, ()):
            return "independent attributes"
        return None
    pair = frozenset((wanted.object, offered.object))
    if pair in _OBJECTS:
        return "independent objects"
    if pair in _ATTACHMENTS:
        return "object and attachment"
    return None


def explain(wanted: str, offered: str) -> dict:
    """Return the decision, checked relationship, and reference traces."""
    left = _FIELDS.get(wanted) if isinstance(wanted, str) else None
    right = _FIELDS.get(offered) if isinstance(offered, str) else None
    known = left is not None and right is not None
    basis = None
    doubt = False
    if left is not None and right is not None:
        basis = _basis(left, right)
        doubt = (
            left.attribute in _UNCERTAIN
            or right.attribute in _UNCERTAIN
            or frozenset((left.object, right.object)) in _POSSIBLE_ALIASES
        )

    evaluated = lens_rules.evaluate([{
        "key": "field-separation",
        "source": known,
        "identity": known,
        "relation": basis is not None,
        "doubt": doubt,
        "replacement": False,
        "observed": False,
    }])
    return {
        "separate": evaluated["allowed"],
        "basis": basis,
        "traces": evaluated["traces"],
    }


def separate(wanted: str, offered: str) -> bool:
    """Exclude only on a checked separation that survives the caution."""
    return explain(wanted, offered)["separate"]
