"""An open program the solver found, written out as a rule set in TOML.

What the solver finds is a ground program: numbered atoms, instances and
conflict keys. To be worth anything it must be a rule set that the
reference's checker accepts and that runs the same there. `writable` asks the
solver to keep to programs that can be written down simply; `write` writes
one; `shows` reads the runs of a saved one and says whether they show what
it was saved as showing.

How a program is written. Each instance is a rule of its own, with no
variables. A given atom `gN` is a predicate of no arguments. A derived atom
under no conflict is a predicate `dN` of no arguments. A functional conflict
key `kN` is a predicate `kN` of one argument under a conflict `cN` keyed on
no position, so that its atoms `kN(mI)` all conflict; a pair is the
predicates `kNa` and `kNb` under `cN`. Every conflict is written
`may_be_undecided`, since the checker's `unranked-conflict` is no part of a
run.
"""

import z3

import ground
from model import truth


def writable(solver, prog):
    """Keep the solver to programs `write` can write: one instance to a
    rule, an atom under one conflict key at most, nothing read that no
    present instance concludes, and overturn conditions on default rules
    only, each reading something (2.2, `unknown-predicate` and
    `overturn-on-fixed`)."""
    insts = prog.insts
    for r in prog.rules:
        solver.add(z3.PbLe([(z3.And(i.present, c), 1) for i in insts for x, c in i.rule if x == r], 1))
    for d in prog.derived:
        solver.add(z3.PbLe([(z3.Or(*prog.side[(d, cell)]), 1) for cell in prog.cells], 1))
    concluded = {d: z3.Or([z3.And(i.present, c) for i in insts for x, c in i.head if x == d]) for d in prog.derived}
    for i in insts:
        for body, on in [(i, i.present)] + [(b, z3.And(i.present, b.present)) for _, b in i.overturns]:
            for d, c in body.reads:
                solver.add(z3.Implies(z3.And(on, c), concluded[d]))
            for cell, c in body.keys:
                member = z3.Or([z3.And(z3.Or(*prog.side[(d, cell)]), concluded[d]) for d in prog.derived])
                solver.add(z3.Implies(z3.And(on, c), member))
        default = z3.Not(z3.Or([z3.And(c, prog.fixed[r]) for r, c in i.rule]))
        for _, b in i.overturns:
            reads = [c for _, c in b.given + b.reads + b.keys]
            solver.add(z3.Implies(b.present, z3.And(i.present, default, z3.Or(reads))))


def live_pair(solver, prog, other):
    """The added pair names two rules that have an instance, so that both
    are written (2.2, `unknown-rule`)."""
    for side in other.pair:
        for r, chosen in side.items():
            live = z3.Or([z3.And(i.present, c) for i in prog.insts for x, c in i.rule if x == r])
            solver.add(z3.Implies(chosen, live))


def weights(prog):
    """What a smaller program has fewer of."""
    out = list(prog.fact.values()) + list(prog.out.values())
    for i in prog.insts:
        for body in [i] + [b for _, b in i.overturns]:
            out += [c for _, c in body.given + body.reads + body.keys]
        out += [b.present for _, b in i.overturns]
    for sides in prog.side.values():
        out += list(sides)
    return out


def q(value):
    if isinstance(value, (list, tuple)):
        return "[" + ", ".join(q(v) for v in value) + "]"
    if isinstance(value, bool):
        return "true" if value else "false"
    return '"' + value + '"'


def table(pairs):
    return "{ " + ", ".join(f"{k} = {q(v)}" for k, v in pairs) + " }"


