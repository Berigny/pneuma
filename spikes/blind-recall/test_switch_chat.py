"""Exercise isolation without requiring local inference weights."""
import os
import tempfile
import unittest

import early_chat
import switch_chat as chat


class Framing(unittest.TestCase):
    def test_arms_rotate_and_only_checked_memory_goes_to_first_call(self):
        contexts = dict(checked="source", full="far", recent="latest", ordinary="hits")
        calls = []
        for offset in range(4):
            measures = chat.measure(lambda r: calls.append(r) or "Raw.", contexts, "Test?", offset)
            self.assertEqual(measures[0]["arm"], chat.ARMS[offset])
            self.assertEqual({r["arm"] for r in measures}, set(chat.ARMS))
            self.assertTrue(all(r["answer"] == "Raw." for r in measures))
        self.assertEqual(calls[0], chat.frame("source", "Test?"))
        self.assertEqual(len(calls), 16)

    def test_recall_limits_and_order(self):
        pairs = [(str(n), "r" + str(n)) for n in range(9)]
        rows = [dict(id=p, text="item" + p) for p, _ in pairs]
        records = [dict(id=i, kind=k, text="item" + i)
                   for p, r in pairs for i, k in ((p, "prompt"), (r, "turn"))]

        def post(path, body):
            self.assertEqual(path, "/recall")
            if body["query"]:
                self.assertEqual(body, dict(query="Ask?", limit=6))
                return dict(records=records[:2])
            return dict(records=records[::-1])

        cases, hits = chat.controls(post, pairs, rows, "Ask?")
        self.assertNotIn("item0", cases["recent"])
        self.assertEqual(cases["recent"].count("User: "), 6)
        self.assertEqual(cases["full"].count("User: "), 9)
        self.assertIn("item0", cases["ordinary"])
        self.assertEqual(hits, ["0", "r0"])
        records.reverse()
        with self.assertRaises(ValueError):
            chat.controls(post, pairs, rows, "Ask?")

    def test_only_complete_receipt_cuts_cross_the_boundary(self):
        pairs = [("p", "r"), ("q", "s")]

        def post(path, body):
            self.assertEqual(body["restart_after"], "r")
            return dict(records=[], available=2, opened=0)
        with self.assertRaises(ValueError):
            chat.verified(post, pairs, 1)


if "PNEUMA_EARLY_TRIAL" in os.environ:
    class Reopen(unittest.TestCase):
        def test_cold_reopen_uses_vault_and_no_generated_reply_becomes_evidence(self):
            pairs, seen = [], []
            question = "What is my badge colour for Kite in Bay?"

            def generate(frame):
                seen.append(frame)
                return "Invented"

            with tempfile.TemporaryDirectory() as tmp:
                def open_bridge():
                    return early_chat.vault(os.environ["PNEUMA_EARLY_TRIAL"], scratch=tmp)

                with open_bridge() as post:
                    chat.turn(post, pairs, 0, "a", "My badge colour for Kite in Bay is Jade.", generate, 0)
                    chat.turn(post, pairs, 0, "b", question, generate, 0)
                with open_bridge() as post:
                    first, _ = chat.turn(post, pairs, 2, "c", question, generate, 1)
                    second, probe = chat.turn(post, pairs, 2, "a", question, generate, 2)
                    for r in (first, second):
                        self.assertEqual(r["reply"], "Jade")
                        self.assertEqual(r["contextUsed"][0]["id"], pairs[0][0])
                    self.assertEqual(len(seen), 12)
                    for run in probe["runs"]:
                        self.assertNotIn("Invented", run["context"])
                        if run["arm"] == "checked":
                            self.assertNotIn("Assistant:", run["context"])
                    with self.assertRaises(RuntimeError):
                        chat.verified(post, pairs, 0)
