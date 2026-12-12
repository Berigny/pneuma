#!/usr/bin/env python3
"""Generate spikes/vectors/subject-walk/ from docs/contracts/subject-walk.md.

Each vector case is a synthetic rule set, the facts for one snapshot, the
reference engine's run, and the status the classifier derives. The Rust test
in pneuma-rules reproduces each run and compares the candidate fates.
"""

import json

from ref import reason, run, subject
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
# Build
# -----------------------------------------------------------------------------


def build():
    files = {
        "statuses.json": STATUS_CASES,
        "revisions.json": REVISION_CASES,
    }
    return envelope(files)


if __name__ == "__main__":
    import sys
    raise SystemExit(run.main(sys.argv[1:], "subject-walk", build))
