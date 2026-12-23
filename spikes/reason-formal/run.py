#!/usr/bin/env python3
"""The formal second check of the rule engine, run by hand (E57-T04).

    python run.py              every part; prints the report
    python run.py --check      every part, held to figures.txt and found.json
    python run.py --write      every part; writes figures.txt and found.json
    python run.py --only vectors,fresh,facts,shipped,embed,bounded,search
    python run.py --times      also print how long each part took
    python run.py --emit DIR   also write the fresh sets the model concluded,
                               for the crate's `plans` test to run

It needs the solver: run it with the Python of the environment the README
names. No CI job runs it and no test imports it. It uses no network and
writes nothing but the files named above.

The report is whole numbers and names, the same on every run with the same
solver version. Times are printed apart and are never part of it.
"""

import argparse
import collections
import json
import multiprocessing
import os
import random
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
VECTORS = ROOT / "spikes" / "vectors" / "reason"
FIGURES = HERE / "figures.txt"
FOUND = HERE / "found.json"

FRESH_AS_R1 = 20_000  # sets drawn as the contract's random sets are, from other seeds
FRESH_OWN = 10_000  # sets drawn by draw.py
FRESH_SEED = "20261224-formal"
EMIT_EACH = 2_500  # of each stream, for the crate
FATES = ("held", "overturned", "blocked", "outranked", "undecided")

# The bounds of the open programs. Each field counts ground things; see
# bounded.py for what they are.
BOUND = dict(given=3, derived=6, rules=6, insts=8, overturns=2, cells=3, stages=3)
BOUND_TWO_RUNS = dict(given=2, derived=5, rules=4, insts=5, overturns=1, cells=2, stages=3)
BOUND_SEARCH = dict(given=2, derived=4, rules=4, insts=5, overturns=1, cells=2, stages=3)
BOUND_EMBED = BOUND  # the cases that fit the bound the claims are proved at


def text_of(lines):
    """A vector's rule set as text: each line ends in a line feed, and a
    line that is not printable ASCII is carried as hex (contract, 8)."""
    return "".join((l if isinstance(l, str) else bytes.fromhex(l["utf8_hex"]).decode("utf-8")) + "\n" for l in lines)


def reference():
    """The Python reference, read from this repository's tools/."""
    tools = str(ROOT / "tools")
    if tools not in sys.path:
        sys.path.insert(0, tools)
    from ref import reason
    return reason


def reference_run(reason, text, facts):
    """What the reference gives: ("refused", lints), ("limit", error),
    or ("run", the run or its fixed-conflict error)."""
    rs = reason.parse_toml(text)
    findings = reason.check(rs)
    if findings:
        return "refused", findings
    try:
        r = reason.run(reason.compile_set(rs), [tuple(f) for f in facts])
    except reason.RunError as err:
        if err.detail["code"] == "limit":
            return "limit", err.detail
        return "run", {"error": err.detail}
    return "run", r.to_json()


def tally(rs, run, out):
    """Count a run into a tally, as the contract's "Random sets" counts,
    and the records at whose conflict and key some atom is held."""
    if "error" in run:
        out["fixed-conflict"] += 1
        return
    out["concluded"] += 1
    out["with-a-record"] += bool(run["undecided"])
    out["records"] += len(run["undecided"])
    taken = {(c, key) for a in run["held"] for c, key, _ in rs.cells(tuple(a))}
    beside = sum((r["conflict"], tuple(r["key"])) in taken for r in run["undecided"])
    out["records-at-a-key-that-holds-an-atom"] += beside
    out["with-such-a-record"] += bool(beside)
    out[f"stages-{len(run['trace'])}"] += 1
    for stage in run["trace"]:
        for c in stage["candidates"]:
            out["candidates-" + c["fate"]] += 1
            out["candidates-reading-a-built-in"] += any(a[0].startswith("undecided:") for a in c["body"])


# -- the tasks, each run in a worker ------------------------------------------


