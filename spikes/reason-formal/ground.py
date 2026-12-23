"""A rule set of the part, read from its TOML text, and its ground instances.

Plain Python, standard library only, no solver. It reads the text of a rule
set (docs/contracts/reason.md, section 1) and lists, for a stated universe of
constants, every instance of every rule and every match of every overturn
condition, by trying each assignment of constants to variables. It does not
join, index or order anything, and it decides nothing: which instances are
candidates, and what becomes of them, is the solver's (model.py).

The part is `pneuma-reason/0` without requests for a check: given facts,
fixed and default rules, comparisons, the `undecided` built-in, overturn
conditions, conflicts and outranking. A set that names another engine is
outside the part.
"""

import itertools
import tomllib

ENGINE = "pneuma-reason/0"
UNDECIDED = "undecided:"
COMPARISONS = ("at-least", "below")
GIVEN = ("checked", "inferred")


class OutsidePart(Exception):
    """The set, or what is asked of it, is not in the part modelled."""


def is_var(arg):
    return arg.startswith("?")


class Conflict:
    def __init__(self, entry):
        self.id = entry["id"]
        self.functional = "predicate" in entry
        if self.functional:
            self.a = self.b = entry["predicate"]
            self.key_a = self.key_b = tuple(entry["key"])
        else:
            self.a, self.b = entry["a"], entry["b"]
            self.key_a, self.key_b = tuple(entry["key_a"]), tuple(entry["key_b"])

    def predicates(self):
        return (self.a,) if self.functional else (self.a, self.b)

    def sides(self, atom):
        """The (side, key) pairs an atom takes under this conflict: side
        "f" under a functional conflict, "a" or "b" under a pair."""
        out = []
        if self.functional:
            if atom[0] == self.a:
                out.append(("f", tuple(atom[1 + p] for p in self.key_a)))
        else:
            if atom[0] == self.a:
                out.append(("a", tuple(atom[1 + p] for p in self.key_a)))
            if atom[0] == self.b:
                out.append(("b", tuple(atom[1 + p] for p in self.key_b)))
        return out


class Clause:
    """A rule or an overturn condition: its body, split by what each atom
    is, and the kind of each variable."""

    def __init__(self, rs, body, head=None):
        self.head = head
        self.body = [tuple(a) for a in body]
        self.kind_of = {}
        atoms = list(self.body) + ([head] if head is not None else [])
        for atom in atoms:
            for arg, kind in zip(atom[1:], rs.arg_kinds(atom)):
                if is_var(arg) and kind is not None:
                    self.kind_of.setdefault(arg, kind)
        self.variables = sorted({a for atom in atoms for a in atom[1:] if is_var(a)})
        for v in self.variables:
            if v not in self.kind_of:
                raise OutsidePart(f"the variable {v} has no kind")


class RuleSet:
    def __init__(self, text):
        data = tomllib.loads(text)
        if data.get("engine") != ENGINE:
            raise OutsidePart(f"engine {data.get('engine')!r}")
        self.id = data["id"]
        self.enums = {name: list(values) for name, values in data.get("enums", {}).items()}
        self.params = {}
        for name, value in data.get("params", {}).items():
            # Rules read integer and decimal parameters only (1.3).
            if isinstance(value, bool):
                continue
            if isinstance(value, int):
                self.params[name] = str(value)
            elif isinstance(value, str):
                self.params[name] = value
        self.kinds, self.given = {}, set()
        for p in data.get("predicate", []):
            self.kinds[p["name"]] = tuple(p["args"])
            if p["origin"] in GIVEN:
                self.given.add(p["name"])
            elif p["origin"] != "derived":
                raise OutsidePart(f"origin {p['origin']!r}")
        self.derived = sorted(set(self.kinds) - self.given)
        self.conflicts = [Conflict(c) for c in data.get("conflict", [])]
        self.conflict = {c.id: c for c in self.conflicts}
        self.rules = []
        for r in data.get("rule", []):
            clause = Clause(self, r["body"], tuple(r["head"]))
            self.rules.append((r["id"], r["kind"], clause))
        self.overturns = []
        for o in data.get("overturn", []):
            self.overturns.append((o["id"], tuple(o["targets"]), Clause(self, o["body"])))
        self.outranks = {(p["higher"], p["lower"]) for p in data.get("outranks", [])}
        self.limits = dict(data.get("limits", {}))

    def arg_kinds(self, atom):
        """The kind at each argument of an atom; None where a comparison
        names its parameter."""
        name = atom[0]
        if name in COMPARISONS:
            return ("count", None)
        if name.startswith(UNDECIDED):
            c = self.conflict[name[len(UNDECIDED):]]
            return tuple(self.kinds[c.a][p] for p in c.key_a)
        return self.kinds[name]

    def reads(self, clause):
        """The predicates a body reads: its predicate atoms', and every
        predicate of a conflict whose built-in it holds (2.1)."""
        out = set()
        for atom in clause.body:
            if atom[0] in COMPARISONS:
                continue
            if atom[0].startswith(UNDECIDED):
                out.update(self.conflict[atom[0][len(UNDECIDED):]].predicates())
            else:
                out.add(atom[0])
        return out

    def classes(self):
        """Derived predicates joined by conflicts, directly or through a
        chain of conflicts (3.1): each predicate's class, as a sorted tuple."""
        group = {p: {p} for p in self.derived}
        for c in self.conflicts:
            joined = set()
            for p in c.predicates():
                joined |= group[p]
            for p in joined:
                group[p] = joined
        return {p: tuple(sorted(g)) for p, g in group.items()}

    def cells(self, atom):
        """Each (conflict id, key, side) a ground atom takes."""
        return [(c.id, key, side) for c in self.conflicts for side, key in c.sides(atom)]


