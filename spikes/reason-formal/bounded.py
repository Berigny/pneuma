"""Any program up to a bound, for the solver to search.

An `Open` program is a `Program` (model.py) in which nothing is known: each
instance's rule, head and body, each rule's kind, each atom's stage, the
conflict keys and the outranking are solver constants. The solver may give
them any values that a real rule set's ground instances could have. Those
limits are stated in `Open.__init__`, each with the sentence of the contract
it comes from, and they are all the solver is told about what a rule set
is. A claim the solver cannot break is then proved for every rule set and
every set of facts whose ground instances fit the bound.

What "fit" means. Take a rule set the checker accepts and a set of facts.
Its ground program is: one given atom per fact some rule reads; one derived
atom per head of an instance, or atom a body reads; one instance per rule
and assignment of constants to its variables whose comparisons hold; for
each instance, one match per overturn condition targeting its rule and
assignment extending the instance's; one conflict key per conflict and key
that some atom takes or some built-in reads. The bound counts those.

`embed` goes the other way: it pins an `Open` program to the ground
instances of a known set and facts, so the runner can show that the limits
admit real rule sets and that the open program then runs as the known one.
"""

from collections import namedtuple

import z3

import model
from model import AND, OR, NOT

Bound = namedtuple("Bound", "given derived rules insts overturns cells stages")


def one_of(solver, conds):
    solver.add(z3.PbEq([(c, 1) for c in conds], 1))


class Level:
    """A stage that the solver chooses, from 1 to a bound: one condition
    per stage number, exactly one of them true. It compares with another
    level or with a number, so the model's `earlier` and `same` read it as
    they read a number."""

    def __init__(self, solver, name, top):
        self.at = {n: z3.Bool(f"{name} is {n}") for n in range(1, top + 1)}
        one_of(solver, list(self.at.values()))

    def __lt__(self, other):
        if isinstance(other, int):
            return OR(*[c for n, c in self.at.items() if n < other])
        return OR(*[AND(c, d) for n, c in self.at.items() for m, d in other.at.items() if n < m])

    def __eq__(self, other):
        if isinstance(other, int):
            return self.at.get(other, False)
        return AND(*[c == other.at[n] for n, c in self.at.items()])

    __hash__ = None


