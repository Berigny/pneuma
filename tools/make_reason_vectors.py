#!/usr/bin/env python3
"""Generate spikes/vectors/reason/ from docs/contracts/reason.md.

The contract is the source; tools/ref/reason.py is its reference engine in
Python, standard library only. Before anything is written this script
asserts what each case of the contract claims (the held atoms, what is left
undecided, the error, the lints, and why and why not), that every outcome
is the same under shuffled rules, facts, overturn conditions, conflicts,
outranking pairs and body atoms, that removing any one part of an accepted
set changes some case of that set, and that each lint fixture gives its lint
and nothing else.

    python3 tools/make_reason_vectors.py           write the files
    python3 tools/make_reason_vectors.py --check   fail if a fresh run differs

A rule set is carried in the vectors as its TOML text, one line per string.
There are no checks against CER for this contract.
"""

import json
import random
import sys
from collections import defaultdict

from ref import reason, run

ABOUT = "docs/contracts/reason.md section 8"
SHUFFLES = 64
SEED = 20261206

T = "enum:thing"
ALL_KINDS = ("record", "seq", "period", "count", "address", "mode", "source")
THING = ("thing", ("t1", "t2", "t3", "t4"))
CHOICE = ("choice", ("one", "two", "three"))
LIMITS = (100, 100, 100)


# ---------------------------------------------------------------------------
# Writing rule sets as TOML


def q(value):
    """A TOML value: strings, lists of them and integers write as in JSON."""
    return json.dumps(value)


def inline(pairs):
    return "{ " + ", ".join(f"{k} = {v}" for k, v in pairs) + " }"


def pred(name, *args, origin="derived", writable=False, counted=False):
    pairs = [("name", q(name)), ("args", q(list(args))), ("origin", q(origin))]
    if writable:
        pairs.append(("model_writable", "true"))
    if counted:
        pairs.append(("counted", "true"))
    return inline(pairs)


def given(*names, origin="checked", args=(T,), writable=False):
    return [pred(n, *args, origin=origin, writable=writable) for n in names]


def derived(*names, args=(T,), counted=False):
    return [pred(n, *args, counted=counted) for n in names]


def rule(rule_id, head, *body, kind="default"):
    return inline([("id", q(rule_id)), ("kind", q(kind)), ("head", q(list(head))),
                   ("body", q([list(a) for a in body]))])


def overturn(over_id, targets, *body):
    return inline([("id", q(over_id)), ("targets", q(list(targets))), ("body", q([list(a) for a in body]))])


def functional(conflict_id, predicate, key, undecided=False):
    pairs = [("id", q(conflict_id)), ("predicate", q(predicate)), ("key", q(list(key)))]
    if undecided:
        pairs.append(("may_be_undecided", "true"))
    return inline(pairs)


def pair(conflict_id, a, b, key_a=(0,), key_b=(0,), undecided=False):
    pairs = [("id", q(conflict_id)), ("a", q(a)), ("b", q(b)), ("key_a", q(list(key_a))), ("key_b", q(list(key_b)))]
    if undecided:
        pairs.append(("may_be_undecided", "true"))
    return inline(pairs)


def ranks(*pairs_):
    return [inline([("higher", q(h)), ("lower", q(low))]) for h, low in pairs_]


def ruleset(name, preds, rules=(), overturns=(), conflicts=(), outranks=(), params=(), enums=(THING,),
            limits=LIMITS):
    """A rule set's TOML text as lines, in the inline form."""
    lines = [f"id = {q('pneuma-rules-' + name + '/0')}", f"engine = {q(reason.ENGINE)}"]
    if enums:
        lines.append("enums = " + inline([(n, q(list(v))) for n, v in enums]))
    if params:
        lines.append("params = " + inline(params))
    lines.append("limits = " + inline(list(zip(reason.LIMITS, (str(n) for n in limits)))))
    for key, items in (("predicate", preds), ("rule", rules), ("overturn", overturns), ("conflict", conflicts),
                       ("outranks", outranks)):
        if items:
            lines.append(f"{key} = [")
            lines += [f"  {item}," for item in items]
            lines.append("]")
    return lines


def text(lines):
    return "".join(line + "\n" for line in lines)


# ---------------------------------------------------------------------------
# The conformance sets (contract, "Cases")

X1 = ruleset("x1", given("a", "b") + derived("p", "q"),
             [rule("r1", ["p", "?t"], ["a", "?t"]), rule("r2", ["q", "?t"], ["a", "?t"], ["b", "?t"])],
             [overturn("o1", ["r1"], ["q", "?t"])])

X2 = ruleset("x2", given("a") + derived("b", "c"),
             [rule("rb", ["b", "?t"], ["a", "?t"]), rule("rc", ["c", "?t"], ["b", "?t"], kind="fixed")])

X2_CLASS = ruleset("x2-class", given("a", "b") + derived("m", "x", "y"),
                   [rule("rm", ["m", "?t"], ["b", "?t"]), rule("rx", ["x", "?t"], ["a", "?t"]),
                    rule("ry", ["y", "?t"], ["m", "?t"])],
                   conflicts=[pair("xy", "x", "y")], outranks=ranks(("ry", "rx")))

X3 = ruleset("x3", given("fx", "fy", "fz") + derived("x", "y", "z"),
             [rule("ra", ["x", "?t"], ["fx", "?t"]), rule("rb", ["y", "?t"], ["fy", "?t"]),
              rule("rc", ["z", "?t"], ["fz", "?t"])],
             conflicts=[pair("xy", "x", "y"), pair("xz", "x", "z"), pair("yz", "y", "z")],
             outranks=ranks(("ra", "rb"), ("rb", "rc")))

X4 = ruleset("x4", given("fa1", "fa2", "fa3", "fb1", "fb2") + derived("pick", args=(T, "enum:choice")),
             [rule("a1", ["pick", "?t", "one"], ["fa1", "?t"]), rule("a2", ["pick", "?t", "one"], ["fa2", "?t"]),
              rule("a3", ["pick", "?t", "one"], ["fa3", "?t"]),
              rule("b1", ["pick", "?t", "two"], ["fb1", "?t"]), rule("b2", ["pick", "?t", "two"], ["fb2", "?t"])],
             conflicts=[functional("pc", "pick", [0])],
             outranks=ranks(("a1", "b1"), ("a2", "b2")), enums=(THING, CHOICE))


def x5(undecided):
    return ruleset(
        "x5", given("a", "b", "f") + derived("x", "y", "flag") + derived("q", args=(T, "enum:answer")),
        [rule("rx", ["x", "?t"], ["a", "?t"]), rule("ry", ["y", "?t"], ["b", "?t"]),
         rule("q_yes", ["q", "?t", "yes"], ["x", "?t"]), rule("q_no", ["q", "?t", "no"], ["f", "?t"]),
         rule("flag", ["flag", "?t"], ["undecided:xy", "?t"])],
        conflicts=[pair("xy", "x", "y", undecided=undecided), functional("qc", "q", [0])],
        outranks=ranks(("q_yes", "q_no")), enums=(THING, ("answer", ("yes", "no"))))


