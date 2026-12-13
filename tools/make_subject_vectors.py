#!/usr/bin/env python3
"""Generate spikes/vectors/subject-walk/ from docs/contracts/subject-walk.md.

Each vector case is a synthetic rule set, the facts for one snapshot, the
reference engine's run, and the status the classifier derives. The Rust test
in pneuma-rules reproduces each run and compares the candidate fates.

passes.json adds a pass map to each case (tools/ref/passes.py). Its walk
cases derive every O and X record from the run, the map and the facts; its
check cases give the map check's findings. The timeout cases take the
spike's rule set, pass map and snapshots from tools/spike_subject_walk.py.
"""

import json

import spike_subject_walk as spike
from ref import passes, reason, run, subject
from ref import ROOT as REPO_ROOT


ABOUT = "docs/contracts/subject-walk.md section 3"


def q(value):
    return json.dumps(value)


def inline(pairs):
    return "{ " + ", ".join(f"{k} = {v}" for k, v in pairs) + " }"


def pred(name, *args, origin="derived", model_writable=False, counted=False):
    pairs = [("name", q(name)), ("args", q(list(args))), ("origin", q(origin))]
    if model_writable:
        pairs.append(("model_writable", "true"))
    if counted:
        pairs.append(("counted", "true"))
    return inline(pairs)


def given(*names, args=("record",)):
    return [pred(n, *args, origin="checked") for n in names]


def derived(*names, args=("record",), counted=False):
    return [pred(n, *args, counted=counted) for n in names]


def rule(rule_id, head, *body, kind="default"):
    return inline([
        ("id", q(rule_id)), ("kind", q(kind)),
        ("head", q(list(head))), ("body", q([list(a) for a in body])),
    ])


def overturn(over_id, targets, *body):
    return inline([
        ("id", q(over_id)), ("targets", q(list(targets))),
        ("body", q([list(a) for a in body])),
    ])


def functional(conflict_id, predicate, key, undecided=False):
    pairs = [("id", q(conflict_id)), ("predicate", q(predicate)), ("key", q(list(key)))]
    if undecided:
        pairs.append(("may_be_undecided", "true"))
    return inline(pairs)


def pair(conflict_id, a, b, key_a=(0,), key_b=(0,), undecided=False):
    pairs = [
        ("id", q(conflict_id)), ("a", q(a)), ("b", q(b)),
        ("key_a", q(list(key_a))), ("key_b", q(list(key_b))),
    ]
    if undecided:
        pairs.append(("may_be_undecided", "true"))
    return inline(pairs)


def ranks(*pairs_):
    return [inline([("higher", q(h)), ("lower", q(low))]) for h, low in pairs_]


def ruleset(name, preds, rules=(), overturns=(), conflicts=(), outranks=(), limits=(10, 10, 10)):
    lines = [f"id = {q('pneuma-rules-subject-' + name + '/0')}", f"engine = {q(reason.ENGINE)}"]
    lines.append("limits = " + inline(list(zip(reason.LIMITS, (str(n) for n in limits)))))
    for key, items in (("predicate", preds), ("rule", rules), ("overturn", overturns),
                       ("conflict", conflicts), ("outranks", outranks)):
        if items:
            lines.append(f"{key} = [")
            lines += [f"  {item}," for item in items]
            lines.append("]")
    return lines


def text(lines):
    return "".join(line + "\n" for line in lines)


TURN = "sha256:" + "1" * 64


def atom(predicate):
    return (predicate, TURN)


def assertion(predicate, conflict=None, evidence=(), coordinate=None):
    return subject.Assertion(
        subject=TURN,
        predicate=predicate,
        args=(TURN,),
        context="subject-vector",
        conflict=conflict,
        evidence=evidence,
        coordinate=coordinate,
    )


def build_case(name, lines, facts, status=None, assertion_=None, rule_id=None, applicable=True, error=None):
    compiled = reason.compile_set(reason.parse_toml(text(lines)))
    if error is not None:
        try:
            subject.run(compiled, facts)
        except subject.WalkError as err:
            if err.detail.get("code") != error:
                raise SystemExit(f"{name}: expected {error}, got {err.detail['code']}") from err
            return {
                "name": name,
                "input": {"rules": lines, "facts": [list(a) for a in facts]},
                "expect": {"error": err.detail},
            }
        raise SystemExit(f"{name}: expected {error}, but run succeeded")
    run_ = subject.run(compiled, facts)
    expect = {"run": run_.to_json()}
    if status is not None:
        got = subject.classify(run_, assertion_, applicable=applicable, rule_id=rule_id)
        if got != status:
            raise SystemExit(f"{name}: expected {status}, got {got}")
        expect["status"] = status
    return {"name": name, "input": {"rules": lines, "facts": [list(a) for a in facts]}, "expect": expect}