def task_vectors(args):
    """A slice of one vector file against the model."""
    import concrete
    import ground
    name, lo, hi = args
    cases = json.loads((VECTORS / name).read_text())["cases"][lo:hi]
    out, differ = collections.Counter(), []
    for case in cases:
        expect = case["expect"]
        out["cases"] += 1
        if "parts" in expect:
            out["left-out-removal"] += 1
            continue
        if expect.get("lints"):
            out["left-out-refused"] += 1
            continue
        try:
            rs = ground.RuleSet(text_of(case["input"]["rules"]))
        except ground.OutsidePart:
            out["left-out-other-engine"] += 1
            continue
        if expect["run"].get("error", {}).get("code") == "limit":
            out["left-out-limit"] += 1
            continue
        got, only = concrete.decide(rs, case["input"]["facts"])
        out["in-part"] += 1
        out["one-answer"] += bool(only)
        out["the-same-from-the-instances-the-facts-leave"] += (
            concrete.decide(rs, case["input"]["facts"], whole=False) == (got, only))
        if got == expect["run"]:
            out["agree"] += 1
            tally(rs, got, out)
        else:
            differ.append(case["name"])
    return out, differ


def fresh_as_r1(n):
    """A set drawn as the contract's random sets are, from another seed."""
    import make_reason_vectors as gen
    rng = random.Random(f"{FRESH_SEED}-as-r1-{n}")
    spec = gen.accepted_set(rng, n)
    facts = []
    for _ in range(rng.randint(0, gen.MAX_FACTS)):
        p = rng.choice([p for p in spec["predicate"] if p["origin"] != "derived"])
        facts.append([p["name"]] + [rng.choice(gen.VALUES[k]) for k in p["args"]])
    return gen.text(gen.random_lines(spec)), facts


def fresh_own(reason, n, out):
    """A set drawn by draw.py that the reference's checker accepts: a
    conflict it finds unranked is marked `may_be_undecided`, and a set with
    another finding is drawn again."""
    import draw
    for attempt in range(50):
        spec, facts = draw.draw(f"{FRESH_SEED}-own-{n}-{attempt}")
        for _ in range(2):
            text = text_of(draw.lines(spec, f"formal-{n}"))
            findings = reason.check(reason.parse_toml(text))
            if not findings:
                return text, facts
            if any(f["lint"] != "unranked-conflict" for f in findings):
                break
            unranked = {f["part"] for f in findings}
            for c in spec["conflicts"]:
                if "conflict:" + c["id"] in unranked:
                    c["may_be_undecided"] = True
        out["drawn-again"] += 1
    raise RuntimeError(f"own-{n}: no accepted set in 50 draws")


def task_fresh(args):
    """A slice of one fresh stream: the model against the reference."""
    import concrete
    import ground
    stream, lo, hi, emit = args
    reason = reference()
    out, differ, emitted = collections.Counter(), [], []
    for n in range(lo, hi):
        text, facts = fresh_as_r1(n) if stream == "as-r1" else fresh_own(reason, n, out)
        out["sets"] += 1
        kind, want = reference_run(reason, text, facts)
        if kind == "refused":
            raise RuntimeError(f"{stream}-{n}: the reference refused an accepted set")
        if kind == "limit":
            out["left-out-limit"] += 1
            continue
        rs = ground.RuleSet(text)
        # Every tenth set is run from every instance over its universe, the
        # rest from the instances its facts leave.
        got, only = concrete.decide(rs, facts, whole=n % 10 == 0)
        out["compared"] += 1
        out["run-from-every-instance"] += n % 10 == 0
        out["one-answer"] += bool(only)
        if got == want:
            out["agree"] += 1
            tally(rs, got, out)
            out["overturn-conditions-reading-a-built-in"] += sum(
                any(a[0].startswith("undecided:") for a in oc.body) for _, _, oc in rs.overturns)
            if "error" not in got and n < emit:
                emitted.append({"name": f"formal-{stream}-{n}", "rules": text, "facts": facts, "held": got["held"]})
        else:
            differ.append(f"{stream}-{n}")
    return out, differ, emitted


