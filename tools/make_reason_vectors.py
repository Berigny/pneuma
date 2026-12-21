#!/usr/bin/env python3
"""Generate spikes/vectors/reason/ from docs/contracts/reason.md.

The contract is the source; tools/ref/reason.py is its reference engine in
Python, standard library only. Before anything is written this script
asserts what each case of the contract claims (the held atoms, what is left
undecided, the error, the lints, and why and why not), that every outcome
is the same under shuffled rules, facts, overturn conditions, conflicts,
outranking pairs and body atoms, that removing any one part of an accepted
set changes some case of that set, and that each lint fixture gives its lint
and nothing else. It draws 2,000 small rule sets from seeded streams for
random.json and asserts their bounds, their order independence and their
tally; and it writes one set in many TOML texts, and with each part changed,
for hash.json, asserting which texts share one hash.

    python3 tools/make_reason_vectors.py           write the files
    python3 tools/make_reason_vectors.py --check   fail if a fresh run differs

A rule set is carried in the vectors as its TOML text, one line per string.
"""

import copy
import json
import random
import re
import sys
import tomllib
from collections import defaultdict

from ref import reason, run
from ref.cases import cells, covers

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


def request(*names, args=(T,)):
    """Requests for a check, which only pneuma-reason/1 declares."""
    return [pred(n, *args, origin="request") for n in names]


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
            limits=LIMITS, engine=reason.ENGINE):
    """A rule set's TOML text as lines, in the inline form."""
    lines = [f"id = {q('pneuma-rules-' + name + '/0')}", f"engine = {q(engine)}"]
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


def carried(lines):
    """The lines as a vector holds them: a line that is not printable ASCII
    as a utf8_hex carrier (contract section 8)."""
    return [line if PLAIN_LINE.fullmatch(line) else {"utf8_hex": line.encode("utf-8").hex()} for line in lines]


PLAIN_LINE = re.compile(r"[ -~]*")


def edit_line(lines, old, new):
    """The lines with the one line equal to old replaced by new."""
    found = [i for i, line in enumerate(lines) if line == old]
    if len(found) != 1:
        raise SystemExit(f"edit: {old!r} is on {len(found)} lines")
    return lines[:found[0]] + [new] + lines[found[0] + 1:]


# ---------------------------------------------------------------------------
# The conformance sets (contract, "Cases")

X1 = ruleset("x1", given("a", "b") + derived("p", "q"),
             [rule("r1", ["p", "?t"], ["a", "?t"]), rule("r2", ["q", "?t"], ["a", "?t"], ["b", "?t"])],
             [overturn("o1", ["r1"], ["q", "?t"])])

# Two overturn conditions, one of them with two targets, so that their
# order, and the order of a target list, are tried (F1.3's tests permute
# every list of every case).
X1_TWO = ruleset("x1-two", given("a", "b", "c") + derived("p", "q"),
                 [rule("r1", ["p", "?t"], ["a", "?t"]), rule("r2", ["q", "?t"], ["a", "?t"])],
                 [overturn("o1", ["r1"], ["b", "?t"]), overturn("o2", ["r2", "r1"], ["c", "?t"])])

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


def join_work(max_candidates):
    """One rule whose join forms 16 bindings on X11-join's facts, 3, then
    12, then 1, for its one candidate."""
    return ruleset("x11-join", given("a", "b") + given("c", args=(T, T)) + derived("x"),
                   [rule("rx", ["x", "?t"], ["a", "?t"], ["b", "?u"], ["c", "?t", "?u"])],
                   limits=(100, max_candidates, 100))


def overturn_work(max_candidates, clash=False):
    """A rule whose three candidates on X11-overturn's facts give two
    bindings to the variables of an overturn condition, whose joins form 5
    and 4; with `clash`, two fixed rules that clash when d holds."""
    preds = given("b") + given("a", "c", args=(T, T)) + derived("x")
    rules = [rule("rx", ["x", "?t"], ["a", "?t", "?v"])]
    more = {}
    if clash:
        preds += given("d") + derived("y", args=(T, "enum:choice"))
        rules += [rule("f1", ["y", "?t", "one"], ["d", "?t"], kind="fixed"),
                  rule("f2", ["y", "?t", "two"], ["d", "?t"], kind="fixed")]
        more = {"conflicts": [functional("yc", "y", [0])], "enums": (THING, CHOICE)}
    return ruleset("x11-overturn", preds, rules, [overturn("o1", ["rx"], ["b", "?u"], ["c", "?t", "?u"])],
                   limits=(100, max_candidates, 100), **more)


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

# X27: keys in their declared order. A pair conflict pairs key_a[i] with
# key_b[i], so key_b = [1, 0] compares x's first argument with y's second;
# a functional key [1, 0] is the key [second, first], and so is the
# built-in that reads it.
def x27(name, key_b):
    return ruleset(name, given("f", "g", args=(T, T)) + derived("x", "y", args=(T, T)),
                   [rule("rx", ["x", "?s", "?u"], ["f", "?s", "?u"]), rule("ry", ["y", "?s", "?u"], ["g", "?s", "?u"])],
                   conflicts=[pair("rev", "x", "y", key_a=(0, 1), key_b=key_b, undecided=True)])


X27 = x27("x27", (1, 0))
X27_ASCENDING = x27("x27-ascending", (0, 1))
X27_BUILTIN = ruleset("x27-builtin", given("fa", "fb", args=(T, T)) + derived("w", args=(T, T, "enum:choice"))
                      + derived("flag", args=(T, T)),
                      [rule("wa", ["w", "?s", "?u", "one"], ["fa", "?s", "?u"]),
                       rule("wb", ["w", "?s", "?u", "two"], ["fb", "?s", "?u"]),
                       rule("rflag", ["flag", "?a", "?b"], ["undecided:pc", "?a", "?b"])],
                      conflicts=[functional("pc", "w", [1, 0], undecided=True)], enums=(THING, CHOICE))

# X28: undecided records in order. Three conflicts written zc, bc, ac: zc
# and bc leave keys undecided at stage 1, ac at stage 2. A stage's records
# sort by conflict whatever order the text lists them in, and the run's by
# conflict across stages.
X28 = ruleset("x28", given("fa") + derived("p", "q", "u", "v", "m", "r", "s"),
              [rule("rp", ["p", "?t"], ["fa", "?t"]), rule("rq", ["q", "?t"], ["fa", "?t"]),
               rule("ru", ["u", "?t"], ["fa", "?t"]), rule("rv", ["v", "?t"], ["fa", "?t"]),
               rule("rm", ["m", "?t"], ["fa", "?t"]), rule("rr", ["r", "?t"], ["m", "?t"]),
               rule("rs", ["s", "?t"], ["m", "?t"])],
              conflicts=[pair("zc", "p", "q", undecided=True), pair("bc", "u", "v", undecided=True),
                         pair("ac", "r", "s", undecided=True)])

# Two bindings of one rule that give one sorted body: the candidates keep
# the order of their bindings, not of their heads.
X29 = ruleset("x29", given("link", args=(T, T)) + derived("p"),
              [rule("rp", ["p", "?y"], ["link", "?x", "?y"], ["link", "?y", "?x"])])

# X30-X32: the status built-ins of pneuma-reason/1 (contract 1.4 and 4.2,
# reading 68). A request for a check reads whether a registered claim, an
# atom of a derived predicate a conflict names, was unknown or unresolved
# at a completed earlier stage, and gives the claim and its opposite no
# support.
#
# X30: claim(t, c) is registered by the functional conflict cc. rc requests
# a check of each asked claim that is unknown, and rd of claim(t4, two)
# alone, with a body of no atom to match.
X30 = ruleset("x30", given("asked", args=(T, "enum:choice")) + given("fa", "fb", "fo")
              + derived("claim", args=(T, "enum:choice")) + request("check", args=(T, "enum:choice")),
              [rule("ra", ["claim", "?t", "one"], ["fa", "?t"]), rule("rb", ["claim", "?t", "two"], ["fb", "?t"]),
               rule("rc", ["check", "?t", "?c"], ["asked", "?t", "?c"], ["unknown:claim", "?t", "?c"]),
               rule("rd", ["check", "t4", "two"], ["unknown:claim", "t4", "two"])],
              [overturn("oa", ["ra"], ["fo", "?t"])],
              conflicts=[functional("cc", "claim", [0], undecided=True)], enums=(THING, CHOICE),
              engine=reason.ENGINE_STATUS)

# X31: q(t1, one) holds and outranks p(t1, one), which a pair conflict sets
# against every q of t1; q(t1, two) is left undecided against p(t1, one).
# So q(t1, two) and q(t1, three) are unresolved, q(t1, one) is held and
# every p of t1 has a held opposite; at t2 nothing is ranked, and each claim
# of t2 is unresolved.
X31 = ruleset("x31", given("asked", args=(T, "enum:choice")) + given("fo", "fy", "fz", "target")
              + given("choice_of", args=("enum:choice",)) + derived("p", "q", args=(T, "enum:choice"))
              + request("ask_p", "ask_q", "verify", args=(T, "enum:choice")),
              [rule("ro", ["q", "?t", "one"], ["fo", "?t"]), rule("ry", ["q", "?t", "two"], ["fy", "?t"]),
               rule("rz", ["p", "?t", "one"], ["fz", "?t"]),
               rule("rp", ["ask_p", "?t", "?c"], ["asked", "?t", "?c"], ["unresolved:p", "?t", "?c"]),
               rule("rq", ["ask_q", "?t", "?c"], ["asked", "?t", "?c"], ["unresolved:q", "?t", "?c"]),
               # Two atoms bind the status built-in's variables, ?c first:
               # it is tested only once both are bound.
               rule("rv", ["verify", "?t", "?c"], ["choice_of", "?c"], ["target", "?t"], ["unresolved:q", "?t", "?c"])],
              conflicts=[pair("pq", "p", "q", undecided=True)], outranks=ranks(("ro", "rz")), enums=(THING, CHOICE),
              engine=reason.ENGINE_STATUS)

# X32: one set under each engine. The run is the same, and the hash, which
# reads the engine, another.
X32_LINES = ruleset("x32", given("a") + derived("b"), [rule("rb", ["b", "?t"], ["a", "?t"])])
X32 = edit_line(X32_LINES, f"engine = {q(reason.ENGINE)}", f"engine = {q(reason.ENGINE_STATUS)}")


def trust_diamond(engine, require_trust):
    """Audit R-T1 with a checked request in place of an empty admission body."""
    predicates = (given("requested_use", "clean_check", "taint_check")
                  + derived("trusted", "tainted", "refused_use")
                  + derived("admitted_use", counted=True))
    admit_body = [["requested_use", "?t"]]
    if require_trust:
        admit_body.append(["trusted", "?t"])
    rules = [
        rule("trust-source", ["trusted", "?t"], ["clean_check", "?t"]),
        rule("taint-source", ["tainted", "?t"], ["taint_check", "?t"]),
        rule("refuse-use", ["refused_use", "?t"], ["requested_use", "?t"], ["tainted", "?t"]),
        rule("admit-use", ["admitted_use", "?t"], *admit_body),
    ]
    if engine == reason.ENGINE_STATUS:
        predicates += request("check_unknown", "check_unresolved")
        rules += [
            rule("check-unknown", ["check_unknown", "?t"], ["requested_use", "?t"], ["unknown:trusted", "?t"]),
            rule("check-unresolved", ["check_unresolved", "?t"], ["requested_use", "?t"], ["unresolved:trusted", "?t"]),
        ]
    conflicts = [pair("source-trust", "tainted", "trusted", undecided=True)]
    outranks = []
    if not require_trust:
        conflicts.append(pair("use-admission", "admitted_use", "refused_use"))
        outranks = ranks(("refuse-use", "admit-use"))
    policy = "guarded" if require_trust else "default"
    return ruleset(f"x33-{policy}", predicates, rules, conflicts=conflicts, outranks=outranks, engine=engine)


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


X11_JOIN_FACTS = [A("a", "t1"), A("a", "t2"), A("a", "t3"), A("b", "t1"), A("b", "t2"), A("b", "t3"), A("b", "t4"),
                  A("c", "t1", "t4")]
