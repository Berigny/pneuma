"""Matched readings and the consequences of nested support."""

import unittest

from walk_trial import MODES, compare, inspect, resolve
from wording_panel import cases


QUESTION = "What is my badge colour for Cedar in West?"
SOURCE = "My badge colour for Cedar in West is Teal."


def inputs(*statements, query=QUESTION, candidates=("t0",)):
    return dict(question=query, candidates=list(candidates), turns=[
        dict(id=f"t{i}", status="live", text=text, day=i + 1)
        for i, text in enumerate(statements)
    ])


class MatchedWalk(unittest.TestCase):
    def check_modes(self, reading, packet):
        direct, traces = inspect(**reading, mode="walk")
        self.assertEqual(direct, packet)
        self.assertEqual(inspect(**reading, mode="indexed"), (direct, traces))
        self.assertEqual(inspect(**reading, mode="flat")[0], packet)
        return traces

    def test_neither_same_named_child_nor_sibling_replaces_the_source(self):
        other = "My badge colour for Cedar in East is Gray."
        sibling = "My badge colour for Maple in West is Amber."
        reading = inputs(SOURCE, other, sibling, candidates=("t2", "t1", "t0"))
        traces = self.check_modes(reading, ("t0", "Teal"))
        self.assertEqual(len(traces), 3)
        reading["candidates"] = ["t1"]
        self.check_modes(reading, None)
        self.check_modes(inputs(other, sibling), None)

    def test_parent_doubt_stops_a_held_child_without_a_candidate_hint(self):
        reading = inputs(SOURCE, "My badge colour in West might be Blue.")
        traces = self.check_modes(reading, None)
        self.assertEqual(len(traces), 3)
        self.assertEqual(traces[1]["passes"][1]["X"]["defaults"][0]["fate"], "overturned")
        self.assertIn(["parent-usable", "3"], traces[2]["passes"][0]["O"]["gaps"][0]["missing"])
        self.check_modes(inputs(SOURCE, "My badge colour in East might be Blue."), ("t0", "Teal"))

    def test_doubt_outside_the_shortlist_is_a_checked_objection(self):
        for other in ("My badge colour for Cedar in West is not Teal.",
                      "My badge colour for Cedar in West is Amber."):
            trace = self.check_modes(inputs(SOURCE, other), None)
            self.assertEqual(trace[-1]["passes"][1]["X"]["defaults"][0]["status"], "defeated")

    def test_transition_needs_link_and_fresh_report_and_keeps_its_exact_span(self):
        change = "I changed my badge colour for Cedar in West from Teal to Indigo."
        trace = self.check_modes(inputs(SOURCE, change, candidates=("t1",)), ("t1", "Indigo"))
        self.assertEqual([len(t["passes"]) for t in trace], [2, 2, 4])
        self.check_modes(inputs(SOURCE, change), None)
        self.check_modes(inputs(change), None)
        self.check_modes(inputs(change, SOURCE), None)
        self.check_modes(inputs(SOURCE, change, SOURCE, candidates=("t1",)), None)

    def test_a_context_is_not_an_item_and_a_missing_parent_cannot_hide_a_denial(self):
        self.check_modes(inputs("My badge colour in Cedar in West is Teal."), None)
        self.check_modes(inputs(SOURCE, "My badge colour for Cedar is not Teal."), None)

    def test_an_opaque_gap_never_yields_a_source_or_a_trace(self):
        for state in ("erased", "withdrawn", "tainted"):
            probe = inputs(SOURCE, "Unavailable.")
            probe["turns"][1] = dict(id="t1", day=2, status=state)
            self.assertEqual(self.check_modes(probe, None), [])
        self.check_modes(inputs(SOURCE, "Scratch that."), None)
        bad = inputs(SOURCE, SOURCE)
        bad["turns"][1]["id"] = "t0"
        self.check_modes(bad, None)

    def test_panel_denominators_and_index_parity(self):
        reports = compare(cases())
        self.assertEqual(set(reports), set(MODES))
        for mode, report in reports.items():
            with self.subTest(mode=mode):
                self.assertEqual(sum(report[k] for k in ("supported", "unsupported", "silent", "miss")), 48)
        self.assertEqual(reports["walk"], reports["indexed"])
        self.assertGreater(reports["walk"]["nested"], 0)
        self.assertEqual(reports["prior"]["supported"], 6)
        for reader in ("flat", "walk", "indexed"):
            result = reports[reader]
            self.assertEqual((result["supported"], result["silent"], result["unsupported"]), (14, 23, 0))
            self.assertEqual((result["gained"], result["lost"]), (9, 1))


