"""Tests for the derived passes and the pass map check (tools/ref/passes.py,
docs/contracts/subject-walk.md section 2)."""

import json
import unittest

import spike_subject_walk as spike
from ref import ROOT, passes, reason, subject


TURN = "sha256:" + "1" * 64
VECTORS = ROOT / "spikes" / "vectors" / "subject-walk" / "passes.json"

# a and b are checked, m is inferred; rp concludes p, and rq reads p, with o1
# overturning rq on b.
CHAIN = """
id = "pneuma-rules-subject-chain/0"
engine = "pneuma-reason/0"
limits = { max_facts = 10, max_candidates = 10, max_held = 10 }
predicate = [
  { name = "a", args = ["record"], origin = "checked" },
  { name = "b", args = ["record"], origin = "checked" },
  { name = "m", args = ["record"], origin = "inferred", model_writable = true },
  { name = "p", args = ["record"], origin = "derived" },
  { name = "q", args = ["record"], origin = "derived" },
]
rule = [
  { id = "rp", kind = "fixed", head = ["p", "?t"], body = [["a", "?t"]] },
  { id = "rq", kind = "default", head = ["q", "?t"], body = [["m", "?t"], ["p", "?t"]] },
]
overturn = [
  { id = "o1", targets = ["rq"], body = [["b", "?t"]] },
]
"""


def compile_(text):
    return reason.compile_set(reason.parse_toml(text))


def pass_map(*entries, set_id="pneuma-rules-subject-chain/0"):
    """Map text: (rules, overturns, reads) for each pass; missing ones are empty."""
    entries = list(entries) + [((), (), ())] * (4 - len(entries))
    lines = [f'set = "{set_id}"']
    for (start, end), (rules, overturns, reads) in zip(passes.PASSES, entries):
        lines += ["[[pass]]", f'from = "{start}"', f'to = "{end}"',
                  f"rules = {json.dumps(list(rules))}", f"overturns = {json.dumps(list(overturns))}",
                  f"reads = {json.dumps(list(reads))}"]
    return passes.load_text("\n".join(lines) + "\n")


def codes(findings):
    return [(f["code"], f.get("part"), f.get("predicate")) for f in findings]


class Check(unittest.TestCase):
    """A rule reads only checked facts, its own pass's conclusions and what
    its pass declares from earlier passes."""

    def setUp(self):
        self.cs = compile_(CHAIN)

    def test_declared_reads_pass(self):
        pm = pass_map((("rp",), (), ()), (("rq",), ("o1",), ("m", "p")))
        self.assertEqual(passes.check(self.cs, pm), [])

    def test_an_undeclared_earlier_conclusion_is_refused_with_the_rule_id(self):
        pm = pass_map((("rp",), (), ()), (("rq",), ("o1",), ("m",)))
        self.assertEqual(passes.check(self.cs, pm),
                         [{"code": "undeclared-read", "pass": "2-3", "part": "rq", "predicate": "p"}])

    def test_an_undeclared_inferred_fact_is_refused(self):
        pm = pass_map((("rp",), (), ()), (("rq",), ("o1",), ("p",)))
        self.assertEqual(codes(passes.check(self.cs, pm)), [("undeclared-read", "rq", "m")])

    def test_a_later_conclusion_is_refused_even_when_declared(self):
        undeclared = pass_map((("rq",), ("o1",), ("m",)), (("rp",), (), ()))
        declared = pass_map((("rq",), ("o1",), ("m", "p")), (("rp",), (), ()))
        self.assertEqual(codes(passes.check(self.cs, undeclared)), [("later-read", "rq", "p")])
        self.assertEqual(codes(passes.check(self.cs, declared)),
                         [("bad-read", None, "p"), ("later-read", "rq", "p")])

    def test_an_overturn_condition_reads_under_the_same_rule(self):
        cs = compile_(CHAIN.replace('body = [["b", "?t"]]', 'body = [["b", "?t"], ["p", "?t"]]'))
        pm = pass_map((("rp",), (), ()), (("rq",), ("o1",), ("m",)))
        self.assertEqual(codes(passes.check(cs, pm)),
                         [("undeclared-read", "o1", "p"), ("undeclared-read", "rq", "p")])

    def test_every_part_is_mapped_once_and_an_overturn_condition_with_its_target(self):
        pm = pass_map((("rp", "nope"), ("o1",), ()), (("rp",), (), ()), set_id="pneuma-rules-subject-other/0")
        self.assertEqual([f["code"] for f in passes.check(self.cs, pm)],
                         ["wrong-set", "unknown-part", "unmapped-part", "mapped-twice", "overturn-apart"])

    def test_the_spike_map_passes(self):
        compiled, pm = spike.load()
        self.assertEqual(passes.check(compiled, pm), [])
        self.assertEqual(pm.set, compiled.id)

    def test_the_spike_map_refused_without_a_declaration(self):
        compiled, _ = spike.load()
        text = (ROOT / "spikes" / "subject-walk.passes.toml").read_text(encoding="utf-8")
        trimmed = passes.load_text(text.replace('reads = ["recommend_override"]', "reads = []"))
        self.assertEqual(codes(passes.check(compiled, trimmed)),
                         [("undeclared-read", "observe-adoption", "recommend_override"),
                          ("undeclared-read", "report-result", "recommend_override")])

    def test_a_refused_map_runs_no_walk(self):
        pm = pass_map((("rp",), (), ()), (("rq",), ("o1",), ()))
        run_ = subject.run(self.cs, [["a", TURN], ["m", TURN]])
        with self.assertRaises(ValueError):
            passes.walk(run_, pm, TURN, "test", "transition")