X11_OVERTURN_FACTS = [A("a", "t1", "t1"), A("a", "t1", "t2"), A("a", "t2", "t1"), A("b", "t1"), A("b", "t2"),
                      A("b", "t3"), A("b", "t4"), A("c", "t1", "t4")]


def trust_cases():
    # Four checked requests with tied, missing, clean and tainted evidence.
    facts = [A("requested_use", t) for t in ("t1", "t2", "t3", "t4")]
    facts += [A("clean_check", "t1"), A("taint_check", "t1"),
              A("clean_check", "t3"), A("taint_check", "t4")]
    for version, engine in enumerate((reason.ENGINE, reason.ENGINE_STATUS)):
        for require_trust in (False, True):
            policy = "guarded" if require_trust else "default"
            expected = {A("trusted", "t3"), A("tainted", "t4"), A("admitted_use", "t3"), A("refused_use", "t4")}
            why = [A("undecided:source-trust", "t1"), A("trusted", "t1"), A("admitted_use", "t3")]
            why_expected = [("undecided", 1, ("taint-source", "trust-source")), None, why_by(2, "admit-use")]
            why_not = [("refuse-use", A("refused_use", "t1")), ("admit-use", A("admitted_use", "t4"))]
            refused_expected = [{"reason": "missing", "missing": [["tainted", "t1"]]}]
            if require_trust:
                why_not += [("admit-use", A("admitted_use", t)) for t in ("t1", "t2")]
                refused_expected += [{"reason": "missing", "missing": [["trusted", t]]} for t in ("t4", "t1", "t2")]
            else:
                expected.update(A("admitted_use", t) for t in ("t1", "t2"))
                refused_expected.append(refusal(("outranked", "outranked_by", ["refuse-use"])))
            if engine == reason.ENGINE_STATUS:
                expected.update([A("check_unresolved", "t1"), A("check_unknown", "t2")])
                why += [A("check_unresolved", "t1"), A("check_unknown", "t2"), A("unresolved:trusted", "t1")]
                why_expected += [why_by(2, "check-unresolved"), why_by(2, "check-unknown"), None]
                why_not += [("check-unknown", A("check_unknown", "t1")),
                            ("check-unresolved", A("check_unresolved", "t2"))]
                refused_expected += [
                    {"reason": "missing", "missing": [["unknown:trusted", "t1"]]},
                    {"reason": "missing", "missing": [["unresolved:trusted", "t2"]]},
                ]
            yield (f"X33-{policy}-{version}", trust_diamond(engine, require_trust), facts, why, why_not, {
                "held": expected,
                "undecided": [undecided("source-trust", ["t1"], ["taint-source", "trust-source"],
                                       [A("tainted", "t1"), A("trusted", "t1")])],
                "why": why_expected,
                "why_not": refused_expected,
            })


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
    ("X1-two", X1_TWO,
     [A("a", "t1"), A("b", "t1"), A("c", "t1"), A("a", "t2"), A("b", "t2"), A("a", "t3"), A("c", "t3"),
      A("a", "t4")],
     [A("q", "t2")], [("r1", A("p", "t1")), ("r2", A("q", "t3"))],
     {**held(A("p", "t4"), A("q", "t2"), A("q", "t4")), "why": [why_by(1, "r2")],
      "why_not": [refusal(("overturned", "overturned_by", ["o1", "o2"])),
                  refusal(("overturned", "overturned_by", ["o2"]))]}),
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
    ("X11-join", join_work(15), X11_JOIN_FACTS, [], [],
     {"error": {"code": "limit", "limit": "max_candidates", "stage": 1}}),
    ("X11-join-at-limit", join_work(16), X11_JOIN_FACTS, [], [], held(A("x", "t1"))),
    ("X11-overturn", overturn_work(11), X11_OVERTURN_FACTS, [], [],
     {"error": {"code": "limit", "limit": "max_candidates", "stage": 1}}),
    ("X11-overturn-at-limit", overturn_work(12), X11_OVERTURN_FACTS, [], [("rx", A("x", "t1"))],
     {**held(A("x", "t2")),
      "why_not": [refusal(("overturned", "overturned_by", ["o1"]), ("overturned", "overturned_by", ["o1"]))]}),
    ("X11-overturn-clash", overturn_work(13, clash=True), X11_OVERTURN_FACTS + [A("d", "t1")], [], [],
     {"error": {"code": "limit", "limit": "max_candidates", "stage": 1}}),
    ("X11-overturn-clash-d", overturn_work(13, clash=True), [A("d", "t1")], [], [],
     {"error": {"code": "fixed-conflict", "stage": 1, "rules": ["f1", "f2"]}}),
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
    ("X27", X27, [A("f", "t1", "t2"), A("g", "t2", "t1")], [], [],
     {"held": set(), "undecided": [undecided("rev", ["t1", "t2"], ["rx", "ry"],
                                             [A("x", "t1", "t2"), A("y", "t2", "t1")])]}),
    ("X27-same-order", X27, [A("f", "t1", "t2"), A("g", "t1", "t2")], [], [],
     held(A("x", "t1", "t2"), A("y", "t1", "t2"))),
    ("X27-ascending", X27_ASCENDING, [A("f", "t1", "t2"), A("g", "t2", "t1")], [], [],
     held(A("x", "t1", "t2"), A("y", "t2", "t1"))),
    ("X27-ascending-same-order", X27_ASCENDING, [A("f", "t1", "t2"), A("g", "t1", "t2")], [], [],
     {"held": set(), "undecided": [undecided("rev", ["t1", "t2"], ["rx", "ry"],
                                             [A("x", "t1", "t2"), A("y", "t1", "t2")])]}),
    ("X27-builtin", X27_BUILTIN, [A("fa", "t1", "t2"), A("fb", "t1", "t2")], [A("undecided:pc", "t2", "t1")], [],
     {"held": {A("flag", "t2", "t1")},
      "undecided": [undecided("pc", ["t2", "t1"], ["wa", "wb"], [A("w", "t1", "t2", "one"), A("w", "t1", "t2", "two")])],
      "why": [("undecided", 1, ("wa", "wb"))]}),
    ("X28", X28, [A("fa", "t1")], [], [],
     {"held": {A("m", "t1")},
      "undecided": [undecided("ac", ["t1"], ["rr", "rs"]), undecided("bc", ["t1"], ["ru", "rv"]),
                    undecided("zc", ["t1"], ["rp", "rq"])],
      "stage_undecided": [["bc", "zc"], ["ac"]]}),
    ("X29", X29, [A("link", "t1", "t2"), A("link", "t2", "t1")], [], [],
     {**held(A("p", "t1"), A("p", "t2")), "candidate_heads": [[["p", "t2"], ["p", "t1"]]]}),
    # t1: nothing for or against claim(t1, one), which is unknown. t2: it is
    # held; t3: its opposite is; t4: overturned, it is defeated. Neither the
    # request nor the read gives claim(t1, _) a why.
    ("X30", X30,
     [A("asked", "t1", "one"), A("asked", "t2", "one"), A("asked", "t3", "one"), A("asked", "t4", "one"),
      A("fa", "t2"), A("fb", "t3"), A("fa", "t4"), A("fo", "t4")],
     [A("check", "t1", "one"), A("claim", "t1", "one"), A("unknown:claim", "t1", "one")],
     [("rc", A("check", "t2", "one")), ("rc", A("check", "t3", "one")), ("rc", A("check", "t4", "one")),
      ("ra", A("claim", "t1", "one"))],
     {**held(A("claim", "t2", "one"), A("claim", "t3", "two"), A("check", "t1", "one"), A("check", "t4", "two")),
      "why": [why_by(2, "rc"), None, None],
      "why_not": [{"reason": "missing", "missing": [["unknown:claim", "t2", "one"]]},
                  {"reason": "missing", "missing": [["unknown:claim", "t3", "one"]]},
                  {"reason": "missing", "missing": [["unknown:claim", "t4", "one"]]},
                  {"reason": "missing", "missing": [["fa", "t1"]]}]}),
    # The key of t1 left undecided: claim(t1, three), with no candidate, is
    # not unknown. claim(t4, two) held: rd requests nothing.
    ("X30-undecided", X30, [A("asked", "t1", "three"), A("fa", "t1"), A("fb", "t1"), A("asked", "t2", "two"),
                            A("fb", "t4")], [], [("rc", A("check", "t1", "three"))],
     {"held": {A("check", "t2", "two"), A("claim", "t4", "two")},
      "undecided": [undecided("cc", ["t1"], ["ra", "rb"], [A("claim", "t1", "one"), A("claim", "t1", "two")])],
      "why_not": [{"reason": "missing", "missing": [["unknown:claim", "t1", "three"]]}]}),
    ("X31", X31,
     [A("asked", "t1", "one"), A("asked", "t1", "two"), A("asked", "t1", "three"), A("asked", "t2", "one"),
      A("asked", "t2", "two"), A("asked", "t3", "one"), A("fo", "t1"), A("fy", "t1"), A("fz", "t1"), A("fy", "t2"),
      A("fz", "t2"), A("choice_of", "two"), A("target", "t2")],
     [A("ask_q", "t1", "two"), A("unresolved:q", "t1", "two")],
     [("rq", A("ask_q", "t1", "one")), ("rp", A("ask_p", "t1", "one")), ("rp", A("ask_p", "t1", "two")),
      ("rq", A("ask_q", "t3", "one"))],
     {"held": {A("q", "t1", "one"), A("ask_q", "t1", "two"), A("ask_q", "t1", "three"), A("ask_q", "t2", "one"),
               A("ask_q", "t2", "two"), A("ask_p", "t2", "one"), A("ask_p", "t2", "two"), A("verify", "t2", "two")},
      "undecided": [undecided("pq", ["t1"], ["ry", "rz"], [A("q", "t1", "two")]),
                    undecided("pq", ["t2"], ["ry", "rz"], [A("p", "t2", "one"), A("q", "t2", "two")])],
      "why": [why_by(2, "rq"), None],
      "why_not": [{"reason": "missing", "missing": [["unresolved:q", "t1", "one"]]},
                  {"reason": "missing", "missing": [["unresolved:p", "t1", "one"]]},
                  {"reason": "missing", "missing": [["unresolved:p", "t1", "two"]]},
                  {"reason": "missing", "missing": [["unresolved:q", "t3", "one"]]}]}),
    ("X32", X32_LINES, [A("a", "t1")], [], [], held(A("b", "t1"))),
    ("X32-status", X32, [A("a", "t1")], [], [], held(A("b", "t1"))),
    *trust_cases(),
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


def lint_number(lint):
    """The number of a lint's fixtures, L<n>: its place in LINTS, from 1, for
    the first twelve; L13 and L14 name the cases of several lints at once
    and of the edges, so the lints after them take L15 and up."""
    n = reason.LINTS.index(lint) + 1
    return n if n <= 12 else n + 2


# The status built-ins' fixtures, under pneuma-reason/1: claim(t, c) is a
# registered claim when the conflict cc names it.
CLAIM = derived("claim", args=(T, "enum:choice"))
CLAIM_C = [functional("cc", "claim", [0], undecided=True)]
CLAIM_ONE = rule("ra", ["claim", "?t", "one"], ["a", "?t"])


def status_set(name, preds, rules=(), overturns=(), conflicts=(), **parts):
    return ruleset(name, given("a", "b") + preds, rules, overturns, conflicts=conflicts, enums=(THING, CHOICE),
                   engine=reason.ENGINE_STATUS, **parts)


