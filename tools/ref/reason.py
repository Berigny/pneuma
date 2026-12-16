"""The rule engine, pneuma-reason/0 and pneuma-reason/1, in Python
(docs/contracts/reason.md).

Standard library only: a rule set is TOML 1.0 text, read with tomllib. This
is the reference that spikes/vectors/reason/ comes from; the crate
pneuma-rules is the second implementation, and where the two disagree the
contract decides. Section numbers below are the contract's.

    parse_toml(text)          a RuleSet, or LoadError with every code (1)
    normalise(rs), digest(rs) the set as one value, and its hash (6)
    check(rs, without=None)   every lint finding, as {"lint", "part"} (2)
    parts(rs), without(rs, p) the removable parts, and a set less one (7)
    compile_set(rs)           a Compiled set, or CheckFailed (2, 3)
    fact_error(cs, atom)      why one fact is refused, or None (4.1)
    run(cs, facts)            a Run, or FactError or RunError (4)
    why(run, atom)            why an atom is held, from the trace (5.1)
    why_not(run, rule, head)  why a rule does not conclude a head (5.2)

Atoms are tuples of strings: a predicate name, then its arguments. An
argument that starts with "?" is a variable. Every check is explicit, never
`assert`, so `python3 -O` keeps them.

A set runs under the engine it names. pneuma-reason/1 is pneuma-reason/0
with request predicates and the two status built-ins, `unknown:<predicate>`
and `unresolved:<predicate>`, which read a registered claim's status from a
completed earlier stage and give no support to it or its opposite (contract
1.4, 2.2 and 4.4). Every shipped set names pneuma-reason/0.
"""

import math
import re
import tomllib
from collections import defaultdict
from dataclasses import dataclass, replace

from . import canon

ENGINE = "pneuma-reason/0"  # the engine every shipped set names
ENGINE_STATUS = "pneuma-reason/1"  # adds request predicates and the status built-ins
ENGINES = (ENGINE, ENGINE_STATUS)

# The enums of the contract, each in the order of its ALL.
LOAD_ERRORS = (
    "not-toml", "unknown-member", "missing-member", "wrong-type", "bad-id", "wrong-engine",
    "bad-name", "bad-kind", "bad-value", "duplicate", "bad-atom", "kind-mismatch",
    "unbound-comparison", "unknown-param", "bad-key",
)
LINTS = (
    "unknown-predicate", "derived-and-given", "loop", "duplicate-id", "unknown-rule",
    "outranking-cycle", "overturn-on-fixed", "head-var-unbound", "inferred-only-counted",
    "overturn-reads-model-writable", "conflict-across-stages", "unranked-conflict",
    "status-outside-request", "status-not-earlier", "overturn-reads-status",
)
FACT_ERRORS = ("unknown-predicate", "not-given", "bad-atom", "bad-value")
RUN_ERRORS = ("limit", "fixed-conflict")
LIMITS = ("max_facts", "max_candidates", "max_held")
FATES = ("held", "overturned", "blocked", "outranked", "undecided")
WHY_NOT = ("no-such-rule", "head-mismatch", "held", "refused", "missing", "no-joint-match")

KINDS = ("record", "seq", "period", "count", "address", "mode", "source")
ORIGINS = ("checked", "inferred", "derived", "request", "reported")
GIVEN = ("checked", "inferred", "reported")
RULE_KINDS = ("fixed", "default")
COMPARISONS = ("at-least", "below")
UNDECIDED = "undecided:"
UNKNOWN = "unknown:"
UNRESOLVED = "unresolved:"
STATUSES = (UNKNOWN, UNRESOLVED)
MODES = ("Text", "Images", "Sound", "Motion", "Measurements", "Actions")
SOURCES = ("default", "model", "person")
PART_KINDS = ("conflict", "outranks", "overturn", "rule")

TOP = ("id", "engine", "enums", "params", "predicate", "rule", "overturn", "conflict", "outranks", "limits")

NAME = re.compile(r"[a-z][a-z0-9]*(?:[_-][a-z0-9]+)*")
VAR = re.compile(r"\?[a-z][a-z0-9_]*")
TOKEN = re.compile(r"[A-Za-z0-9][!#-\[\]-~]*")
# Printable ASCII without space, quote or backslash, not starting with "?".
CONSTANT = re.compile(r"[!#->@-\[\]-~][!#-\[\]-~]*")
SET_ID = re.compile(r"pneuma-rules-[a-z0-9]+(?:-[a-z0-9]+)*/(?:0|[1-9][0-9]*)")
DECIMAL = re.compile(r"0|[1-9][0-9]*")
RECORD = re.compile(r"sha256:[0-9a-f]{64}")
ADDRESS = re.compile(r"b(?:0|[1-9]|1[0-9]|2[0-6])(?:-s(?:[1-9]|1[0-9]|2[0-6])){0,2}")

MAX_NAME = 64
MAX_CONSTANT = 128


class LoadError(ValueError):
    """A rule set that cannot be read: every code found, in LOAD_ERRORS order."""

    def __init__(self, codes):
        found = set(codes)
        self.codes = [code for code in LOAD_ERRORS if code in found]
        super().__init__(", ".join(self.codes))


class CheckFailed(ValueError):
    """A rule set the checker refuses, with every finding."""

    def __init__(self, findings):
        super().__init__(", ".join(f"{f['lint']} {f['part']}" for f in findings))
        self.findings = findings


class FactError(ValueError):
    """A fact refused before a run, with its code."""

    def __init__(self, code):
        super().__init__(code)
        self.code = code


class RunError(Exception):
    """A run that concluded nothing: {"code", "stage", and "limit" or "rules"}."""

    def __init__(self, detail):
        super().__init__(detail["code"])
        self.detail = detail


@dataclass(frozen=True)
class Predicate:
    name: str
    args: tuple
    origin: str
    model_writable: bool = False
    counted: bool = False

    @property
    def given(self):
        return self.origin in GIVEN


@dataclass(frozen=True)
class Rule:
    id: str
    kind: str
    head: tuple
    body: tuple


@dataclass(frozen=True)
class Overturn:
    id: str
    targets: tuple
    body: tuple


@dataclass(frozen=True)
class Conflict:
    id: str
    predicate: object = None  # the functional form: one predicate and its key
    key: tuple = ()
    a: object = None  # the pair form: two predicates and their keys
    b: object = None
    key_a: tuple = ()
    key_b: tuple = ()
    may_be_undecided: bool = False

    def predicates(self):
        return (self.predicate,) if self.predicate is not None else (self.a, self.b)

    def key_of(self, atom):
        """The atom's key under this conflict, or None if it is not one of
        the conflict's predicates."""
        if self.predicate is not None:
            return tuple(atom[1 + k] for k in self.key) if atom[0] == self.predicate else None
        if atom[0] == self.a:
            return tuple(atom[1 + k] for k in self.key_a)
        if atom[0] == self.b:
            return tuple(atom[1 + k] for k in self.key_b)
        return None

    def joins(self, x, y):
        """Whether two ground atoms conflict under this conflict."""
        if self.predicate is not None:
            return x[0] == y[0] == self.predicate and x != y and self.key_of(x) == self.key_of(y)
        if {x[0], y[0]} != {self.a, self.b}:
            return False
        return self.key_of(x) == self.key_of(y)