def envelope(files):
    return {rel: {"about": ABOUT, "contract": "subject-walk", "version": "1", "cases": cases}
            for rel, cases in files.items()}


# -----------------------------------------------------------------------------
# Statuses
# -----------------------------------------------------------------------------

S_STRICT = ruleset("strict", given("a") + derived("p"),
                   [rule("r1", ["p", "?t"], ["a", "?t"], kind="fixed")])
S_WARRANTED = ruleset("warranted", given("a") + derived("p"),
                      [rule("r1", ["p", "?t"], ["a", "?t"])])
S_BLOCKED = ruleset("blocked", given("a", "b") + derived("x", "y"),
                    [rule("rx", ["x", "?t"], ["a", "?t"]),
                     rule("ry", ["y", "?t"], ["b", "?t"], kind="fixed")],
                    conflicts=[pair("xy", "x", "y")])
S_OUTRANKED = ruleset("outranked", given("a", "b") + derived("x", "y"),
                      [rule("rx", ["x", "?t"], ["a", "?t"]),
                       rule("ry", ["y", "?t"], ["b", "?t"])],
                      conflicts=[pair("xy", "x", "y")],
                      outranks=ranks(("ry", "rx")))
S_UNRESOLVED = ruleset("unresolved", given("a", "b") + derived("x", "y"),
                       [rule("rx", ["x", "?t"], ["a", "?t"]),
                        rule("ry", ["y", "?t"], ["b", "?t"])],
                       conflicts=[pair("xy", "x", "y", undecided=True)])
S_DEFEATED = ruleset("defeated", given("a", "b") + derived("x"),
                     [rule("rx", ["x", "?t"], ["a", "?t"])],
                     [overturn("o1", ["rx"], ["b", "?t"])])
S_UNKNOWN = ruleset("unknown", given("a") + derived("x"),
                    [rule("rx", ["x", "?t"], ["a", "?t"])])
S_FIXED_OVER_DEFAULT = ruleset("fixed-over-default", given("a") + derived("m", "p"),
                               [rule("rm", ["m", "?t"], ["a", "?t"]),
                                rule("rp", ["p", "?t"], ["m", "?t"], kind="fixed")])
S_INF_ONLY = ruleset("inferred-only", given("a") + [pred("m", "record", origin="inferred", model_writable=True)] + derived("x"),
                     [rule("rx", ["x", "?t"], ["m", "?t"])])


STATUS_CASES = [
    build_case("S1-strict", S_STRICT, [atom("a")], "strictly-established", assertion("p"), "r1"),
    build_case("S2-warranted", S_WARRANTED, [atom("a")], "defeasibly-warranted", assertion("p"), "r1"),
    build_case("S3-blocked", S_BLOCKED, [atom("a"), atom("b")], "refuted", assertion("x", "xy"), "rx"),
    build_case("S4-outranked", S_OUTRANKED, [atom("a"), atom("b")], "refuted", assertion("x", "xy"), "rx"),
    build_case("S5-unresolved", S_UNRESOLVED, [atom("a"), atom("b")], "unresolved", assertion("x", "xy"), "rx"),
    build_case("S6-defeated", S_DEFEATED, [atom("a"), atom("b")], "defeated", assertion("x"), "rx"),
    build_case("S7-unknown", S_UNKNOWN, [], "unknown", assertion("x"), "rx"),
    build_case("S8-fixed-over-default", S_FIXED_OVER_DEFAULT, [atom("a")], "defeasibly-warranted", assertion("p"), "rp"),
    build_case("S9-not-applicable", S_WARRANTED, [atom("a")], "not-applicable", assertion("p"), "r1", applicable=False),
    build_case("S10-inferred-only", S_INF_ONLY, [atom("a"), atom("m")], "unknown", assertion("x"), "rx"),
]


# -----------------------------------------------------------------------------
# Revisions and the timeout spike
# -----------------------------------------------------------------------------

TIMEOUT_RULES = [line for line in (REPO_ROOT / "spikes" / "subject-walk.toml").read_text(encoding="utf-8").splitlines()
                 if line.strip() != ""]