LINT_CASES = [
    ("L1", ruleset("l1", BASE, [rule("r1", ["zz", "?t"], ["a", "?t"])]), [("unknown-predicate", "rule:r1")]),
    ("L1-conflict", ruleset("l1", BASE, [rule("r1", ["p", "?t"], ["a", "?t"])],
                            conflicts=[functional("c1", "zz", [0])]), [("unknown-predicate", "conflict:c1")]),
    ("L1-undecided", ruleset("l1", BASE, [rule("r1", ["p", "?t"], ["undecided:nope", "?t"])]),
     [("unknown-predicate", "rule:r1")]),
    ("L1-overturn", ruleset("l1", BASE, [rule("r1", ["p", "?t"], ["a", "?t"])],
                            [overturn("o1", ["r1"], ["q", "?t"])]), [("unknown-predicate", "overturn:o1")]),
    # A status built-in reads a registered claim only: a derived predicate
    # that a rule concludes and a conflict names.
    ("L1-status", status_set("l1", CLAIM + request("ask"),
                             [CLAIM_ONE, rule("rk", ["ask", "?t"], ["b", "?t"], ["unknown:claim", "?t", "one"])]),
     [("unknown-predicate", "rule:rk")]),
    ("L1-status-given", status_set("l1", request("ask"), [rule("rk", ["ask", "?t"], ["b", "?t"], ["unknown:a", "?t"])]),
     [("unknown-predicate", "rule:rk")]),
    ("L1-status-unconcluded", status_set("l1", CLAIM + request("ask"),
                                         [rule("rk", ["ask", "?t"], ["b", "?t"], ["unresolved:claim", "?t", "one"])],
                                         conflicts=CLAIM_C), [("unknown-predicate", "rule:rk")]),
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
    # A reported fact, a client's hook id or model name, is inferred for this
    # lint (reading 73): alone, beside an inferred fact or through a derived
    # predicate, it admits no counted conclusion.
    ("L9-reported", status_set("l9", given("rp", origin="reported") + derived("item", counted=True),
                               [rule("r1", ["item", "?t"], ["rp", "?t"])]), [("inferred-only-counted", "rule:r1")]),
    ("L9-reported-and-inferred", status_set("l9", given("rp", origin="reported") + given("i", origin="inferred")
                                            + derived("item", counted=True),
                                            [rule("r1", ["item", "?t"], ["rp", "?t"], ["i", "?t"])]),
     [("inferred-only-counted", "rule:r1")]),
    ("L9-reported-derived", status_set("l9", given("rp", origin="reported") + derived("mid")
                                       + derived("item", counted=True),
                                       [rule("r1", ["mid", "?t"], ["rp", "?t"]),
                                        rule("r2", ["item", "?t"], ["mid", "?t"])]),
     [("inferred-only-counted", "rule:r2")]),
    ("L10", ruleset("l10", given("a") + given("b", origin="inferred", writable=True) + derived("p"),
                    [rule("r1", ["p", "?t"], ["a", "?t"])], [overturn("o1", ["r1"], ["b", "?t"])]),
     [("overturn-reads-model-writable", "overturn:o1")]),
    ("L10-derived", ruleset("l10", given("a") + given("b", origin="inferred", writable=True) + derived("p", "m"),
                            [rule("r1", ["p", "?t"], ["a", "?t"]), rule("rm", ["m", "?t"], ["a", "?t"], ["b", "?t"])],
                            [overturn("o1", ["r1"], ["m", "?t"])]),
     [("overturn-reads-model-writable", "overturn:o1")]),
    ("L10-conflict", ruleset("l10", given("a") + given("b", origin="inferred", writable=True)
                             + derived("p", "q", args=(T, "enum:choice")) + derived("h"),
                             [rule("ra", ["p", "?t", "one"], ["a", "?t"]), rule("rb", ["p", "?t", "two"], ["a", "?t"]),
                              rule("rq", ["q", "?t", "one"], ["b", "?t"], kind="fixed"),
                              rule("rh", ["h", "?t"], ["a", "?t"])],
                             [overturn("oh", ["rh"], ["p", "?t", "two"])],
                             conflicts=[functional("one-p", "p", [0]), pair("pq", "p", "q", (0, 1), (0, 1))],
                             outranks=ranks(("ra", "rb")), enums=(THING, CHOICE)),
     [("overturn-reads-model-writable", "overturn:oh")]),
    # An overturn condition that reads a checked atom beside one a model can
    # write still reads what a model can write.
    ("L10-mixed", ruleset("l10", given("a") + given("b", origin="inferred", writable=True) + derived("p"),
                          [rule("r1", ["p", "?t"], ["a", "?t"])], [overturn("o1", ["r1"], ["b", "?t"], ["a", "?t"])]),
     [("overturn-reads-model-writable", "overturn:o1")]),
    ("L11", ruleset("l11", BASE, [rule("rp", ["p", "?t"], ["a", "?t"]), rule("rq", ["q", "?t"], ["p", "?t"])],
                    conflicts=[pair("pq", "p", "q")], outranks=ranks(("rp", "rq"))),
     [("conflict-across-stages", "conflict:pq")]),
    ("L11-given", ruleset("l11", BASE, [rule("rp", ["p", "?t"], ["b", "?t"])], conflicts=[pair("ap", "a", "p")]),
     [("conflict-across-stages", "conflict:ap")]),
    ("L12", ruleset("l12", BASE, [rule("rp", ["p", "?t"], ["a", "?t"]), rule("rq", ["q", "?t"], ["a", "?t"])],
                    conflicts=[pair("pq", "p", "q")]), [("unranked-conflict", "conflict:pq")]),
    # A claim's status concludes only requests for a check: never a world
    # claim, nor a counted one, directly, through a request or through the
    # undecided key of a conflict over requests; and no conflict joins a
    # request to a predicate that is not one.
    ("L15", status_set("l15", CLAIM + derived("flag"),
                       [CLAIM_ONE, rule("rf", ["flag", "?t"], ["b", "?t"], ["unknown:claim", "?t", "two"])],
                       conflicts=CLAIM_C), [("status-outside-request", "rule:rf")]),
    ("L15-counted", status_set("l15", CLAIM + derived("item", counted=True),
                               [CLAIM_ONE, rule("ri", ["item", "?t"], ["a", "?t"], ["unresolved:claim", "?t", "one"])],
                               conflicts=CLAIM_C), [("status-outside-request", "rule:ri")]),
    ("L15-request", status_set("l15", CLAIM + request("ask") + derived("flag"),
                               [CLAIM_ONE, rule("rk", ["ask", "?t"], ["b", "?t"], ["unknown:claim", "?t", "two"]),
                                rule("rf", ["flag", "?t"], ["ask", "?t"])], conflicts=CLAIM_C),
     [("status-outside-request", "rule:rf")]),
    ("L15-undecided", status_set("l15", request("ask", args=(T, "enum:choice")) + derived("flag"),
                                 [rule("rk1", ["ask", "?t", "one"], ["a", "?t"]),
                                  rule("rk2", ["ask", "?t", "two"], ["b", "?t"]),
                                  rule("rf", ["flag", "?t"], ["undecided:ac", "?t"])],
                                 conflicts=[functional("ac", "ask", [0], undecided=True)]),
     [("status-outside-request", "rule:rf")]),
    ("L15-conflict", status_set("l15", request("ask") + derived("flag"),
                                [rule("rk", ["ask", "?t"], ["a", "?t"]), rule("rf", ["flag", "?t"], ["b", "?t"])],
                                conflicts=[pair("af", "ask", "flag", undecided=True)]),
     [("status-outside-request", "conflict:af")]),
    # A status built-in reads an earlier stage: never its own rule's, as
    # when a request reads a claim of its own class, through a conflict or
    # as its own predicate, or a claim whose stage its own reaches.
    ("L16", status_set("l16", request("ask", args=(T, "enum:choice")),
                       [rule("rk", ["ask", "?t", "one"], ["a", "?t"], ["unknown:ask", "?t", "two"])],
                       conflicts=[functional("ac", "ask", [0], undecided=True)]),
     [("status-not-earlier", "rule:rk")]),
    ("L16-pair", status_set("l16", request("ask", "tell"),
                            [rule("rt", ["tell", "?t"], ["a", "?t"]),
                             rule("rk", ["ask", "?t"], ["b", "?t"], ["unresolved:tell", "?t"])],
                            conflicts=[pair("at", "ask", "tell", undecided=True)]),
     [("status-not-earlier", "rule:rk")]),
    ("L16-chain", status_set("l16", request("ask", "tell", args=(T, "enum:choice")),
                             [rule("rk", ["ask", "?t", "one"], ["a", "?t"], ["unknown:tell", "?t", "one"]),
                              rule("rt", ["tell", "?t", "one"], ["b", "?t"], ["unknown:ask", "?t", "one"])],
                             conflicts=[functional("ac", "ask", [0], undecided=True),
                                        functional("tc", "tell", [0], undecided=True)]),
     [("status-not-earlier", "rule:rk"), ("status-not-earlier", "rule:rt")]),
    # An overturn condition reads no claim's status, directly, through a
    # request or through the undecided key of a conflict over requests.
    ("L17", status_set("l17", CLAIM + derived("p"),
                       [CLAIM_ONE, rule("rp", ["p", "?t"], ["a", "?t"])],
                       [overturn("o1", ["rp"], ["b", "?t"], ["unknown:claim", "?t", "one"])], conflicts=CLAIM_C),
     [("overturn-reads-status", "overturn:o1")]),
    ("L17-request", status_set("l17", CLAIM + request("ask") + derived("p"),
                               [CLAIM_ONE, rule("rk", ["ask", "?t"], ["b", "?t"], ["unknown:claim", "?t", "two"]),
                                rule("rp", ["p", "?t"], ["a", "?t"])],
                               [overturn("o1", ["rp"], ["ask", "?t"])], conflicts=CLAIM_C),
     [("overturn-reads-status", "overturn:o1")]),
    ("L17-undecided", status_set("l17", request("ask", args=(T, "enum:choice")) + derived("p"),
                                 [rule("rk1", ["ask", "?t", "one"], ["a", "?t"]),
                                  rule("rk2", ["ask", "?t", "two"], ["b", "?t"]), rule("rp", ["p", "?t"], ["a", "?t"])],
                                 [overturn("o1", ["rp"], ["undecided:ac", "?t"])],
                                 conflicts=[functional("ac", "ask", [0], undecided=True)]),
     [("overturn-reads-status", "overturn:o1")]),
]

# L13: several lints at once, in the order of LINTS, and the set less each.
L13 = ruleset("l13", given("a", "b") + derived("p", args=(T, T)) + derived("q"),
              [rule("ra", ["a", "?t"], ["b", "?t"]), rule("rp", ["p", "?t", "?u"], ["a", "?t"]),
               rule("rq", ["q", "?t"], ["a", "?t"]), rule("rr", ["q", "?t"], ["b", "?t"]),
               rule("rs", ["q", "?t"], ["zz", "?t"])],
              conflicts=[functional("pc", "p", [0])])
L13_LINTS = [("unknown-predicate", "rule:rs"), ("derived-and-given", "predicate:a"), ("head-var-unbound", "rule:rp")]

# L14: the edges of the lints' matching, each set with the findings the
# reference gives, none or several. An engine that passes L1-L13 can still
# part from the reference here: which conflict a built-in reads, constants
# and variables at key positions, teams of one shape, a pair's two sides,
# the order of the fixpoints, how a built-in, a comparison and a derived
# predicate enter each, and conflicts that chain into one node.
CH = "enum:choice"
EDGE_GIVEN = given("g", "g2") + given("h", args=(CH,))
EDGE_Q = derived("q", args=(T, CH))
EDGE_QC = [functional("c", "q", [0])]


def edge(preds, rules, overturns=(), **parts):
    return ruleset("l14", EDGE_GIVEN + preds, rules, overturns, enums=(THING, CHOICE), **parts)