X6 = ruleset("x6", given("a", "b") + derived("x", "y", "d"),
             [rule("ra", ["x", "?t"], ["a", "?t"]), rule("rb", ["y", "?t"], ["b", "?t"]),
              rule("rd", ["d", "?t"], ["y", "?t"])],
             conflicts=[pair("xy", "x", "y")], outranks=ranks(("ra", "rb")))


def x7(undecided):
    return ruleset("x7", given("w", "l1", "l2") + derived("x", "y"),
                   [rule("rw", ["x", "?t"], ["w", "?t"]), rule("rl1", ["y", "?t"], ["l1", "?t"]),
                    rule("rl2", ["y", "?t"], ["l2", "?t"])],
                   conflicts=[pair("xy", "x", "y", undecided=undecided)], outranks=ranks(("rw", "rl1")))


X8 = ruleset("x8", given("a", "b", "c") + derived("x", "y"),
             [rule("rf", ["x", "?t"], ["a", "?t"], kind="fixed"), rule("rd", ["y", "?t"], ["b", "?t"])],
             [overturn("o1", ["rd"], ["c", "?t"])], conflicts=[pair("xy", "x", "y")])

X9 = ruleset("x9", given("a", "b") + derived("p"),
             [rule("r1", ["p", "?t"], ["a", "?t"], kind="fixed")], [overturn("o1", ["r1"], ["b", "?t"])])

X10 = ruleset("x10", given("m") + derived("h"), [rule("rh", ["h", "?t"], ["m", "?t"])])

def chain(max_candidates):
    """Five rules in a chain, one stage each."""
    return ruleset("x11", given("a") + derived("c1", "c2", "c3", "c4", "c5"),
                   [rule("k1", ["c1", "?t"], ["a", "?t"])]
                   + [rule(f"k{i}", [f"c{i}", "?t"], [f"c{i - 1}", "?t"]) for i in range(2, 6)],
                   limits=(100, max_candidates, 100))


X11 = chain(4)
X11_AT_LIMIT = chain(5)

X13_OUTRANKS = ruleset("x13-outranks", given("a") + derived("p"), [rule("r1", ["p", "?t"], ["a", "?t"])],
                       outranks=ranks(("r1", "zz")))
X13_TARGET = ruleset("x13-target", given("a", "b") + derived("p"), [rule("r1", ["p", "?t"], ["a", "?t"])],
                     [overturn("o1", ["zz"], ["b", "?t"])])

X14 = ruleset("x14", given("a", "b") + derived("p"),
              [rule("r1", ["p", "?t"], ["a", "?t"]), rule("r1", ["p", "?t"], ["b", "?t"])])

X15 = ruleset("x15", derived("p", "q"), [rule("rp", ["p", "?t"], ["q", "?t"]), rule("rq", ["q", "?t"], ["p", "?t"])])

X16 = ruleset("x16", given("a") + derived("p", "m"), [rule("r1", ["p", "?t"], ["a", "?t"], ["m", "?t"])])
X16_UNDECLARED = ruleset("x16-undeclared", given("a") + derived("p"),
                         [rule("r1", ["p", "?t"], ["a", "?t"], ["m", "?t"])])

X17 = ruleset("x17", given("a", "b") + derived("warrant", args=(T, "enum:warrant")),
              [rule("open", ["warrant", "?t", "open"], ["a", "?t"]),
               rule("walk", ["warrant", "?t", "walk"], ["b", "?t"])],
              enums=(THING, ("warrant", ("open", "walk"))))

X18 = ruleset(
    "x18", given("a", "b", "c", "d", "e", "f", "g", "h") + given("link", args=(T, T)) + derived("x", "j")
    + derived("y", "z", args=(T, "enum:choice")),
    [rule("r1", ["x", "?t"], ["a", "?t"]),
     rule("fx", ["y", "?t", "one"], ["c", "?t"], kind="fixed"), rule("dy", ["y", "?t", "two"], ["d", "?t"]),
     rule("za", ["z", "?t", "one"], ["e", "?t"]), rule("zb", ["z", "?t", "two"], ["f", "?t"]),
     rule("zc", ["z", "?t", "three"], ["g", "?t"]),
     rule("j", ["j", "?t"], ["link", "?t", "?u"], ["h", "?u"])],
    [overturn("o1", ["r1"], ["b", "?t"])],
    [functional("ykey", "y", [0]), functional("zkey", "z", [0], undecided=True)],
    ranks(("za", "zb")), enums=(THING, CHOICE))

KIND = ("kind", ("note", "task", "event"))


def x19_params(min_n, types):
    return [("min_n", str(min_n)), ("types", inline([("enum", q("kind")), ("values", q(types))]))]


X19_PREDS = given("n", args=(T, "count")) + given("m") + derived("enough", "ready")
X19_RULES = [rule("enough", ["enough", "?t"], ["n", "?t", "?c"], ["at-least", "?c", "min_n"]),
             rule("ready", ["ready", "?t"], ["m", "?t"], ["enough", "?t"])]
X19_A = ruleset("x19", X19_PREDS, X19_RULES, params=x19_params(2, ["task", "note"]), enums=(THING, KIND))
# The same set: tables for entries, another order everywhere, comments,
# spacing, literal strings and the members of each entry reordered.
X19_B = """\
# The set of X19-a, written another way.
engine = 'pneuma-reason/0'
id     = "pneuma-rules-x19/0"

[params]
types = { values = ["note", "task"], enum = "kind" }
min_n = 2

[[rule]]
body = [["enough", "?t"], ['m', '?t']]
head = ["ready", "?t"]
kind = "default"
id = "ready"

[[rule]]
id = "enough"
kind = "default"
head = ["enough", "?t"]
body = [
  ["at-least", "?c", "min_n"],
  ["n", "?t", "?c"],
]

[limits]
max_held = 100
max_candidates = 100
max_facts = 100

[[predicate]]
name = "ready"
args = ["enum:thing"]
origin = "derived"
counted = false

[[predicate]]
origin = "checked"
name = "n"
args = ["enum:thing", "count"]

[[predicate]]
name = "enough"
origin = "derived"
args = ["enum:thing"]

[[predicate]]
name = "m"
args = ["enum:thing"]
origin = "checked"
model_writable = false

[enums]
kind = ["task", "event", "note"]
thing = ["t4", "t3", "t2", "t1"]
""".splitlines()
X19_C = ruleset("x19", X19_PREDS, X19_RULES, params=x19_params(3, ["task", "note"]), enums=(THING, KIND))

X20 = ruleset("x20", given("b", origin="inferred") + derived("item", counted=True),
              [rule("r1", ["item", "?t"], ["b", "?t"])])
X20_DERIVED = ruleset("x20-derived", given("a") + derived("mid") + derived("item", counted=True),
                      [rule("r1", ["mid", "?t"], ["a", "?t"]), rule("r2", ["item", "?t"], ["mid", "?t"])])
X20_CHECKED = ruleset("x20-checked", given("a") + given("b", origin="inferred") + derived("item", counted=True),
                      [rule("r1", ["item", "?t"], ["a", "?t"], ["b", "?t"])])