def wide_universe(rs, facts=()):
    """The constants the claims are proved over, for every set of facts:
    every value of every declared enum; the counts 0 to 3, each
    parameter's value and the counts one below and one above it, so each
    comparison has a count on each side it can have one; and for every
    kind the constants the set's text and the case's own facts name."""
    import ground
    uni = ground.universe_of(rs, facts)
    for name, values in rs.enums.items():
        uni["enum:" + name] = sorted(values)
    counts = {int(c) for c in uni.get("count", [])} | {0, 1, 2, 3}
    for value in rs.params.values():
        counts |= {n for n in (int(value) - 1, int(value), int(value) + 1) if n >= 0}
    uni["count"] = [str(n) for n in sorted(counts)]
    return uni


def task_facts(args):
    """A slice of one vector file: each rule set of the part, and the
    claims proved for every set of facts over its universe."""
    import z3
    import claims
    import concrete
    import ground
    import model
    name, lo, hi = args
    cases = json.loads((VECTORS / name).read_text())["cases"][lo:hi]
    out, broken, seen = collections.Counter(), [], set()
    for case in cases:
        expect = case["expect"]
        if "parts" in expect or expect.get("lints"):
            continue
        text = text_of(case["input"]["rules"])
        try:
            rs = ground.RuleSet(text)
        except ground.OutsidePart:
            continue
        uni = wide_universe(rs, [tuple(f) for f in case["input"]["facts"]])
        key = (text, json.dumps(uni, sort_keys=True))
        if key in seen:
            continue
        seen.add(key)
        prog = concrete.Known(rs, uni)
        solver = z3.SolverFor("QF_FD")
        st = model.Stages(prog, solver)
        out["sets"] += 1
        out["given-atoms"] += len(prog.fact)
        out["instances"] += len(prog.insts)
        out["most-given-atoms"] = max(out["most-given-atoms"], len(prog.fact))
        whole = model.ALL(claims.claims(st).values())
        for breaks in (model.NOT(whole), claims.a_conflict_is_dropped(st)):
            if breaks is False or case["name"] in broken:
                continue
            solver.push()
            solver.add(z3.BoolVal(True) if st.no_clash is True else st.no_clash, breaks)
            if solver.check() != z3.unsat:
                broken.append(case["name"])
            solver.pop()
        out["proved"] += case["name"] not in broken
        for label, cond in (("can-leave-a-key-undecided", model.AND(model.ANY(st.record.values()), st.no_clash)),
                            ("can-end-in-fixed-conflict", model.ANY(st.clash.values()))):
            if cond is False:
                continue
            solver.push()
            solver.add(cond)
            out[label] += solver.check() == z3.sat
            solver.pop()
        run = expect["run"]
        out["left-a-key-undecided-on-its-own-facts"] += bool(run.get("undecided"))
        out["ended-in-fixed-conflict-on-its-own-facts"] += run.get("error", {}).get("code") == "fixed-conflict"
    return out, broken


SHIPPED = ("place", "evidence", "standing", "recall", "links")
SHIPPED_MOST = 40_000  # instances and overturn matches past which a case is run but not proved over


