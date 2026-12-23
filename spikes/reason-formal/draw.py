"""Seeded rule sets of the part, in shapes the 2,000 of `random.json` lack.

Plain Python, standard library only, no solver. The contract's random sets
(its "Random sets") always key a conflict on the first argument, read a
built-in with one variable, and give overturn conditions predicate atoms
only. These sets also draw: predicates of no, one, two or three arguments;
conflicts keyed on no position, on the second, on two, and pairs whose two
keys name different positions; a predicate under two conflicts; built-ins
with constants; overturn conditions that read a built-in or hold a
comparison; up to four levels, twelve rules and twenty facts.

Every word is made up. A set is text only: whether the checker accepts it is
asked of the reference, by the runner.
"""

import random

T, C, N = "enum:thing", "enum:choice", "count"
VALUES = {T: ("t1", "t2", "t3", "t4"), C: ("one", "two", "three"), N: ("0", "1", "2", "3", "4")}
VARS = {T: ("?t", "?u", "?v"), C: ("?c", "?d"), N: ("?n", "?m")}
GIVEN_SIGS = (((), 1), ((T,), 5), ((C,), 1), ((T, T), 3), ((T, N), 3), ((T, C), 3), ((T, T, C), 1))
DERIVED_SIGS = (((), 1), ((T,), 4), ((T, C), 5), ((T, T), 2), ((T, N), 1), ((C,), 1), ((T, T, C), 1))
LIMITS = 1_000_000


def weighted(rng, options):
    x = rng.randrange(sum(w for _, w in options))
    for item, w in options:
        if x < w:
            return item
        x -= w
    raise AssertionError("unreachable")


def q(value):
    if isinstance(value, (list, tuple)):
        return "[" + ", ".join(q(v) for v in value) + "]"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, int):
        return str(value)
    return '"' + value + '"'


def table(pairs):
    return "{ " + ", ".join(f"{k} = {q(v)}" for k, v in pairs) + " }"


def atom(rng, name, kinds, share=0.8):
    return [name] + [rng.choice(VARS[k]) if rng.random() < share else rng.choice(VALUES[k]) for k in kinds]


def keys_for(rng, kinds_a, kinds_b):
    """Key positions for a pair: the same kinds on both sides, in an order
    of its own on each."""
    for _ in range(8):
        size = weighted(rng, ((0, 1), (1, 6), (2, 2)))
        if size > min(len(kinds_a), len(kinds_b)):
            continue
        ka = rng.sample(range(len(kinds_a)), size)
        want = [kinds_a[p] for p in ka]
        kb, free = [], list(range(len(kinds_b)))
        for kind in want:
            fit = [p for p in free if kinds_b[p] == kind]
            if not fit:
                break
            p = rng.choice(fit)
            kb.append(p)
            free.remove(p)
        else:
            return ka, kb
    return None