class Load(unittest.TestCase):
    def test_the_four_passes_in_order(self):
        text = 'set = "x"\n[[pass]]\nfrom = "2"\nto = "3"\nrules = []\noverturns = []\nreads = []\n'
        with self.assertRaises(passes.MapError):
            passes.load_text(text)

    def test_unknown_and_missing_members(self):
        text = 'set = "x"\nextra = 1\n[[pass]]\nfrom = "0"\nto = "1"\nrules = []\n'
        with self.assertRaises(passes.MapError) as caught:
            passes.load_text(text)
        problems = caught.exception.problems
        self.assertIn("unknown member extra", problems)
        self.assertIn("pass 1: missing member reads", problems)


class Derive(unittest.TestCase):
    """O and X come from the run, the map and the facts."""

    def setUp(self):
        self.cs = compile_(CHAIN)
        self.pm = pass_map((("rp",), (), ()), (("rq",), ("o1",), ("m", "p")))

    def walk(self, facts, reports=None):
        run_ = subject.run(self.cs, facts)
        return passes.walk(run_, self.pm, TURN, "test", "transition", reports)

    def test_o_holds_checked_premises_and_fixed_conclusions(self):
        w = self.walk([["a", TURN], ["m", TURN]])
        self.assertEqual(w["passes"][0]["O"]["checked"], [["a", TURN]])
        self.assertEqual(w["passes"][0]["O"]["held"], [{"rule": "rp", "head": ["p", TURN]}])
        self.assertEqual(w["passes"][0]["X"], {"outcome": "no-applicable-adaptation"})

    def test_x_names_the_fate_the_overturn_condition_and_the_status(self):
        held = self.walk([["a", TURN], ["m", TURN]])["passes"][1]["X"]["defaults"]
        self.assertEqual([(d["rule"], d["fate"], d["status"]) for d in held],
                         [("rq", "held", "defeasibly-warranted")])
        w = self.walk([["a", TURN], ["b", TURN], ["m", TURN]])
        [entry] = w["passes"][1]["X"]["defaults"]
        self.assertEqual((entry["fate"], entry["overturned_by"], entry["status"]),
                         ("overturned", ["o1"], "defeated"))
        self.assertIn(["b", TURN], w["passes"][1]["O"]["checked"])

    def test_a_missing_premise_is_a_gap_and_the_walk_goes_on(self):
        w = self.walk([["m", TURN]])
        self.assertEqual(w["steps"][-1], "7")
        self.assertEqual(len(w["passes"]), 4)
        self.assertEqual(w["passes"][0]["O"]["gaps"],
                         [{"rule": "rp", "head": ["p", TURN], "reason": "missing", "missing": [["a", TURN]]}])
        self.assertEqual(w["passes"][1]["O"]["gaps"],
                         [{"rule": "rq", "head": ["q", TURN], "reason": "missing", "missing": [["p", TURN]]}])
        self.assertEqual(w["passes"][1]["X"], {"outcome": "no-applicable-adaptation"})

    def test_room_for_admitted_reports(self):
        self.assertEqual(self.walk([["a", TURN]])["passes"][0]["O"]["reports"], [])
        report = {"tool": "t", "tool_version": "1", "output_sha256": "0" * 64}
        w = self.walk([["a", TURN]], {"0-1": [report]})
        self.assertEqual(w["passes"][0]["O"]["reports"], [report])
        self.assertEqual(w["passes"][1]["O"]["reports"], [])

    def test_the_goal_sets_the_path(self):
        run_ = subject.run(self.cs, [["a", TURN]])
        self.assertEqual(len(passes.walk(run_, self.pm, TURN, "test", "describe")["passes"]), 2)
        with self.assertRaises(ValueError):
            passes.walk(run_, self.pm, TURN, "test", "predict")