def task_shipped(args):
    """A slice of one shipped set's cases (spikes/vectors/decide/): the
    model's run of the set under rules/ on each case's facts against the
    run the vector holds; then, over the constants of that case, the claims
    for every set of facts, and whether any facts could leave a key
    undecided or end in `fixed-conflict`."""
    import z3
    import claims
    import concrete
    import ground
    import model
    name, lo, hi = args
    rs = ground.RuleSet((ROOT / "rules" / f"{name}.toml").read_text())
    cases = json.loads((ROOT / "spikes" / "vectors" / "decide" / f"{name}.json").read_text())["cases"][lo:hi]
    out, differ = collections.Counter(), []
    for case in cases:
        expect = case["expect"]
        if "run" not in expect:
            continue
        out["cases"] += 1
        got, only = concrete.decide(rs, expect["facts"], whole=False)
        out["one-answer"] += bool(only)
        if got == expect["run"]:
            out["agree"] += 1
        else:
            differ.append(case["name"])
        prog = concrete.Known(rs, wide_universe(rs, [tuple(f) for f in expect["facts"]]))
        size = len(prog.insts) + sum(len(i.overturns) for i in prog.insts)
        if size > SHIPPED_MOST:
            out["too-large-to-prove-over"] += 1
            continue
        solver = z3.SolverFor("QF_FD")
        st = model.Stages(prog, solver)
        out["proved-over"] += 1
        out["most-given-atoms"] = max(out["most-given-atoms"], len(prog.fact))
        fine = True
        for breaks in (model.NOT(model.ALL(claims.claims(st).values())), claims.a_conflict_is_dropped(st)):
            if breaks is False or not fine:
                continue
            solver.push()
            solver.add(z3.BoolVal(True) if st.no_clash is True else st.no_clash, breaks)
            fine = solver.check() == z3.unsat
            solver.pop()
        if not fine:
            differ.append(case["name"] + " (a claim breaks)")
        out["proved"] += fine
        for label, cond in (("can-leave-a-key-undecided", model.AND(model.ANY(st.record.values()), st.no_clash)),
                            ("can-end-in-fixed-conflict", model.ANY(st.clash.values()))):
            if cond is False:
                continue
            solver.push()
            solver.add(cond)
            out[label] += solver.check() == z3.sat
            solver.pop()
    return out, differ


_OPEN = {}


def open_for_embedding():
    """One open program for a worker, built once: each case pins it,
    asks, and lets go."""
    import z3
    import bounded
    import model
    if not _OPEN:
        solver = z3.SolverFor("QF_FD")
        open_ = bounded.Open(solver, bounded.Bound(**BOUND_EMBED))
        _OPEN["it"] = (solver, open_, model.Stages(open_, solver))
    return _OPEN["it"]


def task_embed(args):
    """A slice of one vector file: each case whose ground instances fit
    the bound, pinned into an open program, which must then exist and run
    as the vector says."""
    import z3
    import bounded
    import concrete
    import ground
    import model
    name, lo, hi = args
    bound = bounded.Bound(**BOUND_EMBED)
    cases = json.loads((VECTORS / name).read_text())["cases"][lo:hi]
    out, differ = collections.Counter(), []
    for case in cases:
        expect = case["expect"]
        if "parts" in expect or expect.get("lints") or "error" in expect["run"]:
            continue
        try:
            rs = ground.RuleSet(text_of(case["input"]["rules"]))
        except ground.OutsidePart:
            continue
        facts = {tuple(f) for f in case["input"]["facts"]}
        known = concrete.Known(rs, ground.universe_of(rs, facts))
        parts = bounded.shape(known, facts)
        out["concluded"] += 1
        if not bounded.fits(known, parts, bound):
            continue
        out["fit"] += 1
        solver, open_, st = open_for_embedding()
        solver.push()
        atoms, keys = bounded.embed(solver, open_, known, parts)
        if solver.check() != z3.sat:
            differ.append(case["name"] + " (not admitted)")
            solver.pop()
            continue
        m = solver.model()
        held = sorted(list(d) for d, name_ in atoms.items() if model.truth(m, st.held[name_]))
        records = sorted([cell[0], list(cell[1])] for cell, name_ in keys.items() if model.truth(m, st.record[name_]))
        want = sorted([r["conflict"], r["key"]] for r in expect["run"]["undecided"])
        if held == expect["run"]["held"] and records == want and not model.truth(m, model.ANY(st.clash.values())):
            out["agree"] += 1
        else:
            differ.append(case["name"])
        solver.pop()
    return out, differ


