"""Checked relationships between canonical fields in the cited-answer trial."""

from typing import NamedTuple

import lens_rules
import relations


class _Field(NamedTuple):
    object: str
    attribute: str


# Only complete catalogued phrases can support a field relationship.
# The empty attribute names the object or component itself.
_ROLES = {
    "screening tool": {
        "slip sieve": ("size", "mesh size", "material"),
        "flour sieve": ("size", "mesh size", "material"),
        "strainer": ("mesh size", "material"),
    },
    "mixing tool": {
        "cream whisk": ("length", "material"),
        "cream whisk handle": ("", "length", "material"),
        "vat paddle": ("wrap", "length", "material"),
        "stirring rod": ("", "length", "material"),
    },
    "plain vessel": {
        "mug": ("colour", "capacity", "material"),
        "cake tin": ("shape", "capacity", "material"),
        "glaze jar": ("capacity", "material"),
        "mixing tub": ("capacity", "material", "height"),
        "pitcher": ("capacity", "material"),
        "pitcher base": ("", "material"),
        "tea flask": ("colour", "capacity", "material"),
    },
    "storage rack": {
        "bowl rack": ("material", "width"),
        "drying rack": ("material", "width"),
        "tool rack": ("material", "width"),
    },
    "weighing instrument": {
        "pocket scale": ("", "capacity", "resolution"),
        "bench scale": ("capacity", "resolution"),
        "spring balance": ("capacity", "resolution"),
    },
    "printed reference": {
        "dome chart": ("scale", "material", "width"),
        "star atlas": ("title", "width"),
        "star atlas cover": ("", "material", "colour"),
        "field map": ("scale", "material", "width"),
        "maintenance manual": ("title", "width"),
    },
    "optical assembly": {
        "telescope": ("aperture", "focal length", "colour"),
        "telescope dust cap": ("", "colour", "diameter", "material"),
        "telescope focus knob": ("", "colour", "diameter", "material"),
        "binocular": ("aperture", "focal length"),
    },
    "instrument support": {
        "tripod": ("height", "material"),
        "tripod strap": ("", "length", "material"),
        "tripod head": ("", "material", "colour"),
        "instrument stand": ("height", "material"),
    },
    "field marker": {
        "terrain pin": ("length", "material"),
        "terrain pin foot": ("", "material", "diameter"),
        "route flag": ("", "colour", "material"),
        "trail flag": ("", "colour", "material"),
    },
    "instrument face": {
        "dial": ("colour", "diameter", "material"),
        "dial face": ("colour", "diameter"),
        "timer dial": ("edge", "colour", "diameter"),
        "transit gauge": ("stripe", "length", "material"),
    },
}

_ATTACHMENTS = {
    ("cream whisk", "cream whisk handle"),
    ("pitcher", "pitcher base"),
    ("star atlas", "star atlas cover"),
    ("tripod", "tripod strap"),
    ("tripod", "tripod head"),
    ("telescope", "telescope dust cap"),
    ("telescope", "telescope focus knob"),
    ("terrain pin", "terrain pin foot"),
    ("dial", "dial holder"),
}
_COMPONENTS = {
    # Carrying strap and mounting head, or protective cap and focus control.
    ("tripod strap", "tripod head"),
    ("telescope dust cap", "telescope focus knob"),
    ("kettle handle", "kettle spout"),
}
_OTHER_OBJECTS = {
    "dial holder": ("", "colour", "material"),
    "kettle handle": ("", "material", "length"),
    "kettle spout": ("", "material", "length"),
}
_ALIASES = {
    ("dial", "dial face"),
    ("dial", "timer dial"),
    ("dial face", "timer dial"),
    ("route flag", "trail flag"),
}
_UNCERTAIN = frozenset((
    "appearance", "hue", "shade", "finish", "pigmentation", "pigment",
    "gloss", "sheen", "surface", "texture", "look",
))