RERUN = atom("rerun_progresses_and_completes")
POLICY = atom("override_allowed")
STALL = atom("stall_observed")
CHANGE = atom("change_proposed")

S_RESTORE = ruleset("restore", given("a", "b") + derived("x"),
                    [rule("rx", ["x", "?t"], ["a", "?t"])],
                    [overturn("o1", ["rx"], ["b", "?t"])])
S_RIVAL = ruleset("new-rival", given("a", "b") + derived("x", "y"),
                  [rule("rx", ["x", "?t"], ["a", "?t"]),
                   rule("ry", ["y", "?t"], ["b", "?t"])],
                  conflicts=[pair("xy", "x", "y", undecided=True)])
S_FIXED_CONFLICT = ruleset("fixed-conflict", given("a", "b") + derived("x", "y"),
                           [rule("r1", ["x", "?t"], ["a", "?t"], kind="fixed"),
                            rule("r2", ["y", "?t"], ["b", "?t"], kind="fixed")],
                           conflicts=[pair("xy", "x", "y")])
S_COORDINATE = ruleset("coordinate", given("a") + derived("p"),
                       [rule("r1", ["p", "?t"], ["a", "?t"])])

REVISION_CASES = [
    build_case("T1-describe-seq10", TIMEOUT_RULES, [RERUN], "strictly-established",
               assertion("rerun_completed", evidence=(RERUN,)), "record-checked-rerun"),
    build_case("T2-change-seq10", TIMEOUT_RULES, [RERUN, POLICY, CHANGE], "defeasibly-warranted",
               assertion("recommend_override", evidence=(RERUN, POLICY)), "allow-scoped-override"),
    build_case("T2-report-seq10", TIMEOUT_RULES, [RERUN, POLICY, CHANGE], "defeasibly-warranted",
               assertion("report_recommendation", evidence=(RERUN, POLICY)), "report-result"),
    build_case("T3-change-seq11", TIMEOUT_RULES, [RERUN, POLICY, STALL, CHANGE], "defeated",
               assertion("recommend_override", evidence=(RERUN, POLICY)), "allow-scoped-override"),
    build_case("T3-report-seq11", TIMEOUT_RULES, [RERUN, POLICY, STALL, CHANGE], "unknown",
               assertion("report_recommendation"), "report-result"),
    build_case("R1-restored", S_RESTORE, [atom("a")], "defeasibly-warranted", assertion("x"), "rx"),
    build_case("R2-warranted", S_RIVAL, [atom("a")], "defeasibly-warranted", assertion("x", "xy"), "rx"),
    build_case("R2-unresolved", S_RIVAL, [atom("a"), atom("b")], "unresolved", assertion("x", "xy"), "rx"),
    build_case("R3-fixed-conflict", S_FIXED_CONFLICT, [atom("a"), atom("b")], error="fixed-conflict"),
    build_case("R4-coordinate-keeps-status", S_COORDINATE, [atom("a")], "defeasibly-warranted",
               assertion("p", coordinate="c1"), "r1"),
    build_case("R4-coordinate-revised", S_COORDINATE, [atom("a")], "defeasibly-warranted",
               assertion("p", coordinate="c2"), "r1"),
]


# -----------------------------------------------------------------------------
# Passes
# -----------------------------------------------------------------------------

CONTEXT = "subject-vector"


def pass_map(set_id, *entries):
    """Map lines: one (rules, overturns, reads) for each pass, in walk order."""
    lines = [f"set = {q(set_id)}", "pass = ["]
    for (start, end), (rules, overturns, reads) in zip(passes.PASSES, entries):
        lines.append("  " + inline([
            ("from", q(start)), ("to", q(end)), ("rules", q(list(rules))),
            ("overturns", q(list(overturns))), ("reads", q(list(reads))),
        ]) + ",")
    lines.append("]")
    return lines


def compiled_and_map(rule_lines, map_lines):
    compiled = reason.compile_set(reason.parse_toml(text(rule_lines)))
    return compiled, passes.load_text(text(map_lines))


def walk_case(name, rule_lines, map_lines, facts, goal, want):
    """A walk: the run and every pass record on the goal's path. want(walk)
    is the generator's own check of what the case shows."""
    compiled, pm = compiled_and_map(rule_lines, map_lines)
    findings = passes.check(compiled, pm)
    if findings:
        raise SystemExit(f"{name}: the pass map is refused: {findings}")
    run_ = subject.run(compiled, facts)
    walked = passes.walk(run_, pm, TURN, CONTEXT, goal)
    if not want(walked):
        raise SystemExit(f"{name}: the walk does not show what the case is for")
    return {
        "name": name,
        "input": {"rules": rule_lines, "pass_map": map_lines, "facts": [list(a) for a in facts],
                  "subject": TURN, "context": CONTEXT, "goal": goal},
        "expect": {"run": run_.to_json(), "steps": walked["steps"], "passes": walked["passes"]},
    }


