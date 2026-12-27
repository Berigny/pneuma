"""Check arithmetic in the E67 release of aggregate measurements only."""
from pathlib import Path
import json
import unittest


RESULT, = (Path(__file__).resolve().parents[1] / "epics").glob("epic-67-*/findings/08-results.json")
SIZES = dict(standard=400, rare=225, negative=400, superseded=120, withdrawn=90, erased=90)


def total(rows):
    return [sum(col) for col in zip(*rows, strict=True)]


class AggregateReview(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads(RESULT.read_text(encoding="utf-8"))

    def test_six_separate_readers_with_matching_denominators(self):
        readers = self.data["readers"]
        self.assertEqual(set(readers), {"window", "notes", "lexical", "projected", "sketch", "guarded"})
        self.assertEqual(len({r["report_sha256"] for r in readers.values()}), 6)
        for reader in readers.values():
            whole = reader["all"]
            authors = reader["authors"]
            self.assertEqual([r["all"][0] for r in authors], [663, 662])
            self.assertEqual({k: v[0] for k, v in whole["groups"].items()}, SIZES)
            for category in ("groups", "styles"):
                self.assertEqual(total(whole[category].values()), whole["all"])
                for key, counts in whole[category].items():
                    self.assertEqual(total(a[category][key] for a in authors), counts)
                    count, candidates, packed, supported, answered, exposed = counts
                    self.assertTrue(all(0 <= x <= count for x in counts[1:]))
                    self.assertLessEqual(supported, min(packed, answered))
            for span, size in (("long", 957), ("short", 368)):
                context = whole["context"][span]
                self.assertEqual(context["rows"], size)
                for field in ("rows", "returned_tokens", "full_tokens", "over_budget"):
                    self.assertEqual(context[field], sum(a["context"][span][field] for a in authors))
                self.assertEqual(context["over_budget"], 0)

    def test_retrieval_and_silence_never_count_as_supported_answers(self):
        readers = {name: r["all"] for name, r in self.data["readers"].items()}
        for reader in readers.values():
            self.assertEqual(reader["all"][3:5], [0, 0])
            self.assertEqual(reader["all"][5], reader["groups"]["superseded"][5])
            self.assertEqual(reader["groups"]["erased"][5], 0)
            self.assertEqual(reader["groups"]["withdrawn"][5], 0)
        self.assertEqual(readers["notes"]["all"], [1325, 581, 625, 0, 0, 120])
        self.assertEqual(readers["guarded"]["all"], [1325, 578, 0, 0, 0, 0])
        self.assertEqual(readers["window"]["groups"]["rare"][2], 16)
        self.assertEqual(readers["lexical"]["all"], readers["projected"]["all"])