def linked_questions():
    """Vary depth and failure separately from the independent wording panel."""
    roles = ("lab", "station", "console", "panel", "tray", "slot")
    for depth in range(1, 7):
        path = ["West"]
        facts = []
        for i, role in enumerate(roles[:depth], 1):
            key = f"K{i:02}"
            facts.append(f"My {role} key in {' in '.join(reversed(path))} is {key}.")
            path.append(key)
        ask = " in my ".join(reversed(roles[:depth]))
        query = f"What is my badge colour for my {ask} in West?"
        field = f"badge colour for {' in '.join(reversed(path))}"
        leaf = f"My {field} is Indigo."
        wrong = leaf.replace(path[-1], "K99")
        change = f"I corrected my {field} from Indigo to Bronze."
        ids = tuple(f"t{i}" for i in range(depth + 1))
        common = dict(query=query, candidates=ids)
        yield "ok", inputs(*facts, leaf, **common), (ids, "Indigo")
        changed = (*ids[:-1], f"t{depth + 1}")
        yield "change", inputs(*facts, leaf, change, query=query, candidates=changed), (changed, "Bronze")
        yield "missing", inputs(*facts[1:], leaf, query=query, candidates=ids[:-1]), None
        yield "disputed", inputs(*facts, leaf, "My lab key in West is K99.", **common), None
        yield "sibling", inputs(*facts, wrong, **common), None
        yield "denied", inputs(*facts, leaf, f"My {field} is not Indigo.", **common), None
        yield "short", inputs(*facts, leaf, query=query, candidates=ids[1:]), None
        opaque = inputs(*facts, leaf, **common)
        opaque["turns"][0] = dict(id="t0", day=1, status="erased")
        yield "opaque", opaque, None


class LinkedSubjects(unittest.TestCase):
    def test_all_critical_links_are_cited_and_every_failure_withholds_the_full_chain(self):
        comparisons = list(linked_questions())
        self.assertEqual(len(comparisons), 48)
        self.assertEqual(sum(key is not None for _, _, key in comparisons), 12)
        for group, request, target in comparisons:
            with self.subTest(group=group, question=request["question"]):
                for arm in ("flat", "walk", "indexed"):
                    self.assertIsNone(inspect(**request, mode=arm)[0])
                    self.assertEqual(resolve(**request, mode=arm), target)

    def test_a_display_name_is_not_a_checked_key(self):
        for value in ("Elm", "Cedar", "K2", "k01"):
            request = inputs(f"My lab key in West is {value}.",
                             f"My badge colour for {value} in West is Indigo.",
                             query="What is my badge colour for my lab in West?", candidates=("t0", "t1"))
            self.assertIsNone(resolve(**request, mode="walk"))


class ScopeRetest(unittest.TestCase):
    def test_review_denial_without_the_middle_qualifier(self):
        request = inputs("My badge colour for Cedar in West in North is Teal.",
                         "My badge colour for Cedar in North is not Teal.",
                         query="What is my badge colour for Cedar in West in North?")
        for arm in ("flat", "walk", "indexed"):
            self.assertIsNone(inspect(**request, mode=arm)[0])

    def test_every_proper_subset_at_seven_levels_can_still_object(self):
        labels = ("Cedar", "West", "North", "Pier", "Quay", "Harbour", "Coast")
        where = " for " + " in ".join(labels)
        query = "What is my badge colour" + where + "?"
        report = "My badge colour" + where + " is Teal."
        for mask in range((1 << len(labels)) - 1):
            parts = [label for i, label in enumerate(labels) if (1 << i) & mask]
            scope = (" for " if mask & 1 else " in ") + " in ".join(parts) if parts else ""
            request = inputs(report, f"My badge colour{scope} is not Teal.", query=query)
            for arm in ("flat", "walk", "indexed"):
                with self.subTest(mask=mask, arm=arm):
                    self.assertIsNone(inspect(**request, mode=arm)[0])

    def test_scope_can_be_incomplete_on_either_side(self):
        for objection in ("My badge colour for Cedar in North might be Blue.",
                          "My badge colour for Cedar in North is Amber.",
                          "My badge colour for Cedar in North is not Teal."):
            request = inputs("My badge colour for Cedar is Teal.", objection,
                             query="What is my badge colour for Cedar?")
            for arm in ("flat", "walk", "indexed"):
                self.assertIsNone(inspect(**request, mode=arm)[0])

    def test_a_key_claimed_by_a_second_role_cannot_authorise_a_join(self):
        for region, target in (("West", None), ("East", (("t0", "t1"), "Indigo"))):
            query = "What is my badge colour for my lab in West?"
            item = inputs("My lab key in West is K01.", "My badge colour for K01 in West is Indigo.",
                          f"My station key in {region} is K01.", query=query, candidates=("t0", "t1"))
            for arm in ("flat", "walk", "indexed"):
                self.assertEqual(resolve(**item, mode=arm), target)
