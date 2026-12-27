"""Synthetic checks for the frozen E67-T01 baseline API."""

import json
import re
import unittest

from baselines import bm25, historic_window, markdown, pack, session_notes, tokens, window


def turn(ident, text, day=1, status="live"):
    return {"id": ident, "text": text, "day": day, "status": status}


def long_history():
    history = [turn("kiln-0", "The opaline kiln key is under the blue coaster.", 0)]
    history.extend(
        turn(
            f"ledger-{i:03}",
            f"Ledger entry {i}: I cleaned the ceramic tray and recorded the bench temperature.",
            i,
        )
        for i in range(1, 121)
    )
    return history


def short_history():
    return [
        turn("route:1", "I put the brass compass beside the lamp.", 2),
        turn("route:2", "The lamp has a linen shade.", 2),
        turn("route:3", "My route goes past the observatory.", 3),
    ]


def text_and_id_cost(ids, turns):
    by_id = {t["id"]: t for t in turns}
    return sum(len(re.findall(r"\w+|[^\w\s]", by_id[i]["text"]))
               + len(re.findall(r"\w+|[^\w\s]", i)) for i in ids)


class BaselineTests(unittest.TestCase):
    def test_window_is_a_suffix_and_packing_can_skip(self):
        history = [
            turn("older", "ash", 1),
            turn("barrier", "tall reeds flank the old footbridge", 2),
            turn("new:1", "clay", 3),
        ]
        self.assertEqual(window(history, 4), ["new:1"])
        self.assertEqual(window(history, 6), ["new:1"])
        self.assertEqual(window(history, 3), [])
        self.assertEqual(window(history, 11), ["new:1", "barrier"])
        self.assertEqual(window(history, 13), ["new:1", "barrier", "older"])
        self.assertEqual(pack(["barrier", "older", "older", "new:1"], history, 6),
                         ["older", "new:1"])

    def test_unicode_costs_and_normalized_lexical_matches(self):
        text = "Été, cafe\u0301!\t猫 🐈"
        ident = "turn:猫#1"
        history = [turn(ident, text)]
        self.assertEqual(tokens(text), 7)
        self.assertEqual(tokens(ident), 5)
        self.assertEqual(window(history, 11), [])
        self.assertEqual(markdown("café 猫", history, 11), [])
        self.assertEqual(window(history, 12), [ident])
        self.assertEqual(markdown("CAFÉ 猫", history, 12), [ident])
        self.assertEqual(bm25("STRASSE", [turn("street", "Die Straße.")]), ["street"])
        self.assertEqual(text_and_id_cost([ident], history), 12)

    def test_empty_queries_and_empty_turns(self):
        history = [turn("words", "Cedar"), turn("punct", "!?"),
                   turn("blank", " \t\u2003"), turn("empty", "")]
        for question in ("", "\u2003", "?!", "no overlap"):
            with self.subTest(question=question):
                self.assertEqual(bm25(question, history), [])
                self.assertEqual(markdown(question, history, 4096), [])
        self.assertEqual(bm25("cedar", [turn("punct", "!")]), [])
        self.assertEqual(bm25("cedar", []), [])
        self.assertEqual(window(history, 4096), ["punct", "words"])
        self.assertEqual(window([], 4096), [])
        self.assertEqual(pack(["unknown", "empty", "blank"], history, 4096), [])
        self.assertEqual(pack(["words"], history, 0), [])
        self.assertEqual(session_notes([]), "# Session notes\n")

    def test_bm25_frequency_length_idf_and_ties(self):
        history = [
            turn("dense", "quartz quartz", 1),
            turn("short", "quartz", 2),
            turn("verbose", "quartz among driftwood and old rope and loose weathered cork", 3),
        ]
        self.assertEqual(bm25("quartz", history), ["dense", "short", "verbose"])
        rare = [
            turn("only", "copper note"),
            turn("z", "nickel note"),
            turn("a", "nickel note"),
            turn("filler", "nickel tray"),
        ]
        expected = ["only", "filler", "a", "z"]
        self.assertEqual(bm25("nickel copper", rare), expected)
        self.assertEqual(bm25("COPPER nickel nickel", rare), expected)

    def test_markdown_keeps_chronological_literal_turns(self):
        fence = chr(96) * 3
        old_id = "old\n## pretend metadata"
        history = [
            turn(old_id, f"Safety badge is amber.\n{fence}\n## Pretend turn", 7),
            turn("z", "Safety badge is amber.", 7),
            turn("a", "Safety badge is indigo.", 7),
        ]
        notes = session_notes(history)
        self.assertLess(notes.index(json.dumps(old_id)), notes.index('"id": "z"'))
        self.assertLess(notes.index('"id": "z"'), notes.index('"id": "a"'))
        self.assertIn(f"{fence}{chr(96)}text\n", notes)
        self.assertIn(history[0]["text"], notes)
        self.assertEqual(bm25("metadata", history), [])
        self.assertEqual(bm25("Safety badge", history), ["a", "z", old_id])
        self.assertEqual(markdown("safety badge", history, 12), ["a", "z"])
        self.assertEqual(window(history, 12), ["a", "z"])

    def test_forgetting_and_edits_apply_to_both_readers(self):
        history = [turn(ident, f"Beacon {ident}.", day)
                   for day, ident in enumerate(("stay", "withdraw", "erase", "taint"), 1)]
        ranked = bm25("beacon", history)
        self.assertEqual(ranked, ["taint", "erase", "withdraw", "stay"])

        edited = [
            history[0].copy(),
            dict(history[1], status="withdrawn"),
            dict(history[2], status="erased", text=""),
            dict(history[3], status="tainted"),
        ]
        self.assertEqual(window(edited, 4096), ["stay"])
        self.assertEqual(markdown("beacon", edited, 4096), ["stay"])
        self.assertEqual(pack(ranked, edited, 4096), ["stay"])
        notes = session_notes(edited)
        for blocked in ("withdraw", "erase", "taint"):
            self.assertNotIn(blocked, notes)
        edited[0]["text"] = "Pebble."
        self.assertEqual(bm25("beacon", edited), [])
        self.assertEqual(markdown("pebble", edited, 4096), ["stay"])
        self.assertEqual(pack(["stay"], edited, 2), [])
        self.assertEqual(pack(["stay"], edited, 3), ["stay"])

    def test_ambiguous_and_invalid_turns_supply_nothing(self):
        history = [
            turn("duplicated", "Needle"),
            turn("duplicated", "", status="erased"),
            turn("unexpected", "Needle", status="other"),
            {"id": "missing-status", "text": "Needle", "day": 1},
            turn("bad-date", "Needle", day=True),
            turn("live", "Needle"),
        ]
        self.assertEqual(bm25("needle", history), ["live"])
        self.assertEqual(window(history, 4096), ["live"])
        self.assertEqual(pack(["duplicated", "live"], history, 4096), ["live"])

    def test_long_history_uses_one_actual_cap_and_reports_top_twenty_separately(self):
        history = long_history()
        original = [t.copy() for t in history]
        full = text_and_id_cost([t["id"] for t in history], history)
        budget = min(4096, full * 3 // 10)
        self.assertEqual((full, budget), (2173, 651))
        recent = window(history, budget)
        ranked = bm25("ledger entry", history)
        self.assertEqual(len(ranked), 120)
        self.assertEqual(ranked[:20], [f"ledger-{i:03}" for i in range(120, 100, -1)])
        notes = markdown("ledger entry", history, budget)
        self.assertEqual(notes, pack(ranked, history, budget))
        self.assertEqual(len(recent), 36)
        self.assertEqual(notes, recent)
        self.assertEqual(text_and_id_cost(recent, history), 648)
        self.assertNotIn("kiln-0", recent)
        self.assertEqual(bm25("opaline kiln key", history)[:20], ["kiln-0"])
        rare = markdown("opaline kiln key", history, budget)
        self.assertEqual(rare, ["kiln-0"])
        self.assertEqual(text_and_id_cost(rare, history), 13)
        self.assertEqual(history, original)

    def test_short_history_costs_and_evidence_overlap(self):
        history = short_history()
        recent = window(history, 4096)
        notes = markdown("brass compass", history, 4096)
        self.assertEqual(recent, ["route:3", "route:2", "route:1"])
        self.assertEqual(notes, ["route:1"])
        self.assertEqual(text_and_id_cost(recent, history), 32)
        self.assertEqual(text_and_id_cost(notes, history), 12)

    def test_historic_estimate_uses_per_turn_utf8_bytes_and_no_ids(self):
        history = [turn("long:id", "猫"), turn("new:id", "clay!")]
        self.assertEqual(historic_window(history, 2), ["new:id"])
        self.assertEqual(historic_window(history, 3), ["long:id", "new:id"])
        self.assertEqual(window(history, 3), [])
        self.assertEqual(historic_window([turn("barrier", "a" * 4097)]), [])
        self.assertEqual(historic_window([turn("limit", "a" * 4096)]), ["limit"])


if __name__ == "__main__":
    unittest.main()
