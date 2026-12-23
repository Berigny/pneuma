"""The rule engine's stages for the part, stated as definitions for the solver.

Written from the text of docs/contracts/reason.md, sections 3 and 4.2 to
4.4, and from nothing else: not from the Python reference and not from the
crate. Each definition below quotes the sentence it states.

A `Program` is a set of ground instances: which rule and head each has,
what it reads, which atoms conflict, which rules outrank which. Its entries
are conditions. A condition is a Python `True` or `False`, where the program
is a known rule set (concrete.py), or a solver term, where the program is
any program up to a bound (bounded.py). `Stages` turns a program into
definitions, one solver constant for each thing the contract names, and the
same definitions serve both.

Nothing here orders, joins or iterates stage by stage. A stage's
definitions read only what an earlier stage defined, so the solver has one
answer, and `unique` asks it for a second to show there is none.
"""

import z3


def AND(*parts):
    """A conjunction, with the known conditions folded away."""
    terms = []
    for p in parts:
        if p is False:
            return False
        if p is not True:
            terms.append(p)
    if not terms:
        return True
    return terms[0] if len(terms) == 1 else z3.And(*terms)


def OR(*parts):
    terms = []
    for p in parts:
        if p is True:
            return True
        if p is not False:
            terms.append(p)
    if not terms:
        return False
    return terms[0] if len(terms) == 1 else z3.Or(*terms)


def NOT(p):
    if p is True:
        return False
    if p is False:
        return True
    return z3.Not(p)


def IMP(p, q):
    return OR(NOT(p), q)


def ALL(parts):
    return AND(*list(parts))


def ANY(parts):
    return OR(*list(parts))


def earlier(a, b):
    """Stage `a` is earlier than stage `b`: known when both are numbers,
    else a solver term."""
    return a < b


def same(a, b):
    return a == b


def compare(op, value, param):
    """A comparison over exact integers of any size (1.4): the solver's own
    integers, read from decimal strings. No float is involved."""
    left, right = z3.IntVal(value), z3.IntVal(param)
    return z3.is_true(z3.simplify(left >= right if op == "at-least" else left < right))


class Body:
    """What one instance, or one match of an overturn condition, reads.
    Each entry is (what, condition that the body holds it)."""

    def __init__(self, present=True):
        self.present = present  # the comparisons hold, and the body exists
        self.given = []  # (given atom, condition)
        self.reads = []  # (derived atom, condition)
        self.keys = []  # (conflict key, condition): the `undecided` built-in


class Inst(Body):
    def __init__(self, present=True):
        super().__init__(present)
        self.rule = []  # (rule, condition): its rule
        self.head = []  # (derived atom, condition): its head
        self.stage = 0  # its head's stage
        self.overturns = []  # (overturn condition id, Body)
        self.note = None  # whatever the builder wants to keep with it


class Program:
    def __init__(self):
        self.fact = {}  # given atom -> condition that it is a fact
        self.derived = []  # the derived atoms
        self.stage = {}  # derived atom -> its stage
        self.rules = []  # rule ids
        self.fixed = {}  # rule -> condition that it is a fixed rule
        self.insts = []
        self.cells = []  # conflict keys: one per conflict and key
        self.cell_stage = {}  # conflict key -> the stage of its atoms
        self.functional = {}  # conflict key -> condition: functional, else a pair
        self.side = {}  # (derived atom, conflict key) -> (on side a, on side b)
        self.stages = []  # the stage numbers, in order

    def outranks(self, higher, lower):
        """The condition that `higher` outranks `lower`, in the transitive
        completion of the declared pairs (2.1)."""
        raise NotImplementedError

    def members(self, cell):
        return [d for d in self.derived if (d, cell) in self.side]

    def conflict_in(self, d, e, cell):
        """4.2: "Two ground atoms conflict under a functional conflict when
        both are its predicate, they differ, and their keys are equal;
        under a pair, when one is `a` and the other `b` and their keys are
        equal." A conflict key holds the atoms of one conflict with one
        key; under a functional conflict every member is on side a."""
        if d == e or (d, cell) not in self.side or (e, cell) not in self.side:
            return False
        da, db = self.side[(d, cell)]
        ea, eb = self.side[(e, cell)]
        f = self.functional[cell]
        return OR(AND(f, da, ea), AND(NOT(f), OR(AND(da, eb), AND(db, ea))))


