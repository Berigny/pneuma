"""The decide reference and generator (docs/contracts/decide.md)."""

import copy
import unittest

import make_decide_vectors as gen
from ref import ROOT, decide, reason

CONTRACT = ROOT / "docs" / "contracts" / "decide.md"
BUILT = {}
R, R2, P1, P2, MODEL1, A1 = gen.R, gen.R2, gen.P1, gen.P2, gen.MODEL1, gen.A1


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def facts_of(b):
    return {tuple(a) for a in decide.place_facts(b)}


class LaterTest(unittest.TestCase):
    def test_seqs_compare_as_numbers(self):
        self.assertEqual(decide.later([(10, "c"), (9, "b"), (8, "a")]),
                         [("a", "b"), ("a", "c"), ("b", "c")])

    def test_one_item_has_no_pair(self):
        self.assertEqual(decide.later([(5, "a")]), [])
        self.assertEqual(decide.later([]), [])


class StoredDefaultTest(unittest.TestCase):
    def test_through_the_type_list(self):
        rs = decide.load("place")
        self.assertEqual(decide.stored_default(rs, [{"kind": "text"}], []), {"place": "b1", "also": []})
        self.assertEqual(decide.stored_default(rs, gen.IMAGE, []), {"place": "b2", "also": []})
        self.assertEqual(decide.stored_default(rs, [{"kind": "text"}, {"kind": "tool-use"}], []),
                         {"place": "b1", "also": ["b6"]})
        self.assertEqual(decide.stored_default(rs, [{"kind": "text"}, {"kind": "tool-use"}], ["b12"]),
                         {"place": "b12", "also": []})


class FactsTest(unittest.TestCase):
    def test_each_fact_of_section_3_2(self):
        b = gen.batch([gen.act(A1, 4, R, "b6"), gen.model(MODEL1, 5, R, "b7", session=gen.S2),
                       gen.person(P1, 6, R, "b3"), gen.person(P2, 7, R, "b2")], [gen.retract(8, P2)])
        self.assertEqual(facts_of(b), {
            ("default_place", R, "b1"),
            ("person_also", R, A1),
            ("model_claim", R, MODEL1, "b7"),
            ("closed", MODEL1),
            ("other_session", MODEL1),
            ("person_claim", R, P1, "b3"),
            ("person_claim", R, P2, "b2"),
            ("later_claim", P1, P2),
            ("later_also", A1, P1),
            ("later_also", A1, P2),
            ("retracted", P2),
        })
        given = {p.name for p in decide.load("place").predicates if p.given}
        self.assertEqual({a[0] for a in facts_of(b)}, given)

    def test_a_record_of_no_session_is_no_session_s_own(self):
        b = gen.batch([gen.model(MODEL1, 5, R, "b2")], records=[gen.record(R, session=None)])
        self.assertIn(("other_session", MODEL1), facts_of(b))
        b = gen.batch([gen.model(MODEL1, 5, R, "b2")])
        self.assertNotIn(("other_session", MODEL1), facts_of(b))

    def test_an_entry_not_open_closes_the_claim(self):
        b = gen.batch([gen.model(MODEL1, 5, R, "b2", "b7")])
        self.assertIn(("closed", MODEL1), facts_of(b))
        b["open"] = ["b7"]
        self.assertNotIn(("closed", MODEL1), facts_of(b))

    def test_facts_are_sorted_lists(self):
        b = gen.batch([gen.person(P2, 10, R, "b2"), gen.person(P1, 9, R, "b3")])
        got = decide.place_facts(b)
        self.assertEqual(got, sorted(got))
        self.assertIn(["later_claim", P1, P2], got)


class RefusalTest(unittest.TestCase):
    def test_every_code_is_some_case_s(self):
        codes = {c for _, _, problems in gen.REFUSALS for c, _ in problems}
        self.assertEqual(codes, set(decide.ERRORS))

    def test_each_refusal_lists_its_problems(self):
        for name, edit, problems in gen.REFUSALS:
            with self.subTest(name):
                with self.assertRaises(decide.BuildError) as got:
                    decide.place_facts(gen.changed(edit))
                self.assertEqual(got.exception.problems, problems)
                self.assertEqual(got.exception.json(), [{"code": c, "where": w} for c, w in problems])

    def test_a_refused_batch_runs_nothing(self):
        b = gen.changed(lambda b: b["claims"][0].update(seq="05"))
        with self.assertRaises(decide.BuildError):
            decide.decide_place(b)

    def test_a_batch_that_is_no_object(self):
        for value in ([], "batch", None):
            with self.subTest(value=value):
                with self.assertRaises(decide.BuildError) as got:
                    decide.place_facts(value)
                self.assertEqual(got.exception.problems, [("bad-input", "")])

    def test_lists_that_are_no_lists(self):
        b = gen.p2()
        b["records"] = {}
        with self.assertRaises(decide.BuildError) as got:
            decide.place_facts(b)
        self.assertEqual(got.exception.problems[0], ("bad-input", "/records"))

    def test_pointers_escape(self):
        self.assertEqual(decide.pointer("a/b", "c~d", 3), "/a~1b/c~0d/3")

    def test_only_build_errors(self):
        with self.assertRaises(ValueError):
            decide.BuildError([("no-such-code", "/")])
        with self.assertRaises(ValueError):
            decide.BuildError([])


