"""Independent controls for checked field links and their routing boundary."""

import unittest

import field_links
import phrasing
import relations
import routing


class FieldLinkTests(unittest.TestCase):
    def assert_link(self, left, right, basis):
        for wanted, offered in ((left, right), (right, left)):
            with self.subTest(wanted=wanted, offered=offered):
                result = field_links.explain(wanted, offered)
                self.assertIs(result["separate"], True)
                self.assertEqual(result["basis"], basis)
                self.assertIs(field_links.separate(wanted, offered), True)

    def assert_retained(self, left, right):
        for wanted, offered in ((left, right), (right, left)):
            with self.subTest(wanted=wanted, offered=offered):
                self.assertIs(field_links.separate(wanted, offered), False)

    def test_preserves_prior_positives_vetoes_and_missing_links(self):
        pairs = (
            ("badge colour", "tag holder"),
            ("badge colour", "cap colour"),
            ("badge colour", "cap appearance"),
            ("badge colour", "tag colour"),
            ("tag colour", "cap colour"),
            ("paper colour", "paper weight"),
            ("paper weight", "paper thickness"),
            ("paper colour", "ink colour"),
            ("mug colour", "mug capacity"),
            ("mug colour", "paper colour"),
            ("bicycle frame colour", "bicycle bell tone"),
            ("bicycle bell tone", "bicycle bell colour"),
        )
        for pair in pairs:
            for direction in (pair, pair[::-1]):
                with self.subTest(direction=direction):
                    self.assertEqual(field_links.explain(*direction), relations.explain(*direction))

    def test_distinct_artifact_roles_apply_to_multiple_known_objects(self):
        for left, right in (
            ("slip sieve size", "vat paddle wrap"),
            ("flour sieve mesh size", "stirring rod length"),
            ("cream whisk handle", "glaze jar material"),
            ("pocket scale", "bowl rack material"),
            ("bench scale capacity", "tea flask capacity"),
            ("terrain pin foot", "dome chart scale"),
            ("dome chart scale", "transit gauge stripe"),
            ("maintenance manual title", "tripod strap"),
            ("star atlas cover", "telescope aperture"),
        ):
            self.assert_link(left, right, "independent objects")

    def test_named_attachments_and_components_require_direct_links(self):
        for left, right in (
            ("dial colour", "dial holder"),
            ("tripod height", "tripod strap"),
            ("pitcher capacity", "pitcher base material"),
            ("star atlas title", "star atlas cover"),
            ("terrain pin length", "terrain pin foot"),
        ):
            self.assert_link(left, right, "object and attachment")
        for left, right in (
            ("tripod strap length", "tripod head material"),
            ("telescope dust cap diameter", "telescope focus knob diameter"),
            ("kettle handle", "kettle spout"),
        ):
            self.assert_link(left, right, "independent components")

    def test_exact_attributes_are_required_and_links_do_not_compose(self):
        for left, right in (
            ("flour sieve material", "flour sieve mesh size"),
            ("mixing tub capacity", "mixing tub material"),
            ("dial colour", "dial diameter"),
            ("tea flask colour", "tea flask material"),
        ):
            self.assert_link(left, right, "independent attributes")
        for left, right in (
            ("slip sieve size", "slip sieve mesh size"),
            ("dial colour", "dial label"),
            ("tripod material", "tripod material"),
            ("telescope aperture", "telescope focal length"),
        ):
            self.assert_retained(left, right)

    def test_role_separation_does_not_extend_through_a_shared_neighbour(self):
        self.assert_link("dome chart scale", "dial colour", "independent objects")
        self.assert_link("dome chart scale", "telescope aperture", "independent objects")
        self.assert_retained("dial colour", "telescope aperture")
        self.assert_link("dial colour", "dial holder", "object and attachment")
        self.assert_retained("timer dial colour", "dial holder")
        self.assert_retained("bench scale capacity", "spring balance capacity")

    def test_possible_aliases_and_uncatalogued_names_hold(self):
        for left, right in (
            ("dial colour", "dial face colour"),
            ("dial colour", "timer dial colour"),
            ("route flag colour", "trail flag colour"),
            ("mug colour", "tea flask colour"),
            ("dial colour", "gauge face colour"),
            ("dome chart scale", "terrain pin base cap"),
            ("scope cap", "scope handle"),
            ("slip sieve size", "brush ferry stamp"),
            ("dial colour", "dial holder for Dune"),
            ("dial colour", "Dial Holder"),
            ("dial colour", None),
        ):
            self.assert_retained(left, right)

    def test_real_check_traces_show_held_and_overturned_bases(self):
        held = field_links.explain("field map width", "tripod strap length")
        expected_steps = ["0", "O", "X", "1", "2", "O", "X", "3"]
        self.assertEqual(held["traces"][0]["steps"], expected_steps)
        origin, relation = held["traces"][0]["passes"]
        self.assertIn(["source", "1"], origin["O"]["checked"])
        self.assertIn(["relation", "1"], relation["O"]["checked"])
        self.assertEqual(relation["X"]["defaults"][0]["fate"], "held")

        vetoed = field_links.explain("field map width", "tripod strap finish")
        self.assertIs(vetoed["separate"], False)
        self.assertEqual(vetoed["basis"], "independent objects")
        relation = vetoed["traces"][0]["passes"][1]
        self.assertIn(["doubt", "1"], relation["O"]["checked"])
        self.assertEqual(relation["X"]["defaults"][0]["fate"], "overturned")
        self.assertEqual(relation["X"]["defaults"][0]["overturned_by"], ["deny-use-on-doubt"])

        alias = field_links.explain("route flag colour", "trail flag colour")
        self.assertIn(["doubt", "1"], alias["traces"][0]["passes"][1]["O"]["checked"])
        unknown = field_links.explain("field map width", "travel folio width")
        self.assertTrue(unknown["traces"][0]["passes"][0]["O"]["gaps"])

    def test_same_field_objections_remain_regardless_of_scope_or_value(self):
        target = phrasing.ask("What is my dial colour for Cerule in Warehouse?")[1]
        reports = (
            ("deny", "My dial colour is not Bronze."),
            ("doubt", "I am not sure what my dial colour is."),
            ("correct", "I changed my dial colour for Cerule in Warehouse from Bronze to Umber."),
            ("assert", "My dial colour for Toral in Courtyard is White."),
        )
        for kind, text in reports:
            with self.subTest(kind=kind):
                report = phrasing.read(text)
                self.assertEqual(report["kind"], kind)
                self.assertEqual(report["field"], target)
                self.assert_retained(target, report["field"])

    def test_field_links_respect_rows_protected_by_the_caller(self):
        wanted = phrasing.ask("What is my slip sieve material for Cerule in Warehouse?")[1]
        source = phrasing.read("My slip sieve material for Cerule in Warehouse is Bronze.")
        repeated = phrasing.read("My vat paddle material for Cerule in Warehouse is Bronze.")
        unrelated = phrasing.read("My bowl rack material for Cerule in Warehouse is Ash.")
        self.assertEqual(source["value"], repeated["value"])
        self.assertIs(field_links.separate(wanted, repeated["field"]), True)
        # The caller has protected the repeated literal and the challenge.
        # The directory receives only the resulting field metadata.
        directory = routing.Directory([
            ("source", "reply-0", source["field"]),
            ("value-match", "reply-1", None),
            ("objection", "reply-2", None),
            ("separate", "reply-3", unrelated["field"]),
        ])
        receipts = [
            ("source", "reply-0"), ("value-match", "reply-1"),
            ("objection", "reply-2"), ("separate", "reply-3"),
        ]
        self.assertEqual(
            directory.select((wanted,), receipts, field_links.separate),
            ("source", "value-match", "objection"),
        )
        # A competing reading prevents the same positive exclusion.
        self.assertEqual(
            directory.select((wanted, unrelated["field"]), receipts, field_links.separate),
            ("source", "value-match", "objection", "separate"),
        )

    def test_long_varied_cut_keeps_challenges_and_unlinked_roles_in_order(self):
        # The inventory uses exact field work. Unknown phrases exercise the
        # same routing boundary as the structured reports.
        authored = (
            ("My flour sieve mesh size is Fine.", True, False),
            ("My pocket scale resolution is Coarse.", True, False),
            ("My glaze jar material is Glass.", True, False),
            ("My tool rack width is Wide.", True, False),
            ("My cream whisk handle length is Short.", True, True),
            ("My field map scale is Large.", True, True),
            ("My travel pouch length is Small.", True, True),
            ("My mixing tub finish is Glossy.", True, True),
            ("My vat paddle material is not Copper.", False, True),
            ("I suspect my vat paddle material is Stone.", False, True),
            ("Which wrapping did I use?", False, True),
            ("The other tool may have been meant.", False, True),
        )
        wanted = phrasing.ask("What is my vat paddle material?")[1]
        rows = []
        kept = []
        for i, (text, classifiable, should_keep) in enumerate(authored * 16):
            parsed = phrasing.read(text)
            field = parsed["field"] if classifiable else None
            receipt = (f"prompt-{i}", f"reply-{i}")
            rows.append((*receipt, field))
            if should_keep:
                kept.append(receipt[0])
        cut = [(prompt, reply) for prompt, reply, _ in rows]
        directory = routing.Directory(rows)
        self.assertEqual(len(cut), 192)
        self.assertEqual(len(kept), 128)
        self.assertEqual(directory.select((wanted,), cut, field_links.separate), tuple(kept))