X21 = ruleset("x21", given("a") + derived("s") + derived("y", args=(T, "enum:choice")),
              [rule("rs", ["s", "?t"], ["a", "?t"]), rule("f1", ["y", "?t", "one"], ["s", "?t"], kind="fixed"),
               rule("f2", ["y", "?t", "two"], ["s", "?t"], kind="fixed")],
              conflicts=[functional("yc", "y", [0])], enums=(THING, CHOICE))
X21_HELD = ruleset("x21-held", given("a") + derived("c1", "c2"),
                   [rule("k1", ["c1", "?t"], ["a", "?t"]), rule("k2", ["c2", "?t"], ["c1", "?t"])],
                   limits=(100, 100, 1))
X21_HELD_AT_LIMIT = ruleset("x21-held", given("a") + derived("c1", "c2"),
                            [rule("k1", ["c1", "?t"], ["a", "?t"]), rule("k2", ["c2", "?t"], ["c1", "?t"])],
                            limits=(100, 100, 2))
X21_FACTS = ruleset("x21-facts", given("a") + derived("p"), [rule("r1", ["p", "?t"], ["a", "?t"])],
                    limits=(1, 100, 100))

X22 = ruleset("x22", given("g", "f") + derived("x", "y"),
              [rule("rw", ["x", "?t"], ["g", "?t"]), rule("rl", ["y", "?t"], ["f", "?t"])],
              conflicts=[pair("xy", "x", "y")], outranks=ranks(("rw", "rl")))

BIG = "9007199254740993"  # 2^53 + 1: no double holds it
X23 = ruleset("x23", given("n", args=(T, "count")) + derived("enough", args=(T, "count")) + derived("small"),
              [rule("r1", ["enough", "?t", "?c"], ["n", "?t", "?c"], ["at-least", "?c", "min_n"]),
               rule("r2", ["small", "?t"], ["n", "?t", "?c"], ["below", "?c", "cap"])],
              params=[("min_n", "2"), ("cap", q(BIG))])

X25 = ruleset("x25", given("fa", "fb", "fc") + derived("pick", args=(T, "enum:choice")),
              [rule("ra", ["pick", "?t", "one"], ["fa", "?t"]), rule("rb", ["pick", "?t", "two"], ["fb", "?t"]),
               rule("rc", ["pick", "?t", "three"], ["fc", "?t"])],
              conflicts=[functional("pc", "pick", [0], undecided=True)], outranks=ranks(("rc", "rb")),
              enums=(THING, CHOICE))

REC1, REC2 = "sha256:" + "0" * 64, "sha256:" + "f" * 64
X26 = ruleset("x26", given("k", args=ALL_KINDS) + derived("seen", "core", args=("record",)),
              [rule("r1", ["seen", "?r"], ["k", "?r", "?s", "?p", "?c", "?a", "?m", "?o"]),
               rule("r2", ["core", "?r"], ["k", "?r", "?s", "?p", "?c", "b0", "?m", "person"])], enums=())

X24 = ruleset("x24", given("score", args=(T, "enum:choice")) + derived("grade", args=(T, "enum:choice")),
              [rule("r1", ["grade", "?t", "?g"], ["score", "?t", "?g"])],
              conflicts=[functional("gc", "grade", [0])], enums=(THING, CHOICE))


def A(*atom):
    return tuple(atom)


def held(*atoms):
    return {"held": {tuple(a) for a in atoms}, "undecided": []}


def refused(*findings):
    return {"lints": [{"lint": lint, "part": part} for lint, part in findings]}


def undecided(conflict, key, rules, heads=None):
    return (conflict, tuple(key), tuple(rules), None if heads is None else tuple(tuple(h) for h in heads))


def why_by(stage, *rules):
    return ("by", stage, tuple(rules))


def refusal(*fates):
    return {"reason": "refused", "fates": list(fates)}