class DecisionTest(unittest.TestCase):
    def test_states_by_fate(self):
        def cand(fate, by=()):
            key = {"overturned": "overturned_by", "outranked": "outranked_by"}.get(fate)
            return {"fate": fate, **({key: list(by)} if key else {})}

        self.assertEqual(decide.state_of(cand("held")), ("in_force", []))
        self.assertEqual(decide.state_of(cand("outranked", ["by-person"])), ("outranked", ["by-person"]))
        for by, state in ((["closed", "retracted"], "refused"), (["other-session", "replaced"], "refused"),
                          (["replaced", "retracted"], "retracted"), (["replaced", "same-as-default"], "replaced"),
                          (["same-as-default"], "same_as_default")):
            with self.subTest(by=by):
                self.assertEqual(decide.state_of(cand("overturned", by)), (state, by))
        with self.assertRaises(ValueError):
            decide.state_of(cand("undecided"))

    def test_p2(self):
        out = decide.decide_place(gen.p2())
        self.assertEqual(out["decision"]["records"], [{
            "record": R, "place": "b3", "source": "person", "claim": P1, "also": [], "also_source": "person",
            "also_act": P1}])
        self.assertEqual(out["decision"]["claims"], [
            {"claim": MODEL1, "state": "outranked", "by": ["by-person"]},
            {"claim": P1, "state": "in_force", "by": []}])
        self.assertEqual(out["decision"]["set"]["id"], "pneuma-rules-place/0")

    def test_the_default_s_entries(self):
        b = gen.batch([], records=[gen.record(R, [{"kind": "text"}, {"kind": "tool-use"}])])
        rec = decide.decide_place(b)["decision"]["records"][0]
        self.assertEqual((rec["place"], rec["source"], rec["also"], rec["also_act"]), ("b1", "default", ["b6"], R))

    def test_entries_in_category_order(self):
        b = gen.batch([gen.act(A1, 5, R, "b12", "b6", "b2")], open_=["b12"])
        self.assertEqual(decide.decide_place(b)["decision"]["records"][0]["also"], ["b2", "b6", "b12"])


class RemovalTest(unittest.TestCase):
    def test_a_refused_removal_is_repaired(self):
        rs = decide.load("place")
        self.assertTrue(reason.check(reason.without(rs, "rule:by-model")))
        cs = decide.repaired(rs, "rule:by-model")
        self.assertIn(("by-person", "by-default"), set(cs.rs.outranks))

    def test_an_idle_part_is_found(self):
        rs = decide.load("place")
        cases = [("P1", decide.place_facts(gen.batch([gen.model(MODEL1, 5, R, "b2")])))]
        idle = {p["part"] for p in decide.removals(rs, cases) if not p["changes"]}
        self.assertIn("overturn:closed", idle)
        self.assertNotIn("rule:by-model", idle)


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual(list(files), ["place.json"])
        cases = files["place.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 42)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 20)
        self.assertEqual(len(cases), 63)

    def test_p6_is_p3(self):
        cases = {c["name"]: c for c in build()["place.json"]["cases"]}
        self.assertEqual(cases["P6"]["expect"], cases["P3"]["expect"])
        self.assertNotEqual(cases["P6"]["input"], cases["P3"]["input"])

    def test_a_wrong_claim_fails_the_build(self):
        saved = copy.deepcopy(gen.CASES)
        try:
            name, about, b, why_not, places, states, replaced = gen.CASES[0]
            gen.CASES[0] = (name, about, b, why_not, places, {MODEL1: ("refused", ["closed"])}, replaced)
            with self.assertRaises(gen.Failed):
                gen.build_place()
        finally:
            gen.CASES[:] = saved

    def test_contract_tables_match(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(gen.contract_problems(markdown, build()), [])

    def test_contract_table_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        files = build()
        plants = {
            "a code dropped": ("| `bad-also` | An \"also\" entry", "| `bad-entry` | An \"also\" entry"),
            "a code whose case gives another": ("| P11-repeated-seq |", "| P11-repeated-id |"),
            "the code table missing": ("| Code | Meaning |", "| Error | Meaning |"),
            "states out of order": ("| `replaced` | Overturned by `replaced`", "| `superseded` | Overturned by"),
            "a state whose case does not give it": ("| `retracted` | Overturned by `retracted`, and by neither "
                                                    "refusal | P4 |",
                                                    "| `retracted` | Overturned by `retracted`, and by neither "
                                                    "refusal | P1 |"),
            "the state table missing": ("| State | Meaning |", "| Status | Meaning |"),
            "a fact dropped": ("| `other_session` | claim |", "| `session_of` | claim |"),
            "the fact table missing": ("| Fact | Arguments |", "| Atom | Arguments |"),
            "a part whose case does not change": ("| `overturn:same-as-default` | P8 |",
                                                  "| `overturn:same-as-default` | P9 |"),
            "a part dropped": ("| `rule:later-replaces` | P3 | none |\n", ""),
            "the part table missing": ("| Part | A case", "| Piece | A case"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.contract_problems(markdown.replace(old, new), files))


if __name__ == "__main__":
    unittest.main()