def draw(seed):
    """One set and its facts: (lines of TOML, facts)."""
    rng = random.Random(seed)
    given, derived, level = [], [], {}
    for name in "abcd"[:rng.randint(2, 4)]:
        given.append({"name": name, "args": list(weighted(rng, GIVEN_SIGS)),
                      "origin": "inferred" if rng.random() < 0.25 else "checked"})
        level[name] = 0
    top = rng.randint(1, 4)
    for name in "pqrsvw"[:rng.randint(2, 6)]:
        derived.append({"name": name, "args": list(weighted(rng, DERIVED_SIGS)), "origin": "derived"})
        level[name] = rng.randint(1, top)
    kinds = {p["name"]: p["args"] for p in given + derived}

    conflicts = []
    for k in range(weighted(rng, ((0, 1), (1, 4), (2, 4), (3, 2), (4, 1)))):
        cid = f"c{k + 1}"
        if rng.random() < 0.5:
            name = rng.choice(derived)["name"]
            n = len(kinds[name])
            size = weighted(rng, ((0, 2), (1, 6), (2, 2)))
            if size > n:
                continue
            conflicts.append({"id": cid, "predicate": name, "key": rng.sample(range(n), size)})
        else:
            pairs = [(x["name"], y["name"]) for x in derived for y in derived
                     if x["name"] != y["name"] and level[x["name"]] == level[y["name"]]]
            if not pairs:
                continue
            a, b = rng.choice(pairs)
            keys = keys_for(rng, kinds[a], kinds[b])
            if keys is None:
                continue
            conflicts.append({"id": cid, "a": a, "b": b, "key_a": keys[0], "key_b": keys[1]})
        if rng.random() < 0.5:
            conflicts[-1]["may_be_undecided"] = True
    of = lambda c: [c["predicate"]] if "predicate" in c else [c["a"], c["b"]]
    key_kinds = lambda c: [kinds[of(c)[0]][p] for p in (c["key"] if "predicate" in c else c["key_a"])]

    def body_for(floor, most, tests=True):
        """Atoms that read only what lies below a level."""
        below = [n for n in kinds if level[n] < floor]
        builtins = [c for c in conflicts if all(level[n] < floor for n in of(c))]
        body, counted = [], set()
        for _ in range(rng.randint(0, most)):
            if builtins and rng.random() < 0.35:
                c = rng.choice(builtins)
                a = atom(rng, "undecided:" + c["id"], key_kinds(c), share=0.7)
            elif below:
                name = rng.choice(below)
                a = atom(rng, name, kinds[name])
                counted |= {x for x, k in zip(a[1:], kinds[name]) if k == N and x.startswith("?")}
            else:
                continue
            if a not in body:
                body.append(a)
        if tests and counted and rng.random() < 0.5:
            body.append([rng.choice(("at-least", "below")), rng.choice(sorted(counted)), rng.choice(("min_n", "cap"))])
        return body

    heads = [p["name"] for p in derived]
    joined = [n for c in conflicts for n in of(c)]
    wanted = rng.randint(len(derived), 12)
    while len(heads) < wanted:
        heads.append(rng.choice(joined) if joined and rng.random() < 0.7 else rng.choice(derived)["name"])
    rng.shuffle(heads)
    rules = []
    for i, name in enumerate(heads):
        body = body_for(level[name], 3)
        bound = {a for b in body if b[0] not in ("at-least", "below") for a in b[1:] if a.startswith("?")}
        head = [name]
        for k in kinds[name]:
            mine = [v for v in VARS[k] if v in bound]
            head.append(rng.choice(mine) if mine and rng.random() < 0.8 else rng.choice(VALUES[k]))
        rules.append({"id": f"r{i + 1}", "kind": "fixed" if rng.random() < 0.15 else "default", "head": head,
                      "body": body})

    defaults = [r for r in rules if r["kind"] == "default"]
    overturns = []
    for k in range(weighted(rng, ((0, 2), (1, 3), (2, 3), (3, 2), (4, 1))) if defaults else 0):
        targets = rng.sample(defaults, min(len(defaults), weighted(rng, ((1, 4), (2, 2), (3, 1)))))
        body = body_for(min(level[r["head"][0]] for r in targets), 2)
        if rng.random() < 0.9 and not body:
            continue
        overturns.append({"id": f"o{k + 1}", "targets": [r["id"] for r in targets], "body": body})

    order = [r["id"] for r in rules]
    rng.shuffle(order)
    head_of = {r["id"]: r["head"][0] for r in rules}
    outranks = []
    for i, higher in enumerate(order):
        for lower in order[i + 1:]:
            related = any({head_of[higher], head_of[lower]} <= set(of(c)) for c in conflicts)
            if rng.random() < (0.4 if related else 0.04):
                outranks.append({"higher": higher, "lower": lower})

    facts = []
    for _ in range(rng.randint(0, 20)):
        p = rng.choice(given)
        f = [p["name"]] + [rng.choice(VALUES[k]) for k in p["args"]]
        if f not in facts:
            facts.append(f)
    spec = {"given": given, "derived": derived, "rules": rules, "overturns": overturns, "conflicts": conflicts,
            "outranks": outranks, "min_n": rng.randint(-1, 4), "cap": str(rng.randint(0, 5))}
    return spec, facts


def lines(spec, name):
    """The set as TOML, one entry a line."""
    out = [f'id = "pneuma-rules-{name}/0"', 'engine = "pneuma-reason/0"',
           "enums = " + table([("thing", VALUES[T]), ("choice", VALUES[C])]),
           "params = " + table([("min_n", spec["min_n"]), ("cap", spec["cap"])]),
           "limits = " + table([(k, LIMITS) for k in ("max_facts", "max_candidates", "max_held")])]
    for key, entries in (("predicate", spec["given"] + spec["derived"]), ("rule", spec["rules"]),
                         ("overturn", spec["overturns"]), ("conflict", spec["conflicts"]),
                         ("outranks", spec["outranks"])):
        if entries:
            out.append(f"{key} = [")
            out += ["  " + table(list(e.items())) + "," for e in entries]
            out.append("]")
    return out