def write(prog, m, name, other=None):
    """The program of a solver's answer as TOML lines, with its facts; with
    `other`, the same set again with the added pair."""
    on = lambda cond: truth(m, cond)
    number = lambda x: x[1:]
    atom, preds, conflicts = {}, {}, []
    for cell in prog.cells:
        members = [(d, on(prog.side[(d, cell)][0])) for d in prog.derived if on(z3.Or(*prog.side[(d, cell)]))]
        if not members:
            continue
        if on(prog.functional[cell]):
            preds[cell] = ["enum:mark"]
            conflicts.append([("id", "c" + number(cell)), ("predicate", cell), ("key", []), ("may_be_undecided", True)])
            for d, _ in members:
                atom[d] = [cell, "m" + number(d)]
        else:
            preds[cell + "a"] = preds[cell + "b"] = ["enum:mark"]
            conflicts.append([("id", "c" + number(cell)), ("a", cell + "a"), ("b", cell + "b"), ("key_a", []),
                              ("key_b", []), ("may_be_undecided", True)])
            for d, side_a in members:
                atom[d] = [cell + ("a" if side_a else "b"), "m" + number(d)]
    present = [i for i in prog.insts if on(i.present)]
    rule_of = lambda i: next(r for r, c in i.rule if on(c))
    head_of = lambda i: next(d for d, c in i.head if on(c))

    def body_of(body):
        out = [[g] for g, c in body.given if on(c)]
        for d, c in body.reads:
            if on(c):
                out.append(atom.setdefault(d, [d]))
        out += [["undecided:c" + number(cell)] for cell, c in body.keys if on(c)]
        return out

    rules, overturns, givens = [], [], set()
    for i in present:
        head = atom.setdefault(head_of(i), [head_of(i)])
        r = rule_of(i)
        rules.append([("id", r), ("kind", "fixed" if on(prog.fixed[r]) else "default"), ("head", head),
                      ("body", body_of(i))])
        givens |= {g for g, c in i.given if on(c)}
        for oid, b in i.overturns:
            if on(b.present):
                overturns.append([("id", oid), ("targets", [r]), ("body", body_of(b))])
                givens |= {g for g, c in b.given if on(c)}
    for a in atom.values():
        preds.setdefault(a[0], ["enum:mark"] if len(a) > 1 else [])
    live = [rule_of(i) for i in present]
    marks = sorted({a[1] for a in atom.values() if len(a) > 1})

    def lines(p, tag):
        out = [f'id = "pneuma-rules-found-{tag}/0"', 'engine = "pneuma-reason/0"']
        if marks:
            out.append("enums = " + table([("mark", marks)]))
        out.append("limits = " + "{ max_facts = 1000, max_candidates = 1000, max_held = 1000 }")
        out.append("predicate = [")
        out += ["  " + table([("name", g), ("args", []), ("origin", "checked")]) + "," for g in sorted(givens)]
        out += ["  " + table([("name", n), ("args", args), ("origin", "derived")]) + ","
                for n, args in sorted(preds.items())]
        out.append("]")
        pairs = [[("higher", h), ("lower", l)] for h in live for l in live if on(p.out[(h, l)])]
        for key, entries in (("rule", rules), ("overturn", overturns), ("conflict", conflicts), ("outranks", pairs)):
            if entries:
                out.append(f"{key} = [")
                out += ["  " + table(e) + "," for e in entries]
                out.append("]")
        return out

    texts = [lines(prog, "a")]
    if other is not None:
        texts.append(lines(other, "b"))
    facts = [[g] for g in sorted(givens) if on(prog.fact[g])]
    return {"name": name, "instances": len(present), "rules": texts, "facts": facts}


def shows(entry, runs):
    """Whether the reference's runs of a saved set show what its name
    says."""
    name = entry["name"]
    if any("error" in r for r in runs):
        return False
    first = runs[0]
    if name == "the-place-set-leaves-a-key-undecided":
        return bool(first["undecided"])
    if name == "a-new-pair-turns-a-held-atom-undecided":
        undecided = [h for r in runs[1]["undecided"] for h in r["heads"]]
        return any(a in undecided for a in first["held"])
    if name == "a-new-pair-turns-a-held-atom-undecided-among-the-same-candidates":
        bare = lambda st: sorted((c["rule"], c["head"], c["body"]) for c in st["candidates"])
        return any(bare(a) == bare(b) and any(h in r["heads"] for h in a["held"] for r in b["undecided"])
                   for a, b in zip(first["trace"], runs[1]["trace"]))
    if name == "the-same-candidates-are-not-enough":
        # A stage with the same candidates in both runs, where an atom
        # held without the pair is not held with it.
        bare = lambda st: sorted((c["rule"], c["head"], c["body"]) for c in st["candidates"])
        return any(bare(a) == bare(b) and any(h not in b["held"] for h in a["held"])
                   for a, b in zip(first["trace"], runs[1]["trace"]))
    if name == "a-pair-key-with-a-record-holds-an-atom":
        rs = ground.RuleSet("".join(l + "\n" for l in entry["rules"][0]))
        keys = {(r["conflict"], tuple(r["key"])) for r in first["undecided"]}
        return any(not rs.conflict[c].functional and (c, key) in keys
                   for a in first["held"] for c, key, _ in rs.cells(tuple(a)))
    if name == "a-key-can-be-undecided-and-a-later-stage-reads-it":
        left = {r["conflict"]: st["stage"] for st in first["trace"] for r in st["undecided"]}
        return any(c["fate"] == "held" and a[0].startswith("undecided:") and left.get(a[0][10:], 99) < st["stage"]
                   for st in first["trace"] for c in st["candidates"] for a in c["body"])
    return False