@dataclass(frozen=True)
class RuleSet:
    id: str
    engine: str
    enums: tuple  # ((name, (value, ...)), ...)
    params: tuple  # ((name, ("integer", n) | ("decimal", text) | ("enum", enum, (value, ...))), ...)
    predicates: tuple
    rules: tuple
    overturns: tuple
    conflicts: tuple
    outranks: tuple  # ((higher, lower), ...)
    limits: tuple  # ((name, n), ...) in LIMITS order


def is_var(arg):
    return arg.startswith("?")


def status_of(name):
    """The predicate a status built-in names, or None for any other atom."""
    for prefix in STATUSES:
        if name.startswith(prefix):
            return name[len(prefix):]
    return None


def is_test(atom):
    """A comparison or a status built-in: an atom that binds nothing and is
    tested once each of its variables is bound (contract 4.5)."""
    return atom[0] in COMPARISONS or status_of(atom[0]) is not None


def _ready(atom, binding):
    """Whether a binding holds every variable of a test."""
    return all(not is_var(a) or a in binding for a in atom[1:])


def _int(value):
    return isinstance(value, int) and not isinstance(value, bool)


def _name(value, reserved=False):
    return (isinstance(value, str) and len(value) <= MAX_NAME and NAME.fullmatch(value) is not None
            and not (reserved and value in COMPARISONS))


def is_value(kind, value, enums):
    """Whether a constant is a value of a kind. An enum the set does not
    declare takes no value."""
    if kind == "record":
        return RECORD.fullmatch(value) is not None
    if kind in ("seq", "period", "count"):
        return DECIMAL.fullmatch(value) is not None
    if kind == "address":
        return ADDRESS.fullmatch(value) is not None and not value.startswith("b0-")
    if kind == "mode":
        return value in MODES
    if kind == "source":
        return value in SOURCES
    if kind.startswith("enum:"):
        return value in enums.get(kind[5:], ())
    return False


def _kind_syntax(kind):
    return isinstance(kind, str) and (kind in KINDS or (kind.startswith("enum:") and _name(kind[5:])))


# ---------------------------------------------------------------------------
# 1. Loading


# The deepest a container may nest in a rule set's document, the top-level
# table counted as 1 (reading 27). A rule set needs 5.
MAX_DEPTH = 32
INT64 = 2 ** 63


class _Overflow(ValueError):
    """A float written finite that binary64 cannot hold."""


def _float(text):
    """tomllib's parse_float: a float, except one written finite that
    overflows, which a 64-bit reader refuses (reading 27)."""
    value = float(text)
    if math.isinf(value) and "inf" not in text:
        raise _Overflow(text)
    return value


def _holdable(value, depth):
    """Whether every integer fits in signed 64 bits and no container nests
    deeper than MAX_DEPTH (reading 27)."""
    if isinstance(value, dict):
        return depth <= MAX_DEPTH and all(_holdable(v, depth + 1) for v in value.values())
    if isinstance(value, list):
        return depth <= MAX_DEPTH and all(_holdable(v, depth + 1) for v in value)
    if _int(value):
        return -INT64 <= value < INT64
    return True


def parse_toml(text):
    """Read a rule set from TOML text. Raises LoadError.

    A text is read only when every reader would read it alike (reading 27):
    tomllib reads TOML 1.0 and refuses a byte-order mark, a leap second and
    the year 0 itself; this also refuses an integer outside signed 64 bits,
    a float written finite that overflows, and nesting past MAX_DEPTH, which
    tomllib takes."""
    try:
        data = tomllib.loads(text, parse_float=_float)
    except (tomllib.TOMLDecodeError, _Overflow, RecursionError):
        raise LoadError(["not-toml"]) from None
    if not _holdable(data, 1):
        raise LoadError(["not-toml"])
    return load(data)


def _members(entry, allowed, required, codes):
    for key in entry:
        if key not in allowed:
            codes.add("unknown-member")
    for key in required:
        if key not in entry:
            codes.add("missing-member")


def _tables(data, key, codes):
    """The entries of an array of tables, or [] after a wrong type."""
    value = data.get(key, [])
    if not isinstance(value, list):
        codes.add("wrong-type")
        return []
    out = []
    for entry in value:
        if isinstance(entry, dict):
            out.append(entry)
        else:
            codes.add("wrong-type")
    return out


def _atom(value, codes, head, engine=ENGINE):
    """Phase 1 of one atom: its shape and the syntax of its parts. Returns the
    atom as a tuple, or None after a problem. A status built-in is an atom
    only in a body under pneuma-reason/1."""
    if not isinstance(value, list) or not all(isinstance(x, str) for x in value):
        codes.add("wrong-type")
        return None
    if not value:
        codes.add("bad-atom")
        return None
    first, args = value[0], value[1:]
    if not head and first in COMPARISONS:
        if len(args) == 2 and VAR.fullmatch(args[0]) and len(args[0]) <= MAX_NAME and _name(args[1]):
            return tuple(value)
        codes.add("bad-atom")
        return None
    if not head and first.startswith(UNDECIDED):
        ok = _name(first[len(UNDECIDED):])
    elif not head and engine == ENGINE_STATUS and status_of(first) is not None:
        ok = _name(status_of(first))
    else:
        ok = _name(first, reserved=True)
    if not ok:
        codes.add("bad-atom")
        return None
    good = True
    for arg in args:
        if is_var(arg):
            if not (VAR.fullmatch(arg) and len(arg) <= MAX_NAME):
                codes.add("bad-atom")
                return None
        elif not (CONSTANT.fullmatch(arg) and len(arg) <= MAX_CONSTANT):
            codes.add("bad-value")
            good = False
    return tuple(value) if good else None


def _body(value, codes, engine):
    if not isinstance(value, list):
        codes.add("wrong-type")
        return ()
    atoms = [_atom(item, codes, head=False, engine=engine) for item in value]
    atoms = [a for a in atoms if a is not None]
    if len(set(atoms)) != len(atoms):
        codes.add("duplicate")
    return tuple(atoms)


def _names(value, codes):
    """A list of names, each checked; duplicates refused."""
    if not isinstance(value, list) or not all(isinstance(x, str) for x in value):
        codes.add("wrong-type")
        return ()
    for item in value:
        if not _name(item):
            codes.add("bad-name")
    if len(set(value)) != len(value):
        codes.add("duplicate")
    return tuple(value)


def _positions(value, codes):
    if not isinstance(value, list) or not all(_int(x) for x in value):
        codes.add("wrong-type")
        return ()
    if any(not 0 <= x <= canon.SAFE_INT for x in value):
        codes.add("bad-key")
    if len(set(value)) != len(value):
        codes.add("duplicate")
    return tuple(value)


def _flag(entry, key, codes):
    value = entry.get(key, False)
    if not isinstance(value, bool):
        codes.add("wrong-type")
        return False
    return value


def _string(entry, key, codes):
    value = entry.get(key)
    if value is not None and not isinstance(value, str):
        codes.add("wrong-type")
        return None
    return value


