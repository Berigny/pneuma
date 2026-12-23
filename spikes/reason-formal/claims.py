"""What the contract says of every run, stated over the model's definitions.

Each claim is a condition that should hold in every run that concludes. The
solver is asked for a program, facts and run in which the claim fails; when
it finds none within a bound, the claim is proved there.
"""

import z3

from model import ALL, AND, ANY, IMP, NOT, OR


def claims(st):
    """The claims that need nothing but one run, by name."""
    p = st.p
    out = {}

    # 4.8, "Conflicting defaults": "Two conflicting default heads are never
    # both held. Nor are any two held heads".
    out["no-two-held-atoms-conflict"] = ALL(
        NOT(AND(st.held[d], st.held[e], cond)) for d in p.derived for e, cond in st.conf[d].items())

    # The ticket's claim, first half: a conflict nothing outranks is
    # undecided. A surviving head with a surviving rival candidate that no
    # rule of its team outranks is not held ...
    out["a-head-with-an-unbeaten-rival-is-not-held"] = ALL(
        IMP(AND(st.shead[d], cond, on, NOT(st.beats(d, s))), NOT(st.held[d]))
        for d in p.derived for e, cond in st.conf[d].items() for s, on in st.team[e].items())

    # ... and when no rival's team dominates its own either, it is
    # undecided and stands in a record under a conflict and key (4.4).
    out["an-undecided-head-is-in-a-record"] = ALL(
        IMP(st.undecided[d], ANY(c for (x, _), c in st.in_record.items() if x == d)) for d in p.derived)

    # 4.4: "Neither rival's head is held".
    out["no-rival-of-an-undecided-head-is-held"] = ALL(
        IMP(AND(st.undecided[d], cond), NOT(st.held[e])) for d in p.derived for e, cond in st.conf[d].items())
    out["an-undecided-or-outranked-head-is-not-held"] = ALL(
        IMP(OR(st.undecided[d], st.outranked[d]), NOT(st.held[d])) for d in p.derived)

    # Second half: it passes that on. 4.4: "so no later stage reads it; a
    # later stage reads ["undecided:<conflict>", key...] instead". A
    # candidate's body holds only held atoms and keys with a record.
    reads = []
    for n, i in enumerate(p.insts):
        for d, c in i.reads:
            reads.append(IMP(AND(st.cand[n], c), AND(st.held.get(d, False), NOT(st.undecided.get(d, False)))))
        for cell, c in i.keys:
            reads.append(IMP(AND(st.cand[n], c), st.record.get(cell, False)))
    out["a-candidate-reads-only-held-atoms-and-undecided-keys"] = ALL(reads)

    # 4.3 and 4.6: a candidate that is not held names what refused it.
    named = []
    for n in range(len(p.insts)):
        named.append(IMP(st.overturned[n], ANY(st.overturned_by[n].values())))
        named.append(IMP(st.blocked[n], ANY(st.blocked_by[n].values())))
    for d in p.derived:
        named.append(IMP(st.outranked[d], ANY(st.outranked_by[d].values())))
        named.append(IMP(st.undecided[d], ANY(st.against[d].values())))
    out["a-refused-candidate-names-what-refused-it"] = ALL(named)

    # Under a functional conflict, a key with a record holds nothing.
    out["a-functional-key-with-a-record-holds-nothing"] = ALL(
        IMP(AND(p.functional[cell], st.record[cell], OR(*p.side[(d, cell)])), NOT(st.held[d]))
        for cell in p.cells for d in p.members(cell))
    return out


def a_conflict_is_dropped(st):
    """The epic's overturn condition, as a thing to look for: a conflict
    that ends with every head outranked and none held or undecided, so
    that nothing is held and no record says why. Some heads, each of them
    outranked, and each beaten by a rival among them. When there is no
    such set, every outranked head is beaten, at the end of a chain of
    dominating rivals, by a head that is held or undecided."""
    p = st.p
    among = {d: z3.Bool(f"{st.tag}among {d}") for d in p.derived}
    closed = [IMP(among[d], AND(st.outranked[d], ANY(
        AND(among[e], st.shead[e], cond, st.dominates(e, d)) for e, cond in st.conf[d].items())))
        for d in p.derived]
    return AND(ANY(among.values()), ALL(closed))