class Stages:
    """The definitions of one run of a program."""

    def __init__(self, prog, solver, tag=""):
        self.p, self.s, self.tag = prog, solver, tag
        self.defined = []  # every solver constant given a definition
        p = prog

        # Conclusions that later stages read are named before they are
        # defined, since an instance's body is stated first.
        self.held = {d: self.const("held", d) for d in p.derived}
        self.record = {c: self.const("record", c) for c in p.cells}

        # The atoms each conflict key holds, and each atom's rivals.
        self.rivals = {d: {} for d in p.derived}  # d -> e -> [(cell, condition)]
        for cell in p.cells:
            members = p.members(cell)
            for d in members:
                for e in members:
                    cond = p.conflict_in(d, e, cell)
                    if cond is not False:
                        self.rivals[d].setdefault(e, []).append((cell, cond))
        self.conf = {d: {e: ANY(c for _, c in cells) for e, cells in rv.items()}
                     for d, rv in self.rivals.items()}

        # 4.2, step 1. "Every instance of every rule whose head is stage s:
        # one per distinct binding under which each predicate atom of its
        # body matches a fact or a conclusion of an earlier stage, each
        # built-in matches an earlier undecided key, each comparison holds".
        self.cand, self.is_fixed = [], []
        for n, i in enumerate(p.insts):
            self.cand.append(self.define(("candidate", n), self.matches(i, i.stage)))
            self.is_fixed.append(ANY(AND(c, p.fixed[r]) for r, c in i.rule))
        self.fcand = [AND(c, f) for c, f in zip(self.cand, self.is_fixed)]
        self.dcand = [AND(c, NOT(f)) for c, f in zip(self.cand, self.is_fixed)]

        # Step 2. "Every fixed candidate's head is held."
        heads = {d: [] for d in p.derived}  # d -> [(instance, condition)]
        for n, i in enumerate(p.insts):
            for d, c in i.head:
                heads[d].append((n, c))
        self.heads = heads
        self.fheld = {d: self.define(("fixed-held", d), ANY(AND(self.fcand[n], c) for n, c in heads[d]))
                      for d in p.derived}

        # "Two fixed heads that conflict are the error `fixed-conflict`."
        # The error names its stage and every fixed rule of the clash (4.5).
        self.clash = {s: False for s in p.stages}
        self.clash_rules = {s: {} for s in p.stages}
        for d in p.derived:
            for e, cond in self.conf[d].items():
                both = AND(self.fheld[d], self.fheld[e], cond)
                if both is False:
                    continue
                for s in p.stages:
                    here = AND(both, same(p.stage[d], s))
                    if here is False:
                        continue
                    self.clash[s] = OR(self.clash[s], here)
                    for n, c in heads[d]:
                        for r, rc in p.insts[n].rule:
                            mine = AND(here, self.fcand[n], c, rc)
                            if mine is not False:
                                self.clash_rules[s][r] = OR(self.clash_rules[s].get(r, False), mine)
        self.clash = {s: self.define(("clash", s), c) for s, c in self.clash.items()}
        self.no_clash = NOT(ANY(self.clash.values()))

        # Step 3. "A default candidate is overturned when an overturn
        # condition targeting its rule matches under some binding that
        # extends the candidate's".
        self.overturned_by, self.overturned = [], []
        for n, i in enumerate(p.insts):
            by = {}
            for name, body in i.overturns:
                hit = AND(self.dcand[n], self.matches(body, i.stage))
                if hit is not False:
                    by[name] = OR(by.get(name, False), hit)
            self.overturned_by.append(by)
            self.overturned.append(self.define(("overturned", n), ANY(by.values())))

        # Step 4. "A default candidate that is not overturned is blocked
        # when a held fixed head conflicts with its head."
        self.blocked_by, self.blocked = [], []
        for n, i in enumerate(p.insts):
            open_ = AND(self.dcand[n], NOT(self.overturned[n]))
            by = {}
            if open_ is not False:
                for d, c in i.head:
                    for e, cond in self.conf[d].items():
                        for m, mc in heads[e]:
                            for r, rc in p.insts[m].rule:
                                hit = AND(open_, c, cond, self.fcand[m], mc, rc)
                                if hit is not False:
                                    by[r] = OR(by.get(r, False), hit)
            self.blocked_by.append(by)
            self.blocked.append(self.define(("blocked", n), ANY(by.values())))

        # Step 5. "Surviving default candidates are grouped by head: a
        # head's team is the rules of its surviving candidates."
        self.surv = [self.define(("surviving", n), AND(self.dcand[n], NOT(self.overturned[n]), NOT(self.blocked[n])))
                     for n in range(len(p.insts))]
        self.team = {}
        for d in p.derived:
            team = {}
            for n, c in heads[d]:
                for r, rc in p.insts[n].rule:
                    mine = AND(self.surv[n], c, rc)
                    if mine is not False:
                        team[r] = OR(team.get(r, False), mine)
            self.team[d] = {r: self.define(("team", d, r), c) for r, c in team.items()}
        self.shead = {d: self.define(("surviving-head", d), ANY(self.team[d].values())) for d in p.derived}

        # 4.3. "A surviving head is held when, for every surviving
        # candidate that conflicts with it, some rule of its team outranks
        # the rival's rule".
        self._beats, self._dom = {}, {}
        self.dheld = {}
        for d in p.derived:
            wins = ALL(IMP(cond, ALL(IMP(on, self.beats(d, s)) for s, on in self.team[e].items()))
                       for e, cond in self.conf[d].items())
            self.dheld[d] = self.define(("default-held", d), AND(self.shead[d], wins))

        # "A head that is not held is outranked when some rival head's team
        # dominates its team: every rule of its team is outranked by some
        # rule of the rival's. Its candidates name, as `outranked_by`, the
        # rules of each dominating team that outrank one of its own."
        self.outranked, self.outranked_by = {}, {}
        for d in p.derived:
            lost = AND(self.shead[d], NOT(self.dheld[d]))
            by, any_ = {}, False
            if lost is not False:
                for e, cond in self.conf[d].items():
                    over = AND(lost, self.shead[e], cond, self.dominates(e, d))
                    if over is False:
                        continue
                    any_ = OR(any_, over)
                    for s, on in self.team[e].items():
                        hit = AND(over, on, ANY(AND(mine, p.outranks(s, r)) for r, mine in self.team[d].items()))
                        if hit is not False:
                            by[s] = OR(by.get(s, False), hit)
            self.outranked[d] = self.define(("outranked", d), any_)
            self.outranked_by[d] = by

        # "A head neither held nor outranked is undecided. Its candidates
        # name, as `against`, the rules of the rivals whose heads its team
        # does not dominate."
        self.undecided, self.against = {}, {}
        for d in p.derived:
            self.undecided[d] = self.define(
                ("undecided", d), AND(self.shead[d], NOT(self.dheld[d]), NOT(self.outranked[d])))
            by = {}
            if self.undecided[d] is not False:
                for e, cond in self.conf[d].items():
                    open_ = AND(self.undecided[d], self.shead[e], cond, NOT(self.dominates(d, e)))
                    for s, on in self.team[e].items():
                        hit = AND(open_, on)
                        if hit is not False:
                            by[s] = OR(by.get(s, False), hit)
            self.against[d] = by

        # 4.4. "For each conflict and key, the undecided heads with a rival
        # under that conflict that their team does not dominate form one
        # record: {conflict, key, heads, rules}, where `heads` are those
        # heads and `rules` their teams and the teams of those rivals".
        self.in_record = {}
        self.record_rules = {c: {} for c in p.cells}
        for d in p.derived:
            for e, cells in self.rivals[d].items():
                for cell, cond in cells:
                    open_ = AND(self.undecided[d], self.shead[e], cond, NOT(self.dominates(d, e)))
                    if open_ is False:
                        continue
                    self.in_record[(d, cell)] = OR(self.in_record.get((d, cell), False), open_)
                    rules = self.record_rules[cell]
                    for r, on in self.team[d].items():
                        rules[r] = OR(rules.get(r, False), AND(open_, on))
                    for s, on in self.team[e].items():
                        rules[s] = OR(rules.get(s, False), AND(open_, on))
        self.in_record = {k: self.define(("in-record",) + k, c) for k, c in self.in_record.items()}
        for cell in p.cells:
            self.settle(self.record[cell], ANY(c for (d, k), c in self.in_record.items() if k == cell))

        # What a later stage may read: a fixed candidate's head, and a
        # surviving head that is held.
        for d in p.derived:
            self.settle(self.held[d], OR(self.fheld[d], self.dheld[d]))

    # -- pieces ---------------------------------------------------------

    def const(self, *name):
        return z3.Bool(self.tag + " ".join(str(n) for n in name))

    def define(self, name, cond):
        """A named solver constant equal to a condition; a known condition
        stays known."""
        if cond is True or cond is False:
            return cond
        v = self.const(*name)
        self.settle(v, cond)
        return v

    def settle(self, v, cond):
        self.s.add(v == (z3.BoolVal(cond) if isinstance(cond, bool) else cond))
        self.defined.append(v)

    def matches(self, body, stage):
        """A body matches at a stage: each given atom is a fact, each
        derived atom a conclusion of an earlier stage, each built-in a key
        that an earlier stage left undecided."""
        p = self.p
        parts = [body.present]
        for g, c in body.given:
            parts.append(IMP(c, p.fact.get(g, False)))
        for d, c in body.reads:
            parts.append(IMP(c, AND(self.held.get(d, False), earlier(p.stage[d], stage)) if d in self.held else False))
        for cell, c in body.keys:
            parts.append(IMP(c, AND(self.record[cell], earlier(p.cell_stage[cell], stage))
                             if cell in self.record else False))
        return AND(*parts)

    def beats(self, d, s):
        """Some rule of d's team outranks the rule s."""
        if (d, s) not in self._beats:
            cond = ANY(AND(on, self.p.outranks(r, s)) for r, on in self.team[d].items())
            self._beats[(d, s)] = self.define(("beats", d, s), cond)
        return self._beats[(d, s)]

    def dominates(self, d, e):
        """d's team dominates e's: every rule of e's team is outranked by
        some rule of d's."""
        if (d, e) not in self._dom:
            cond = ALL(IMP(on, self.beats(d, s)) for s, on in self.team[e].items())
            self._dom[(d, e)] = self.define(("dominates", d, e), cond)
        return self._dom[(d, e)]

    def unique(self, model):
        """Whether the definitions have no second answer: the solver is
        asked for one that differs from `model` somewhere."""
        if not self.defined:
            return True
        self.s.push()
        self.s.add(z3.Or(*[v != model.eval(v, model_completion=True) for v in self.defined]))
        answer = self.s.check()
        self.s.pop()
        return answer == z3.unsat


def truth(model, cond):
    """A condition's value in a solver's answer."""
    if cond is True or cond is False:
        return cond
    return z3.is_true(model.eval(cond, model_completion=True))