def load(data):
    """A RuleSet from parsed TOML. Raises LoadError with every code found:
    phase 1 (the document) first, and phase 2 (references between entries)
    only when phase 1 found nothing."""
    codes = set()
    _members(data, TOP, ("id", "engine", "limits"), codes)

    set_id = _string(data, "id", codes)
    if set_id is not None and not (SET_ID.fullmatch(set_id)):
        codes.add("bad-id")
    engine = _string(data, "engine", codes)
    if engine is not None and engine not in ENGINES:
        codes.add("wrong-engine")
    # What the text may hold: a set naming no engine it may name is read as
    # pneuma-reason/0's.
    reads = engine if engine in ENGINES else ENGINE

    enums = []
    raw = data.get("enums", {})
    if not isinstance(raw, dict):
        codes.add("wrong-type")
        raw = {}
    for name, values in raw.items():
        if not _name(name):
            codes.add("bad-name")
        if not isinstance(values, list) or not all(isinstance(v, str) for v in values):
            codes.add("wrong-type")
            continue
        if not values:
            codes.add("bad-value")
        for value in values:
            if not (TOKEN.fullmatch(value) and len(value) <= MAX_NAME):
                codes.add("bad-value")
        if len(set(values)) != len(values):
            codes.add("duplicate")
        enums.append((name, tuple(values)))

    params = []
    raw = data.get("params", {})
    if not isinstance(raw, dict):
        codes.add("wrong-type")
        raw = {}
    for name, value in raw.items():
        if not _name(name):
            codes.add("bad-name")
        if _int(value):
            if abs(value) > canon.SAFE_INT:
                codes.add("bad-value")
            params.append((name, ("integer", value)))
        elif isinstance(value, str):
            if not DECIMAL.fullmatch(value):
                codes.add("bad-value")
            params.append((name, ("decimal", value)))
        elif isinstance(value, dict):
            _members(value, ("enum", "values"), ("enum", "values"), codes)
            enum = _string(value, "enum", codes)
            if enum is not None and not _name(enum):
                codes.add("bad-name")
            values = value.get("values", [])
            if not isinstance(values, list) or not all(isinstance(v, str) for v in values):
                codes.add("wrong-type")
                values = []
            for item in values:
                if not (TOKEN.fullmatch(item) and len(item) <= MAX_NAME):
                    codes.add("bad-value")
            if len(set(values)) != len(values):
                codes.add("duplicate")
            params.append((name, ("enum", enum, tuple(values))))
        else:
            codes.add("wrong-type")

    predicates = []
    for entry in _tables(data, "predicate", codes):
        _members(entry, ("name", "args", "origin", "model_writable", "counted"), ("name", "args", "origin"), codes)
        name = _string(entry, "name", codes)
        if name is not None and not _name(name, reserved=True):
            codes.add("bad-name")
        args = entry.get("args", [])
        if not isinstance(args, list) or not all(isinstance(k, str) for k in args):
            codes.add("wrong-type")
            args = []
        for kind in args:
            if not _kind_syntax(kind):
                codes.add("bad-kind")
        origin = _string(entry, "origin", codes)
        if origin is not None and (origin not in ORIGINS or (origin in ("request", "reported") and reads != ENGINE_STATUS)):
            codes.add("bad-value")
        writable = _flag(entry, "model_writable", codes)
        counted = _flag(entry, "counted", codes)
        if writable and origin in ("derived", "request"):
            codes.add("bad-value")
        if counted and origin in ("checked", "inferred", "request", "reported"):
            codes.add("bad-value")
        predicates.append(Predicate(name, tuple(args), origin, writable, counted))
    names = [p.name for p in predicates if _name(p.name)]
    if len(set(names)) != len(names):
        codes.add("duplicate")

    rules = []
    for entry in _tables(data, "rule", codes):
        _members(entry, ("id", "kind", "head", "body"), ("id", "kind", "head", "body"), codes)
        rule_id = _string(entry, "id", codes)
        if rule_id is not None and not _name(rule_id):
            codes.add("bad-name")
        kind = _string(entry, "kind", codes)
        if kind is not None and kind not in RULE_KINDS:
            codes.add("bad-value")
        head = _atom(entry["head"], codes, head=True) if "head" in entry else None
        body = _body(entry.get("body", []), codes, reads)
        rules.append(Rule(rule_id, kind, head, body))

    overturns = []
    for entry in _tables(data, "overturn", codes):
        _members(entry, ("id", "targets", "body"), ("id", "targets", "body"), codes)
        over_id = _string(entry, "id", codes)
        if over_id is not None and not _name(over_id):
            codes.add("bad-name")
        targets = _names(entry.get("targets", []), codes)
        if "targets" in entry and not targets and isinstance(entry["targets"], list):
            codes.add("bad-value")
        body = _body(entry.get("body", []), codes, reads)
        overturns.append(Overturn(over_id, targets, body))

    conflicts = []
    for entry in _tables(data, "conflict", codes):
        common = ("id", "may_be_undecided")
        if "predicate" in entry:
            _members(entry, common + ("predicate", "key"), ("id", "predicate", "key"), codes)
        else:
            _members(entry, common + ("a", "b", "key_a", "key_b"), ("id", "a", "b", "key_a", "key_b"), codes)
        conflict_id = _string(entry, "id", codes)
        if conflict_id is not None and not _name(conflict_id):
            codes.add("bad-name")
        undecided = _flag(entry, "may_be_undecided", codes)
        if "predicate" in entry:
            predicate = _string(entry, "predicate", codes)
            if predicate is not None and not _name(predicate, reserved=True):
                codes.add("bad-name")
            key = _positions(entry.get("key", []), codes)
            conflicts.append(Conflict(conflict_id, predicate=predicate, key=key, may_be_undecided=undecided))
        else:
            a = _string(entry, "a", codes)
            b = _string(entry, "b", codes)
            for name in (a, b):
                if name is not None and not _name(name, reserved=True):
                    codes.add("bad-name")
            key_a = _positions(entry.get("key_a", []), codes)
            key_b = _positions(entry.get("key_b", []), codes)
            if len(key_a) != len(key_b) or (a is not None and a == b):
                codes.add("bad-key")
            conflicts.append(Conflict(conflict_id, a=a, b=b, key_a=key_a, key_b=key_b, may_be_undecided=undecided))

    outranks = []
    for entry in _tables(data, "outranks", codes):
        _members(entry, ("higher", "lower"), ("higher", "lower"), codes)
        higher = _string(entry, "higher", codes)
        lower = _string(entry, "lower", codes)
        for name in (higher, lower):
            if name is not None and not _name(name):
                codes.add("bad-name")
        outranks.append((higher, lower))

    limits = []
    raw = data.get("limits", {})
    if not isinstance(raw, dict):
        codes.add("wrong-type")
        raw = {}
    if "limits" in data and isinstance(data["limits"], dict):
        _members(raw, LIMITS, LIMITS, codes)
    for name in LIMITS:
        value = raw.get(name, 0)
        if not _int(value):
            codes.add("wrong-type")
            value = 0
        elif not 0 <= value <= canon.SAFE_INT:
            codes.add("bad-value")
        limits.append((name, value))

    if codes:
        raise LoadError(codes)
    rs = RuleSet(set_id, engine, tuple(enums), tuple(params), tuple(predicates), tuple(rules),
                 tuple(overturns), tuple(conflicts), tuple(outranks), tuple(limits))
    _references(rs, codes)
    if codes:
        raise LoadError(codes)
    return rs