# Direct relationships between defined object roles, independent of the
# number of shared words, the field value and any proposed answer.
_ROLE_PAIRS = {
    # A screen filters, a paddle or whisk stirs, and a plain vessel holds.
    ("screening tool", "mixing tool"),
    ("screening tool", "plain vessel"),
    ("mixing tool", "plain vessel"),
    # A standalone scale weighs. These tools and fixtures do not name it.
    ("weighing instrument", "screening tool"),
    ("weighing instrument", "mixing tool"),
    ("weighing instrument", "plain vessel"),
    ("weighing instrument", "storage rack"),
    # A rack stores loose tools and vessels as independent objects.
    ("storage rack", "plain vessel"),
    ("storage rack", "screening tool"),
    ("storage rack", "mixing tool"),
    # A fixed publication or sheet represents information. The listed
    # apparatus and physical markers have separate object identities.
    ("printed reference", "optical assembly"),
    ("printed reference", "instrument support"),
    ("printed reference", "field marker"),
    ("printed reference", "instrument face"),
    ("printed reference", "weighing instrument"),
    ("printed reference", "plain vessel"),
}
_ATTRIBUTE_PAIRS = {
    ("colour", "capacity"),
    ("colour", "material"),
    ("colour", "diameter"),
    ("capacity", "material"),
    ("material", "width"),
    ("material", "length"),
    ("material", "diameter"),
    ("material", "height"),
    ("material", "mesh size"),
}


def _pairs(entries):
    return frozenset(frozenset(pair) for pair in entries)


_ATTACHMENT_PAIRS = _pairs(_ATTACHMENTS)
_COMPONENT_PAIRS = _pairs(_COMPONENTS)
_ALIAS_PAIRS = _pairs(_ALIASES)
_ROLE_PAIRS = _pairs(_ROLE_PAIRS)
_ATTRIBUTE_PAIRS = _pairs(_ATTRIBUTE_PAIRS)
_ROLE_OF = {name: role for role, objects in _ROLES.items() for name in objects}
_OBJECTS = {name: attrs for objects in _ROLES.values() for name, attrs in objects.items()}
_OBJECTS.update(_OTHER_OBJECTS)
_FIELDS = dict(relations._FIELDS)
_FIELDS.update({
    f"{name} {attribute}".rstrip(): _Field(name, attribute)
    for name, attributes in _OBJECTS.items()
    for attribute in (*attributes, *_UNCERTAIN)
})


def _basis(left: _Field, right: _Field) -> str | None:
    if left.object == right.object:
        if frozenset((left.attribute, right.attribute)) in _ATTRIBUTE_PAIRS:
            return "independent attributes"
        return None
    subjects = frozenset((left.object, right.object))
    if subjects in _ATTACHMENT_PAIRS:
        return "object and attachment"
    if subjects in _COMPONENT_PAIRS:
        return "independent components"
    roles = frozenset((_ROLE_OF.get(left.object), _ROLE_OF.get(right.object)))
    if roles in _ROLE_PAIRS:
        return "independent objects"
    return None


def explain(wanted: str, offered: str) -> dict:
    """Give the checked field decision, its direct basis and the rule traces."""
    if (isinstance(wanted, str) and isinstance(offered, str)
            and wanted in relations._FIELDS and offered in relations._FIELDS):
        return relations.explain(wanted, offered)
    left = _FIELDS.get(wanted) if isinstance(wanted, str) else None
    right = _FIELDS.get(offered) if isinstance(offered, str) else None
    known = left is not None and right is not None
    basis = _basis(left, right) if known else None
    doubt = known and (
        left.attribute in _UNCERTAIN
        or right.attribute in _UNCERTAIN
        or frozenset((left.object, right.object)) in _ALIAS_PAIRS
    )
    checked = lens_rules.evaluate([{
        "key": "field-separation",
        "source": known,
        "identity": known,
        "relation": basis is not None,
        "doubt": doubt,
        "replacement": False,
        "observed": False,
    }])
    return {"separate": checked["allowed"], "basis": basis, "traces": checked["traces"]}


def separate(wanted: str, offered: str) -> bool:
    """Allow omission only for the checked relationship between the fields."""
    return explain(wanted, offered)["separate"]