def check_case(name, rule_lines, map_lines, findings):
    """A map check: its findings, each with the part's id where it has one."""
    compiled, pm = compiled_and_map(rule_lines, map_lines)
    got = passes.check(compiled, pm)
    if got != findings:
        raise SystemExit(f"{name}: expected {findings}, got {got}")
    return {"name": name, "input": {"rules": rule_lines, "pass_map": map_lines}, "expect": {"findings": got}}


def lines_of(path):
    """A file's lines, less blank lines and comments."""
    return [line for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.lstrip().startswith("#")]


SPIKE_MAP = lines_of(REPO_ROOT / "spikes" / "subject-walk.passes.toml")
NONE = ((), (), ())


def finding(code, pass_="", part="", predicate=""):
    out = {"code": code}
    for key, value in (("pass", pass_), ("part", part), ("predicate", predicate)):
        if value:
            out[key] = value
    return out


def x_of(walked, i):
    return walked["passes"][i]["X"]


def gap_rules(walked, i):
    return [g["rule"] for g in walked["passes"][i]["O"]["gaps"]]


S_CHAIN = ruleset("chain", given("a", "b") + [pred("m", "record", origin="inferred", model_writable=True)]
                  + derived("p", "q"),
                  [rule("rp", ["p", "?t"], ["a", "?t"], kind="fixed"),
                   rule("rq", ["q", "?t"], ["p", "?t"])],
                  [overturn("o1", ["rq"], ["b", "?t"])])
S_INFERRED = ruleset("reads-inferred", given("a") + [pred("m", "record", origin="inferred", model_writable=True)]
                     + derived("q"),
                     [rule("rq", ["q", "?t"], ["a", "?t"], ["m", "?t"])])
S_OVERTURN_READS = ruleset("overturn-reads", given("a", "b") + derived("p", "q"),
                           [rule("rp", ["p", "?t"], ["b", "?t"], kind="fixed"),
                            rule("rq", ["q", "?t"], ["a", "?t"])],
                           [overturn("o1", ["rq"], ["p", "?t"])])
S_HEAD = ruleset("head", [pred("a", "record", "record", origin="checked")] + derived("p", args=("record", "record")),
                 [rule("rp", ["p", "?t", "?u"], ["a", "?t", "?u"], kind="fixed")])
S_SPLIT = ruleset("split", given("a", "b") + derived("p"),
                  [rule("r1", ["p", "?t"], ["a", "?t"], kind="fixed"),
                   rule("r2", ["p", "?t"], ["b", "?t"], kind="fixed")])
def defaults_map(name):
    return pass_map(f"pneuma-rules-subject-{name}/0", (("rx", "ry"), (), ()), NONE, NONE, NONE)


