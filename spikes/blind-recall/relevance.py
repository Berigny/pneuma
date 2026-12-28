"""Conservative exclusion checks for the synthetic selective-chat reader."""

import re

import lens_rules
import phrasing


# Only these declarative properties are treated as independent for exclusion.
# Names, keys, and other possible bindings stay available to the reader.
_PROPERTY_OBJECTS = {
    "badge": "badge", "pass": "badge", "card": "badge", "tag": "badge",
    "cup": "cup", "mug": "cup", "glass": "cup",
    "dish": "plate", "plate": "plate", "bowl": "bowl",
    "coat": "coat", "jacket": "coat",
    "bin": "container", "box": "container", "crate": "container",
    "cabinet": "cabinet", "locker": "cabinet",
    "desk": "table", "table": "table", "counter": "table",
    "cloth": "cloth", "towel": "cloth", "napkin": "cloth",
    **{noun: noun for noun in ("book", "folder", "lamp", "radio", "shelf", "tray")},
}
_ATTRIBUTES = {
    "colour": "colour", "hue": "colour", "shade": "colour", "tint": "colour",
    "code": "code", "number": "code",
    "shape": "shape", "size": "size", "type": "type",
}
_ACTIVITY = re.compile(r"i ([a-z]+) the ([a-z]+)\.", re.IGNORECASE | re.ASCII)
_WASHABLE = frozenset(("tray", "cup", "mug", "bowl", "dish", "plate", "spoon"))
_COMPLETED = {
    "washed": _WASHABLE,
    "rinsed": _WASHABLE,
    "dried": _WASHABLE | {"cloth", "towel"},
    "folded": {"cloth", "napkin", "towel"},
    "wiped": {"counter", "desk", "table", "tray"},
    "dusted": {"desk", "shelf", "table"},
    "swept": {"floor", "steps"},
}
_WORD = re.compile(r"[^\W_]+(?:['’][^\W_]+)?")
_CAUTION = frozenset("""
    actually alleged allegedly ambiguous approximate assumed cancel cancelled canceled
    cannot ceased change changed changing deactivated discontinued
    correction corrected deny denied disputed doubt doubtful erase erased except
    expired false former formerly gone guess guessed hypothetical inactive invalid lost
    maybe missing mistaken moved neither never no non not obsolete old or
    partial perhaps possible possibly previous provisional reassign reassigned
    rename renamed replace replaced reported reportedly retract retracted
    retire retired revoke revoked scratch speculate supposed supposedly swapped
    tainted tentative temporarily uncertain unless unverified updated was were
    whether withdraw withdrawn wrong
""".split())
_AMBIGUOUS_FIELD = frozenset(("detail", "details", "information", "attribute", "property"))
_ACTIVITY_INDEPENDENT = frozenset((
    "allergy", "allergen", "backup signal", "call sign", "emergency contact", "loan device",
))


def _property(field):
    parts = field.split()
    if len(parts) != 2:
        return None
    noun, attribute = parts
    if noun in _PROPERTY_OBJECTS and attribute in _ATTRIBUTES:
        return _PROPERTY_OBJECTS[noun], _ATTRIBUTES[attribute]
    return None


def _words(text):
    return _WORD.findall(text.casefold().replace("’", "'"))


def _has_caution(text):
    return any(word in _CAUTION or word.endswith("n't") for word in _words(text))


def _level(depth, *, source=True, identity=True, relation=True, doubt=False):
    return {
        "key": f"level-{depth}",
        "source": source,
        "identity": identity,
        "relation": relation,
        "doubt": doubt,
        "replacement": False,
        "observed": False,
    }


def _report_levels(request, report, caution):
    path, field = request
    other_path = report["path"]
    levels = []
    for depth in range(max(len(path), len(other_path))):
        present = depth < len(path) and depth < len(other_path)
        equal = present and path[depth] == other_path[depth]
        levels.append(_level(depth, identity=equal, relation=present))

    requested = _property(field)
    offered = _property(report["field"])
    same = field == report["field"]
    comparable = requested is not None and offered is not None
    objection = same or (comparable and requested == offered)
    levels.append(_level(
        len(levels),
        relation=same or comparable,
        doubt=objection or report["kind"] != "assert" or caution,
    ))
    return levels


def _current_question(text):
    if isinstance(text, str) and not _has_caution(text):
        request = phrasing.ask(text)
        if request is not None and _AMBIGUOUS_FIELD.isdisjoint(request[1].split()):
            return request
    return None


def _prior_question(text):
    if not text.endswith("?") or any(char in text for char in "\r\n"):
        return None
    # A request must have its own reading and no reading as an assertion.
    return _current_question(text) if phrasing.read(text[:-1]) is None else None


def _activity(text):
    if match := _ACTIVITY.fullmatch(text):
        action, noun = match.group(1).lower(), match.group(2).lower()
        if noun in _COMPLETED.get(action, ()):
            return noun
    return None


def _activity_levels(request, noun):
    path, field = request
    family = _PROPERTY_OBJECTS.get(noun, noun)

    def reaches(label):
        return any(_PROPERTY_OBJECTS.get(word, word) == family for word in _words(label))

    levels = [_level(depth, doubt=reaches(label)) for depth, label in enumerate(path)]
    independent = _property(field) is not None or field in _ACTIVITY_INDEPENDENT
    levels.append(_level(len(path), relation=independent, doubt=reaches(field)))
    return levels


def check_activity(request, noun, reports, position):
    """Evaluate an activity against exact reports at this cut, including their values."""
    path, field = request
    levels = _activity_levels(request, noun)
    family = _PROPERTY_OBJECTS.get(noun, noun)
    grounded = False
    for offset, report in reports:
        if report["path"] != path or report["field"] != field:
            continue
        # For an otherwise unknown unqualified field, the activity has to
        # precede a positive report. It cannot change that later report.
        if report["kind"] in {"assert", "confirm", "correct"} and (path or offset > position):
            grounded = True
        for label in (report["old"], report["value"]):
            if label and any(_PROPERTY_OBJECTS.get(w, w) == family for w in _words(label)):
                levels[-1]["doubt"] = True
    if grounded and set(_words(field)).isdisjoint({
            "key", "keys", "location", "status", "state", "activity", "action", "position",
            "last", "clean", "cleanliness", "wet", "dry", "use", "condition", "whereabouts"}):
        levels[-1]["relation"] = True
    result = lens_rules.evaluate(levels)
    return "skip" if result["allowed"] else "hold"


def explain(question, text):
    """Return the decision and the reference walk for each checked level."""
    request = _current_question(question)
    fallback = "hold"
    if request is None or not isinstance(text, str):
        levels = [_level(0, source=False, identity=False, relation=False, doubt=True)]
    elif report := phrasing.read(text):
        caution = report["kind"] == "assert" and _has_caution(text)
        # A surface that looks assertive to the shared parser can still be ambiguous.
        fallback = "hold" if caution else "keep"
        levels = _report_levels(request, report, caution)
    elif earlier := _prior_question(text.strip()):
        levels = [_level(depth) for depth in range(max(len(request[0]), len(earlier[0])) + 1)]
    elif noun := _activity(text.strip()):
        levels = _activity_levels(request, noun)
    else:
        levels = [_level(depth, source=False, identity=False, relation=False, doubt=True)
                  for depth in range(len(request[0]) + 1)]

    result = lens_rules.evaluate(levels)
    return {"decision": "skip" if result["allowed"] else fallback, "traces": result["traces"]}


def classify(question, text):
    """Return keep, skip or hold for one earlier turn."""
    return explain(question, text)["decision"]
