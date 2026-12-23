"""A known rule set as a program for the model, and the model's run of it.

`stages_of` states section 3.1 for the solver and reads each predicate's
stage from its answer. `program` lists the set's ground instances
(ground.py) as a `Program` whose only unknowns are the facts. `decide` asks
the solver for the run on given facts and writes it in the shape of a
vector's `run` (contract, 4.6), so it can be compared member for member.
Limits are outside the part: the model has none, and never answers `limit`.
"""

import z3

import ground
import model
from model import truth


def completion(pairs):
    """The transitive completion of the declared pairs (2.1)."""
    out = set(pairs)
    while True:
        more = {(a, d) for a, b in out for c, d in out if b == c} - out
        if not more:
            return out
        out |= more


def stages_of(rs):
    """3.1: "Given predicates are stage 0. Derived predicates joined by
    conflicts, directly or through a chain of conflicts, form one class and
    share one stage. A class's stage is one more than the highest stage of
    every predicate its rules read in their bodies or through overturn
    conditions targeting them ... and 1 when they read none." One integer
    for each derived predicate; the solver finds them, and there is no
    answer when the set has a loop."""
    classes = rs.classes()
    reads = {k: set() for k in set(classes.values())}
    head_of = {}
    for rule_id, _, clause in rs.rules:
        head_of[rule_id] = clause.head[0]
        reads[classes[clause.head[0]]] |= rs.reads(clause)
    for _, targets, clause in rs.overturns:
        for t in targets:
            reads[classes[head_of[t]]] |= rs.reads(clause)
    s = z3.Solver()
    stage = {p: z3.Int(f"stage {p}") for p in rs.derived}
    of = lambda p: 0 if p in rs.given else stage[p]
    for p in rs.derived:
        read = sorted(reads[classes[p]])
        s.add(stage[p] >= 1)
        # One more than the highest: above each, and exactly above one of
        # them, or 1 when none is read.
        for q in read:
            s.add(stage[p] >= of(q) + 1)
        s.add(z3.Or([stage[p] == 1] + [stage[p] == of(q) + 1 for q in read]))
    if s.check() != z3.sat:
        raise ground.OutsidePart("the set has no stages")
    m = s.model()
    out = {p: m.eval(stage[p]).as_long() for p in rs.derived}
    s.add(z3.Or([stage[p] != out[p] for p in rs.derived] or [z3.BoolVal(False)]))
    if s.check() != z3.unsat:
        raise AssertionError("two answers for one set's stages")
    return out


class Known(model.Program):
    """A known rule set over a universe of constants. Each given atom its
    instances read is a solver constant: a fact or not. With `facts`, only
    the instances those facts leave (ground.instances)."""

    def __init__(self, rs, universe, tag="", facts=None):
        super().__init__()
        self.rs = rs
        self.pred_stage = stages_of(rs)
        top = max(self.pred_stage.values(), default=0)
        self.stages = list(range(1, top + 1))
        self.rules = [rule_id for rule_id, _, _ in rs.rules]
        self.fixed = {rule_id: kind == "fixed" for rule_id, kind, _ in rs.rules}
        self.gt = completion(rs.outranks)
        self.tag = tag
        raw = ground.instances(rs, universe, facts)
        self.derived = sorted({i.head for i in raw})
        self.stage = {d: self.pred_stage[d[0]] for d in self.derived}
        cells = set()
        for d in self.derived:
            for conflict, key, side in rs.cells(d):
                cell = (conflict, key)
                cells.add(cell)
                self.side[(d, cell)] = (side != "b", side == "b")
                self.functional[cell] = rs.conflict[conflict].functional
                self.cell_stage[cell] = self.stage[d]
        self.cells = sorted(cells)
        for i in raw:
            inst = model.Inst(self.body(i.ground))
            inst.rule = [(i.rule, True)]
            inst.head = [(i.head, True)]
            inst.stage = self.stage[i.head]
            inst.note = i
            self.fill(inst, i.ground)
            for name, g in i.overturns:
                over = model.Body(self.body(g))
                self.fill(over, g)
                inst.overturns.append((name, over))
            self.insts.append(inst)

    def outranks(self, higher, lower):
        return (higher, lower) in self.gt

    def body(self, g):
        return model.AND(*[model.compare(*t) for t in g.tests])

    def fill(self, body, g):
        for atom in g.reads:
            if atom[0] in self.rs.given:
                if atom not in self.fact:
                    self.fact[atom] = z3.Bool(self.tag + "fact " + " ".join(atom))
                body.given.append((atom, True))
            else:
                body.reads.append((atom, True))
        for conflict, key in g.keys:
            body.keys.append(((conflict, tuple(key)), True))