# Each case: name, rule set lines, facts, why atoms, why-not queries, and its
# claims. A claim of "held" is the whole held set; "undecided" the whole
# list as (conflict, key, rules); "error" the whole error; "lints" the whole
# list; "why" and "why_not" one entry per query.
CASES = [
    ("X1", X1, [A("a", "t1"), A("b", "t1")], [A("q", "t1")], [("r1", A("p", "t1"))],
     {**held(A("q", "t1")), "why": [why_by(1, "r2")],
      "why_not": [{"reason": "refused", "fates": [("overturned", "overturned_by", ["o1"])]}]}),
    ("X1-no-b", X1, [A("a", "t1")], [], [("r2", A("q", "t1"))],
     {**held(A("p", "t1")), "why_not": [{"reason": "missing", "missing": [["b", "t1"]]}]}),
    ("X2", X2, [A("a", "t1")], [A("c", "t1")], [],
     {**held(A("b", "t1"), A("c", "t1")), "stages": [["b"], ["c"]], "why": [why_by(2, "rc")]}),
    ("X2-class", X2_CLASS, [A("a", "t1"), A("b", "t1")], [], [],
     {**held(A("m", "t1"), A("y", "t1")), "stages": [["m"], ["x", "y"]]}),
    ("X2-class-a", X2_CLASS, [A("a", "t1")], [], [], held(A("x", "t1"))),
    ("X3", X3, [A("fx", "t1"), A("fy", "t1"), A("fz", "t1")], [], [("rb", A("y", "t1")), ("rc", A("z", "t1"))],
     {**held(A("x", "t1")),
      "why_not": [refusal(("outranked", "outranked_by", ["ra"])),
                  refusal(("outranked", "outranked_by", ["ra", "rb"]))]}),
    ("X3-x-z", X3, [A("fx", "t1"), A("fz", "t1")], [], [], held(A("x", "t1"))),
    ("X3-y-z", X3, [A("fy", "t1"), A("fz", "t1")], [], [], held(A("y", "t1"))),
    ("X3-z", X3, [A("fz", "t1")], [], [], held(A("z", "t1"))),
    ("X4", X4, [A("fa1", "t1"), A("fa2", "t1"), A("fa3", "t1"), A("fb1", "t1"), A("fb2", "t1")],
     [A("pick", "t1", "one")], [("b2", A("pick", "t1", "two"))],
     {**held(A("pick", "t1", "one")), "why": [why_by(1, "a1", "a2", "a3")],
      "why_not": [refusal(("outranked", "outranked_by", ["a1", "a2"]))]}),
    ("X4-a3-b1", X4, [A("fa3", "t1"), A("fb1", "t1")], [], [],
     {"held": set(), "undecided": [undecided("pc", ["t1"], ["a3", "b1"])]}),
    ("X4-a1-b2", X4, [A("fa1", "t1"), A("fb2", "t1")], [], [],
     {"held": set(), "undecided": [undecided("pc", ["t1"], ["a1", "b2"])]}),
    ("X4-b1", X4, [A("fb1", "t1")], [], [], held(A("pick", "t1", "two"))),
    ("X4-b2", X4, [A("fb2", "t1")], [], [], held(A("pick", "t1", "two"))),
    ("X5", x5(True), [A("a", "t1"), A("b", "t1"), A("f", "t1")], [A("undecided:xy", "t1"), A("flag", "t1")],
     [("q_yes", A("q", "t1", "yes"))],
     {"held": {A("q", "t1", "no"), A("flag", "t1")},
      "undecided": [undecided("xy", ["t1"], ["rx", "ry"], [A("x", "t1"), A("y", "t1")])],
      "stages": [["x", "y"], ["flag", "q"]],
      "why": [("undecided", 1, ("rx", "ry")), why_by(2, "flag")],
      "why_not": [{"reason": "missing", "missing": [["x", "t1"]]}]}),
    ("X5-a", x5(True), [A("a", "t1"), A("f", "t1")], [], [("q_no", A("q", "t1", "no"))],
     {**held(A("x", "t1"), A("q", "t1", "yes")), "why_not": [refusal(("outranked", "outranked_by", ["q_yes"]))]}),
    ("X5-strict", x5(False), [], [], [], refused(("unranked-conflict", "conflict:xy"))),
    ("X6", X6, [A("a", "t1"), A("b", "t1")], [], [("rd", A("d", "t1"))],
     {**held(A("x", "t1")), "why_not": [{"reason": "missing", "missing": [["y", "t1"]]}]}),
    ("X6-b", X6, [A("b", "t1")], [], [], held(A("y", "t1"), A("d", "t1"))),
    ("X7", x7(True), [A("w", "t1"), A("l1", "t1"), A("l2", "t1")], [], [("rw", A("x", "t1"))],
     {"held": set(), "undecided": [undecided("xy", ["t1"], ["rl1", "rl2", "rw"])],
      "why_not": [refusal(("undecided", "against", ["rl1", "rl2"]))]}),
    ("X7-w-l1", x7(True), [A("w", "t1"), A("l1", "t1")], [], [], held(A("x", "t1"))),
    ("X7-l1", x7(True), [A("l1", "t1")], [], [], held(A("y", "t1"))),
    ("X7-l2", x7(True), [A("l2", "t1")], [], [], held(A("y", "t1"))),
    ("X7-strict", x7(False), [], [], [], refused(("unranked-conflict", "conflict:xy"))),
    ("X8", X8, [A("a", "t1"), A("b", "t1")], [], [("rd", A("y", "t1"))],
     {**held(A("x", "t1")), "why_not": [refusal(("blocked", "blocked_by", ["rf"]))]}),
    ("X8-b", X8, [A("b", "t1")], [], [], held(A("y", "t1"))),
    ("X8-c", X8, [A("a", "t1"), A("b", "t1"), A("c", "t1")], [], [("rd", A("y", "t1"))],
     {**held(A("x", "t1")), "why_not": [refusal(("overturned", "overturned_by", ["o1"]))]}),
    ("X8-b-c", X8, [A("b", "t1"), A("c", "t1")], [], [], held()),
    ("X9", X9, [], [], [], refused(("overturn-on-fixed", "overturn:o1"))),
    ("X10", X10, [], [], [("rh", A("h", "t1"))],
     {**held(), "stages": [["h"]], "why_not": [{"reason": "missing", "missing": [["m", "t1"]]}]}),
    ("X10-m", X10, [A("m", "t1")], [A("h", "t1")], [], {**held(A("h", "t1")), "why": [why_by(1, "rh")]}),
    ("X11", X11, [A("a", "t1")], [], [], {"error": {"code": "limit", "limit": "max_candidates", "stage": 5}}),
    ("X11-at-limit", X11_AT_LIMIT, [A("a", "t1")], [], [],
     held(A("c1", "t1"), A("c2", "t1"), A("c3", "t1"), A("c4", "t1"), A("c5", "t1"))),
    ("X13-outranks", X13_OUTRANKS, [], [], [], refused(("unknown-rule", "outranks:r1>zz"))),
    ("X13-target", X13_TARGET, [], [], [], refused(("unknown-rule", "overturn:o1"))),
    ("X14", X14, [], [], [], refused(("duplicate-id", "rule:r1"))),
    ("X15", X15, [], [], [], refused(("loop", "predicate:p"), ("loop", "predicate:q"))),
    ("X16", X16, [], [], [], refused(("unknown-predicate", "rule:r1"))),
    ("X16-undeclared", X16_UNDECLARED, [], [], [], refused(("unknown-predicate", "rule:r1"))),
    ("X17", X17, [A("a", "t1"), A("b", "t1")], [], [],
     held(A("warrant", "t1", "open"), A("warrant", "t1", "walk"))),
    ("X17-a", X17, [A("a", "t1")], [], [], held(A("warrant", "t1", "open"))),
    ("X17-b", X17, [A("b", "t1")], [], [], held(A("warrant", "t1", "walk"))),
    ("X18", X18,
     [A("a", "t1"), A("b", "t1"), A("a", "t2"), A("c", "t1"), A("d", "t1"), A("d", "t2"), A("e", "t1"),
      A("f", "t1"), A("f", "t2"), A("g", "t2"), A("link", "t1", "t2"), A("link", "t2", "t1"), A("h", "t1")],
     [A("x", "t2"), A("a", "t1"), A("z", "t2", "two"), A("undecided:zkey", "t2"), A("y", "t1", "one")],
     [("r1", A("x", "t1")), ("dy", A("y", "t1", "two")), ("zb", A("z", "t1", "two")), ("zb", A("z", "t2", "two")),
      ("j", A("j", "t1")), ("j", A("j", "t3")), ("fx", A("y", "t1", "one")), ("r1", A("y", "t1", "one")),
      ("r1", A("x", "?t")), ("nope", A("x", "t1"))],
     {"held": {A("x", "t2"), A("y", "t1", "one"), A("y", "t2", "two"), A("z", "t1", "one"), A("j", "t2")},
      "undecided": [undecided("zkey", ["t2"], ["zb", "zc"])],
      "why": [why_by(1, "r1"), ("given",), None, ("undecided", 1, ("zb", "zc")), why_by(1, "fx")],
      "why_not": [refusal(("overturned", "overturned_by", ["o1"])), refusal(("blocked", "blocked_by", ["fx"])),
                  refusal(("outranked", "outranked_by", ["za"])), refusal(("undecided", "against", ["zc"])),
                  {"reason": "no-joint-match"}, {"reason": "missing", "missing": [["link", "t3", "?u"]]},
                  {"reason": "held"}, {"reason": "head-mismatch"}, {"reason": "head-mismatch"},
                  {"reason": "no-such-rule"}]}),
    ("X19-a", X19_A, [A("n", "t1", "2"), A("n", "t2", "3"), A("m", "t1"), A("m", "t2")], [], [],
     held(A("enough", "t1"), A("enough", "t2"), A("ready", "t1"), A("ready", "t2"))),
    ("X19-b", X19_B, [A("n", "t1", "2"), A("n", "t2", "3"), A("m", "t1"), A("m", "t2")], [], [],
     held(A("enough", "t1"), A("enough", "t2"), A("ready", "t1"), A("ready", "t2"))),
    ("X19-c", X19_C, [A("n", "t1", "2"), A("n", "t2", "3"), A("m", "t1"), A("m", "t2")], [], [],
     held(A("enough", "t2"), A("ready", "t2"))),
    ("X20", X20, [], [], [], refused(("inferred-only-counted", "rule:r1"))),
    ("X20-checked", X20_CHECKED, [A("a", "t1"), A("b", "t1")], [], [], held(A("item", "t1"))),
    ("X20-derived", X20_DERIVED, [A("a", "t1")], [], [], held(A("mid", "t1"), A("item", "t1"))),
    ("X21", X21, [A("a", "t1")], [], [], {"error": {"code": "fixed-conflict", "stage": 2, "rules": ["f1", "f2"]}}),
    ("X21-held", X21_HELD, [A("a", "t1")], [], [], {"error": {"code": "limit", "limit": "max_held", "stage": 2}}),
    ("X21-held-at-limit", X21_HELD_AT_LIMIT, [A("a", "t1")], [], [], held(A("c1", "t1"), A("c2", "t1"))),
    ("X21-facts", X21_FACTS, [A("a", "t1"), A("a", "t2")], [], [],
     {"error": {"code": "limit", "limit": "max_facts", "stage": 0}}),
    ("X21-facts-ok", X21_FACTS, [A("a", "t1"), A("a", "t1")], [], [], held(A("p", "t1"))),
    ("X22", X22, [A("f", "t1")], [], [], held(A("y", "t1"))),
    ("X22-g", X22, [A("f", "t1"), A("g", "t1")], [], [], held(A("x", "t1"))),
    ("X23", X23, [A("n", "t1", "1"), A("n", "t2", "2"), A("n", "t3", "9007199254740992"), A("n", "t4", BIG)], [],
     [("r1", A("enough", "t1", "1")), ("r2", A("small", "t4"))],
     {**held(A("enough", "t2", "2"), A("enough", "t3", "9007199254740992"), A("enough", "t4", BIG),
             A("small", "t1"), A("small", "t2"), A("small", "t3")),
      "why_not": [{"reason": "missing", "missing": [["at-least", "1", "min_n"]]}, {"reason": "no-joint-match"}]}),
    ("X24", X24, [A("score", "t1", "one"), A("score", "t1", "two"), A("score", "t2", "one")], [],
     [("r1", A("grade", "t1", "one"))],
     {"held": {A("grade", "t2", "one")},
      "undecided": [undecided("gc", ["t1"], ["r1"], [A("grade", "t1", "one"), A("grade", "t1", "two")])],
      "why_not": [refusal(("undecided", "against", ["r1"]))]}),
    ("X25", X25, [A("fa", "t1"), A("fb", "t1"), A("fc", "t1")], [],
     [("ra", A("pick", "t1", "one")), ("rb", A("pick", "t1", "two")), ("rc", A("pick", "t1", "three"))],
     {"held": set(),
      "undecided": [undecided("pc", ["t1"], ["ra", "rb", "rc"], [A("pick", "t1", "one"), A("pick", "t1", "three")])],
      "why_not": [refusal(("undecided", "against", ["rb", "rc"])), refusal(("outranked", "outranked_by", ["rc"])),
                  refusal(("undecided", "against", ["ra"]))]}),
    ("X25-a-b", X25, [A("fa", "t1"), A("fb", "t1")], [], [],
     {"held": set(), "undecided": [undecided("pc", ["t1"], ["ra", "rb"])]}),
    ("X25-b-c", X25, [A("fb", "t1"), A("fc", "t1")], [], [], held(A("pick", "t1", "three"))),
    ("X26", X26,
     [A("k", REC1, "0", "7", "3", "b0", "Text", "person"),
      A("k", REC2, "18446744073709551616", "0", "0", "b26-s26-s26", "Actions", "model")], [], [],
     held(A("seen", REC1), A("seen", REC2), A("core", REC1))),
]