def _signature(name, preds, conflicts):
    """(arity, kinds) for an atom's first element, kinds None when unknown;
    None when nothing is known (an undeclared predicate, or a conflict id
    that names no single conflict). A status built-in has its claim's
    signature."""
    if name.startswith(UNDECIDED):
        found = [c for c in conflicts if c.id == name[len(UNDECIDED):]]
        if len(found) != 1:
            return None
        c = found[0]
        if c.predicate is not None:
            p = preds.get(c.predicate)
            kinds = tuple(p.args[k] for k in c.key) if p and all(k < len(p.args) for k in c.key) else None
            return len(c.key), kinds
        for name_, key in ((c.a, c.key_a), (c.b, c.key_b)):
            p = preds.get(name_)
            if p and all(k < len(p.args) for k in key):
                return len(key), tuple(p.args[k] for k in key)
        return len(c.key_a), None
    p = preds.get(status_of(name) or name)
    return (len(p.args), p.args) if p else None


def _clause(head, body, rs, preds, enums, codes):
    """Phase 2 of one rule (head and body) or overturn condition (body). A
    status built-in is a test, as a comparison is: a predicate or undecided
    atom of the body binds its variables (reading 68)."""
    kinds = defaultdict(set)
    bound = set()
    params = dict(rs.params)
    atoms = ([head] if head is not None else []) + list(body)
    for index, atom in enumerate(atoms):
        if atom[0] in COMPARISONS:
            continue
        in_body = head is None or index > 0
        if in_body and status_of(atom[0]) is None:
            bound.update(a for a in atom[1:] if is_var(a))
        sig = _signature(atom[0], preds, rs.conflicts)
        if sig is None:
            continue
        arity, arg_kinds = sig
        if len(atom) - 1 != arity:
            codes.add("bad-atom")
            continue
        if arg_kinds is None:
            continue
        for arg, kind in zip(atom[1:], arg_kinds):
            if is_var(arg):
                kinds[arg].add(kind)
            elif (not kind.startswith("enum:") or kind[5:] in enums) and not is_value(kind, arg, enums):
                codes.add("bad-value")
    if any(len(found) > 1 for found in kinds.values()):
        codes.add("kind-mismatch")
    for atom in body:
        if status_of(atom[0]) is not None and not _ready(atom, bound):
            codes.add("unbound-comparison")
        if atom[0] not in COMPARISONS:
            continue
        var, param = atom[1], atom[2]
        if var not in bound:
            codes.add("unbound-comparison")
        elif kinds.get(var) and kinds[var] != {"count"}:
            codes.add("kind-mismatch")
        if param not in params or params[param][0] == "enum":
            codes.add("unknown-param")


def _references(rs, codes):
    """Phase 2: what one entry says about another."""
    enums = dict(rs.enums)
    preds = {p.name: p for p in rs.predicates}
    for p in rs.predicates:
        for kind in p.args:
            if kind.startswith("enum:") and kind[5:] not in enums:
                codes.add("bad-kind")
    for _, value in rs.params:
        if value[0] == "enum":
            if value[1] not in enums:
                codes.add("bad-kind")
            elif any(v not in enums[value[1]] for v in value[2]):
                codes.add("bad-value")
    for c in rs.conflicts:
        if c.predicate is not None:
            p = preds.get(c.predicate)
            if p and any(k >= len(p.args) for k in c.key):
                codes.add("bad-key")
            continue
        pa, pb = preds.get(c.a), preds.get(c.b)
        in_a = pa is not None and all(k < len(pa.args) for k in c.key_a)
        in_b = pb is not None and all(k < len(pb.args) for k in c.key_b)
        if (pa and not in_a) or (pb and not in_b):
            codes.add("bad-key")
        if in_a and in_b and any(pa.args[i] != pb.args[j] for i, j in zip(c.key_a, c.key_b)):
            codes.add("kind-mismatch")
    for r in rs.rules:
        _clause(r.head, r.body, rs, preds, enums, codes)
    for o in rs.overturns:
        _clause(None, o.body, rs, preds, enums, codes)


# ---------------------------------------------------------------------------
# 6. The normalised set and its hash


def _param_value(value):
    """An integer as a JSON integer and a decimal as a JSON string, so the
    two forms of one number hash apart; an enum list as a sorted set."""
    if value[0] == "enum":
        return {"enum": value[1], "values": sorted(value[2])}
    return value[1]


def _sorted(items, key):
    return sorted(items, key=lambda item: (key(item), canon.canonical(item)))


def normalise(rs):
    """The set as one JSON value: lists whose order carries no meaning are
    sorted, and absent flags written out."""
    conflicts = []
    for c in rs.conflicts:
        if c.predicate is not None:
            conflicts.append({"id": c.id, "predicate": c.predicate, "key": list(c.key),
                              "may_be_undecided": c.may_be_undecided})
        else:
            conflicts.append({"id": c.id, "a": c.a, "b": c.b, "key_a": list(c.key_a), "key_b": list(c.key_b),
                              "may_be_undecided": c.may_be_undecided})
    return {
        "id": rs.id,
        "engine": rs.engine,
        "enums": {name: sorted(values) for name, values in rs.enums},
        "params": {name: _param_value(value) for name, value in rs.params},
        "predicates": _sorted(
            [{"name": p.name, "args": list(p.args), "origin": p.origin, "model_writable": p.model_writable,
              "counted": p.counted} for p in rs.predicates], lambda x: x["name"]),
        "rules": _sorted(
            [{"id": r.id, "kind": r.kind, "head": list(r.head), "body": [list(a) for a in sorted(r.body)]}
             for r in rs.rules], lambda x: x["id"]),
        "overturns": _sorted(
            [{"id": o.id, "targets": sorted(o.targets), "body": [list(a) for a in sorted(o.body)]}
             for o in rs.overturns], lambda x: x["id"]),
        "conflicts": _sorted(conflicts, lambda x: x["id"]),
        "outranks": [{"higher": h, "lower": low} for h, low in sorted(rs.outranks)],
        "limits": dict(rs.limits),
    }


def digest(rs):
    """"sha256:<hex>" of the normalised set's canonical bytes."""
    return canon.digest(normalise(rs))


# ---------------------------------------------------------------------------
# 2. The checker


def _sources(atom, conflicts):
    """The predicates an atom reads: none for a comparison, every predicate
    of the named conflict for a built-in undecided atom, and its claim's
    predicate for a status built-in."""
    if atom[0] in COMPARISONS:
        return ()
    if atom[0].startswith(UNDECIDED):
        cid = atom[0][len(UNDECIDED):]
        return tuple(p for c in conflicts if c.id == cid for p in c.predicates())
    return (status_of(atom[0]) or atom[0],)


def _graph(rs, status=True):
    """The dependency graph: {target predicate: set of source predicates},
    from rule bodies and from overturn conditions on each target's rules.
    With status false it leaves out the edges of status built-ins, which
    status-not-earlier judges in place of loop and conflict-across-stages."""
    by_id = defaultdict(list)
    for r in rs.rules:
        by_id[r.id].append(r)
    graph = defaultdict(set)

    def read(target, body):
        for atom in body:
            if status or status_of(atom[0]) is None:
                graph[target].update(_sources(atom, rs.conflicts))

    for r in rs.rules:
        read(r.head[0], r.body)
    for o in rs.overturns:
        for target in o.targets:
            for r in by_id.get(target, ()):
                read(r.head[0], o.body)
    return graph


