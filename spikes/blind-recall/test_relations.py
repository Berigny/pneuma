"""Local E71-T01 controls for checked separation."""

import unittest

import phrasing
import relations


class RelationTests(unittest.TestCase):
    def assert_separate_in_both_directions(self, a, b, basis):
        for wanted, offered in ((a, b), (b, a)):
            with self.subTest(wanted=wanted, offered=offered):
                trace = relations.explain(wanted, offered)
                self.assertIs(trace["separate"], True)
                self.assertEqual(trace["basis"], basis)
                self.assertIs(relations.separate(wanted, offered), True)

    def assert_retained_in_both_directions(self, a, b):
        for wanted, offered in ((a, b), (b, a)):
            with self.subTest(wanted=wanted, offered=offered):
                self.assertIs(relations.separate(wanted, offered), False)

    def test_badge_and_holder_are_separate_in_both_directions(self):
        for holder in ("tag holder", "badge holder", "tag holder colour"):
            self.assert_separate_in_both_directions(
                "badge colour", holder, "object and attachment"
            )

    def test_bound_badge_code_stays_separate_from_its_holder(self):
        self.assert_separate_in_both_directions("badge code", "tag holder", "object and attachment")
        self.assert_retained_in_both_directions("badge code", "tag code")

    def test_requested_holder_keeps_holder_objections(self):
        question = "What is my tag holder for Reed in Dune?"
        target = phrasing.ask(question)
        badge = phrasing.read("My badge colour for Reed in Dune is Maroon.")
        denial = phrasing.read("My tag holder for Reed in Dune is not Felt Loop.")
        self.assertEqual((target, badge["path"], denial["path"]),
                         ((("dune", "reed"), "tag holder"),
                          ("dune", "reed"), ("dune", "reed")))
        self.assertEqual(denial["kind"], "deny")
        self.assertTrue(relations.separate(target[1], badge["field"]))
        self.assertFalse(relations.separate(target[1], denial["field"]))

    def test_cap_and_badge_are_independent_objects(self):
        self.assert_separate_in_both_directions(
            "badge colour", "cap colour", "independent objects"
        )

    def test_paper_attributes_and_mug_attributes_are_checked_individually(self):
        for pair in (
            ("paper weight", "paper colour"),
            ("paper thickness", "paper colour"),
            ("mug capacity", "mug colour"),
        ):
            self.assert_separate_in_both_directions(*pair, "independent attributes")

    def test_two_named_bicycle_components_have_an_explicit_relationship(self):
        for offered in ("bicycle bell colour", "bicycle bell tone"):
            self.assert_separate_in_both_directions(
                "bicycle frame colour", offered, "independent objects"
            )
        self.assert_retained_in_both_directions("bicycle bell tone", "bicycle bell colour")

    def test_possible_aliases_remain_visible(self):
        for pair in (
            ("badge colour", "tag colour"),
            ("badge holder", "tag holder"),
            ("badge holder colour", "tag holder colour"),
        ):
            self.assert_retained_in_both_directions(*pair)
            explained = relations.explain(*pair)
            self.assertIn(["doubt", "1"], explained["traces"][0]["passes"][1]["O"]["checked"])

    def test_uncertain_attributes_even_on_separately_named_objects(self):
        for attribute in ("appearance", "hue", "shade", "finish", "pigmentation"):
            for name in ("badge", "tag", "tag holder", "cap"):
                self.assert_retained_in_both_directions("badge colour", f"{name} {attribute}")

    def test_missing_links_or_context_never_supply_separation(self):
        for pair in (
            ("badge colour", "holder"),
            ("badge colour", "tag mount colour"),
            ("badge colour", "colour"),
            ("badge colour", "badge cap colour"),
            ("cap colour", "badge colour for Reed"),
            ("paper colour", "ink colour"),
            ("paper colour", "mug colour"),
            ("bicycle frame colour", "bicycle colour"),
            ("bicycle frame colour", "bicycle wheel colour"),
            ("tag holder", ""),
            ("tag holder", None),
        ):
            self.assert_retained_in_both_directions(*pair)

    def test_symmetric_links_do_not_propagate_through_their_cycles(self):
        self.assertTrue(relations.separate("badge colour", "tag holder"))
        self.assertTrue(relations.separate("tag holder", "tag colour"))
        self.assert_retained_in_both_directions("badge colour", "tag colour")
        self.assertTrue(relations.separate("badge colour", "cap colour"))
        self.assert_retained_in_both_directions("tag colour", "cap colour")
        self.assertTrue(relations.separate("paper weight", "paper colour"))
        self.assertTrue(relations.separate("paper colour", "paper thickness"))
        self.assert_retained_in_both_directions("paper weight", "paper thickness")

    def test_same_object_and_attribute_objection_is_retained(self):
        path, wanted = phrasing.ask("What is my badge colour for Reed in Dune?")
        for text in (
            "My badge colour for Reed in Dune is not Maroon.",
            "I suspect my badge colour for Reed in Dune is Violet.",
            "I changed my badge colour for Reed in Dune from Maroon to Violet.",
            "My tag colour for Reed in Dune is Indigo.",
        ):
            with self.subTest(text=text):
                report = phrasing.read(text)
                self.assertEqual(report["path"], path)
                self.assertFalse(relations.separate(wanted, report["field"]))

    def test_explain_contains_held_constraint_and_adaptation_traces(self):
        result = relations.explain("paper weight", "paper colour")
        self.assertTrue(result["separate"])
        (trace,) = result["traces"]
        self.assertEqual(trace["steps"], ["0", "O", "X", "1", "2", "O", "X", "3"])
        origin, relation = trace["passes"]
        self.assertIn(["source", "1"], origin["O"]["checked"])
        self.assertIn(["relation", "1"], relation["O"]["checked"])
        (default,) = relation["X"]["defaults"]
        self.assertEqual(default["fate"], "held")

    def test_explain_overturns_a_separation_when_attribute_scope_is_uncertain(self):
        result = relations.explain("badge colour", "cap appearance")
        self.assertFalse(result["separate"])
        self.assertEqual(result["basis"], "independent objects")
        relation = result["traces"][0]["passes"][1]
        self.assertIn(["relation", "1"], relation["O"]["checked"])
        self.assertIn(["doubt", "1"], relation["O"]["checked"])
        (default,) = relation["X"]["defaults"]
        self.assertEqual(default["fate"], "overturned")
        self.assertEqual(default["overturned_by"], ["deny-use-on-doubt"])

    def test_unknown_field_leaves_a_constraint_gap(self):
        result = relations.explain("badge colour", "tag mount colour")
        self.assertFalse(result["separate"])
        self.assertIsNone(result["basis"])
        origin, relation = result["traces"][0]["passes"]
        self.assertTrue(origin["O"]["gaps"])
        self.assertEqual(relation["X"].get("defaults", []), [])


if __name__ == "__main__":
    unittest.main()