UNRANKED_C = [("unranked-conflict", "conflict:c")]
L14_CASES = [
    ("L14-builtin-conflict", edge(derived("x") + derived("y", args=(T, CH)),
                                  [rule("rx", ["x", "?t"], ["g", "?t"]),
                                   rule("ry", ["y", "?t", "?c"], ["undecided:c1", "?t"], ["h", "?c"])],
                                  conflicts=[functional("c1", "x", [0]), functional("c2", "y", [0, 1])]), []),
    ("L14-key-constants", edge(EDGE_Q, [rule("ra", ["q", "t1", "one"], ["g", "t1"]),
                                        rule("rb", ["q", "t2", "two"], ["g", "t2"])], conflicts=EDGE_QC), []),
    ("L14-key-variable", edge(EDGE_Q, [rule("ra", ["q", "?t", "one"], ["g", "?t"]),
                                       rule("rb", ["q", "t1", "two"], ["g", "t1"])], conflicts=EDGE_QC), UNRANKED_C),
    ("L14-key-variables", edge(EDGE_Q, [rule("ra", ["q", "?t", "one"], ["g", "?t"]),
                                        rule("rb", ["q", "?u", "two"], ["g", "?u"])], conflicts=EDGE_QC), UNRANKED_C),
    ("L14-key-same", edge(EDGE_Q, [rule("ra", ["q", "t1", "one"], ["g", "t1"]),
                                   rule("rb", ["q", "t1", "two"], ["g2", "t1"])], conflicts=EDGE_QC), UNRANKED_C),
    ("L14-one-shape", edge(EDGE_Q, [rule("ra", ["q", "?t", "?c"], ["g", "?t"], ["h", "?c"]),
                                    rule("rb", ["q", "?t", "?c"], ["g2", "?t"], ["h", "?c"])], conflicts=EDGE_QC),
     UNRANKED_C),
    ("L14-one-shape-ranked", edge(EDGE_Q, [rule("ra", ["q", "?t", "?c"], ["g", "?t"], ["h", "?c"]),
                                           rule("rb", ["q", "?t", "?c"], ["g2", "?t"], ["h", "?c"])],
                                  conflicts=EDGE_QC, outranks=ranks(("ra", "rb"))), []),
    ("L14-team", edge(EDGE_Q, [rule("ra1", ["q", "?t", "one"], ["g", "?t"]), rule("ra2", ["q", "?t", "one"], ["g2", "?t"]),
                               rule("rb", ["q", "?t", "two"], ["g", "?t"])], conflicts=EDGE_QC,
                      outranks=ranks(("ra1", "rb"))), []),
    ("L14-pair-sides", edge(derived("a", "b"), [rule("a1", ["a", "?t"], ["g", "?t"]), rule("a2", ["a", "?t"], ["g2", "?t"]),
                                                rule("b1", ["b", "?t"], ["g", "?t"]), rule("b2", ["b", "?t"], ["g2", "?t"])],
                            conflicts=[pair("p", "a", "b")],
                            outranks=ranks(("a1", "b1"), ("a1", "b2"), ("a2", "b1"), ("a2", "b2"))), []),
    ("L14-pair-arity", edge(derived("a", args=(T, CH)) + derived("b"),
                            [rule("a1", ["a", "?t", "one"], ["g", "?t"]), rule("b1", ["b", "t1"], ["g", "t1"]),
                             rule("b2", ["b", "?t"], ["g2", "?t"])], conflicts=[pair("p", "a", "b")]),
     [("unranked-conflict", "conflict:p")]),
    ("L14-overturn-id", edge(derived("p"), [rule("r1", ["p", "?t"], ["g", "?t"])], [overturn("r1", ["r1"], ["g2", "?t"])]),
     [("duplicate-id", "overturn:r1"), ("duplicate-id", "rule:r1")]),
    ("L14-outranks-unknown", edge(derived("p"), [rule("r1", ["p", "?t"], ["g", "?t"])],
                                  outranks=ranks(("r1", "zz"), ("zz", "r1"))),
     [("unknown-rule", "outranks:r1>zz"), ("unknown-rule", "outranks:zz>r1")]),
    ("L14-builtin-rests", edge(given("i", origin="inferred") + derived("x", "y") + derived("n", "m", counted=True),
                               [rule("rx", ["x", "?t"], ["g", "?t"]), rule("ry", ["y", "?t"], ["i", "?t"]),
                                rule("rn", ["n", "?t"], ["undecided:c1", "?t"]), rule("rm", ["m", "?t"], ["undecided:c2", "?t"])],
                               conflicts=[functional("c1", "x", [0]), functional("c2", "y", [0])]),
     [("inferred-only-counted", "rule:rm")]),
    # A built-in rests only when every predicate of its conflict does: x
    # rests on g, y only on the inferred i.
    ("L14-builtin-rests-every", edge(given("i", origin="inferred") + derived("x", "y") + derived("p", counted=True),
                                     [rule("rx", ["x", "?t"], ["g", "?t"]), rule("ry", ["y", "?t"], ["i", "?t"]),
                                      rule("rp", ["p", "?t"], ["undecided:xy", "?t"])],
                                     conflicts=[pair("xy", "x", "y", undecided=True)]),
     [("inferred-only-counted", "rule:rp")]),
    ("L14-given-head-rests", edge(given("i", origin="inferred") + derived("c", counted=True),
                                  [rule("ri", ["i", "?t"], ["g", "?t"]), rule("rc", ["c", "?t"], ["i", "?t"])]),
     [("derived-and-given", "predicate:i"), ("inferred-only-counted", "rule:rc")]),
    ("L14-checked-chain", edge(derived("z", "a") + derived("c", counted=True),
                               [rule("rz", ["z", "?t"], ["g", "?t"]), rule("ra", ["a", "?t"], ["z", "?t"]),
                                rule("rc", ["c", "?t"], ["a", "?t"])]), []),
    # A comparison rests on nothing, so a count read from an inferred fact
    # reaches no counted head.
    ("L14-compare-rests", edge(given("i", origin="inferred", args=(T, "count")) + derived("p", counted=True),
                               [rule("rp", ["p", "?t"], ["i", "?t", "?n"], ["at-least", "?n", "min_n"])],
                               params=[("min_n", "2")]),
     [("inferred-only-counted", "rule:rp")]),
    # A derived predicate rests only when each of its concluding rules reads
    # an atom that rests: m has a rule on g and another on the inferred i.
    ("L14-derived-rests-each", edge(given("i", origin="inferred") + derived("m") + derived("p", counted=True),
                                    [rule("rmg", ["m", "?t"], ["g", "?t"]), rule("rmi", ["m", "?t"], ["i", "?t"]),
                                     rule("rp", ["p", "?t"], ["m", "?t"])]),
     [("inferred-only-counted", "rule:rp")]),
    # A reported fact beside a checked one keys a counted conclusion that
    # rests on the checked one (reading 73).
    ("L14-reported-rests", edge(given("rp", origin="reported") + derived("p", counted=True),
                                [rule("rp1", ["p", "?t"], ["rp", "?t"], ["g", "?t"])], engine=reason.ENGINE_STATUS),
     []),
    ("L14-given-head-written", edge(given("w", writable=True) + given("i", origin="inferred") + derived("p"),
                                    [rule("ri", ["i", "?t"], ["w", "?t"]), rule("rp", ["p", "?t"], ["g", "?t"])],
                                    [overturn("o", ["rp"], ["i", "?t"])]),
     [("derived-and-given", "predicate:i")]),
    ("L14-written-chain", edge(given("w", writable=True) + derived("z", "a", "p"),
                               [rule("rz", ["z", "?t"], ["w", "?t"]), rule("ra", ["a", "?t"], ["z", "?t"]),
                                rule("rp", ["p", "?t"], ["g", "?t"])], [overturn("o", ["rp"], ["a", "?t"])]),
     [("overturn-reads-model-writable", "overturn:o")]),
    # A built-in is what a model can write when a predicate of its conflict
    # is: x(t, two) comes from the model's w, so the undecided key of cx, a
    # conflict over x alone, is a model's to make, read through q by o and
    # directly by o2.
    ("L14-builtin-written", edge(given("w", origin="inferred", writable=True) + derived("x", args=(T, CH))
                                 + derived("q", "p"),
                                 [rule("rx1", ["x", "?t", "one"], ["g", "?t"]), rule("rx2", ["x", "?t", "two"], ["w", "?t"]),
                                  rule("rq", ["q", "?t"], ["undecided:cx", "?t"]), rule("rp", ["p", "?t"], ["g", "?t"])],
                                 [overturn("o", ["rp"], ["q", "?t"]), overturn("o2", ["rp"], ["undecided:cx", "?t"])],
                                 conflicts=[functional("cx", "x", [0], undecided=True)]),
     [("overturn-reads-model-writable", "overturn:o"), ("overturn-reads-model-writable", "overturn:o2")]),
    # Some predicate of its conflict, not every one: c pairs x, which the
    # model's w gives, with the checked g2, so o reads what a model can
    # write though g2 is not, and c, naming a given predicate, is refused
    # too.
    ("L14-builtin-written-pair", edge(given("w", origin="inferred", writable=True) + derived("x", "p"),
                                      [rule("rx", ["x", "?t"], ["w", "?t"]), rule("rp", ["p", "?t"], ["g", "?t"])],
                                      [overturn("o", ["rp"], ["undecided:c", "?t"])],
                                      conflicts=[pair("c", "x", "g2", undecided=True)]),
     [("overturn-reads-model-writable", "overturn:o"), ("conflict-across-stages", "conflict:c")]),
    ("L14-given-conflict-written", edge(given("w", writable=True) + derived("p"), [rule("rp", ["p", "?t"], ["g", "?t"])],
                                        [overturn("o", ["rp"], ["g2", "?t"])], conflicts=[pair("c", "w", "g2")]),
     [("conflict-across-stages", "conflict:c")]),
    # The fixpoint's second pass grows the set through a conflict alone (c2
    # passes q's write, which c1 gave p, on to s), and only a third pass
    # reaches k through a rule; c2 comes first, so that a pass that grows
    # the set by a conflict alone must still count as growing it.
    ("L14-conflict-written-chain", edge(given("w", writable=True) + derived("q", "p", "s", "k", "x"),
                                        [rule("rq", ["q", "?t"], ["w", "?t"], kind="fixed"),
                                         rule("rp", ["p", "?t"], ["g", "?t"]), rule("rs", ["s", "?t"], ["g", "?t"]),
                                         rule("rk", ["k", "?t"], ["s", "?t"]), rule("rx", ["x", "?t"], ["g", "?t"])],
                                        [overturn("o", ["rx"], ["k", "?t"])],
                                        conflicts=[pair("c2", "p", "s"), pair("c1", "q", "p")],
                                        outranks=ranks(("rp", "rs"))),
     [("overturn-reads-model-writable", "overturn:o")]),
    ("L14-conflict-chain", edge(derived("x", "y", "w"), [rule("rw", ["w", "?t"], ["g", "?t"]), rule("rx", ["x", "?t"], ["w", "?t"]),
                                                         rule("ry", ["y", "?t"], ["g2", "?t"])],
                                conflicts=[pair("c1", "x", "y", undecided=True), pair("c2", "y", "w", undecided=True)]),
     [("conflict-across-stages", "conflict:c1"), ("conflict-across-stages", "conflict:c2")]),
]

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
LIMITS_LINE = "limits = { max_facts = 100, max_candidates = 100, max_held = 100 }"
N_LINE = '  { name = "n", args = ["enum:thing", "count"], origin = "checked" },'


def with_rule(*body, head=("p", "?t")):
    return edit(GOOD, RULE_LINE, "  " + rule("r1", list(head), *body) + ",")


P_LINE = '  { name = "p", args = ["enum:thing"], origin = "derived" },'


def on_status(lines):
    """The lines under pneuma-reason/1."""
    return edit(lines, f"engine = {q(reason.ENGINE)}", f"engine = {q(reason.ENGINE_STATUS)}")