PASS_CASES = [
    walk_case("T4-walk-describe-seq10", TIMEOUT_RULES, SPIKE_MAP, spike.facts(spike.DESCRIBE, "10"), "describe",
              lambda w: w["steps"][-1] == "3" and all(p["O"]["gaps"] == [] for p in w["passes"])),
    walk_case("T5-walk-transition-seq10", TIMEOUT_RULES, SPIKE_MAP, spike.facts(spike.CHANGE, "10"), "transition",
              lambda w: x_of(w, 2)["defaults"][0]["status"] == "defeasibly-warranted"
              and gap_rules(w, 3) == ["observe-adoption"]),
    walk_case("T6-walk-transition-seq11", TIMEOUT_RULES, SPIKE_MAP, spike.facts(spike.CHANGE, "11"), "transition",
              lambda w: x_of(w, 2)["defaults"][0]["overturned_by"] == ["checked-stall"]
              and x_of(w, 2)["defaults"][0]["status"] == "defeated" and len(w["passes"]) == 4),
    walk_case("T7-walk-gap-continues", TIMEOUT_RULES, SPIKE_MAP, (spike.TIMEOUT, spike.POLICY, spike.PROPOSED),
              "transition",
              lambda w: gap_rules(w, 1) == ["record-checked-rerun"] and gap_rules(w, 2) == ["allow-scoped-override"]
              and w["steps"][-1] == "7" and len(w["passes"]) == 4),
    walk_case("T8-walk-describe-no-facts", TIMEOUT_RULES, SPIKE_MAP, (), "describe",
              lambda w: [gap_rules(w, i) for i in (0, 1)] == [["record-timeout"], ["record-checked-rerun"]]
              and w["steps"][-1] == "3"),
    walk_case("W1-outranked", S_OUTRANKED, defaults_map("outranked"), [atom("a"), atom("b")], "describe",
              lambda w: [(d["fate"], d["status"]) for d in x_of(w, 0)["defaults"]]
              == [("outranked", "refuted"), ("held", "defeasibly-warranted")]
              and x_of(w, 0)["defaults"][0]["outranked_by"] == ["ry"]),
    walk_case("W2-undecided", S_UNRESOLVED, defaults_map("unresolved"), [atom("a"), atom("b")], "describe",
              lambda w: [(d["fate"], d["status"]) for d in x_of(w, 0)["defaults"]]
              == [("undecided", "unresolved"), ("undecided", "unresolved")]),
    walk_case("W3-blocked", S_BLOCKED, defaults_map("blocked"), [atom("a"), atom("b")], "describe",
              lambda w: x_of(w, 0)["defaults"][0]["blocked_by"] == ["ry"]
              and w["passes"][0]["O"]["held"] == [{"rule": "ry", "head": ["y", TURN]}]),
    check_case("P1-undeclared-earlier", S_CHAIN,
               pass_map("pneuma-rules-subject-chain/0", (("rp",), (), ()), (("rq",), ("o1",), ()), NONE, NONE),
               [finding("undeclared-read", "2-3", "rq", "p")]),
    check_case("P2-declared-earlier", S_CHAIN,
               pass_map("pneuma-rules-subject-chain/0", (("rp",), (), ()), (("rq",), ("o1",), ("p",)), NONE, NONE),
               []),
    check_case("P3-later-read", S_CHAIN,
               pass_map("pneuma-rules-subject-chain/0", (("rq",), ("o1",), ()), (("rp",), (), ()), NONE, NONE),
               [finding("later-read", "0-1", "rq", "p")]),
    check_case("P4-later-read-declared", S_CHAIN,
               pass_map("pneuma-rules-subject-chain/0", (("rq",), ("o1",), ("p",)), (("rp",), (), ()), NONE, NONE),
               [finding("bad-read", "0-1", "", "p"), finding("later-read", "0-1", "rq", "p")]),
    check_case("P5-inferred-undeclared", S_INFERRED,
               pass_map("pneuma-rules-subject-reads-inferred/0", NONE, NONE, (("rq",), (), ()), NONE),
               [finding("undeclared-read", "4-5", "rq", "m")]),
    check_case("P6-overturn-undeclared", S_OVERTURN_READS,
               pass_map("pneuma-rules-subject-overturn-reads/0", (("rp",), (), ()), (("rq",), ("o1",), ()), NONE, NONE),
               [finding("undeclared-read", "2-3", "o1", "p")]),
    check_case("P7-map-shape", S_CHAIN,
               pass_map("pneuma-rules-subject-other/0", (("nope", "rp"), ("o1",), ("a",)), (("rp",), (), ()),
                        NONE, NONE),
               [finding("wrong-set"), finding("unknown-part", "0-1", "nope"), finding("unmapped-part", "", "rq"),
                finding("mapped-twice", "2-3", "rp"), finding("overturn-apart", "0-1", "o1"),
                finding("bad-read", "0-1", "", "a")]),
    check_case("P8-head-not-subject", S_HEAD,
               pass_map("pneuma-rules-subject-head/0", (("rp",), (), ()), NONE, NONE, NONE),
               [finding("head-not-subject", "0-1", "rp")]),
    check_case("P9-split-predicate", S_SPLIT,
               pass_map("pneuma-rules-subject-split/0", (("r1",), (), ()), (("r2",), (), ()), NONE, NONE),
               [finding("split-predicate", "2-3", "", "p")]),
]


# -----------------------------------------------------------------------------
# Build
# -----------------------------------------------------------------------------


def build():
    files = {
        "statuses.json": STATUS_CASES,
        "revisions.json": REVISION_CASES,
        "passes.json": PASS_CASES,
    }
    return envelope(files)


if __name__ == "__main__":
    import sys
    raise SystemExit(run.main(sys.argv[1:], "subject-walk", build))