# X12: the removal of each part, recorded for two sets.
REMOVALS = [("X12-x5", "X5"), ("X12-x18", "X18")]

# The hand mutants of foundation 5.2, each with the case that must fail
# (contract, "Mutants"). F1.4 adds them to tools/hand_mutants.toml against
# the crate's tests.
HAND_MUTANTS = [
    ("a default rule made fixed", "X5-a",
     '  { id = "q_no", kind = "default", head = ["q", "?t", "no"], body = [["f", "?t"]] },',
     '  { id = "q_no", kind = "fixed", head = ["q", "?t", "no"], body = [["f", "?t"]] },'),
    ("an outranking pair reversed", "X3", '  { higher = "ra", lower = "rb" },', '  { higher = "rb", lower = "ra" },'),
    ("a conflict key widened", "X24", '  { id = "gc", predicate = "grade", key = [0] },',
     '  { id = "gc", predicate = "grade", key = [0, 1] },'),
    ("a parameter moved by one", "X23", f'params = {{ min_n = 2, cap = "{BIG}" }}',
     f'params = {{ min_n = 3, cap = "{BIG}" }}'),
]


# ---------------------------------------------------------------------------
# The lint fixtures and the refusals before a run (contract, "Cases")

BASE = given("a", "b") + derived("p", "q")