def _on_cycles(edges):
    """The nodes that reach themselves along one edge or more. edges: {node:
    set of successors}."""
    out = set()
    for start in list(edges):
        seen, stack = set(), list(edges.get(start, ()))
        while stack:
            node = stack.pop()
            if node == start:
                out.add(start)
                break
            if node not in seen:
                seen.add(node)
                stack.extend(edges.get(node, ()))
    return out


def _reach(edges, start):
    """The nodes reachable from start along no edge or more, start
    included."""
    seen, stack = {start}, [start]
    while stack:
        for node in edges.get(stack.pop(), ()):
            if node not in seen:
                seen.add(node)
                stack.append(node)
    return seen


def completion(pairs):
    """The declared outranking pairs and their transitive completion."""
    gt = set(pairs)
    changed = True
    while changed:
        changed = False
        for a, b in list(gt):
            for c, d in list(gt):
                if b == c and (a, d) not in gt:
                    gt.add((a, d))
                    changed = True
    return gt


def _alpha(head):
    """A head up to renaming its variables."""
    first = {}
    for i, arg in enumerate(head[1:]):
        if is_var(arg):
            first.setdefault(arg, i)
    return (head[0],) + tuple(("?", first[a]) if is_var(a) else a for a in head[1:])


def _may_conflict(c, h1, h2):
    """Whether two head patterns can give atoms that conflict under c."""

    def differ(x, y):
        return not is_var(x) and not is_var(y) and x != y

    if c.predicate is not None:
        if h1[0] != c.predicate or h2[0] != c.predicate:
            return False
        if any(differ(h1[1 + k], h2[1 + k]) for k in c.key):
            return False
        free = [j for j in range(len(h1) - 1) if j not in c.key]
        return any(not (not is_var(h1[1 + j]) and not is_var(h2[1 + j]) and h1[1 + j] == h2[1 + j]) for j in free)
    if h1[0] == c.a and h2[0] == c.b:
        x, y = h1, h2
    elif h1[0] == c.b and h2[0] == c.a:
        x, y = h2, h1
    else:
        return False
    return not any(differ(x[1 + i], y[1 + j]) for i, j in zip(c.key_a, c.key_b))


def check(rs, without=None):
    """Every lint finding, as {"lint", "part"}, sorted by the lint's place in
    LINTS and then by part. `without` names one lint to leave out: the
    removal seam (contract, "Ablation")."""
    found = set()

    def add(lint, part):
        if lint != without:
            found.add((lint, part))

    preds = {p.name: p for p in rs.predicates}
    rule_ids = {r.id for r in rs.rules}
    conflict_ids = {c.id for c in rs.conflicts}
    concluded = defaultdict(list)
    for r in rs.rules:
        concluded[r.head[0]].append(r)

    named = {p for c in rs.conflicts for p in c.predicates()}

    def readable(name):
        if name.startswith(UNDECIDED):
            return name[len(UNDECIDED):] in conflict_ids
        claim = status_of(name)
        if claim is not None:
            # A registered claim: concluded by rules and named by a conflict.
            return claim in preds and not preds[claim].given and claim in concluded and claim in named
        p = preds.get(name)
        return p is not None and (p.given or name in concluded)

    # unknown-predicate
    for r in rs.rules:
        if r.head[0] not in preds or any(a[0] not in COMPARISONS and not readable(a[0]) for a in r.body):
            add("unknown-predicate", f"rule:{r.id}")
    for o in rs.overturns:
        if any(a[0] not in COMPARISONS and not readable(a[0]) for a in o.body):
            add("unknown-predicate", f"overturn:{o.id}")
    for c in rs.conflicts:
        if any(p not in preds for p in c.predicates()):
            add("unknown-predicate", f"conflict:{c.id}")

    # derived-and-given
    for r in rs.rules:
        p = preds.get(r.head[0])
        if p is not None and p.given:
            add("derived-and-given", f"predicate:{p.name}")

    # loop
    graph = _graph(rs, status=False)
    edges = defaultdict(set)
    for target, sources in graph.items():
        for source in sources:
            edges[source].add(target)
    for name in _on_cycles(edges):
        add("loop", f"predicate:{name}")

    # duplicate-id: one namespace for rules, overturn conditions and conflicts
    seen = defaultdict(set)
    for kind, items in (("rule", rs.rules), ("overturn", rs.overturns), ("conflict", rs.conflicts)):
        for item in items:
            seen[item.id].add(kind)
    counts = defaultdict(int)
    for items in (rs.rules, rs.overturns, rs.conflicts):
        for item in items:
            counts[item.id] += 1
    for part_id, n in counts.items():
        if n > 1:
            for kind in seen[part_id]:
                add("duplicate-id", f"{kind}:{part_id}")
    pair_counts = defaultdict(int)
    for pair in rs.outranks:
        pair_counts[pair] += 1
    for (higher, lower), n in pair_counts.items():
        if n > 1:
            add("duplicate-id", f"outranks:{higher}>{lower}")

    # unknown-rule
    for o in rs.overturns:
        if any(t not in rule_ids for t in o.targets):
            add("unknown-rule", f"overturn:{o.id}")
    for higher, lower in rs.outranks:
        if higher not in rule_ids or lower not in rule_ids:
            add("unknown-rule", f"outranks:{higher}>{lower}")

    # outranking-cycle
    gt = completion((h, low) for h, low in rs.outranks if h in rule_ids and low in rule_ids)
    for a, b in gt:
        if a == b:
            add("outranking-cycle", f"rule:{a}")

    # overturn-on-fixed
    fixed = {r.id for r in rs.rules if r.kind == "fixed"}
    for o in rs.overturns:
        if any(t in fixed for t in o.targets):
            add("overturn-on-fixed", f"overturn:{o.id}")

    # head-var-unbound
    for r in rs.rules:
        bound = {a for atom in r.body if atom[0] not in COMPARISONS for a in atom[1:] if is_var(a)}
        if any(is_var(a) and a not in bound for a in r.head[1:]):
            add("head-var-unbound", f"rule:{r.id}")

    # inferred-only-counted: what rests on checked facts, as a least fixpoint.
    # A reported fact is inferred here (reading 73): it rests on nothing.
    checked = {p.name for p in rs.predicates if p.origin == "checked"}

    def rests(atom):
        if is_test(atom):
            return False
        if atom[0].startswith(UNDECIDED):
            cs = [c for c in rs.conflicts if c.id == atom[0][len(UNDECIDED):]]
            return bool(cs) and all(p in checked for c in cs for p in c.predicates())
        return atom[0] in checked

    changed = True
    while changed:
        changed = False
        for name, rules in concluded.items():
            if name in checked or (name in preds and preds[name].given):
                continue
            if all(any(rests(a) for a in r.body) for r in rules):
                checked.add(name)
                changed = True
    for r in rs.rules:
        p = preds.get(r.head[0])
        if p is not None and p.counted and not any(rests(a) for a in r.body):
            add("inferred-only-counted", f"rule:{r.id}")

    # overturn-reads-model-writable: what a model can write, as a least fixpoint
    writable = {p.name for p in rs.predicates if p.given and p.model_writable}

    def written(atom):
        if atom[0] in COMPARISONS:
            return False
        return any(p in writable for p in _sources(atom, rs.conflicts))

    # A derived predicate joins through a rule's body, or through a conflict
    # with a predicate in the set: a model's fact can then block one of its
    # atoms and so let another be held.
    changed = True
    while changed:
        changed = False
        for name, rules in concluded.items():
            if name in writable or (name in preds and preds[name].given):
                continue
            if any(written(a) for r in rules for a in r.body):
                writable.add(name)
                changed = True
        for c in rs.conflicts:
            if any(p in writable for p in c.predicates()):
                for p in c.predicates():
                    if p not in writable and not (p in preds and preds[p].given):
                        writable.add(p)
                        changed = True
    for o in rs.overturns:
        if any(written(a) for a in o.body):
            add("overturn-reads-model-writable", f"overturn:{o.id}")

    # conflict-across-stages
    parent = {}

    def find(x):
        parent.setdefault(x, x)
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for c in rs.conflicts:
        ps = c.predicates()
        parent[find(ps[0])] = find(ps[-1])
    quotient = defaultdict(set)
    for source, targets in edges.items():
        for target in targets:
            quotient[find(source)].add(find(target))
    looping = _on_cycles(quotient)
    for c in rs.conflicts:
        ps = c.predicates()
        if any(p in preds and preds[p].given for p in ps) or find(ps[0]) in looping:
            add("conflict-across-stages", f"conflict:{c.id}")

    # unranked-conflict
    for c in rs.conflicts:
        if c.may_be_undecided or any(p not in preds for p in c.predicates()):
            continue
        members = [r for r in rs.rules if r.kind == "default" and r.head[0] in c.predicates()]

        def team(r):
            return [s for s in members if _alpha(s.head) == _alpha(r.head)]

        def beats(t, u):
            return all(any((x.id, y.id) in gt for x in t) for y in u)

        for i, r1 in enumerate(members):
            for r2 in members[i + 1:]:
                if r1.id == r2.id or not _may_conflict(c, r1.head, r2.head):
                    continue
                if (r1.id, r2.id) in gt or (r2.id, r1.id) in gt:
                    continue
                if beats(team(r1), team(r2)) or beats(team(r2), team(r1)):
                    continue
                add("unranked-conflict", f"conflict:{c.id}")

    # status-outside-request: a claim's status, read directly, through a
    # request or through the undecided built-in of a conflict over requests,
    # concludes only requests; and a conflict joins requests only to
    # requests, so a request can neither block nor outrank a claim.
    requests = {p.name for p in rs.predicates if p.origin == "request"}

    def reads_status(atom):
        return status_of(atom[0]) is not None or any(p in requests for p in _sources(atom, rs.conflicts))

    for r in rs.rules:
        if r.head[0] not in requests and any(reads_status(a) for a in r.body):
            add("status-outside-request", f"rule:{r.id}")
    for c in rs.conflicts:
        ps = c.predicates()
        if any(p in requests for p in ps) and any(p not in requests for p in ps):
            add("status-outside-request", f"conflict:{c.id}")

    # status-not-earlier: a status built-in reads a stage before its rule's,
    # so the claim's class must not be the head's, nor one the head's class
    # reaches through every edge, a status built-in's included.
    quotient_all = defaultdict(set)
    for target, sources in _graph(rs).items():
        for source in sources:
            quotient_all[find(source)].add(find(target))
    for r in rs.rules:
        after = _reach(quotient_all, find(r.head[0]))
        for atom in r.body:
            claim = status_of(atom[0])
            if claim is not None and find(claim) in after:
                add("status-not-earlier", f"rule:{r.id}")

    # overturn-reads-status: an overturn condition reads no claim's status,
    # directly or through a request.
    for o in rs.overturns:
        if any(reads_status(a) for a in o.body):
            add("overturn-reads-status", f"overturn:{o.id}")

    return [{"lint": lint, "part": part} for lint, part in sorted(found, key=lambda f: (LINTS.index(f[0]), f[1]))]


