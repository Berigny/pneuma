"""Evaluate nested synthetic subject checks with the reference rule engine."""

from functools import lru_cache
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
try:
    from ref import passes, reason
finally:
    sys.path.pop(0)


_FOUNDATION_FLAGS = ("source", "identity", "relation", "doubt")
_FLAGS = (*_FOUNDATION_FLAGS, "replacement", "observed")
_FIELDS = frozenset(("key", *_FLAGS))
_RULES = """
id = "$SET"
engine = "pneuma-reason/1"
limits = { max_facts = 16, max_candidates = 32, max_held = 16 }

predicate = [
  { name = "source", args = ["count"], origin = "checked" },
  { name = "identity", args = ["count"], origin = "checked" },
  { name = "relation", args = ["count"], origin = "checked" },
  { name = "doubt", args = ["count"], origin = "checked" },
  { name = "replacement", args = ["count"], origin = "checked" },
  { name = "observed", args = ["count"], origin = "checked" },
  { name = "parent-usable", args = ["count"], origin = "inferred" },
  { name = "distinguished", args = ["count"], origin = "derived" },
  { name = "related", args = ["count"], origin = "derived" },
  { name = "usable", args = ["count"], origin = "derived" },
  { name = "regulated", args = ["count"], origin = "derived" },
  { name = "operation-verified", args = ["count"], origin = "derived" },
]

[[rule]]
id = "distinguish"
kind = "fixed"
head = ["distinguished", "?level"]
body = [["source", "?level"], ["identity", "?level"]$PARENT]

[[rule]]
id = "relate"
kind = "fixed"
head = ["related", "?level"]
body = [["distinguished", "?level"], ["relation", "?level"]]

[[rule]]
id = "allow-use"
kind = "default"
head = ["usable", "?level"]
body = [["related", "?level"]]

[[overturn]]
id = "deny-use-on-doubt"
targets = ["allow-use"]
body = [["doubt", "?level"]]

[[rule]]
id = "regulate-replacement"
kind = "fixed"
head = ["regulated", "?level"]
body = [["usable", "?level"], ["replacement", "?level"]]

[[rule]]
id = "verify-operation"
kind = "fixed"
head = ["operation-verified", "?level"]
body = [["regulated", "?level"], ["observed", "?level"]]
"""

_MAP = """
set = "$SET"

[[pass]]
from = "0"
to = "1"
rules = ["distinguish"]
overturns = []
reads = [$PARENT]

[[pass]]
from = "2"
to = "3"
rules = ["relate", "allow-use"]
overturns = ["deny-use-on-doubt"]
reads = ["distinguished"]

[[pass]]
from = "4"
to = "5"
rules = ["regulate-replacement"]
overturns = []
reads = ["usable"]

[[pass]]
from = "6"
to = "7"
rules = ["verify-operation"]
overturns = []
reads = ["regulated"]
"""


@lru_cache(maxsize=2)
def _checked_rules(nested):
    frame = "child" if nested else "root"
    set_id = f"pneuma-rules-assertion-{frame}/0"
    parent_body = ', ["parent-usable", "?level"]' if nested else ""
    parent_read = '"parent-usable"' if nested else ""
    rule_text = _RULES.replace("$SET", set_id).replace("$PARENT", parent_body)
    pass_text = _MAP.replace("$SET", set_id).replace("$PARENT", parent_read)
    compiled = reason.compile_set(reason.parse_toml(rule_text))
    pass_map = passes.load_text(pass_text)
    if findings := passes.check(compiled, pass_map):
        raise ValueError(f"the pass map is refused: {findings}")
    return compiled, pass_map


def _validate(levels, transition):
    if not isinstance(levels, list) or not 1 <= len(levels) <= 8:
        raise ValueError("levels must be a list of one to eight entries")
    if type(transition) is not bool:
        raise ValueError("transition must be a boolean")

    keys = set()
    for level in levels:
        if not isinstance(level, dict) or level.keys() != _FIELDS:
            raise ValueError("each level must have a key and the six checked flags")
        key = level["key"]
        if not isinstance(key, str) or not key or key in keys:
            raise ValueError("each key must be a unique nonempty string")
        if any(type(level[flag]) is not bool for flag in _FLAGS):
            raise ValueError("each checked flag must be a boolean")
        keys.add(key)


def evaluate(levels, *, transition=False):
    """Return a release decision and reference walks, outermost first."""
    _validate(levels, transition)
    traces = []
    allowed = False
    for depth, level in enumerate(levels, 1):
        # This local ordinal is an engine argument, independent of the key.
        subject = str(depth)
        nested = depth > 1
        transition_leaf = transition and depth == len(levels)
        compiled, pass_map = _checked_rules(nested)
        flags = _FLAGS if transition_leaf else _FOUNDATION_FLAGS
        facts = [(flag, subject) for flag in flags if level[flag]]
        if nested and allowed:
            # A verified earlier decision carries its default support forward.
            # It is an inferred premise here and supplies no checked source.
            facts.append(("parent-usable", subject))
        run = reason.run(compiled, facts)
        goal = "transition" if transition_leaf else "describe"
        traces.append(passes.walk(run, pass_map, subject, "nested-assertion", goal))
        conclusion = "operation-verified" if transition_leaf else "usable"
        allowed = (conclusion, subject) in run.held()
    return {"allowed": allowed, "traces": traces}