class Open(model.Program):
    def __init__(self, solver, bound, tag="", acyclic=True, ordered=True):
        super().__init__()
        self.bound, self.tag = bound, tag
        b, s = bound, solver
        B = lambda *name: z3.Bool(tag + " ".join(str(n) for n in name))
        self.givens = [f"g{n}" for n in range(b.given)]
        self.derived = [f"d{n}" for n in range(b.derived)]
        self.rules = [f"r{n}" for n in range(b.rules)]
        self.cells = [f"k{n}" for n in range(b.cells)]
        self.stages = list(range(1, b.stages + 1))

        # Any set of facts.
        self.fact = {g: B("fact", g) for g in self.givens}

        # 3.1: every derived predicate has a stage from 1 up, and an atom
        # has its predicate's.
        self.stage = {d: Level(s, f"{tag}stage {d}", b.stages) for d in self.derived}

        # 1.1: a rule's kind is `fixed` or `default`.
        self.fixed = {r: B("fixed", r) for r in self.rules}

        # 2.1: "Outranking is the declared pairs that name two rules, and
        # their transitive completion". 2.2, `outranking-cycle`: no rule
        # outranks itself there. `acyclic=False` leaves that lint out, for
        # the check that the claims need it.
        self.out = {(h, l): B("outranks", h, l) for h in self.rules for l in self.rules}
        for x in self.rules:
            for y in self.rules:
                for z in self.rules:
                    s.add(z3.Implies(z3.And(self.out[(x, y)], self.out[(y, z)]), self.out[(x, z)]))
        if acyclic:
            for r in self.rules:
                s.add(z3.Not(self.out[(r, r)]))

        # 4.2: a conflict is functional or a pair. A conflict key holds the
        # atoms of one conflict with one key: under a functional conflict
        # the atoms of its predicate, written here as side a; under a pair,
        # atoms of `a` and atoms of `b`, and no atom is both, since a pair's
        # `a` and `b` differ (1.5, `bad-key`). 3.1: predicates joined by a
        # conflict share one stage.
        for cell in self.cells:
            self.functional[cell] = B("functional", cell)
            self.cell_stage[cell] = Level(s, f"{tag}stage {cell}", b.stages)
            for d in self.derived:
                a, bb = B("side-a", d, cell), B("side-b", d, cell)
                self.side[(d, cell)] = (a, bb)
                s.add(z3.Not(z3.And(a, bb)))
                s.add(z3.Implies(self.functional[cell], z3.Not(bb)))
                s.add(z3.Implies(z3.Or(a, bb), self.stage[d] == self.cell_stage[cell]))

        # 4.2, step 1: an instance has one rule and one head, and reads
        # given atoms, derived atoms and undecided keys. 3.1: what a rule
        # reads, in its body or through an overturn condition targeting
        # it, is of an earlier stage than its head; a built-in reads every
        # predicate of its conflict (2.1).
        for n in range(b.insts):
            inst = model.Inst(B("present", n))
            inst.rule = [(r, B("rule", n, r)) for r in self.rules]
            inst.head = [(d, B("head", n, d)) for d in self.derived]
            one_of(s, [c for _, c in inst.rule])
            one_of(s, [c for _, c in inst.head])
            inst.stage = Level(s, f"{tag}stage of {n}", b.stages)
            for d, c in inst.head:
                s.add(z3.Implies(c, inst.stage == self.stage[d]))
            self.fill(s, inst, inst.stage, ("body", n))
            for k in range(b.overturns):
                over = model.Body(B("overturn", n, k))
                self.fill(s, over, inst.stage, ("overturn", n, k))
                inst.overturns.append((f"o{n}-{k}", over))
            self.insts.append(inst)

        if ordered:
            self.order(s)

    def order(self, s):
        """One program of each kind is enough. Instances, atoms, rules and
        conflict keys are numbered here, and a program numbered another way
        is the same program, so the solver is told to number them one way:
        atoms by stage, rules with the fixed ones first, conflict keys with
        the functional ones first, and instances with the present ones
        first and then by head. Every claim speaks of all atoms, rules and
        instances alike, so none depends on the numbering."""
        for a, b in zip(self.derived, self.derived[1:]):
            s.add(z3.Not(self.stage[b] < self.stage[a]))
        for a, b in zip(self.rules, self.rules[1:]):
            s.add(z3.Implies(self.fixed[b], self.fixed[a]))
        for a, b in zip(self.cells, self.cells[1:]):
            s.add(z3.Implies(self.functional[b], self.functional[a]))
        for a, b in zip(self.insts, self.insts[1:]):
            s.add(z3.Implies(b.present, a.present))
            for n, (d, c) in enumerate(b.head):
                s.add(z3.Implies(z3.And(b.present, c), z3.Or([ca for _, ca in a.head[:n + 1]])))

    def fill(self, s, body, stage, name):
        B = lambda *rest: z3.Bool(self.tag + " ".join(str(x) for x in name + rest))
        body.given = [(g, B("reads", g)) for g in self.givens]
        body.reads = [(d, B("reads", d)) for d in self.derived]
        body.keys = [(cell, B("reads undecided", cell)) for cell in self.cells]
        for d, c in body.reads:
            s.add(z3.Implies(c, self.stage[d] < stage))
        for cell, c in body.keys:
            s.add(z3.Implies(c, self.cell_stage[cell] < stage))

    def outranks(self, higher, lower):
        return self.out[(higher, lower)]

    def with_pair(self, solver, tag):
        """The same program with one more outranking pair, completed again
        (4.8, "Adding an outranking pair"). The pair's addition is one the
        checker accepts: no rule then outranks itself."""
        other = Open.__new__(Open)
        other.__dict__.update(self.__dict__)
        hi = {r: z3.Bool(f"{tag}pair higher {r}") for r in self.rules}
        lo = {r: z3.Bool(f"{tag}pair lower {r}") for r in self.rules}
        one_of(solver, list(hi.values()))
        one_of(solver, list(lo.values()))
        above = {r: z3.Or(hi[r], z3.Or([z3.And(self.out[(r, x)], hi[x]) for x in self.rules])) for r in self.rules}
        below = {r: z3.Or(lo[r], z3.Or([z3.And(lo[x], self.out[(x, r)]) for x in self.rules])) for r in self.rules}
        other.out = {}
        for h in self.rules:
            for l in self.rules:
                v = z3.Bool(f"{tag}outranks {h} {l}")
                solver.add(v == z3.Or(self.out[(h, l)], z3.And(above[h], below[l])))
                other.out[(h, l)] = v
        for r in self.rules:
            solver.add(z3.Not(other.out[(r, r)]))
        other.pair = (hi, lo)
        return other