# ---------------------------------------------------------------------------
# 7. Parts and removal


def parts(rs):
    """Every removable part's id, sorted: conflict:<id>, outranks:<higher>><lower>,
    overturn:<id>, rule:<id>."""
    out = {f"rule:{r.id}" for r in rs.rules}
    out |= {f"overturn:{o.id}" for o in rs.overturns}
    out |= {f"conflict:{c.id}" for c in rs.conflicts}
    out |= {f"outranks:{h}>{low}" for h, low in rs.outranks}
    return sorted(out)


def without(rs, part):
    """The set with one part removed. Removing a rule also removes the
    outranking pairs that name it and drops it from overturn conditions'
    targets; an overturn condition left with no target goes too."""
    kind, _, name = part.partition(":")
    if kind == "rule":
        overturns = []
        for o in rs.overturns:
            targets = tuple(t for t in o.targets if t != name)
            if targets:
                overturns.append(replace(o, targets=targets))
        return replace(rs, rules=tuple(r for r in rs.rules if r.id != name), overturns=tuple(overturns),
                       outranks=tuple(p for p in rs.outranks if name not in p))
    if kind == "overturn":
        return replace(rs, overturns=tuple(o for o in rs.overturns if o.id != name))
    if kind == "conflict":
        return replace(rs, conflicts=tuple(c for c in rs.conflicts if c.id != name))
    if kind == "outranks":
        higher, _, lower = name.partition(">")
        return replace(rs, outranks=tuple(p for p in rs.outranks if p != (higher, lower)))
    raise ValueError(f"not a part: {part}")


# ---------------------------------------------------------------------------
# 3. Stages and compiling


@dataclass(frozen=True)
class Compiled:
    rs: RuleSet
    id: str
    hash: str
    preds: dict
    enums: dict
    params: dict
    limits: dict
    rules: dict  # id -> Rule, its body sorted
    overturns_for: dict  # rule id -> [Overturn]
    conflicts: tuple
    gt: frozenset
    stage: dict  # derived predicate -> stage
    stages: int


def compile_set(rs):
    """A checked set, ready to run. Raises CheckFailed."""
    findings = check(rs)
    if findings:
        raise CheckFailed(findings)
    preds = {p.name: p for p in rs.predicates}
    rules = {r.id: replace(r, body=tuple(sorted(r.body))) for r in rs.rules}
    overturns_for = defaultdict(list)
    for o in sorted(rs.overturns, key=lambda o: o.id):
        for target in o.targets:
            overturns_for[target].append(replace(o, body=tuple(sorted(o.body))))
    parent = {p.name: p.name for p in rs.predicates if not p.given}

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for c in rs.conflicts:
        ps = c.predicates()
        parent[find(ps[0])] = find(ps[-1])
    deps = defaultdict(set)
    for target, sources in _graph(rs).items():
        deps[find(target)].update(sources)
    memo = {}

    def stage_of(name):
        if preds[name].given:
            return 0
        k = find(name)
        if k not in memo:
            memo[k] = 1 + max([stage_of(s) for s in deps[k]] or [0])
        return memo[k]

    stage = {name: stage_of(name) for name in parent}
    return Compiled(rs, rs.id, digest(rs), preds, dict(rs.enums), dict(rs.params), dict(rs.limits), rules,
                    dict(overturns_for), tuple(sorted(rs.conflicts, key=lambda c: c.id)),
                    frozenset(completion(rs.outranks)), stage, max(stage.values(), default=0))