LOAD_CASES = [
    ("P1", edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "pneuma-rules-p/0'), ["not-toml"]),
    # Reading 27: only text every reader reads alike. First TOML 1.1's forms,
    # which a TOML 1.1 reader would take.
    ("P1-inline-newline", edit(GOOD, LIMITS_LINE, ["limits = { max_facts = 100,",
                                                   "  max_candidates = 100, max_held = 100 }"]), ["not-toml"]),
    ("P1-inline-comment", edit(GOOD, LIMITS_LINE, ["limits = { max_facts = 100, # a comment",
                                                   "  max_candidates = 100, max_held = 100 }"]), ["not-toml"]),
    ("P1-trailing-comma", edit(GOOD, LIMITS_LINE, LIMITS_LINE[:-2] + ", }"), ["not-toml"]),
    ("P1-escape-e", edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "pneuma-rules-p/0\\e"'), ["not-toml"]),
    ("P1-escape-x", edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "pneuma-rules-p/\\x30"'), ["not-toml"]),
    ("P1-time", edit(GOOD, "params = { min_n = 2 }", "params = { min_n = 2, at = 07:32 }"), ["not-toml"]),
    # Then the edges where TOML 1.0 readers differ.
    # A byte-order mark, which tomllib refuses and a TOML 1.1 reader takes;
    # its line is carried as utf8_hex (section 8).
    ("P1-bom", ["\ufeff" + GOOD[0]] + GOOD[1:], ["not-toml"]),
    ("P1-leap-second", edit(GOOD, "params = { min_n = 2 }", "params = { min_n = 2, at = 23:59:60 }"),
     ["not-toml"]),
    ("P1-year-zero", edit(GOOD, "params = { min_n = 2 }", "params = { min_n = 2, at = 0000-01-01 }"),
     ["not-toml"]),
    ("P1-integer", edit(GOOD, "params = { min_n = 2 }", "params = { min_n = 9223372036854775808 }"),
     ["not-toml"]),
    ("P1-float", edit(GOOD, "params = { min_n = 2 }", "params = { min_n = 1e999 }"), ["not-toml"]),
    ("P1-depth", GOOD + ["deep = " + "[" * 32 + "]" * 32], ["not-toml"]),
    ("P1-depth-100", GOOD + ["deep = " + "[" * 100 + "]" * 100], ["not-toml"]),
    ("P2", edit(GOOD, RULE_LINE, '  { id = "r1", kind = "default", head = ["p", "?t"], body = [["a", "?t"]], '
                                 'note = "x" },'), ["unknown-member"]),
    ("P2-depth-32", GOOD + ["deep = " + "[" * 31 + "]" * 31], ["unknown-member"]),
    ("P3", edit(GOOD, RULE_LINE, '  { id = "r1", kind = "default", head = ["p", "?t"] },'), ["missing-member"]),
    ("P4", edit(GOOD, RULE_LINE, '  { id = "r1", kind = 1, head = ["p", "?t"], body = [["a", "?t"]] },'),
     ["wrong-type"]),
    ("P4-float", edit(GOOD, "params = { min_n = 2 }", "params = { min_n = 2.0 }"), ["wrong-type"]),
    ("P5", edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "rules-p/0"'), ["bad-id"]),
    ("P6", edit(GOOD, 'engine = "pneuma-reason/0"', 'engine = "pneuma-reason/2"'), ["wrong-engine"]),
    ("P7", edit(GOOD, RULE_LINE, '  { id = "R1", kind = "default", head = ["p", "?t"], body = [["a", "?t"]] },'),
     ["bad-name"]),
    ("P7-reserved", edit(GOOD, '  { name = "n", args = ["enum:thing", "count"], origin = "checked" },',
                         '  { name = "below", args = ["enum:thing", "count"], origin = "checked" },'), ["bad-name"]),
    ("P7-reserved-pair", GOOD + ['conflict = [{ id = "c1", a = "below", b = "p", key_a = [0], key_b = [0] }]'],
     ["bad-name"]),
    ("P8", edit(GOOD, '  { name = "n", args = ["enum:thing", "count"], origin = "checked" },',
                '  { name = "n", args = ["enum:thing", "enum:colour"], origin = "checked" },'), ["bad-kind"]),
    # A constant of a kind no enum declares is not also a bad value.
    ("P8-constant", edit(with_rule(["a", "?t"], ["n", "?t", "red"]), N_LINE,
                         '  { name = "n", args = ["enum:thing", "enum:colour"], origin = "checked" },'), ["bad-kind"]),
    ("P9", with_rule(["a", "t9"]), ["bad-value"]),
    ("P9-empty-enum", edit(GOOD, 'enums = { thing = ["t1", "t2", "t3", "t4"] }',
                           'enums = { thing = ["t1", "t2", "t3", "t4"], none = [] }'), ["bad-value"]),
    ("P9-enum-list", edit(GOOD, "params = { min_n = 2 }",
                          'params = { min_n = 2, some = { enum = "thing", values = ["t9"] } }'), ["bad-value"]),
    ("P9-address", with_rule(["a", "?t"], ["k", "?r", "?s", "?p", "?c", "b0-s1", "?m", "?o"]), ["bad-value"]),
    # A request for a check under pneuma-reason/0, and a counted one.
    ("P9-request", edit(GOOD, P_LINE, P_LINE.replace('"derived"', '"request"')), ["bad-value"]),
    ("P9-request-counted", on_status(edit(GOOD, P_LINE, P_LINE.replace('"derived" }', '"request", counted = true }'))),
     ["bad-value"]),
    # A reported fact under pneuma-reason/0, and a counted one under
    # pneuma-reason/1 (reading 73).
    ("P9-reported", edit(GOOD, '  { name = "a", args = ["enum:thing"], origin = "checked" },',
                         '  { name = "a", args = ["enum:thing"], origin = "reported" },'), ["bad-value"]),
    ("P9-reported-counted", on_status(edit(GOOD, P_LINE, P_LINE.replace('"derived" }', '"reported", counted = true }'))),
     ["bad-value"]),
    ("P10", edit(GOOD, '  { name = "a", args = ["enum:thing"], origin = "checked" },',
                 ['  { name = "a", args = ["enum:thing"], origin = "checked" },',
                  '  { name = "a", args = ["enum:thing"], origin = "inferred" },']), ["duplicate"]),
    ("P11", with_rule(["a", "?t", "?t"]), ["bad-atom"]),
    ("P11-comparison", with_rule(["a", "?t"], ["at-least", "t", "min_n"]), ["bad-atom"]),
    ("P11-builtin-head", with_rule(["a", "?t"], head=("undecided:c1", "?t")), ["bad-atom"]),
    # A status built-in under pneuma-reason/0; and under pneuma-reason/1 as
    # a head, or not of its claim's arity.
    ("P11-status", with_rule(["a", "?t"], ["unknown:p", "?t"]), ["bad-atom"]),
    ("P11-status-head", on_status(with_rule(["a", "?t"], head=("unknown:p", "?t"))), ["bad-atom"]),
    ("P11-status-arity", on_status(with_rule(["a", "?t"], ["unresolved:p", "?t", "?t"])), ["bad-atom"]),
    ("P12", with_rule(["a", "?t"], ["n", "t1", "?t"]), ["kind-mismatch"]),
    ("P12-comparison", with_rule(["a", "?t"], ["at-least", "?t", "min_n"]), ["kind-mismatch"]),
    ("P12-pair", GOOD + ['conflict = [{ id = "c1", a = "a", b = "n", key_a = [0], key_b = [1] }]'],
     ["kind-mismatch"]),
    ("P12-status", on_status(with_rule(["a", "?t"], ["n", "?t", "?c"], ["unknown:p", "?c"])), ["kind-mismatch"]),
    ("P13", with_rule(["a", "?t"], ["at-least", "?c", "min_n"]), ["unbound-comparison"]),
    # A status built-in is a test: a predicate atom binds its variables.
    ("P13-status", on_status(with_rule(["a", "?t"], ["unknown:p", "?u"])), ["unbound-comparison"]),
    ("P14", with_rule(["n", "?t", "?c"], ["at-least", "?c", "max_n"]), ["unknown-param"]),
    ("P15", GOOD + ['conflict = [{ id = "c1", predicate = "p", key = [1] }]'], ["bad-key"]),
    ("P15-lengths", GOOD + ['conflict = [{ id = "c1", a = "a", b = "n", key_a = [0], key_b = [0, 1] }]'],
     ["bad-key"]),
    ("P15-same-sides", GOOD + ['conflict = [{ id = "c1", a = "a", b = "a", key_a = [0], key_b = [0] }]'],
     ["bad-key"]),
    ("P15-one-side", GOOD + ['conflict = [{ id = "c1", a = "a", b = "p", key_a = [0], key_b = [1] }]'],
     ["bad-key"]),
    ("P15-past-safe", GOOD + ['conflict = [{ id = "c1", predicate = "zz", key = [9007199254740992] }]'],
     ["bad-key"]),
    ("P16", edit(edit(GOOD, 'id = "pneuma-rules-p/0"', 'id = "rules-p/0"'), 'engine = "pneuma-reason/0"',
                 'engine = "pneuma-reason/2"'), ["bad-id", "wrong-engine"]),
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
    if "stage_undecided" in claims:
        require([[u["conflict"] for u in st["undecided"]] for st in result["trace"]] == claims["stage_undecided"],
                f"{name}: each stage's undecided records")
    if "candidate_heads" in claims:
        require([[c["head"] for c in st["candidates"]] for st in result["trace"]] == claims["candidate_heads"],
                f"{name}: each stage's candidates")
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

    # X32: a set runs under the engine it names; the hash reads the engine.
    require(by_name["X32"]["id"] == by_name["X32-status"]["id"], "X32: ids")
    require(by_name["X32"]["run"] == by_name["X32-status"]["run"], "X32: the engines ran one set apart")
    require(by_name["X32"]["hash"] != by_name["X32-status"]["hash"], "X32: the engine is not in the hash")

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
        require(lint_number(lint) == int(name[1:].split("-")[0]), f"{name}: numbered by LINTS")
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

    for name, lines, want in L14_CASES:
        rs = reason.parse_toml(text(lines))
        findings = reason.check(rs)
        require([(f["lint"], f["part"]) for f in findings] == want, f"{name}: lints {findings}")
        for other in (reversed_set(rs), shuffled(rs, random.Random(f"{SEED}-{name}"))):
            require(reason.check(other) == findings, f"{name}: order changed the lints")
        cases.append({"name": name, "input": {"rules": list(lines)}, "expect": {"lints": findings}})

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
        cases.append({"name": name, "input": {"rules": carried(lines)}, "expect": {"load": got}})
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


# ---------------------------------------------------------------------------
# Rule sets as data, and the many TOML texts of one set (random.json and
# hash.json)
#
# A spec is a rule set as plain data: "id" and "engine"; "enums", "params"
# and "limits" as lists of (name, value), an enum-list parameter as
# {"enum": name, "values": [...]}; and each array of tables as a list of
# dicts, a flag present only when it is true. A Writer turns a spec into
# TOML lines.

ARRAYS = ("predicate", "rule", "overturn", "conflict", "outranks")
KEYED = ("enums", "params", "limits")
MEMBERS = {
    "predicate": ("name", "args", "origin", "model_writable", "counted"),
    "rule": ("id", "kind", "head", "body"),
    "overturn": ("id", "targets", "body"),
    "conflict": ("id", "predicate", "key", "a", "b", "key_a", "key_b", "may_be_undecided"),
    "outranks": ("higher", "lower"),
}
FLAGS = {"predicate": ("model_writable", "counted"), "conflict": ("may_be_undecided",)}
# The members holding lists whose order carries no meaning (contract 6).
FREE = {"rule": ("body",), "overturn": ("targets", "body")}
# What a Writer may vary (contract, "The hash").
ASPECTS = ("order", "keys", "space", "forms", "lists")
PLAIN_TEXT = re.compile(r"[!#-&(-\[\]-~]+")


class Writer:
    """TOML text for a spec. With no aspect the text is plain: inline tables,
    one entry of an array per line, members and entries in the spec's order,
    strings in double quotes (or single, if `literal`), integers in decimal.
    Each aspect named is varied from a seeded stream:

        order   the top-level sections, and the entries of each array
        keys    the keys of every table and inline table
        space   spacing, blank lines, indentation and comments
        forms   tables, arrays of tables and dotted keys for inline ones;
                quoted keys; literal, multi-line and escaped strings; signed,
                hexadecimal, octal, binary and underscored integers; absent
                flags written out as false
        lists   the lists whose order carries no meaning: enum values,
                enum-list values, bodies and targets

    Every text it writes is TOML 1.0, so tomllib and the crate's parser read
    the same data from it."""

    def __init__(self, aspects=(), seed=None, literal=False):
        unknown = set(aspects) - set(ASPECTS)
        if unknown or (aspects and seed is None):
            raise ValueError(f"aspects {sorted(unknown)}, seed {seed!r}")
        self.aspects = frozenset(aspects)
        self.rng = random.Random(f"{SEED}-text-{seed}")
        self.literal = literal

    def on(self, aspect):
        return aspect in self.aspects

    def choose(self, options):
        return self.rng.choice(options)

    # Atoms of text

    def key(self, name):
        return self.choose((name, name, f'"{name}"', f"'{name}'")) if self.on("forms") else name

    def string(self, s):
        if not PLAIN_TEXT.fullmatch(s):
            raise ValueError(f"a string the writer does not take: {s!r}")
        if self.literal:
            return f"'{s}'"
        if self.on("forms"):
            form = self.rng.randrange(6)
            if form == 0:
                return f"'{s}'"
            if form == 1:
                return f'"""{s}"""'
            if form == 2:
                return f"'''{s}'''"
            if form == 3:
                i = self.rng.randrange(len(s))
                return f'"{s[:i]}\\u{ord(s[i]):04x}{s[i + 1:]}"'
        return f'"{s}"'

    def integer(self, n):
        if self.on("forms"):
            form = self.rng.randrange(6)
            if n >= 0 and form == 0:
                return f"+{n}"
            if n >= 0 and form == 1:
                return f"0x{n:x}"
            if n >= 0 and form == 2:
                return f"0o{n:o}"
            if n >= 0 and form == 3:
                return f"0b{n:b}"
            digits = str(abs(n))
            if form == 4 and len(digits) > 1:
                return ("-" if n < 0 else "") + digits[0] + "_" + digits[1:]
        return str(n)

    def eq(self):
        return self.choose((" = ", "=", "  =  ", " =", "= ")) if self.on("space") else " = "

    def comma(self):
        return self.choose((", ", ",", " , ", ",  ")) if self.on("space") else ", "

    def pad(self):
        return self.choose(("", " ", "  ")) if self.on("space") else ""

    def lead(self):
        return self.choose(("", "", "  ", "    ")) if self.on("space") else ""

    def comment(self):
        return self.choose(("", "", " # a note", "  #note")) if self.on("space") else ""

    def gap(self, lines):
        """Maybe a blank line or a comment line."""
        if self.on("space"):
            lines += self.choose(([], [], [""], ["# a comment line"], ["", "#"]))

    def header(self, *parts, array=False):
        name = ".".join(self.key(p) for p in parts)
        pad = self.choose(("", " ")) if self.on("space") else ""
        return f"[[{pad}{name}{pad}]]" if array else f"[{pad}{name}{pad}]"

    def value(self, v, free=False):
        if isinstance(v, bool):
            return "true" if v else "false"
        if isinstance(v, int):
            return self.integer(v)
        if isinstance(v, str):
            return self.string(v)
        if isinstance(v, dict):
            return self.inline(self.enum_list(v))
        items = list(v)
        if free and self.on("lists"):
            self.rng.shuffle(items)
        pad = self.pad()
        return "[" + pad + self.comma().join(self.value(x) for x in items) + pad + "]"

    def keyed(self, pairs):
        pairs = list(pairs)
        if self.on("keys"):
            self.rng.shuffle(pairs)
        return pairs

    def inline(self, pairs):
        """An inline table, which TOML 1.0 keeps on one line."""
        body = self.comma().join(f"{self.key(k)}{self.eq()}{self.value(v, free)}" for k, v, free in pairs)
        pad = self.pad() if self.on("space") else " "
        return "{" + pad + body + pad + "}" if body else "{}"

    def enum_list(self, v):
        return self.keyed([("enum", v["enum"], False), ("values", v["values"], True)])

    def members(self, kind, entry):
        """(key, value, free) for each member an entry writes."""
        names = [m for m in MEMBERS[kind] if m in entry]
        if self.on("forms"):
            names += [f for f in FLAGS.get(kind, ()) if f not in entry and self.rng.randrange(2)]
        return self.keyed((m, entry.get(m, False), m in FREE.get(kind, ())) for m in names)

    # Sections: each gives ("top", lines) for key/value lines that belong
    # before every table header, or ("table", lines).

    def keyed_section(self, section, items):
        """enums, params or limits: an inline table, a table, or dotted keys."""
        items = self.keyed(items)
        free = section == "enums"
        form = self.choose(("inline", "table", "dotted")) if self.on("forms") else "inline"
        if form == "inline":
            return "top", [f"{self.lead()}{self.key(section)}{self.eq()}"
                           f"{self.inline([(n, v, free) for n, v in items])}{self.comment()}"]
        lines, subtables = [], []
        if form == "table":
            lines.append(self.header(section))
        for name, v in items:
            self.gap(lines)
            split = isinstance(v, dict) and self.rng.randrange(2)
            if form == "dotted" and split:
                for k, x, f in self.enum_list(v):
                    lines.append(f"{self.lead()}{self.key(section)}.{self.key(name)}.{self.key(k)}{self.eq()}"
                                 f"{self.value(x, f)}{self.comment()}")
            elif form == "table" and split:
                subtables.append([self.header(section, name)] + [
                    f"{self.lead()}{self.key(k)}{self.eq()}{self.value(x, f)}{self.comment()}"
                    for k, x, f in self.enum_list(v)])
            else:
                where = f"{self.key(section)}." if form == "dotted" else ""
                lines.append(f"{self.lead()}{where}{self.key(name)}{self.eq()}{self.value(v, free)}{self.comment()}")
        for sub in subtables:
            self.gap(lines)
            lines += sub
        return ("top" if form == "dotted" else "table"), lines

    def array_section(self, section, entries):
        """An array of tables: inline tables in an array, or [[section]]."""
        entries = list(entries)
        if self.on("order"):
            self.rng.shuffle(entries)
        form = self.choose(("inline", "inline", "one-line", "table")) if self.on("forms") else "inline"
        if form == "table":
            lines = []
            for entry in entries:
                self.gap(lines)
                lines.append(self.header(section, array=True))
                for k, v, free in self.members(section, entry):
                    lines += self.member(k, v, free)
            return "table", lines
        rendered = [self.inline(self.members(section, entry)) for entry in entries]
        start = f"{self.lead()}{self.key(section)}{self.eq()}["
        if form == "one-line":
            return "top", [start + self.comma().join(rendered) + "]" + self.comment()]
        lines = [start + self.comment()]
        for i, item in enumerate(rendered):
            self.gap(lines)
            last = i == len(rendered) - 1
            comma = self.choose((",", "")) if last and self.on("space") else ","
            lines.append(f"{self.lead() or '  '}{item}{comma}{self.comment()}")
        lines.append("]")
        return "top", lines

    def member(self, k, v, free):
        """One key of a [[section]] table; a list of atoms may take a line
        each."""
        if self.on("forms") and isinstance(v, list) and v and isinstance(v[0], list) and self.rng.randrange(2):
            items = list(v)
            if free and self.on("lists"):
                self.rng.shuffle(items)
            lines = [f"{self.lead()}{self.key(k)}{self.eq()}[{self.comment()}"]
            for item in items:
                self.gap(lines)
                lines.append(f"  {self.value(item)},{self.comment()}")
            return lines + ["]"]
        return [f"{self.lead()}{self.key(k)}{self.eq()}{self.value(v, free)}{self.comment()}"]

    def lines(self, spec):
        top = [[f"{self.lead()}{self.key(k)}{self.eq()}{self.value(spec[k])}{self.comment()}"]
               for k in ("id", "engine")]
        tables = []
        for section in KEYED + ARRAYS:
            items = spec.get(section) or []
            if not items:
                continue
            where, lines = (self.keyed_section if section in KEYED else self.array_section)(section, items)
            (top if where == "top" else tables).append(lines)
        if self.on("order"):
            self.rng.shuffle(top)
            self.rng.shuffle(tables)
        out = []
        for block in top + tables:
            self.gap(out)
            out += block
        return out


# ---------------------------------------------------------------------------
# Random sets (contract, "Random sets")

RANDOM_CASES = 2000
RANDOM_SHUFFLES = 2  # per case, beside a reversal of every list
RANDOM_ATTEMPTS = 50
RANDOM_TIGHT = 0.12  # the share of sets with one limit set at its total, or one below
RANDOM_LIMITS = (100, 1000, 1000)
MAX_PREDICATES, MAX_RULES, MAX_OVERTURNS, MAX_FACTS = 6, 8, 3, 10

C = "enum:choice"
RANDOM_THINGS = ("t1", "t2", "t3")
RANDOM_CHOICES = ("one", "two")
VARS = {T: ("?t", "?u"), C: ("?c",), "count": ("?n", "?m")}
VALUES = {T: RANDOM_THINGS, C: RANDOM_CHOICES, "count": ("0", "1", "2", "3")}
GIVEN_SIGS = (((T,), 4), ((T, T), 2), ((T, "count"), 2), ((T, C), 2))
DERIVED_SIGS = (((T,), 4), ((T, C), 3), ((T, T), 1), ((T, "count"), 1))


def weighted(rng, options):
    """One of (item, weight) pairs, by weight."""
    x = rng.randrange(sum(w for _, w in options))
    for item, w in options:
        if x < w:
            return item
        x -= w
    raise AssertionError("unreachable")


def conflict_predicates(c):
    return [c["predicate"]] if "predicate" in c else [c["a"], c["b"]]


def draw_atom(rng, name, kinds):
    """A predicate atom: each argument a variable of its kind, or a value."""
    return [name] + [rng.choice(VARS[k]) if rng.random() < 0.8 else rng.choice(VALUES[k]) for k in kinds]


def draw_set(rng, index):
    """A spec within the bounds of foundation 5.2: up to 6 predicates, 8
    rules and 3 overturn conditions, with acyclic outranking. Derived
    predicates take levels; a rule reads given predicates and those of lower
    levels, and the built-ins of conflicts wholly below it, so the set has no
    loop; a pair conflict joins predicates of one level."""
    n_given = rng.randint(1, 3)
    n_derived = rng.randint(1, min(4, MAX_PREDICATES - n_given))
    given_ = []
    for name in "abc"[:n_given]:
        p = {"name": name, "args": list(weighted(rng, GIVEN_SIGS)),
             "origin": "inferred" if rng.random() < 0.3 else "checked"}
        if rng.random() < 0.2:
            p["model_writable"] = True
        given_.append(p)
    derived_, level = [], {p["name"]: 0 for p in given_}
    for name in "pqrs"[:n_derived]:
        p = {"name": name, "args": list(weighted(rng, DERIVED_SIGS)), "origin": "derived"}
        if rng.random() < 0.15:
            p["counted"] = True
        derived_.append(p)
        level[name] = rng.randint(1, 3)
    kinds = {p["name"]: p["args"] for p in given_ + derived_}

    conflicts = []
    for k in range(weighted(rng, ((0, 2), (1, 5), (2, 3)))):
        functional_ = [p["name"] for p in derived_ if len(p["args"]) == 2]
        pairs_ = [(x["name"], y["name"]) for i, x in enumerate(derived_) for y in derived_[i + 1:]
                  if level[x["name"]] == level[y["name"]]]
        if functional_ and (not pairs_ or rng.random() < 0.5):
            c = {"id": f"c{k + 1}", "predicate": rng.choice(functional_), "key": [0]}
        elif pairs_:
            a, b = rng.choice(pairs_)
            if rng.random() < 0.5:
                a, b = b, a
            c = {"id": f"c{k + 1}", "a": a, "b": b, "key_a": [0], "key_b": [0]}
        else:
            continue
        if rng.random() < 0.3:
            c["may_be_undecided"] = True
        conflicts.append(c)

    heads = [p["name"] for p in derived_]
    joined = [n for c in conflicts for n in conflict_predicates(c)]
    n_rules = rng.randint(n_derived, MAX_RULES)
    while len(heads) < n_rules:
        heads.append(rng.choice(joined) if joined and rng.random() < 0.6 else rng.choice(derived_)["name"])
    rng.shuffle(heads)
    rules = []
    for i, head_name in enumerate(heads):
        below = [n for n in kinds if level[n] < level[head_name]]
        builtins = [c for c in conflicts if all(level[n] < level[head_name] for n in conflict_predicates(c))]
        body = []
        for _ in range(weighted(rng, ((0, 1), (1, 6), (2, 6), (3, 3)))):
            if builtins and rng.random() < 0.35:
                atom = ["undecided:" + rng.choice(builtins)["id"], rng.choice(VARS[T])]
            else:
                name = rng.choice(below)
                atom = draw_atom(rng, name, kinds[name])
            if atom not in body:
                body.append(atom)
        bound = {a for atom in body for a in atom[1:] if a.startswith("?")}
        counts = sorted(v for v in bound if v in VARS["count"])
        if counts and rng.random() < 0.5:
            body.append([rng.choice(("at-least", "below")), rng.choice(counts), rng.choice(("min_n", "cap"))])
        head = [head_name]
        for k in kinds[head_name]:
            mine = [v for v in VARS[k] if v in bound]
            head.append(rng.choice(mine) if mine and rng.random() < 0.85 else rng.choice(VALUES[k]))
        rules.append({"id": f"r{i + 1}", "kind": "fixed" if rng.random() < 0.15 else "default", "head": head,
                      "body": body})

    defaults = [r for r in rules if r["kind"] == "default"]
    writable = {p["name"] for p in given_ if p.get("model_writable")}
    overturns = []
    for k in range(weighted(rng, ((0, 3), (1, 3), (2, 2), (3, 1))) if defaults else 0):
        targets = rng.sample(defaults, min(len(defaults), weighted(rng, ((1, 3), (2, 1)))))
        floor = min(level[r["head"][0]] for r in targets)
        sources = [n for n in kinds if level[n] < floor and not (n in writable and rng.random() < 0.9)]
        if not sources:
            continue
        body = []
        for _ in range(weighted(rng, ((1, 3), (2, 1)))):
            name = rng.choice(sources)
            atom = draw_atom(rng, name, kinds[name])
            if atom not in body:
                body.append(atom)
        overturns.append({"id": f"o{k + 1}", "targets": [r["id"] for r in targets], "body": body})

    order = [r["id"] for r in rules]
    rng.shuffle(order)
    heads_of = {r["id"]: r["head"][0] for r in rules}
    outranks = []
    for i, higher in enumerate(order):
        for lower in order[i + 1:]:
            related = any({heads_of[higher], heads_of[lower]} <= set(conflict_predicates(c)) for c in conflicts)
            if rng.random() < (0.45 if related else 0.05):
                outranks.append({"higher": higher, "lower": lower})

    return {
        "id": f"pneuma-rules-random-{index}/0",
        "engine": reason.ENGINE,
        "enums": [("thing", list(RANDOM_THINGS)), ("choice", list(RANDOM_CHOICES))],
        "params": [("min_n", rng.randint(-1, 3)), ("cap", str(rng.randint(0, 4))),
                   ("kinds", {"enum": "choice", "values": rng.sample(RANDOM_CHOICES, rng.randint(1, 2))})],
        "limits": list(zip(reason.LIMITS, RANDOM_LIMITS)),
        "predicate": given_ + derived_,
        "rule": rules,
        "overturn": overturns,
        "conflict": conflicts,
        "outranks": outranks,
    }


def random_lines(spec):
    return Writer(literal=True).lines(spec)


def accepted_set(rng, index):
    """A drawn set the checker accepts: a conflict the checker finds
    unranked is marked may_be_undecided, and a set with any other finding is
    drawn again from the same stream."""
    for _ in range(RANDOM_ATTEMPTS):
        spec = draw_set(rng, index)
        findings = reason.check(reason.parse_toml(text(random_lines(spec))))
        if findings and all(f["lint"] == "unranked-conflict" for f in findings):
            unranked = {f["part"] for f in findings}
            for c in spec["conflict"]:
                if f"conflict:{c['id']}" in unranked:
                    c["may_be_undecided"] = True
            findings = reason.check(reason.parse_toml(text(random_lines(spec))))
        if not findings:
            return spec
    raise Failed(f"R1-{index:04d}: no accepted set in {RANDOM_ATTEMPTS} draws")


def ground(rng, rs, head):
    """A head pattern with each variable given a value of its kind."""
    kinds = {p.name: p.args for p in rs.predicates}[head[0]]
    values = {}
    for arg, kind in zip(head[1:], kinds):
        if reason.is_var(arg):
            values.setdefault(arg, rng.choice(VALUES[kind]))
    return [values.get(a, a) for a in head]


def draw_queries(rng, rs, r):
    """One why and one why-not query for a run."""
    held_ = [list(a) for a in r.held()]
    facts = sorted(list(a) for a in r.facts)
    built = [["undecided:" + u["conflict"]] + u["key"] for u in r.undecided()]
    pool = rng.choice([p for p in (held_, facts, built) if p] + [None])
    derived_ = sorted(p.name for p in rs.predicates if not p.given)
    if pool is None:
        p = rng.choice(derived_)
        atom = ground(rng, rs, [p] + ["?" + chr(ord("a") + i) for i in range(len(r.compiled.preds[p].args))])
    else:
        atom = rng.choice(pool)
    rule_id = rng.choice(sorted(r.compiled.rules))
    rule_ = r.compiled.rules[rule_id]
    mine = [c["head"] for st in r.trace for c in st["candidates"] if c["rule"] == rule_id]
    head = rng.choice(mine) if mine and rng.randrange(2) else ground(rng, rs, list(rule_.head))
    return [atom], [(rule_id, tuple(head))]


def random_case(index):
    rng = random.Random(f"{SEED}-random-{index}")
    spec = accepted_set(rng, index)
    facts = []
    for _ in range(rng.randint(0, MAX_FACTS)):
        p = rng.choice([p for p in spec["predicate"] if p["origin"] != "derived"])
        facts.append([p["name"]] + [rng.choice(VALUES[k]) for k in p["args"]])
    rs = reason.parse_toml(text(random_lines(spec)))
    require(len(rs.predicates) <= MAX_PREDICATES and len(rs.rules) <= MAX_RULES
            and len(rs.overturns) <= MAX_OVERTURNS and len(facts) <= MAX_FACTS, f"R1-{index:04d}: past the bounds")
    # Some sets have one limit at its total, or one below it.
    if rng.random() < RANDOM_TIGHT:
        try:
            r = reason.run(reason.compile_set(rs), facts)
        except reason.RunError:
            pass
        else:
            totals = {"max_facts": len(r.facts), "max_held": len(r.held()), "max_candidates": r.formed}
            name = rng.choice(reason.LIMITS)
            spec["limits"] = [(n, max(0, totals[n] - rng.randrange(2)) if n == name else v)
                              for n, v in spec["limits"]]
            rs = reason.parse_toml(text(random_lines(spec)))
    why_, why_not_ = (), ()
    try:
        r = reason.run(reason.compile_set(rs), facts)
    except reason.RunError:
        pass
    else:
        why_, why_not_ = draw_queries(rng, rs, r)
    lines = random_lines(spec)
    name = f"R1-{index:04d}"
    expect = evaluate(rs, facts, why_, why_not_)
    order = random.Random(f"{SEED}-random-{index}-order")
    variants = [(reversed_set(rs), list(reversed(facts)))]
    for _ in range(RANDOM_SHUFFLES):
        f = list(facts)
        order.shuffle(f)
        variants.append((shuffled(rs, order), f))
    for other, f in variants:
        require(evaluate(other, f, why_, why_not_) == expect, f"{name}: order changed the outcome")
    case = {"name": name, "input": {"rules": lines, "facts": facts}}
    if why_:
        case["input"]["why"] = facts_of(why_)
        case["input"]["why_not"] = [{"rule": rid, "head": list(h)} for rid, h in why_not_]
    case["expect"] = expect
    return case


def random_tally(cases):
    """What the random cases cover (contract, "Random sets")."""
    tally = defaultdict(int)
    for case in cases:
        result = case["expect"]["run"]
        if "error" in result:
            err = result["error"]
            tally[f"runs ending in {err['code']}" + (f" {err['limit']}" if err["code"] == "limit" else "")] += 1
            continue
        tally["runs that conclude"] += 1
        stages = len(result["trace"])
        tally[f"runs with {stages} stage" + ("" if stages == 1 else "s")] += 1
        if result["undecided"]:
            tally["runs with an undecided record"] += 1
        for st in result["trace"]:
            for c in st["candidates"]:
                tally[f"candidates {c['fate']}"] += 1
                firsts = {a[0] for a in c["body"]}
                if any(f.startswith(reason.UNDECIDED) for f in firsts):
                    tally["candidates reading a built-in"] += 1
                for test in reason.COMPARISONS:
                    if test in firsts:
                        tally[f"candidates comparing with {test}"] += 1
        found = case["expect"]["why"][0]
        tally["why " + ("given" if found == {"given": True} else "null" if found is None
                        else "undecided" if "undecided" in found else "held")] += 1
        tally["why not " + case["expect"]["why_not"][0]["reason"]] += 1
        tight = tomllib.loads(text(case["input"]["rules"]))["limits"] != dict(zip(reason.LIMITS, RANDOM_LIMITS))
        if tight:
            tally["runs that meet a limit exactly"] += 1
    return dict(sorted(tally.items()))


# The tally of the 2,000 cases, as the contract's table gives it.
RANDOM_TALLY = {
    "candidates blocked": 504,
    "candidates comparing with at-least": 633,
    "candidates comparing with below": 489,
    "candidates held": 9381,
    "candidates outranked": 527,
    "candidates overturned": 2137,
    "candidates reading a built-in": 92,
    "candidates undecided": 1019,
    "runs ending in fixed-conflict": 48,
    "runs ending in limit max_candidates": 28,
    "runs ending in limit max_facts": 34,
    "runs ending in limit max_held": 39,
    "runs that conclude": 1851,
    "runs that meet a limit exactly": 141,
    "runs with 1 stage": 941,
    "runs with 2 stages": 802,
    "runs with 3 stages": 108,
    "runs with an undecided record": 165,
    "why given": 595,
    "why held": 646,
    "why not held": 612,
    "why not missing": 961,
    "why not no-joint-match": 29,
    "why not refused": 249,
    "why null": 569,
    "why undecided": 41,
}


def build_random():
    cases = [random_case(i) for i in range(RANDOM_CASES)]
    require(len({c["name"] for c in cases}) == RANDOM_CASES, "random: names repeat")
    tally = random_tally(cases)
    require(tally == RANDOM_TALLY, f"random: the tally is {tally}")
    require(all(n > 0 for n in tally.values()), "random: an outcome no case has")
    return {"about": ABOUT, "contract": "reason", "version": "1", "cases": cases}


# ---------------------------------------------------------------------------
# The hash (contract, "The hash")

HASH_TEXTS = 256  # texts of H1's set with every aspect varied, all checked
HASH_WRITTEN = 16  # of which H7 writes these
HASH_RETEXTS = 8  # texts of each changed set, checked against its plain text

HASH_BASE = {
    "id": "pneuma-rules-hash/0",
    "engine": reason.ENGINE,
    "enums": [("thing", ["t1", "t2", "t3"]), ("choice", ["one", "two", "three"])],
    "params": [("min_n", 2), ("cap", BIG), ("kinds", {"enum": "choice", "values": ["one", "three"]}),
               ("spare", -70), ("floor", "12")],
    "limits": [("max_facts", 50), ("max_candidates", 200), ("max_held", 60)],
    "predicate": [
        {"name": "a", "args": [T], "origin": "checked"},
        {"name": "b", "args": [T], "origin": "inferred", "model_writable": True},
        {"name": "e", "args": [T], "origin": "checked"},
        {"name": "n", "args": [T, "count"], "origin": "checked"},
        {"name": "p", "args": [T], "origin": "derived", "counted": True},
        {"name": "x", "args": [T], "origin": "derived"},
        {"name": "y", "args": [T], "origin": "derived"},
        {"name": "pick", "args": [T, "enum:choice"], "origin": "derived"},
        {"name": "flag", "args": [T], "origin": "derived"},
        {"name": "grade", "args": [T, "enum:choice"], "origin": "derived"},
    ],
    "rule": [
        {"id": "rp", "kind": "fixed", "head": ["p", "?t"],
         "body": [["a", "?t"], ["n", "?t", "?c"], ["at-least", "?c", "min_n"], ["below", "?c", "cap"]]},
        {"id": "rx", "kind": "default", "head": ["x", "?t"], "body": [["a", "?t"], ["b", "?t"]]},
        {"id": "ry", "kind": "default", "head": ["y", "?t"], "body": [["e", "?t"]]},
        {"id": "r1", "kind": "default", "head": ["pick", "?t", "one"], "body": [["a", "?t"]]},
        {"id": "r2", "kind": "default", "head": ["pick", "?t", "two"], "body": [["b", "?t"]]},
        {"id": "r3", "kind": "fixed", "head": ["pick", "?t", "three"], "body": [["e", "?t"], ["p", "?t"]]},
        {"id": "rf", "kind": "default", "head": ["flag", "?t"], "body": [["undecided:pc", "?t"]]},
        {"id": "rg", "kind": "default", "head": ["grade", "?t", "two"], "body": [["n", "?t", "?c"]]},
    ],
    "overturn": [
        {"id": "o1", "targets": ["r1", "rx"], "body": [["e", "?t"]]},
        {"id": "o2", "targets": ["r2"], "body": [["n", "?t", "?c"], ["at-least", "?c", "min_n"]]},
    ],
    "conflict": [
        {"id": "pc", "predicate": "pick", "key": [0], "may_be_undecided": True},
        {"id": "xy", "a": "x", "b": "y", "key_a": [0], "key_b": [0]},
        {"id": "gc", "predicate": "grade", "key": [0]},
    ],
    "outranks": [{"higher": "r1", "lower": "r2"}, {"higher": "ry", "lower": "rx"}],
}
DROP = object()


def hash_spec(**changes):
    """H1's set with some top-level members replaced."""
    spec = copy.deepcopy(HASH_BASE)
    spec.update(copy.deepcopy(changes))
    return spec


def with_params(*extra, **values):
    """H1's set with parameters changed (DROP removes one) or added."""
    kept = [(n, values.get(n, v)) for n, v in HASH_BASE["params"] if values.get(n) is not DROP]
    return hash_spec(params=kept + list(extra))


def changed(section, index, **members):
    """H1's set with members of one entry of an array changed (DROP removes
    one)."""
    entries = copy.deepcopy(HASH_BASE[section])
    for k, v in members.items():
        if v is DROP:
            del entries[index][k]
        else:
            entries[index][k] = v
    return hash_spec(**{section: entries})


def params_line(**texts):
    """The plain text's params line, with some values written as given."""
    plain = Writer()
    return "params = { " + ", ".join(f"{n} = {texts.get(n) or plain.value(v)}" for n, v in HASH_BASE["params"]) + " }"


def hash_cases():
    """(name, lines, spec, same): `same` when the text is H1's set in another
    form; otherwise `spec` is the set, which the build writes in other forms
    too."""
    plain = Writer().lines(HASH_BASE)
    line = params_line()

    def notation(**texts):
        return edit(plain, line, params_line(**texts))

    def other(name, spec):
        return (name, Writer().lines(spec), spec, False)

    out = [("H1", plain, HASH_BASE, False)]
    for case_id, aspect, count in (("H2", "order", 4), ("H3", "keys", 4), ("H4", "space", 4), ("H5", "forms", 6),
                                   ("H6", "lists", 4)):
        out += [(f"{case_id}-{i}", Writer([aspect], seed=f"{case_id}-{i}").lines(HASH_BASE), None, True)
                for i in range(1, count + 1)]
    out += [(f"H7-{i}", Writer(ASPECTS, seed=f"H7-{i}").lines(HASH_BASE), None, True)
            for i in range(1, HASH_WRITTEN + 1)]
    out += [
        # H8: the integer parameters, min_n = 2 and spare = -70.
        ("H8-plus", notation(min_n="+2"), None, True),
        ("H8-hex", notation(min_n="0x2"), None, True),
        ("H8-octal", notation(min_n="0o2"), None, True),
        ("H8-binary", notation(min_n="0b10"), None, True),
        ("H8-underscore", notation(spare="-7_0"), None, True),
        other("H8-up", with_params(min_n=3)),
        other("H8-down", with_params(min_n=1)),
        other("H8-sign", with_params(spare=70)),
        other("H8-spare-up", with_params(spare=-69)),
        # H9: the decimal parameter cap, 2^53 + 1.
        ("H9-literal", notation(cap=f"'{BIG}'"), None, True),
        ("H9-escape", notation(cap=f'"\\u0039{BIG[1:]}"'), None, True),
        ("H9-multi-line", notation(cap=f'"""{BIG}"""'), None, True),
        ("H9-multi-line-literal", notation(cap=f"'''{BIG}'''"), None, True),
        other("H9-up", with_params(cap="9007199254740994")),
        other("H9-down", with_params(cap="9007199254740992")),
        # H10: the enum-list parameter kinds.
        ("H10-order", notation(kinds='{ enum = "choice", values = ["three", "one"] }'), None, True),
        ("H10-keys", notation(kinds='{ values = ["one", "three"], enum = "choice" }'), None, True),
        ("H10-table", [x for x in plain if x != line] + [
            "", "[params]", "min_n = 2", f'cap = "{BIG}"', "spare = -70", 'floor = "12"',
            "", "[params.kinds]", 'values = ["one", "three"]', 'enum = "choice"'], None, True),
        ("H10-dotted", edit(plain, line, [
            "params.floor = '12'", "params.kinds.values = ['three', 'one']", "params.min_n = 2",
            "params.kinds.enum = 'choice'", f"params.cap = '{BIG}'", "params.spare = -70"]), None, True),
        other("H10-added", with_params(kinds={"enum": "choice", "values": ["one", "three", "two"]})),
        other("H10-removed", with_params(kinds={"enum": "choice", "values": ["one"]})),
        other("H10-replaced", with_params(kinds={"enum": "choice", "values": ["one", "two"]})),
        other("H10-enum", with_params(kinds={"enum": "thing", "values": ["t1", "t3"]})),
        # H11: a parameter in another of the three forms.
        other("H11-integer-as-decimal", with_params(min_n="2")),
        other("H11-decimal-as-integer", with_params(floor=12)),
        # H12: a parameter added, removed or renamed.
        other("H12-added", with_params(("extra", 1))),
        other("H12-removed", with_params(spare=DROP)),
        other("H12-renamed", with_params(("spare_b", -70), spare=DROP)),
        # H13: other changes of meaning.
        other("H13-id", hash_spec(id="pneuma-rules-hash/1")),
        other("H13-kind", changed("rule", 2, kind="fixed")),
        other("H13-body", changed("rule", 1, body=[["a", "?t"], ["e", "?t"]])),
        other("H13-head", changed("rule", 4, head=["pick", "?t", "three"])),
        other("H13-may-be-undecided", changed("conflict", 1, may_be_undecided=True)),
        other("H13-key", changed("conflict", 2, key=[1])),
        other("H13-key-pair", changed("conflict", 2, key=[0, 1])),
        other("H13-key-order", changed("conflict", 2, key=[1, 0])),
        other("H13-outranks", changed("outranks", 1, higher="rx", lower="ry")),
        other("H13-target", changed("overturn", 1, targets=["r2", "ry"])),
        other("H13-counted", changed("predicate", 4, counted=DROP)),
        other("H13-limit", hash_spec(limits=[("max_facts", 50), ("max_candidates", 200), ("max_held", 61)])),
        other("H13-enum", hash_spec(enums=[("thing", ["t1", "t2", "t3", "t4"]), ("choice", ["one", "two", "three"])])),
        # H14: the same meaning in other data, which the hash reads as written.
        other("H14-variables", changed("rule", 0, head=["p", "?s"], body=[
            ["a", "?s"], ["n", "?s", "?k"], ["at-least", "?k", "min_n"], ["below", "?k", "cap"]])),
        other("H14-sides", changed("conflict", 1, a="y", b="x")),
    ]
    return out


def build_hash():
    plain = Writer().lines(HASH_BASE)
    require(params_line() in plain, "H1: no params line")
    base = reason.parse_toml(text(plain))
    require(reason.check(base) == [], "H1: the set is refused")
    want, norm = reason.digest(base), reason.normalise(base)
    for i in range(1, HASH_TEXTS + 1):
        rs = reason.parse_toml(text(Writer(ASPECTS, seed=f"H7-{i}").lines(HASH_BASE)))
        require(reason.digest(rs) == want, f"H7-{i}: another hash")
    cases, seen = [], {}
    for name, lines, spec, same in hash_cases():
        rs = reason.parse_toml(text(lines))
        got = reason.digest(rs)
        expect = {"id": rs.id, "hash": got}
        if same:
            require(lines != plain, f"{name}: the text of H1")
            require(got == want and reason.normalise(rs) == norm, f"{name}: another hash")
        else:
            require(got not in seen, f"{name}: the hash of {seen.get(got)}")
            seen[got] = name
            for i in range(HASH_RETEXTS):
                retext = reason.parse_toml(text(Writer(ASPECTS, seed=f"{name}-{i}").lines(spec)))
                require(reason.digest(retext) == got, f"{name}: another hash in another text")
            expect["normalised"] = reason.normalise(rs)
        if name == "H13-key-order":
            require(next(c for c in expect["normalised"]["conflicts"] if c["id"] == "gc")["key"] == [1, 0],
                    f"{name}: the key is not in its declared order")
        cases.append({"name": name, "input": {"rules": lines}, "expect": expect})
    return {"about": ABOUT, "contract": "reason", "version": "1", "cases": cases}


# ---------------------------------------------------------------------------
# The contract's enum tables (contract, "Conformance"): each lists its codes
# in the order of its ALL, which the reference's tuple and the crate's ALL
# keep. --check reads them, so a code the contract adds, drops or moves
# fails the run, and a lint the contract lists with no L fixture too.

ENUM_TABLES = (
    ("### 1.5 Load errors", "Code", "LOAD_ERRORS"),
    ("### 2.2 The lints", "Lint", "LINTS"),
    ("### 4.1 Facts", "Code", "FACT_ERRORS"),
    ("### 5.2 Why not", "Reason", "WHY_NOT"),
)
CODE_SPAN = re.compile(r"`([a-z0-9_-]+)`")


def enum_table(markdown, heading, first):
    """The codes in the first column of the first table under a heading, in
    order, or a problem: (codes, None) or (None, problem)."""
    lines = markdown.splitlines()
    if heading not in lines:
        return None, f"no section {heading[4:]!r}"
    rows = []
    for line in lines[lines.index(heading) + 1:]:
        if line.startswith("#"):
            break
        if line.startswith("|"):
            rows.append(cells(line))
        elif rows:
            break
    if len(rows) < 2 or rows[0][0] != first:
        return None, f"section {heading[4:]!r} has no table headed {first!r}"
    codes = []
    for row in rows[2:]:
        code = CODE_SPAN.fullmatch(row[0])
        if code is None:
            return None, f"section {heading[4:]!r}: a row whose first cell is not one code: {row[0]!r}"
        codes.append(code.group(1))
    return codes, None


def contract_problems(markdown, files):
    """What in the contract's enum tables the reference or the vectors do
    not match: a table in another order than its tuple, a code only one of
    them has, and a lint with no L fixture in lints.json."""
    out = []
    for heading, first, name in ENUM_TABLES:
        codes, problem = enum_table(markdown, heading, first)
        if problem:
            out.append(problem)
            continue
        ours = list(getattr(reason, name))
        if codes != ours:
            out.append(f"section {heading[4:]!r} lists {codes}; tools/ref/reason.py's {name} is {ours}")
        if name == "LINTS":
            # Lint n's fixtures are L<n> and its variants, each giving that
            # lint alone; past the twelfth, L13 and L14 are skipped
            # (lint_number).
            fixtures = files.get("lints.json", {}).get("cases", [])
            for n, code in enumerate(codes, 1):
                n = n if n <= 12 else n + 2
                if not any(covers(f"L{n}", c["name"]) and c["expect"].get("lints")
                           and all(f["lint"] == code for f in c["expect"]["lints"]) for c in fixtures):
                    out.append(f"lint {code} has no vector case")
    return out


def build():
    try:
        return {"conformance.json": build_conformance(), "lints.json": build_lints(),
                "random.json": build_random(), "hash.json": build_hash()}
    except Failed as err:
        raise SystemExit(f"reason: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "reason", build, errors=(), contract_checks=contract_problems))