def task_prove(args):
    """One claim over every open program of a bound: "proved" when the
    solver finds no program, facts and run that break it."""
    import z3
    import bounded
    import claims
    import model
    name, bound = args
    began = time.time()
    bound = bounded.Bound(**bound)
    solver = z3.SolverFor("QF_FD")
    prog = bounded.Open(solver, bound)
    if name == "one-answer":
        a, b = model.Stages(prog, solver, "one: "), model.Stages(prog, solver, "two: ")
        solver.add(model.NOT(claims.same_answer(a, b)))
    elif name.startswith("a-new-pair-keeps-what-was-held-"):
        a = model.Stages(prog, solver, "without: ")
        b = model.Stages(prog.with_pair(solver, "with: "), solver, "with: ")
        when = {"where-a-stage-reads-as-it-did": claims.reads_as_it_did,
                "where-a-stage-keeps-its-survivors": claims.same_survivors}[name[len("a-new-pair-keeps-what-was-held-"):]]
        solver.add(a.no_clash, b.no_clash, model.NOT(claims.kept_under_a_new_pair(a, b, when)))
    else:
        st = model.Stages(prog, solver)
        solver.add(st.no_clash)
        if name == "nothing-held-rests-on-an-atom-that-is-not-held":
            solver.add(model.NOT(claims.rests_only_on_held(st, claims.rests(st))))
        elif name == "no-conflict-is-dropped":
            solver.add(claims.a_conflict_is_dropped(st))
        else:
            solver.add(model.NOT(claims.claims(st)[name]))
    answer = solver.check()
    return name, ("proved" if answer == z3.unsat else "BROKEN" if answer == z3.sat else "unknown", time.time() - began)


SINGLE = ("no-two-held-atoms-conflict", "a-head-with-an-unbeaten-rival-is-not-held",
          "an-undecided-head-is-in-a-record", "no-rival-of-an-undecided-head-is-held",
          "an-undecided-or-outranked-head-is-not-held", "a-candidate-reads-only-held-atoms-and-undecided-keys",
          "a-refused-candidate-names-what-refused-it", "a-functional-key-with-a-record-holds-nothing",
          "nothing-held-rests-on-an-atom-that-is-not-held", "no-conflict-is-dropped")
TWO = ("a-new-pair-keeps-what-was-held-where-a-stage-reads-as-it-did",
       "a-new-pair-keeps-what-was-held-where-a-stage-keeps-its-survivors")
SEARCHES = ("a-new-pair-turns-a-held-atom-undecided", "the-same-candidates-are-not-enough",
            "a-new-pair-turns-a-held-atom-undecided-among-the-same-candidates",
            "a-pair-key-with-a-record-holds-an-atom", "a-key-can-be-undecided-and-a-later-stage-reads-it",
            "without-the-cycle-lint-two-held-atoms-conflict", "the-place-set-leaves-a-key-undecided")
PLACE = "rules/place.toml"


def search_place():
    """The fewest facts, over the constants of the place set's first case,
    on which the shipped place set leaves a key undecided."""
    import z3
    import concrete
    import ground
    import model
    name = "the-place-set-leaves-a-key-undecided"
    rs = ground.RuleSet((ROOT / PLACE).read_text())
    cases = json.loads((ROOT / "spikes" / "vectors" / "decide" / "place.json").read_text())["cases"]
    first = next(c for c in cases if "run" in c["expect"])
    prog = concrete.Known(rs, wide_universe(rs, [tuple(f) for f in first["expect"]["facts"]]))
    solver = z3.SolverFor("QF_FD")
    st = model.Stages(prog, solver)
    solver.add(model.ANY(st.record.values()), st.no_clash)
    for most in range(0, len(prog.fact) + 1):
        solver.push()
        solver.add(z3.PbLe([(v, 1) for v in prog.fact.values()], most))
        if solver.check() == z3.sat:
            m = solver.model()
            facts = sorted(list(a) for a, v in prog.fact.items() if model.truth(m, v))
            live = sum(model.truth(m, c) for c in st.cand)
            return name, live, {"name": name, "instances": live, "set": PLACE, "facts": facts}
        solver.pop()
    return name, None, None