# ---------------------------------------------------------------------------
# 4. A run


def fact_error(cs, atom):
    """The code refusing one fact, or None (contract 4.1)."""
    if not isinstance(atom, (list, tuple)) or not atom or not all(isinstance(x, str) for x in atom):
        return "bad-atom"
    p = cs.preds.get(atom[0])
    if p is None:
        return "unknown-predicate"
    if not p.given:
        return "not-given"
    if len(atom) - 1 != len(p.args):
        return "bad-atom"
    if not all(len(v) <= MAX_CONSTANT and is_value(k, v, cs.enums) for k, v in zip(p.args, atom[1:])):
        return "bad-value"
    return None


def _param(cs, name):
    kind, value = cs.params[name][0], cs.params[name][1]
    return value if kind == "integer" else int(value)


def _holds(cs, atom, binding):
    value = int(binding[atom[1]])
    limit = _param(cs, atom[2])
    return value >= limit if atom[0] == "at-least" else value < limit


class Seen:
    """What completed stages tell a status built-in, read from their trace
    entries: every candidate's head, every held head and every undecided
    key, as (conflict, key)."""

    def __init__(self, entries=()):
        self.heads, self.held, self.records = set(), set(), set()
        for st in entries:
            self.add(st)

    def add(self, st):
        self.heads.update(tuple(c["head"]) for c in st["candidates"])
        self.held.update(tuple(a) for a in st["held"])
        self.records.update((r["conflict"], tuple(r["key"])) for r in st["undecided"])


def status_holds(cs, atom, seen):
    """Whether a ground status built-in holds of what completed stages left
    (contract 4.4), in the first-matching order of the subject walk's
    statuses. Its claim is unresolved when it is not held, no held atom
    conflicts with it and a conflict naming its predicate left its key
    undecided; unknown when no candidate has it as its head, no held atom
    conflicts with it and no such key is undecided."""
    claim = (status_of(atom[0]),) + tuple(atom[1:])
    keyed = [(c, c.key_of(claim)) for c in cs.conflicts if c.key_of(claim) is not None]
    opposite = any(c.joins(claim, h) for c, _ in keyed for h in seen.held)
    undecided = any((c.id, key) in seen.records for c, key in keyed)
    if atom[0].startswith(UNKNOWN):
        return claim not in seen.heads and not opposite and not undecided
    return claim not in seen.held and not opposite and undecided


def _test(cs, atom, binding, seen):
    """Whether a test holds under a binding that holds its variables."""
    if atom[0] in COMPARISONS:
        return _holds(cs, atom, binding)
    return status_holds(cs, instantiate(atom, binding), seen)


def _match(atom, binding, readable):
    """Each extension of the binding under which the atom is readable."""
    args = atom[1:]
    for known in readable.get(atom[0], ()):
        if len(known) - 1 != len(args):
            continue
        b = dict(binding)
        for arg, value in zip(args, known[1:]):
            if is_var(arg):
                if b.setdefault(arg, value) != value:
                    break
            elif arg != value:
                break
        else:
            yield b


class _Bindings:
    """The bindings a stage's joins have formed, counted against
    max_candidates (contract 4.5): a join that passes the limit stops the
    run there, with the error the stage would give once all were counted."""

    def __init__(self, cs, stage, total):
        self.limit, self.stage, self.total = cs.limits["max_candidates"], stage, total

    def add(self):
        self.total += 1
        if self.total > self.limit:
            raise RunError({"code": "limit", "limit": "max_candidates", "stage": self.stage})


def _variables(body):
    return {a for atom in body for a in atom[1:] if is_var(a)}


def join(cs, body, binding, readable, formed, seen=None):
    """Every binding, extending the given one, under which each predicate and
    undecided atom of the body is readable and each test holds, sorted
    (contract 4.2). The atoms are joined depth first in the body's sorted
    order, each test, a comparison or a status built-in, as soon as its
    variables are bound, and formed.add() is told of each binding the join
    forms: one for each binding of the first i atoms, 1 <= i <= k, under
    which they match and every test whose variables are bound holds, or the
    one it starts from when the body has no atom to match (contract 4.5).
    seen is what completed stages left, which status built-ins read."""
    atoms = [a for a in body if not is_test(a)]
    tests = [a for a in body if is_test(a)]
    out = {}

    def ok(b):
        return all(_test(cs, t, b, seen) for t in tests if _ready(t, b))

    def walk(i, b):
        if i == len(atoms):
            out.setdefault(tuple(sorted(b.items())), b)
            return
        for nb in _match(atoms[i], b, readable):
            if ok(nb):
                formed.add()
                walk(i + 1, nb)

    start = dict(binding)
    if ok(start):
        if not atoms:
            formed.add()
        walk(0, start)
    return [out[k] for k in sorted(out)]


def instantiate(atom, binding):
    return tuple(binding.get(a, a) if is_var(a) else a for a in atom)


def _conflict(cs, x, y):
    return any(c.joins(x, y) for c in cs.conflicts)


@dataclass
class Run:
    compiled: Compiled
    facts: frozenset
    trace: list  # one dict per stage, as the vectors write it
    formed: int = 0  # the bindings its joins formed, which max_candidates bounds

    def held(self):
        return sorted({tuple(a) for st in self.trace for a in st["held"]})

    def undecided(self):
        records = [r for st in self.trace for r in st["undecided"]]
        return sorted(records, key=lambda r: (r["conflict"], r["key"]))

    def to_json(self):
        return {"held": [list(a) for a in self.held()], "undecided": self.undecided(), "trace": self.trace}