def universe_of(rs, facts):
    """The constants a run on these facts can bind a variable to, by kind:
    those the facts hold and those the set's text names, each at positions
    of that kind. A variable is bound by a predicate or built-in atom of its
    body, whose arguments come from facts and from rule text."""
    found = {}

    def note(atom):
        for arg, kind in zip(atom[1:], rs.arg_kinds(atom)):
            if kind is not None and not is_var(arg):
                found.setdefault(kind, set()).add(arg)

    for fact in facts:
        note(fact)
    for _, _, clause in rs.rules:
        note(clause.head)
        for atom in clause.body:
            note(atom)
    for _, _, clause in rs.overturns:
        for atom in clause.body:
            note(atom)
    return {kind: sorted(values) for kind, values in found.items()}


def instantiate(atom, binding):
    return tuple(binding.get(a, a) for a in atom)


class Ground:
    """One clause under one assignment: what it reads, what it tests."""

    __slots__ = ("reads", "keys", "tests", "body")

    def __init__(self, rs, clause, binding):
        self.reads, self.keys, self.tests = [], [], []
        self.body = sorted(instantiate(a, binding) for a in clause.body)
        for atom in self.body:
            if atom[0] in COMPARISONS:
                self.tests.append((atom[0], atom[1], rs.params[atom[2]]))
            elif atom[0].startswith(UNDECIDED):
                self.keys.append((atom[0][len(UNDECIDED):], atom[1:]))
            else:
                self.reads.append(atom)


class Instance:
    __slots__ = ("rule", "kind", "head", "binding", "ground", "overturns")


def assignments(variables, kind_of, universe):
    pools = [universe.get(kind_of[v], ()) for v in variables]
    for values in itertools.product(*pools):
        yield dict(zip(variables, values))


def instances(rs, universe, facts=None):
    """Every instance of every rule over the universe: one per assignment
    of constants to the rule's variables (4.2, step 1), each with the
    matches of every overturn condition that targets its rule, one per
    assignment that extends the instance's (step 3).

    With `facts`, the instances and matches that those facts rule out are
    left out: one that reads a given atom which is no fact can never match.
    Nothing else is decided here."""
    dead = (lambda g: False) if facts is None else (
        lambda g: any(a[0] in rs.given and a not in facts for a in g.reads))
    out = []
    for rule_id, kind, clause in rs.rules:
        targeting = [(oid, oc) for oid, targets, oc in rs.overturns if rule_id in targets]
        for binding in assignments(clause.variables, clause.kind_of, universe):
            inst = Instance()
            inst.rule, inst.kind, inst.binding = rule_id, kind, binding
            inst.head = instantiate(clause.head, binding)
            inst.ground = Ground(rs, clause, binding)
            if dead(inst.ground):
                continue
            inst.overturns = []
            for oid, oc in targeting:
                # A variable of the condition with the same name as one of
                # the rule's takes the instance's value; the others range.
                shared = {v: binding[v] for v in oc.variables if v in binding}
                free = [v for v in oc.variables if v not in binding]
                for rest in assignments(free, oc.kind_of, universe):
                    g = Ground(rs, oc, {**shared, **rest})
                    if not dead(g):
                        inst.overturns.append((oid, g))
            out.append(inst)
    return out