LINT_CASES = [
    ("L1", ruleset("l1", BASE, [rule("r1", ["zz", "?t"], ["a", "?t"])]), [("unknown-predicate", "rule:r1")]),
    ("L1-conflict", ruleset("l1", BASE, [rule("r1", ["p", "?t"], ["a", "?t"])],
                            conflicts=[functional("c1", "zz", [0])]), [("unknown-predicate", "conflict:c1")]),
    ("L1-undecided", ruleset("l1", BASE, [rule("r1", ["p", "?t"], ["undecided:nope", "?t"])]),
     [("unknown-predicate", "rule:r1")]),
    ("L1-overturn", ruleset("l1", BASE, [rule("r1", ["p", "?t"], ["a", "?t"])],
                            [overturn("o1", ["r1"], ["q", "?t"])]), [("unknown-predicate", "overturn:o1")]),
    ("L2", ruleset("l2", BASE, [rule("r1", ["a", "?t"], ["b", "?t"])]), [("derived-and-given", "predicate:a")]),
    ("L3", ruleset("l3", BASE, [rule("rp", ["p", "?t"], ["a", "?t"]), rule("rq", ["q", "?t"], ["p", "?t"])],
                   [overturn("o1", ["rp"], ["q", "?t"])]), [("loop", "predicate:p"), ("loop", "predicate:q")]),
    ("L4", ruleset("l4", BASE, [rule("dup", ["p", "?t"], ["a", "?t"])], conflicts=[functional("dup", "p", [0])]),
     [("duplicate-id", "conflict:dup"), ("duplicate-id", "rule:dup")]),
    ("L4-outranks", ruleset("l4", BASE, [rule("r1", ["p", "?t"], ["a", "?t"]), rule("r2", ["q", "?t"], ["a", "?t"])],
                            outranks=ranks(("r1", "r2"), ("r1", "r2"))), [("duplicate-id", "outranks:r1>r2")]),
    ("L5", ruleset("l5", BASE, [rule("r1", ["p", "?t"], ["a", "?t"])], [overturn("o1", ["r1", "zz"], ["b", "?t"])]),
     [("unknown-rule", "overturn:o1")]),
    ("L6", ruleset("l6", BASE, [rule("r1", ["p", "?t"], ["a", "?t"]), rule("r2", ["q", "?t"], ["a", "?t"])],
                   outranks=ranks(("r1", "r2"), ("r2", "r1"))),
     [("outranking-cycle", "rule:r1"), ("outranking-cycle", "rule:r2")]),
    ("L7", ruleset("l7", BASE, [rule("r1", ["p", "?t"], ["a", "?t"], kind="fixed")],
                   [overturn("o1", ["r1"], ["b", "?t"])]), [("overturn-on-fixed", "overturn:o1")]),
    ("L8", ruleset("l8", given("a") + derived("p", args=(T, T)), [rule("r1", ["p", "?t", "?u"], ["a", "?t"])]),
     [("head-var-unbound", "rule:r1")]),
    ("L9", ruleset("l9", given("b", origin="inferred") + derived("item", counted=True),
                   [rule("r1", ["item", "?t"], ["b", "?t"])]), [("inferred-only-counted", "rule:r1")]),
    ("L9-derived", ruleset("l9", given("b", origin="inferred") + derived("mid") + derived("item", counted=True),
                           [rule("r1", ["mid", "?t"], ["b", "?t"]), rule("r2", ["item", "?t"], ["mid", "?t"])]),
     [("inferred-only-counted", "rule:r2")]),
    ("L10", ruleset("l10", given("a") + given("b", origin="inferred", writable=True) + derived("p"),
                    [rule("r1", ["p", "?t"], ["a", "?t"])], [overturn("o1", ["r1"], ["b", "?t"])]),
     [("overturn-reads-model-writable", "overturn:o1")]),
    ("L10-derived", ruleset("l10", given("a") + given("b", origin="inferred", writable=True) + derived("p", "m"),
                            [rule("r1", ["p", "?t"], ["a", "?t"]), rule("rm", ["m", "?t"], ["a", "?t"], ["b", "?t"])],
                            [overturn("o1", ["r1"], ["m", "?t"])]),
     [("overturn-reads-model-writable", "overturn:o1")]),
    ("L11", ruleset("l11", BASE, [rule("rp", ["p", "?t"], ["a", "?t"]), rule("rq", ["q", "?t"], ["p", "?t"])],
                    conflicts=[pair("pq", "p", "q")], outranks=ranks(("rp", "rq"))),
     [("conflict-across-stages", "conflict:pq")]),
    ("L11-given", ruleset("l11", BASE, [rule("rp", ["p", "?t"], ["b", "?t"])], conflicts=[pair("ap", "a", "p")]),
     [("conflict-across-stages", "conflict:ap")]),
    ("L12", ruleset("l12", BASE, [rule("rp", ["p", "?t"], ["a", "?t"]), rule("rq", ["q", "?t"], ["a", "?t"])],
                    conflicts=[pair("pq", "p", "q")]), [("unranked-conflict", "conflict:pq")]),
]

# L13: several lints at once, in the order of LINTS, and the set less each.
L13 = ruleset("l13", given("a", "b") + derived("p", args=(T, T)) + derived("q"),
              [rule("ra", ["a", "?t"], ["b", "?t"]), rule("rp", ["p", "?t", "?u"], ["a", "?t"]),
               rule("rq", ["q", "?t"], ["a", "?t"]), rule("rr", ["q", "?t"], ["b", "?t"]),
               rule("rs", ["q", "?t"], ["zz", "?t"])],
              conflicts=[functional("pc", "p", [0])])
L13_LINTS = [("unknown-predicate", "rule:rs"), ("derived-and-given", "predicate:a"), ("head-var-unbound", "rule:rp")]

GOOD = ruleset("p", given("a") + given("n", args=(T, "count")) + given("k", args=ALL_KINDS) + derived("p"),
               [rule("r1", ["p", "?t"], ["a", "?t"])], params=[("min_n", "2")])


def edit(lines, old, new):
    """The lines with one line replaced; the old line must be there once."""
    found = [i for i, line in enumerate(lines) if line == old]
    if len(found) != 1:
        raise SystemExit(f"edit: {old!r} is on {len(found)} lines")
    out = list(lines)
    out[found[0]:found[0] + 1] = new if isinstance(new, list) else [new]
    return out


RULE_LINE = "  " + rule("r1", ["p", "?t"], ["a", "?t"]) + ","


def with_rule(*body, head=("p", "?t")):
    return edit(GOOD, RULE_LINE, "  " + rule("r1", list(head), *body) + ",")