def decide(rs, facts, check_unique=True, whole=True):
    """The model's run of a set on its facts, as a vector writes a run, with
    whether the solver's answer was its only one. `whole` hands the solver
    every instance over the universe; otherwise only those the facts leave,
    which is quicker and must give the same run."""
    facts = {tuple(f) for f in facts}
    prog = Known(rs, ground.universe_of(rs, facts), facts=None if whole else facts)
    solver = z3.Solver()
    st = model.Stages(prog, solver)
    for atom, v in prog.fact.items():
        solver.add(v == z3.BoolVal(atom in facts))
    if solver.check() != z3.sat:
        raise AssertionError(f"{rs.id}: the definitions have no answer")
    m = solver.model()
    only = st.unique(m) if check_unique else None
    return written(prog, st, m), only


def written(prog, st, m):
    """4.5 and 4.6: the error of the first stage where fixed heads clash,
    or `{held, undecided, trace}`."""
    for s in prog.stages:
        if truth(m, st.clash[s]):
            rules = sorted(r for r, c in st.clash_rules[s].items() if truth(m, c))
            return {"error": {"code": "fixed-conflict", "stage": s, "rules": rules}}
    lists = lambda atoms: [list(a) for a in atoms]
    names = lambda by: sorted(r for r, c in by.items() if truth(m, c))
    records = {}
    for (d, cell), c in st.in_record.items():
        if truth(m, c):
            records.setdefault(cell, []).append(d)
    trace, held_all, records_all = [], [], []
    for s in prog.stages:
        cands = []
        for n, inst in enumerate(prog.insts):
            if inst.stage != s or not truth(m, st.cand[n]):
                continue
            i = inst.note
            c = {"rule": i.rule, "kind": i.kind, "head": list(i.head), "body": lists(i.ground.body)}
            if truth(m, st.is_fixed[n]):
                c["fate"] = "held"
            elif truth(m, st.overturned[n]):
                c["fate"], c["overturned_by"] = "overturned", names(st.overturned_by[n])
            elif truth(m, st.blocked[n]):
                c["fate"], c["blocked_by"] = "blocked", names(st.blocked_by[n])
            elif truth(m, st.dheld[i.head]):
                c["fate"] = "held"
            elif truth(m, st.outranked[i.head]):
                c["fate"], c["outranked_by"] = "outranked", names(st.outranked_by[i.head])
            else:
                c["fate"], c["against"] = "undecided", names(st.against[i.head])
            # 4.6: by rule and body, then by the binding's sorted pairs.
            cands.append(((i.rule, i.ground.body, sorted(i.binding.items())), c))
        cands.sort(key=lambda kc: kc[0])
        held = [d for d in prog.derived if prog.stage[d] == s and truth(m, st.held[d])]
        und = [{"conflict": cell[0], "key": list(cell[1]), "heads": lists(sorted(records[cell])),
                "rules": names(st.record_rules[cell])}
               for cell in prog.cells if prog.cell_stage[cell] == s and cell in records]
        trace.append({"stage": s, "predicates": sorted(p for p, n in prog.pred_stage.items() if n == s),
                      "candidates": [c for _, c in cands], "held": lists(held), "undecided": und})
        held_all += held
        records_all += und
    records_all.sort(key=lambda r: (r["conflict"], r["key"]))
    return {"held": lists(sorted(held_all)), "undecided": records_all, "trace": trace}