class NoHandWrittenPasses(unittest.TestCase):
    """RULE-34-07: every O and X record in the spike and the vectors is
    reproduced from the run, the pass map and the facts at its sequence."""

    def test_the_spike_passes_are_the_derived_ones(self):
        compiled, pm = spike.load()
        for proposal, seq in ((spike.DESCRIBE, "10"), (spike.CHANGE, "10"), (spike.CHANGE, "11")):
            trace = spike.evaluate(compiled, pm, proposal, seq)
            run_ = subject.run(compiled, spike.facts(proposal, seq))
            derived = passes.walk(run_, pm, spike.TURN, spike.CONTEXT, proposal["goal"])
            self.assertEqual(trace["passes"], derived["passes"])
            self.assertEqual(trace["steps"], derived["steps"])
            self.assertEqual(trace["pass_map"]["sha256"], pm.sha256)

    def test_the_spike_passes_follow_the_map(self):
        compiled, pm = spike.load()
        text = (ROOT / "spikes" / "subject-walk.passes.toml").read_text(encoding="utf-8")
        moved = passes.load_text(text.replace('rules = ["observe-adoption", "report-result"]',
                                              'rules = ["report-result"]')
                                 .replace('rules = ["allow-scoped-override"]',
                                          'rules = ["allow-scoped-override", "observe-adoption"]'))
        self.assertEqual(passes.check(compiled, moved), [])
        before = spike.evaluate(compiled, pm, spike.CHANGE, "10")["passes"]
        after = spike.evaluate(compiled, moved, spike.CHANGE, "10")["passes"]
        self.assertNotEqual(before, after)
        self.assertIn("observe-adoption", [g["rule"] for g in after[2]["O"]["gaps"]])

    def test_every_vector_pass_is_reproduced(self):
        data = json.loads(VECTORS.read_text(encoding="utf-8"))
        walks = checks = 0
        for case in data["cases"]:
            inp, expect = case["input"], case["expect"]
            compiled = compile_("".join(line + "\n" for line in inp["rules"]))
            pm = passes.load_text("".join(line + "\n" for line in inp["pass_map"]))
            if "findings" in expect:
                self.assertEqual(passes.check(compiled, pm), expect["findings"], case["name"])
                checks += 1
                continue
            run_ = subject.run(compiled, [tuple(a) for a in inp["facts"]])
            self.assertEqual(json.loads(json.dumps(run_.to_json())), expect["run"], case["name"])
            walked = passes.walk(run_, pm, inp["subject"], inp["context"], inp["goal"])
            self.assertEqual(json.loads(json.dumps(walked["passes"])), expect["passes"], case["name"])
            self.assertEqual(walked["steps"], expect["steps"], case["name"])
            walks += 1
        self.assertGreaterEqual(walks, 5)
        self.assertGreaterEqual(checks, 5)


if __name__ == "__main__":
    unittest.main()