def task_search(name):
    """Ask the solver for a rule set, the smallest it can find by number
    of instances, and write it out as TOML to be run again elsewhere."""
    import z3
    import bounded
    import claims
    import model
    import replay
    if name == "the-place-set-leaves-a-key-undecided":
        return search_place()
    bound = bounded.Bound(**BOUND_SEARCH)
    solver = z3.SolverFor("QF_FD")
    cyclic = name == "without-the-cycle-lint-two-held-atoms-conflict"
    prog = bounded.Open(solver, bound, acyclic=not cyclic)
    replay.writable(solver, prog)
    other = None
    if "pair-turns" in name or name == "the-same-candidates-are-not-enough":
        a = model.Stages(prog, solver, "without: ")
        other = prog.with_pair(solver, "with: ")
        b = model.Stages(other, solver, "with: ")
        replay.live_pair(solver, prog, other)
        solver.add(a.no_clash, b.no_clash)
        if name == "the-same-candidates-are-not-enough":
            solver.add(model.NOT(claims.kept_under_a_new_pair(a, b, claims.same_candidates)))
        elif name.endswith("among-the-same-candidates"):
            solver.add(claims.held_turns_undecided_among_the_same_candidates(a, b))
        else:
            solver.add(claims.held_turns_undecided(a, b))
        st = a
    else:
        st = model.Stages(prog, solver)
        solver.add(st.no_clash)
        if name == "a-pair-key-with-a-record-holds-an-atom":
            solver.add(claims.pair_key_holds_something(st))
        elif name == "a-key-can-be-undecided-and-a-later-stage-reads-it":
            solver.add(model.ANY(model.AND(st.cand[n], c) for n, i in enumerate(prog.insts) for _, c in i.keys))
        else:
            solver.add(model.NOT(claims.claims(st)["no-two-held-atoms-conflict"]))
    size = None
    for most in range(1, bound.insts + 1):
        solver.push()
        solver.add(z3.PbLe([(i.present, 1) for i in prog.insts], most))
        if solver.check() == z3.sat:
            size = most
            break
        solver.pop()
    if size is None:
        return name, None, None
    # Among those, one with the fewest facts, body atoms and memberships.
    weights = replay.weights(prog)
    for most in range(0, len(weights) + 1):
        solver.push()
        solver.add(z3.PbLe([(w, 1) for w in weights], most))
        if solver.check() == z3.sat:
            break
        solver.pop()
    m = solver.model()
    if cyclic:
        return name, size, None
    return name, size, replay.write(prog, m, name, other)


# -- the report ---------------------------------------------------------------


def slices(n, size):
    return [(lo, min(lo + size, n)) for lo in range(0, n, size)]


def line(*parts):
    return " ".join(str(p) for p in parts)


def counted(out, keys):
    return " ".join(f"{k}={out[k]}" for k in keys)


def replayed(found):
    """Run each saved rule set again, on the reference and on the model,
    and say whether each shows what it is saved as showing."""
    import concrete
    import ground
    import replay
    reason = reference()
    lines_ = []
    for entry in found:
        ok = True
        runs = []
        texts = entry["rules"] if "rules" in entry else [(ROOT / entry["set"]).read_text().splitlines()]
        for text in texts:
            kind, want = reference_run(reason, text_of(text), entry["facts"])
            got, only = concrete.decide(ground.RuleSet(text_of(text)), entry["facts"])
            ok = ok and kind == "run" and got == want and bool(only)
            runs.append(want)
        ok = ok and replay.shows(entry, runs)
        lines_.append(line("found", entry["name"], "instances=" + str(entry["instances"]),
                           "the-reference-and-the-model-agree-and-show-it=" + ("yes" if ok else "NO")))
    return lines_