LOAD_CASES = [
    ("P1", edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "pneuma-rules-p/0'), ["not-toml"]),
    ("P2", edit(GOOD, RULE_LINE, '  { id = "r1", kind = "default", head = ["p", "?t"], body = [["a", "?t"]], '
                                 'note = "x" },'), ["unknown-member"]),
    ("P3", edit(GOOD, RULE_LINE, '  { id = "r1", kind = "default", head = ["p", "?t"] },'), ["missing-member"]),
    ("P4", edit(GOOD, RULE_LINE, '  { id = "r1", kind = 1, head = ["p", "?t"], body = [["a", "?t"]] },'),
     ["wrong-type"]),
    ("P4-float", edit(GOOD, "params = { min_n = 2 }", "params = { min_n = 2.0 }"), ["wrong-type"]),
    ("P5", edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "rules-p/0"'), ["bad-id"]),
    ("P6", edit(GOOD, 'engine = "pneuma-reason/0"', 'engine = "pneuma-reason/1"'), ["wrong-engine"]),
    ("P7", edit(GOOD, RULE_LINE, '  { id = "R1", kind = "default", head = ["p", "?t"], body = [["a", "?t"]] },'),
     ["bad-name"]),
    ("P7-reserved", edit(GOOD, '  { name = "n", args = ["enum:thing", "count"], origin = "checked" },',
                         '  { name = "below", args = ["enum:thing", "count"], origin = "checked" },'), ["bad-name"]),
    ("P8", edit(GOOD, '  { name = "n", args = ["enum:thing", "count"], origin = "checked" },',
                '  { name = "n", args = ["enum:thing", "enum:colour"], origin = "checked" },'), ["bad-kind"]),
    ("P9", with_rule(["a", "t9"]), ["bad-value"]),
    ("P9-enum-list", edit(GOOD, "params = { min_n = 2 }",
                          'params = { min_n = 2, some = { enum = "thing", values = ["t9"] } }'), ["bad-value"]),
    ("P9-address", with_rule(["a", "?t"], ["k", "?r", "?s", "?p", "?c", "b0-s1", "?m", "?o"]), ["bad-value"]),
    ("P10", edit(GOOD, '  { name = "a", args = ["enum:thing"], origin = "checked" },',
                 ['  { name = "a", args = ["enum:thing"], origin = "checked" },',
                  '  { name = "a", args = ["enum:thing"], origin = "inferred" },']), ["duplicate"]),
    ("P11", with_rule(["a", "?t", "?t"]), ["bad-atom"]),
    ("P12", with_rule(["a", "?t"], ["n", "t1", "?t"]), ["kind-mismatch"]),
    ("P12-comparison", with_rule(["a", "?t"], ["at-least", "?t", "min_n"]), ["kind-mismatch"]),
    ("P12-pair", GOOD + ['conflict = [{ id = "c1", a = "a", b = "n", key_a = [0], key_b = [1] }]'],
     ["kind-mismatch"]),
    ("P13", with_rule(["a", "?t"], ["at-least", "?c", "min_n"]), ["unbound-comparison"]),
    ("P14", with_rule(["n", "?t", "?c"], ["at-least", "?c", "max_n"]), ["unknown-param"]),
    ("P15", GOOD + ['conflict = [{ id = "c1", predicate = "p", key = [1] }]'], ["bad-key"]),
    ("P16", edit(edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "rules-p/0"'), 'engine = "pneuma-reason/0"',
                 'engine = "pneuma-reason/1"'), ["bad-id", "wrong-engine"]),
    ("P17", edit(with_rule(["n", "?t", "?c"], ["at-least", "?c", "max_n"]), 'id = "pneuma-rules-p/0"',
                 'id = "rules-p/0"'), ["bad-id"]),
]

FACT_CASES = [
    ("P18", ["zz", "t1"], "unknown-predicate"),
    ("P19", ["p", "t1"], "not-given"),
    ("P19-arity", ["p", "t1", "t2"], "not-given"),
    ("P20", ["a"], "bad-atom"),
    ("P21", ["a", "t9"], "bad-value"),
    ("P21-record", ["k", "sha256:" + "0" * 63, "0", "0", "0", "b0", "Text", "person"], "bad-value"),
    ("P21-seq", ["k", "sha256:" + "0" * 64, "01", "0", "0", "b0", "Text", "person"], "bad-value"),
    ("P21-address", ["k", "sha256:" + "0" * 64, "0", "0", "0", "b0-s1", "Text", "person"], "bad-value"),
    ("P21-address-27", ["k", "sha256:" + "0" * 64, "0", "0", "0", "b27", "Text", "person"], "bad-value"),
    ("P21-mode", ["k", "sha256:" + "0" * 64, "0", "0", "0", "b0", "text", "person"], "bad-value"),
    ("P21-source", ["k", "sha256:" + "0" * 64, "0", "0", "0", "b0", "Text", "system"], "bad-value"),
]


# ---------------------------------------------------------------------------
# Running a case


def facts_of(facts):
    return [list(a) for a in facts]


def evaluate(rs, facts, why=(), why_not=()):
    """A case's expect: the set's id, hash and lints, and when it is
    accepted the run (or its error), why and why not."""
    findings = reason.check(rs)
    out = {"id": rs.id, "hash": reason.digest(rs), "lints": findings}
    if findings:
        if why or why_not:
            raise SystemExit(f"{rs.id}: a refused set has no why or why not")
        return out
    cs = reason.compile_set(rs)
    try:
        r = reason.run(cs, facts)
    except reason.RunError as err:
        out["run"] = {"error": err.detail}
        if why or why_not:
            raise SystemExit(f"{rs.id}: a run that failed has no why or why not")
        return out
    out["run"] = r.to_json()
    if why:
        out["why"] = [reason.why(r, a) for a in why]
    if why_not:
        out["why_not"] = [reason.why_not(r, rule_id, head) for rule_id, head in why_not]
    return out


def summary(rs, facts):
    """What X12 compares: the lints, and the held atoms, undecided records
    or error of an accepted set's run."""
    findings = reason.check(rs)
    out = {"lints": findings}
    if not findings:
        try:
            r = reason.run(reason.compile_set(rs), facts)
        except reason.RunError as err:
            out["run"] = {"error": err.detail}
        else:
            out["run"] = {"held": [list(a) for a in r.held()], "undecided": r.undecided()}
    return out


def shuffled(rs, rng):
    def sh(items):
        items = list(items)
        rng.shuffle(items)
        return tuple(items)

    params = [(n, v if v[0] != "enum" else ("enum", v[1], sh(v[2]))) for n, v in rs.params]
    return reason.RuleSet(
        rs.id, rs.engine, sh((n, sh(v)) for n, v in rs.enums), sh(params), sh(rs.predicates),
        sh(reason.Rule(r.id, r.kind, r.head, sh(r.body)) for r in rs.rules),
        sh(reason.Overturn(o.id, sh(o.targets), sh(o.body)) for o in rs.overturns),
        sh(rs.conflicts), sh(rs.outranks), rs.limits)


def reversed_set(rs):
    def rv(items):
        return tuple(reversed(tuple(items)))

    return reason.RuleSet(
        rs.id, rs.engine, rv((n, rv(v)) for n, v in rs.enums), rv(rs.params), rv(rs.predicates),
        rv(reason.Rule(r.id, r.kind, r.head, rv(r.body)) for r in rs.rules),
        rv(reason.Overturn(o.id, rv(o.targets), rv(o.body)) for o in rs.overturns),
        rv(rs.conflicts), rv(rs.outranks), rs.limits)


class Failed(Exception):
    pass


def require(ok, what):
    if not ok:
        raise Failed(what)


def assert_claims(name, expect, claims):
    """The contract's claims for one case."""
    lints = [(f["lint"], f["part"]) for f in expect["lints"]]
    if "lints" in claims:
        require(lints == [(f["lint"], f["part"]) for f in claims["lints"]], f"{name}: lints {lints}")
        require("run" not in expect, f"{name}: a refused set ran")
        return
    require(not lints, f"{name}: refused with {lints}")
    result = expect["run"]
    if "error" in claims:
        require(result == {"error": claims["error"]}, f"{name}: run {result}")
        return
    require("error" not in result, f"{name}: failed with {result.get('error')}")
    got = {tuple(a) for a in result["held"]}
    require(got == claims["held"], f"{name}: held {sorted(got)}")
    records = [(u["conflict"], tuple(u["key"]), tuple(u["rules"]), tuple(tuple(h) for h in u["heads"]))
               for u in result["undecided"]]
    want = claims["undecided"]
    require(len(records) == len(want), f"{name}: undecided {records}")
    for (c, key, rules, heads), (wc, wkey, wrules, wheads) in zip(records, want):
        require((c, key, rules) == (wc, wkey, wrules) and (wheads is None or heads == wheads),
                f"{name}: undecided {records}")
    if "stages" in claims:
        require([st["predicates"] for st in result["trace"]] == claims["stages"], f"{name}: stages")
    for got_why, want_why in zip(expect.get("why", []), claims.get("why", [])):
        if want_why is None:
            require(got_why is None, f"{name}: why {got_why}")
        elif want_why[0] == "given":
            require(got_why == {"given": True}, f"{name}: why {got_why}")
        elif want_why[0] == "by":
            require(got_why is not None and got_why.get("stage") == want_why[1]
                    and tuple(b["rule"] for b in got_why["by"]) == want_why[2], f"{name}: why {got_why}")
        else:
            require(got_why is not None and got_why.get("stage") == want_why[1]
                    and tuple(got_why["undecided"]["rules"]) == want_why[2], f"{name}: why {got_why}")
    require(len(expect.get("why", [])) == len(claims.get("why", [])), f"{name}: why claims")
    got_not = expect.get("why_not", [])
    require(len(got_not) == len(claims.get("why_not", [])), f"{name}: why-not claims")
    for got, want in zip(got_not, claims.get("why_not", [])):
        if want["reason"] == "refused":
            fates = [(c["fate"], key, c.get(key)) for c in got.get("candidates", [])
                     for key in ("overturned_by", "blocked_by", "outranked_by", "against") if key in c]
            require(got["reason"] == "refused" and fates == [(f, k, v) for f, k, v in want["fates"]],
                    f"{name}: why not {got}")
        else:
            require(got == want, f"{name}: why not {got}")


def build_conformance():
    cases = []
    sets = defaultdict(list)  # hash -> [(name, rs, facts)] of accepted sets
    expects = {}
    for name, lines, facts, why, why_not, claims in CASES:
        rs = reason.parse_toml(text(lines))
        expect = evaluate(rs, facts, why, why_not)
        assert_claims(name, expect, claims)
        # The same outcome under reversed and shuffled order.
        rng = random.Random(f"{SEED}-{name}")
        variants = [(reversed_set(rs), list(reversed(facts)))]
        for _ in range(SHUFFLES):
            f = list(facts)
            rng.shuffle(f)
            variants.append((shuffled(rs, rng), f))
        for other, f in variants:
            require(evaluate(other, f, why, why_not) == expect, f"{name}: order changed the outcome")
        if not expect["lints"]:
            sets[expect["hash"]].append((name, rs, facts))
        expects[name] = (rs, facts)
        case = {"name": name, "input": {"rules": list(lines), "facts": facts_of(facts)}}
        if why:
            case["input"]["why"] = facts_of(why)
        if why_not:
            case["input"]["why_not"] = [{"rule": r, "head": list(h)} for r, h in why_not]
        case["expect"] = expect
        cases.append(case)

    # X19: the two texts of one set give one id and hash; a parameter moved
    # by one gives another hash.
    by_name = {c["name"]: c["expect"] for c in cases}
    require(by_name["X19-a"]["hash"] == by_name["X19-b"]["hash"], "X19: the two texts differ in hash")
    require(by_name["X19-a"]["id"] == by_name["X19-b"]["id"] == by_name["X19-c"]["id"], "X19: ids")
    require(by_name["X19-a"]["hash"] != by_name["X19-c"]["hash"], "X19: a parameter change kept the hash")

    # X12: removing any one part of an accepted set changes some case of it.
    for digest_, group in sorted(sets.items()):
        rs = group[0][1]
        for part in reason.parts(rs):
            less = reason.without(rs, part)
            require(all(f["lint"] != "unknown-rule" for f in reason.check(less)),
                    f"X12: removing {part} from {rs.id} leaves an unknown rule")
            require(part not in reason.parts(less) and all(o.targets for o in less.overturns),
                    f"X12: removing {part} from {rs.id} leaves it, or an overturn condition with no target")
            changed = [n for n, s, f in group if summary(less, f) != summary(s, f)]
            require(changed, f"X12: removing {part} from {rs.id} ({', '.join(n for n, _, _ in group)}) "
                             "changes no case")

    for what, name, old, new in HAND_MUTANTS:
        _, lines, facts, *_ = next(c for c in CASES if c[0] == name)
        mutant = reason.parse_toml(text(edit(lines, old, new)))
        require(summary(mutant, facts) != summary(reason.parse_toml(text(lines)), facts),
                f"{name}: survives {what}")

    for name, of in REMOVALS:
        rs, facts = expects[of]
        lines = next(lines for n, lines, *_ in CASES if n == of)
        without = []
        for part in reason.parts(rs):
            less = reason.without(rs, part)
            entry = {"part": part, "parts": reason.parts(less), **summary(less, facts)}
            without.append(entry)
        cases.append({"name": name, "input": {"rules": list(lines), "facts": facts_of(facts)},
                      "expect": {"parts": reason.parts(rs), "without": without}})
    return {"about": ABOUT, "contract": "reason", "version": "1", "cases": cases}


def build_lints():
    cases = []
    named = set()
    for name, lines, want in LINT_CASES:
        rs = reason.parse_toml(text(lines))
        findings = reason.check(rs)
        require([(f["lint"], f["part"]) for f in findings] == want, f"{name}: lints {findings}")
        lint = want[0][0]
        require({f["lint"] for f in findings} == {lint}, f"{name}: more than one lint")
        require(reason.check(rs, without=lint) == [], f"{name}: the set less {lint} still fails")
        require(reason.LINTS.index(lint) + 1 == int(name[1:].split("-")[0]), f"{name}: numbered by LINTS")
        for other in (reversed_set(rs), shuffled(rs, random.Random(f"{SEED}-{name}"))):
            require(reason.check(other) == findings, f"{name}: order changed the lints")
        named.add(lint)
        cases.append({"name": name, "input": {"rules": list(lines)}, "expect": {"lints": findings}})
    require(named == set(reason.LINTS), f"no fixture for {sorted(set(reason.LINTS) - named)}")

    rs = reason.parse_toml(text(L13))
    findings = reason.check(rs)
    require([(f["lint"], f["part"]) for f in findings] == L13_LINTS, f"L13: lints {findings}")
    without = []
    for lint in reason.LINTS:
        if any(f["lint"] == lint for f in findings):
            rest = reason.check(rs, without=lint)
            require(rest == [f for f in findings if f["lint"] != lint], f"L13: without {lint}")
            without.append({"lint": lint, "lints": rest})
    cases.append({"name": "L13", "input": {"rules": list(L13)}, "expect": {"lints": findings, "without": without}})

    codes = set()
    for name, lines, want in LOAD_CASES:
        try:
            reason.parse_toml(text(lines))
        except reason.LoadError as err:
            got = err.codes
        else:
            got = []
        require(got == want, f"{name}: load {got}")
        codes.update(got)
        cases.append({"name": name, "input": {"rules": list(lines)}, "expect": {"load": got}})
    require(codes == set(reason.LOAD_ERRORS), f"no load case for {sorted(set(reason.LOAD_ERRORS) - codes)}")
    require(reason.check(reason.parse_toml(text(GOOD))) == [], "the base of the P cases is refused")

    cs = reason.compile_set(reason.parse_toml(text(GOOD)))
    codes = set()
    for name, fact, want in FACT_CASES:
        got = reason.fact_error(cs, fact)
        require(got == want, f"{name}: fact {got}")
        try:
            reason.run(cs, [fact])
        except reason.FactError as err:
            require(err.code == want, f"{name}: run refused with {err.code}")
        else:
            require(False, f"{name}: the run took the fact")
        codes.add(got)
        cases.append({"name": name, "input": {"rules": list(GOOD), "fact": fact}, "expect": {"fact": got}})
    require(codes == set(reason.FACT_ERRORS), "a fact code has no case")
    return {"about": ABOUT, "contract": "reason", "version": "1", "cases": cases}


def build():
    # F1.1b adds random.json and hash.json here, from the same engine.
    try:
        return {"conformance.json": build_conformance(), "lints.json": build_lints()}
    except Failed as err:
        raise SystemExit(f"reason: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "reason", build, errors=()))
