"""Term selection must never invent words, ids, answers or extra results."""
import unittest

from vault_probe import focus, package


class VaultProbe(unittest.TestCase):
    def test_focus_preserves_words_and_prefers_selective_terms(self):
        question = "Which tram for Orchard?"
        visible = ["tram for Orchard", "tram for us", "for the walk"]
        self.assertEqual(focus(question, visible), [question, "orchard tram for", "orchard"])
        self.assertEqual(focus("Unknown?", visible), ["Unknown?"] * 3)

    def test_positions_are_distinct_and_in_range(self):
        row = {"id": "q", "turns": [{"id": "u", "text": "Blue", "day": 1, "status": "live"}]}
        def read(raw):
            return package(row, ["u"], {"u": "Blue"}, 2, 2, raw)
        self.assertEqual(read(b"[0]\n[]\n[]\n")["arms"]["full"]["returned"], ["u"])
        for raw in (b"[]", b"[-1]\n[]\n[]", b"[1]\n[]\n[]", b"[0,0]\n[]\n[]"):
            with self.assertRaises(ValueError):
                read(raw)