def report(only, jobs, emit):
    import z3
    from importlib import metadata
    lines_, times, found, emitted = [], [], [], []
    lines_.append(line("solver", "z3=" + z3.get_version_string(), "z3-solver=" + metadata.version("z3-solver")))
    ctx = multiprocessing.get_context("spawn")
    with ctx.Pool(jobs, initializer=worker) as pool:
        def gather(task, args):
            total, names, extra = collections.Counter(), [], []
            for result in pool.imap(task, args):
                for k, v in result[0].items():
                    total[k] = max(total[k], v) if k.startswith("most-") else total[k] + v
                names += result[1]
                if len(result) > 2:
                    extra += result[2]
            return total, names, extra

        sizes = {name: len(json.loads((VECTORS / name).read_text())["cases"])
                 for name in ("conformance.json", "random.json")}

        # The proofs over open programs take longest, so they start first
        # and are collected last, beside the other parts.
        proofs = [(n, BOUND) for n in SINGLE] + [(n, BOUND_TWO_RUNS) for n in ("one-answer",) + TWO]
        pending = pool.map_async(task_prove, proofs, chunksize=1) if "bounded" in only else None

        if "vectors" in only:
            t = time.time()
            for name in sizes:
                out, differ, _ = gather(task_vectors, [(name, lo, hi) for lo, hi in slices(sizes[name], 50)])
                lines_.append(line("vectors", name, counted(out, (
                    "cases", "in-part", "agree", "one-answer", "the-same-from-the-instances-the-facts-leave",
                    "left-out-other-engine", "left-out-refused", "left-out-limit", "left-out-removal"))))
                lines_.append(line("vectors", name, "the-model-counts", counted(out, (
                    "concluded", "fixed-conflict", "with-a-record", "stages-1", "stages-2", "stages-3",
                    "candidates-held", "candidates-overturned", "candidates-blocked", "candidates-outranked",
                    "candidates-undecided", "candidates-reading-a-built-in", "records",
                    "records-at-a-key-that-holds-an-atom", "with-such-a-record"))))
                lines_ += [line("vectors", name, "DIFFERS", d) for d in differ]
            times.append(("vectors", time.time() - t))

        if "fresh" in only:
            t = time.time()
            for stream, n in (("as-r1", FRESH_AS_R1), ("own", FRESH_OWN)):
                want = EMIT_EACH if emit else 0
                out, differ, sets = gather(task_fresh, [(stream, lo, hi, want) for lo, hi in slices(n, 250)])
                emitted += sets
                lines_.append(line("fresh", stream, "seed=" + FRESH_SEED, counted(out, (
                    "sets", "compared", "agree", "one-answer", "run-from-every-instance", "left-out-limit",
                    "drawn-again"))))
                lines_.append(line("fresh", stream, "the-model-counts", counted(out, (
                    "concluded", "fixed-conflict", "with-a-record", "records", "stages-1", "stages-2", "stages-3",
                    "stages-4", "candidates-held", "candidates-overturned", "candidates-blocked",
                    "candidates-outranked", "candidates-undecided", "candidates-reading-a-built-in",
                    "overturn-conditions-reading-a-built-in", "records-at-a-key-that-holds-an-atom",
                    "with-such-a-record"))))
                lines_ += [line("fresh", stream, "DIFFERS", d) for d in differ]
            times.append(("fresh", time.time() - t))

        if "facts" in only:
            t = time.time()
            for name in sizes:
                out, broken, _ = gather(task_facts, [(name, lo, hi) for lo, hi in slices(sizes[name], 50)])
                # A conformance set is often shared by several cases, so
                # only the random file's sets are counted on their own facts.
                own = ("left-a-key-undecided-on-its-own-facts", "ended-in-fixed-conflict-on-its-own-facts")
                lines_.append(line("every-set-of-facts", name, counted(out, (
                    "sets", "proved", "given-atoms", "most-given-atoms", "instances", "can-leave-a-key-undecided",
                    "can-end-in-fixed-conflict") + (own if name == "random.json" else ()))))
                lines_ += [line("every-set-of-facts", name, "BROKEN", b) for b in broken]
            times.append(("facts", time.time() - t))

        if "shipped" in only:
            t = time.time()
            for name in SHIPPED:
                n = len(json.loads((ROOT / "spikes" / "vectors" / "decide" / f"{name}.json").read_text())["cases"])
                out, differ, _ = gather(task_shipped, [(name, lo, hi) for lo, hi in slices(n, 2)])
                lines_.append(line("shipped", name, counted(out, (
                    "cases", "agree", "one-answer", "proved-over", "proved", "too-large-to-prove-over",
                    "most-given-atoms", "can-leave-a-key-undecided", "can-end-in-fixed-conflict"))))
                lines_ += [line("shipped", name, "DIFFERS", d) for d in differ]
            times.append(("shipped", time.time() - t))

        if "embed" in only:
            t = time.time()
            lines_.append(line("embed", "bound", counted(BOUND_EMBED, BOUND_EMBED)))
            for name in sizes:
                out, differ, _ = gather(task_embed, [(name, lo, hi) for lo, hi in slices(sizes[name], 50)])
                lines_.append(line("embed", name, counted(out, ("concluded", "fit", "agree"))))
                lines_ += [line("embed", name, "DIFFERS", d) for d in differ]
            times.append(("embed", time.time() - t))

        if "bounded" in only:
            t = time.time()
            results = dict(pending.get())
            lines_.append(line("bounded", "bound", counted(BOUND, BOUND)))
            lines_ += [line("bounded", n, results[n][0]) for n in SINGLE]
            lines_.append(line("bounded", "bound-for-two-runs", counted(BOUND_TWO_RUNS, BOUND_TWO_RUNS)))
            lines_ += [line("bounded", n, results[n][0]) for n in ("one-answer",) + TWO]
            times.append(("bounded, after the parts above", time.time() - t))
            times += [("  " + n, results[n][1]) for n in SINGLE + ("one-answer",) + TWO]

        if "search" in only:
            t = time.time()
            lines_.append(line("search", "bound", counted(BOUND_SEARCH, BOUND_SEARCH)))
            for name, size, entry in pool.imap(task_search, SEARCHES):
                what = "candidates" if name.startswith("the-place-set") else "instances"
                lines_.append(line("search", name, "none-found" if size is None else f"found {what}={size}"))
                if entry is not None:
                    found.append(entry)
            times.append(("search", time.time() - t))
    return lines_, times, found, emitted