def shape(known, facts):
    """The ground instances of a known set that its facts leave: an
    instance or a match that reads a given atom which is no fact, or whose
    comparison fails, can never match, and is left out. Returns the atoms,
    rules, conflict keys and instances, or None when nothing is left."""
    alive = lambda body: body.present is True and all(g in facts for g, _ in body.given)
    insts = [i for i in known.insts if alive(i)]
    atoms, cells = [], []

    def note(body):
        for d, _ in body.reads:
            if d not in atoms:
                atoms.append(d)
        for cell, _ in body.keys:
            if cell not in cells:
                cells.append(cell)

    kept = []
    for i in insts:
        overs = [body for _, body in i.overturns if alive(body)]
        kept.append((i, overs))
        if i.head[0][0] not in atoms:
            atoms.append(i.head[0][0])
        note(i)
        for body in overs:
            note(body)
    for d in atoms:
        for cell in known.cells:
            if (d, cell) in known.side and cell not in cells:
                cells.append(cell)
    # Numbered as `Open.order` numbers them.
    stage = lambda d: known.stage.get(d, known.pred_stage[d[0]])
    atoms.sort(key=lambda d: (stage(d), d))
    rules = sorted({i.rule[0][0] for i, _ in kept}, key=lambda r: (not known.fixed[r], r))
    cells.sort(key=lambda c: (not known.rs.conflict[c[0]].functional, c))
    kept.sort(key=lambda io: atoms.index(io[0].head[0][0]))
    return atoms, rules, cells, kept


def fits(known, parts, bound):
    atoms, rules, cells, kept = parts
    return (len(atoms) <= bound.derived and len(rules) <= bound.rules and len(cells) <= bound.cells
            and len(kept) <= bound.insts and all(len(overs) <= bound.overturns for _, overs in kept)
            and len(known.stages) <= bound.stages)


def embed(solver, open_, known, parts):
    """Pin an open program to a known set's ground instances. Returns the
    open program's name for each of the known set's atoms and conflict
    keys."""
    atoms, rules, cells, kept = parts
    A = dict(zip(atoms, open_.derived))
    R = dict(zip(rules, open_.rules))
    K = dict(zip(cells, open_.cells))
    pin = lambda cond, value: solver.add(cond if value else z3.Not(cond))
    for d, name in A.items():
        solver.add(open_.stage[name] == known.stage.get(d, known.pred_stage[d[0]]))
    for r in open_.rules:
        real = [x for x, name in R.items() if name == r]
        pin(open_.fixed[r], bool(real) and known.fixed[real[0]])
    for h in open_.rules:
        for l in open_.rules:
            rh = [x for x, name in R.items() if name == h]
            rl = [x for x, name in R.items() if name == l]
            pin(open_.out[(h, l)], bool(rh and rl) and known.outranks(rh[0], rl[0]))
    for cell in open_.cells:
        real = [x for x, name in K.items() if name == cell]
        if real:
            pin(open_.functional[cell], known.functional.get(real[0], known.rs.conflict[real[0][0]].functional))
        for d in open_.derived:
            rd = [x for x, name in A.items() if name == d]
            a, b = open_.side[(d, cell)]
            on = known.side.get((rd[0], real[0]), (False, False)) if rd and real else (False, False)
            pin(a, on[0])
            pin(b, on[1])
    for g in open_.givens:
        pin(open_.fact[g], False)

    def pin_body(body, real):
        pin(body.present, real is not None)
        reads = {A[d] for d, _ in real.reads} if real else set()
        keys = {K[c] for c, _ in real.keys} if real else set()
        for g, c in body.given:
            pin(c, False)
        for d, c in body.reads:
            pin(c, d in reads)
        for cell, c in body.keys:
            pin(c, cell in keys)

    for n, inst in enumerate(open_.insts):
        real, overs = kept[n] if n < len(kept) else (None, [])
        pin_body(inst, real)
        if real is not None:
            for r, c in inst.rule:
                pin(c, r == R[real.rule[0][0]])
            for d, c in inst.head:
                pin(c, d == A[real.head[0][0]])
        for k, (_, body) in enumerate(inst.overturns):
            pin_body(body, overs[k] if k < len(overs) else None)
    return A, K