def pair_key_holds_something(st):
    """Whether, under a pair conflict, a key with a record can hold an atom
    all the same. Asked, not claimed."""
    p = st.p
    return ANY(AND(NOT(p.functional[cell]), st.record[cell], OR(*p.side[(d, cell)]), st.held[d])
               for cell in p.cells for d in p.members(cell))


def rests(st):
    """What a held atom rests on, through any number of rules: the derived
    atoms the bodies of its held candidates read, and what those rest on.
    Well founded, since a body reads only earlier stages."""
    p, s = st.p, st.s
    on = {(d, u): z3.Bool(f"{st.tag}rests {d} {u}") for d in p.derived for u in p.derived}
    for d in p.derived:
        for u in p.derived:
            via = []
            for n, c in st.heads[d]:
                holds = AND(c, OR(st.fcand[n], AND(st.surv[n], st.dheld[d])))
                for x, cx in p.insts[n].reads:
                    step = True if x == u else on[(x, u)]
                    via.append(AND(holds, cx, step))
            s.add(on[(d, u)] == ANY(via))
    return on


def rests_only_on_held(st, on):
    """The ticket's claim, in full: nothing held rests, at any remove, on
    an atom that is not held; so on none that is undecided, outranked,
    overturned or blocked."""
    p = st.p
    return ALL(IMP(on[(d, u)], AND(st.held[u], NOT(st.undecided[u]), NOT(st.outranked[u])))
               for d in p.derived for u in p.derived)


def same_answer(a, b):
    """Two runs of one program give one answer: every defined thing is the
    same in both."""
    return ALL(x == y for x, y in zip(a.defined, b.defined))


def kept_under_a_new_pair(a, b, condition):
    """4.8, "Adding an outranking pair": the run with the pair "still
    holds every atom that the run without it held at a stage whose reading
    the pair leaves as it was". `condition(a, b, s)` says when stage s reads
    as it did."""
    p = a.p
    out = []
    for s in p.stages:
        at = lambda d: (p.stage[d] == s)
        kept = ALL(IMP(AND(at(d), a.held[d]), AND(b.held[d], NOT(b.undecided[d]))) for d in p.derived)
        out.append(IMP(condition(a, b, s), kept))
    return ALL(out)


def reads_as_it_did(a, b, s):
    """4.8: "the same candidates, and the same ones overturned"."""
    p = a.p
    return ALL(IMP(i.stage == s, AND(a.cand[n] == b.cand[n], a.overturned[n] == b.overturned[n]))
               for n, i in enumerate(p.insts))


def same_candidates(a, b, s):
    """Only the first half of that: the same candidates."""
    p = a.p
    return ALL(IMP(i.stage == s, a.cand[n] == b.cand[n]) for n, i in enumerate(p.insts))


def same_survivors(a, b, s):
    """A weaker condition than the contract's: the same fixed candidates
    and the same surviving default candidates, whatever was overturned or
    blocked on the way."""
    p = a.p
    return ALL(IMP(i.stage == s, AND(a.fcand[n] == b.fcand[n], a.surv[n] == b.surv[n]))
               for n, i in enumerate(p.insts))


def always(a, b, s):
    return True


def held_turns_undecided(a, b):
    """Some atom held without the pair is undecided with it."""
    return ANY(AND(a.held[d], b.undecided[d]) for d in a.p.derived)


def held_turns_undecided_among_the_same_candidates(a, b):
    """The same, at a stage whose candidates the pair leaves as they
    were."""
    p = a.p
    return ANY(AND(same_candidates(a, b, s), ANY(AND(p.stage[d] == s, a.held[d], b.undecided[d]) for d in p.derived))
               for s in p.stages)