PARTS = ("vectors", "fresh", "facts", "shipped", "embed", "bounded", "search")


def worker():
    sys.path.insert(0, str(HERE))
    reference()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--times", action="store_true")
    ap.add_argument("--only", default=",".join(PARTS))
    ap.add_argument("--jobs", type=int, default=max(1, min(12, (os.cpu_count() or 2) - 2)))
    ap.add_argument("--emit")
    args = ap.parse_args()
    only = set(args.only.split(","))
    whole = only == set(PARTS)
    if (args.check or args.write) and not whole:
        raise SystemExit("--check and --write need every part")
    worker()
    started = time.time()
    lines_, times, found, emitted = report(only, args.jobs, args.emit)
    saved = json.loads(FOUND.read_text()) if FOUND.exists() and not args.write else found
    if args.write:
        FOUND.write_text(json.dumps(found, indent=1) + "\n")
    if "search" in only:
        lines_ += replayed(found if args.write else saved)
    text = "".join(l + "\n" for l in lines_)
    sys.stdout.write(text)
    if args.times:
        for name, secs in times + [("all", time.time() - started)]:
            print(f"# {name}: {secs:.0f} s", file=sys.stderr)
    if args.emit:
        out = Path(args.emit)
        out.mkdir(parents=True, exist_ok=True)
        (out / "formal-fresh.json").write_text(json.dumps({"sets": emitted}) + "\n")
        print(f"# wrote {len(emitted)} sets to {out / 'formal-fresh.json'}", file=sys.stderr)
    bad = [l for l in lines_ if "DIFFERS" in l or "BROKEN" in l or "=NO" in l or "unknown" in l.split()]
    if args.write:
        FIGURES.write_text(text)
    if args.check and text != FIGURES.read_text():
        print("the report differs from figures.txt", file=sys.stderr)
        return 1
    if bad:
        print(f"{len(bad)} lines report a difference", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