def run(cs, facts):
    """Run a compiled set over facts. Raises FactError or RunError; a run
    that fails concludes nothing."""
    given = set()
    for atom in facts:
        code = fact_error(cs, atom)
        if code:
            raise FactError(code)
        given.add(tuple(atom))
    if len(given) > cs.limits["max_facts"]:
        raise RunError({"code": "limit", "limit": "max_facts", "stage": 0})
    readable = defaultdict(set)
    for atom in given:
        readable[atom[0]].add(atom)
    trace = []
    seen = Seen()
    all_held = set()
    formed_so_far = 0
    for s in range(1, cs.stages + 1):
        # Every binding the stage's joins form counts against max_candidates:
        # each rule's, and each overturn condition's once per distinct
        # binding a default candidate gives its variables (contract 4.5).
        formed = _Bindings(cs, s, formed_so_far)
        rules = [cs.rules[i] for i in sorted(cs.rules) if cs.stage[cs.rules[i].head[0]] == s]
        cands = []
        for r in rules:
            for b in join(cs, r.body, {}, readable, formed, seen):
                cands.append({"rule": r, "binding": b, "head": instantiate(r.head, b),
                              "body": sorted(instantiate(a, b) for a in r.body)})
        defaults = [c for c in cands if c["rule"].kind == "default"]
        tested = {}
        for c in defaults:
            matched = set()
            for o in cs.overturns_for.get(c["rule"].id, ()):
                shared = tuple(sorted((v, x) for v, x in c["binding"].items() if v in _variables(o.body)))
                if (o.id, shared) not in tested:
                    tested[(o.id, shared)] = bool(join(cs, o.body, dict(shared), readable, formed, seen))
                if tested[(o.id, shared)]:
                    matched.add(o.id)
            c["overturned_by"] = sorted(matched)
        formed_so_far = formed.total
        fixed = [c for c in cands if c["rule"].kind == "fixed"]
        clash = sorted({x["rule"].id for x in fixed for y in fixed if _conflict(cs, x["head"], y["head"])})
        if clash:
            raise RunError({"code": "fixed-conflict", "stage": s, "rules": clash})
        for c in defaults:
            c["blocked_by"] = [] if c["overturned_by"] else sorted(
                {f["rule"].id for f in fixed if _conflict(cs, f["head"], c["head"])})
        surviving = [c for c in defaults if not c["overturned_by"] and not c["blocked_by"]]
        team = defaultdict(list)
        for c in surviving:
            team[c["head"]].append(c["rule"].id)
        rivals = {h: [c for c in surviving if _conflict(cs, c["head"], h)] for h in team}

        def dominates(h2, h):
            return all(any((x, y) in cs.gt for x in team[h2]) for y in team[h])

        fate = {}
        for h in team:
            if all(any((t, r["rule"].id) in cs.gt for t in team[h]) for r in rivals[h]):
                fate[h] = ("held", ())
                continue
            heads = sorted({r["head"] for r in rivals[h]})
            winners = [h2 for h2 in heads if dominates(h2, h)]
            if winners:
                fate[h] = ("outranked", sorted({x for h2 in winners for x in team[h2]
                                                if any((x, y) in cs.gt for y in team[h])}))
            else:
                fate[h] = ("undecided", sorted({r["rule"].id for r in rivals[h] if not dominates(h, r["head"])}))
        stage_held = {c["head"] for c in fixed} | {h for h in team if fate[h][0] == "held"}

        records = []
        for c in cs.conflicts:
            heads, rules_of = defaultdict(set), defaultdict(set)
            for h in team:
                key = c.key_of(h)
                if key is None or fate[h][0] != "undecided":
                    continue
                unbeaten = [h2 for h2 in team if c.joins(h, h2) and not dominates(h, h2)]
                if unbeaten:
                    heads[key].add(h)
                    rules_of[key].update(team[h])
                    for h2 in unbeaten:
                        rules_of[key].update(team[h2])
            for key in sorted(heads):
                records.append({"conflict": c.id, "key": list(key), "heads": [list(h) for h in sorted(heads[key])],
                                "rules": sorted(rules_of[key])})

        all_held |= stage_held
        if len(all_held) > cs.limits["max_held"]:
            raise RunError({"code": "limit", "limit": "max_held", "stage": s})

        out = []
        for c in sorted(cands, key=lambda c: (c["rule"].id, c["body"])):
            entry = {"rule": c["rule"].id, "kind": c["rule"].kind, "head": list(c["head"]),
                     "body": [list(a) for a in c["body"]]}
            if c["rule"].kind == "fixed":
                entry["fate"] = "held"
            else:
                if c["overturned_by"]:
                    entry["fate"] = "overturned"
                elif c["blocked_by"]:
                    entry["fate"] = "blocked"
                else:
                    entry["fate"] = fate[c["head"]][0]
                if c["overturned_by"]:
                    entry["overturned_by"] = c["overturned_by"]
                if c["blocked_by"]:
                    entry["blocked_by"] = c["blocked_by"]
                if entry["fate"] == "outranked":
                    entry["outranked_by"] = list(fate[c["head"]][1])
                if entry["fate"] == "undecided":
                    entry["against"] = list(fate[c["head"]][1])
            out.append(entry)
        trace.append({
            "stage": s,
            "predicates": sorted(n for n, k in cs.stage.items() if k == s),
            "candidates": out,
            "held": [list(a) for a in sorted(stage_held)],
            "undecided": records,
        })
        seen.add(trace[-1])
        for atom in stage_held:
            readable[atom[0]].add(atom)
        for rec in records:
            name = UNDECIDED + rec["conflict"]
            readable[name].add((name,) + tuple(rec["key"]))
    return Run(cs, frozenset(given), trace, formed_so_far)


# ---------------------------------------------------------------------------
# 5. Why and why not: views of a run's trace


def _readable(run_, stage):
    """What the rules of a stage read: the facts, and what earlier stages of
    the trace held or left undecided."""
    readable = defaultdict(set)
    for atom in run_.facts:
        readable[atom[0]].add(atom)
    for st in run_.trace[:stage - 1]:
        for atom in st["held"]:
            readable[atom[0]].add(tuple(atom))
        for rec in st["undecided"]:
            name = UNDECIDED + rec["conflict"]
            readable[name].add((name,) + tuple(rec["key"]))
    return readable


def why(run_, atom):
    """Why an atom is held: {"given": true} for a fact, the stage and the
    rules that hold it for a conclusion, the conflict's record for a built-in
    undecided atom, and None for anything else."""
    atom = tuple(atom)
    if atom in run_.facts:
        return {"given": True}
    for st in run_.trace:
        if list(atom) in st["held"]:
            by = [{"rule": c["rule"], "kind": c["kind"], "body": c["body"]}
                  for c in st["candidates"] if c["head"] == list(atom) and c["fate"] == "held"]
            return {"stage": st["stage"], "by": by}
        for rec in st["undecided"]:
            if atom == (UNDECIDED + rec["conflict"],) + tuple(rec["key"]):
                return {"stage": st["stage"], "undecided": {"heads": rec["heads"], "rules": rec["rules"]}}
    return None


def _unify(pattern, head):
    """The binding that turns a head pattern into a ground head, or None."""
    if len(pattern) != len(head) or pattern[0] != head[0] or any(is_var(a) for a in head):
        return None
    b = {}
    for p, v in zip(pattern[1:], head[1:]):
        if is_var(p):
            if b.setdefault(p, v) != v:
                return None
        elif p != v:
            return None
    return b


def why_not(run_, rule_id, head):
    """Why a rule does not conclude a head (contract 5.2)."""
    cs = run_.compiled
    rule = cs.rules.get(rule_id)
    if rule is None:
        return {"reason": "no-such-rule"}
    head = tuple(head)
    theta = _unify(rule.head, head)
    if theta is None:
        return {"reason": "head-mismatch"}
    stage = cs.stage[rule.head[0]]
    mine = [c for c in run_.trace[stage - 1]["candidates"] if c["rule"] == rule_id and c["head"] == list(head)]
    if any(c["fate"] == "held" for c in mine):
        return {"reason": "held"}
    if mine:
        keep = ("body", "fate", "overturned_by", "blocked_by", "outranked_by", "against")
        return {"reason": "refused", "candidates": [{k: c[k] for k in keep if k in c} for c in mine]}
    readable = _readable(run_, stage)
    seen = Seen(run_.trace[:stage - 1])
    missing = set()
    for atom in rule.body:
        if is_test(atom):
            if _ready(atom, theta) and not _test(cs, atom, theta, seen):
                missing.add(instantiate(atom, theta))
        elif next(_match(atom, theta, readable), None) is None:
            missing.add(instantiate(atom, theta))
    if missing:
        return {"reason": "missing", "missing": [list(a) for a in sorted(missing)]}
    return {"reason": "no-joint-match"}
