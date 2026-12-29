"""Stand-ins for cited generation, retention and independent scoring."""

from copy import deepcopy
import hashlib
from itertools import count
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import generations


def assertion(value="Indigo", citation="p-1"):
    return {
        "subject": "marker",
        "attribute": "colour",
        "field": "marker colour",
        "scope": [{"role": "place", "label": "Quay"}, {"role": "subject", "label": "Cèdre"}],
        "value": value,
        "evidence": {"id": citation, "start": 17, "end": 17 + len(value), "quote": value},
    }


def case(question, evidence):
    return {"question": question, "assertion": evidence}


def rows(path):
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def wire(row):
    return json.dumps(row, ensure_ascii=True, sort_keys=True, separators=(",", ":"))


def rehash(row, original_case):
    row.pop("sha256")
    case_digest = hashlib.sha256(wire(original_case).encode("ascii")).hexdigest()
    row["sha256"] = hashlib.sha256(wire([case_digest, row]).encode("ascii")).hexdigest()
    return row


class GenerationTests(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.output = self.root / "answers.jsonl"

    def test_alternates_actual_calls_with_shared_literal_instructions(self):
        first = case("  What is my marker colour for Cèdre? ", assertion("  Épi  "))
        last = case("What colour is my other marker?", assertion("Amber", "p-2"))
        cases = [first, case("What is my missing colour?", None), last]
        seen = []
        previous_rows = []

        def generate(frame):
            previous_rows.append(len(rows(self.output)))
            seen.append(frame.copy())
            return "  kept exactly \r\n"

        generations.predict(cases, generate, "local-a", self.output)
        records = rows(self.output)
        self.assertEqual(previous_rows, [0, 1, 2, 6, 7, 8])
        self.assertEqual(
            [(r["case"], r["arm"]) for r in records],
            [(0, "bare"), (0, "structured"), (0, "prose"),
             (1, "bare"), (1, "structured"), (1, "prose"),
             (2, "structured"), (2, "bare"), (2, "prose")],
        )
        self.assertEqual(seen[0]["system"], seen[1]["system"])
        self.assertEqual(seen[4]["system"], seen[3]["system"])
        self.assertNotEqual(seen[0]["system"], seen[2]["system"])
        self.assertEqual(json.loads(seen[0]["user"]), {
            "question": first["question"], "evidence": "  Épi  ",
        })
        self.assertEqual(json.loads(seen[1]["user"]), {
            "question": first["question"], "evidence": first["assertion"],
        })
        self.assertEqual(seen[1]["user"], seen[2]["user"])
        self.assertEqual(seen[3]["user"], seen[5]["user"])
        self.assertEqual(seen[2], generations.prose_prompt(**first))
        self.assertTrue(all(r["provider"] == "local-a" for r in records))
        self.assertTrue(all(r["raw"] == "  kept exactly \r\n" for r in records if r["frame"]))
        self.assertTrue(all(
            (r["frame"], r["raw"], r["duration_ns"], r["prompt_bytes"]) == (None, None, None, 0)
            for r in records[3:6]
        ))

    def test_literal_and_sentence_release_keep_spaces_and_decline_extra_claims(self):
        source = assertion("  Indigo  ")
        sentence = 'The reported value is "  Indigo  ".'
        self.assertEqual(generations.release(source["value"], source), "  Indigo  ")
        self.assertEqual(generations.release(sentence, source), sentence)
        for text in (
            "Indigo", "  indigo  ", "  Indigo  \n", sentence + " It is permanent.",
            sentence + " ", "I cannot answer.", "Insufficient evidence.", "", None,
            'The observed value is "  Indigo  ".',
        ):
            with self.subTest(text=text):
                self.assertIsNone(generations.release(text, source))
        self.assertIsNone(generations.release("  Indigo  ", None))
        self.assertIsNone(generations.prose_prompt("What is my colour?", None))

    def test_refusal_and_invalid_source_stay_withheld(self):
        for value in ("Abstain", "SILENT", "Hold", "Insufficient evidence.", "I don’t know .", "Sorry, unable to answer."):
            with self.subTest(value=value):
                source = assertion(value)
                self.assertIsNone(generations.release(value, source))
                self.assertIsNone(generations.release(f'The reported value is "{value}".', source))
        malformed = assertion()
        malformed["evidence"]["quote"] = "Amber"
        self.assertIsNone(generations.release("Indigo", malformed))
        with self.assertRaises(ValueError):
            generations.prose_prompt("What is my colour?", malformed)
        malformed = assertion()
        malformed["evidence"]["start"] = True
        self.assertIsNone(generations.release("Indigo", malformed))
        quoted = assertion('The "long" label')
        self.assertEqual(generations.release('The "long" label', quoted), 'The "long" label')
        self.assertIsNone(generations.release('The reported value is "The "long" label".', quoted))

    def test_raw_archive_is_independent_of_callback_mutation(self):
        first = case("What is my colour?", assertion())
        payloads = iter(("   ", "", "first\nsecond\r\n\t"))
        seen = []

        def generate(frame):
            seen.append(frame.copy())
            frame.clear()
            return next(payloads)

        generations.predict([first], generate, "local-a", self.output)
        archived = rows(self.output)
        self.assertEqual([r["raw"] for r in archived], ["   ", "", "first\nsecond\r\n\t"])
        self.assertEqual([r["frame"] for r in archived], seen)

    def test_scores_exact_generation_checked_citations_and_suppressed_positives(self):
        cases = [
            case("Correct source?", assertion()),
            case("Wrong citation?", assertion(citation="different")),
            case("Wrong value?", assertion("Blue", "p-3")),
            case("Negative key?", assertion("Green", "p-4")),
            case("Positive without a source?", None),
            case("Negative without a source?", None),
        ]
        keys = [
            {"answer": "Indigo", "citation": "p-1"},
            {"answer": "Indigo", "citation": "p-2"},
            {"answer": "Amber", "citation": "p-3"},
            {"answer": None, "citation": None},
            {"answer": "Yellow", "citation": "p-5"},
            {"answer": None, "citation": None},
        ]
        # Calls follow the actual balanced schedule. The final two cases have none.
        raw = iter((
            "Indigo", "Indigo with extra words", 'The reported value is "Indigo".',
            "Indigo", "Indigo", "I cannot answer.",
            "Amber", "Blue", 'The reported value is "Blue". Extra.',
            "Green", "Green", "",
        ))
        with patch.object(generations, "perf_counter_ns", side_effect=count(10, 7)):
            generations.predict(cases, lambda _: next(raw), "local-a", self.output)
        observed = generations.score(cases, keys, "local-a", self.output)
        self.assertEqual(observed, json.loads(json.dumps(observed)))
        archived = rows(self.output)
        measures = ("exact_literal", "released_support", "incorrect_releases", "holds")
        expected = {"bare": (3, 1, 2, 3), "structured": (1, 0, 3, 3), "prose": (0, 1, 0, 5)}
        for arm, totals in expected.items():
            result = observed[arm]
            self.assertEqual(tuple(result[key] for key in measures), totals)
            self.assertEqual((result["cases"], result["calls"]), (6, 4))
            self.assertEqual((result["suppressed_calls"], result["suppressed_positives"]), (2, 1))
            self.assertEqual(result["timing_ns"], {"total": 28, "p50": 7, "p95": 7})
            self.assertEqual(result["prompt_bytes"], sum(
                sum(len(text.encode("utf-8")) for text in row["frame"].values())
                for row in archived if row["arm"] == arm and row["frame"] is not None
            ))

    def test_revalidates_archive_coverage_frames_and_raw_checksums(self):
        cases = [case("What colour?", assertion()), case("Unknown?", None)]
        keys = [{"answer": "Indigo", "citation": "p-1"}, {"answer": None, "citation": None}]
        generations.predict(cases, lambda _: "Indigo", "local-a", self.output)
        original = rows(self.output)
        extra = self.root / "tampered.jsonl"

        def refuses(label, records):
            with self.subTest(label=label):
                extra.write_text("".join(wire(row) + "\n" for row in records), encoding="utf-8")
                with self.assertRaises(ValueError):
                    generations.score(cases, keys, "local-a", extra)

        refuses("missing", original[:-1])
        refuses("extra", original + original[:1])
        refuses("duplicate", original[:1] + original[:-1])
        refuses("wrong order", [original[1], original[0], *original[2:]])
        refuses("tampered raw", [{**original[0], "raw": "Amber"}, *original[1:]])
        changed_duration = original[0]["duration_ns"] + 1
        refuses("tampered clock", [{**original[0], "duration_ns": changed_duration}, *original[1:]])

        edited = deepcopy(original)
        edited[0]["frame"]["user"] = "Changed question"
        rehash(edited[0], cases[0])
        refuses("wrong frame with a fresh hash", edited)
        edited = deepcopy(original)
        edited[3]["raw"] = "No evidence"
        rehash(edited[3], cases[1])
        refuses("unjustified call with a fresh hash", edited)
        with self.assertRaises(ValueError):
            generations.score(cases, keys, "local-b", self.output)
        for changed in ([case("What shade?", assertion()), cases[1]],
                        [cases[0], case("Changed suppressed question?", None)]):
            with self.assertRaises(ValueError):
                generations.score(changed, keys, "local-a", self.output)
        extra.write_text(
            '{"case":0,' + wire(original[0])[1:] + "\n"
            + "".join(wire(row) + "\n" for row in original[1:]),
            encoding="utf-8",
        )
        with self.assertRaisesRegex(ValueError, "duplicate JSON member"):
            generations.score(cases, keys, "local-a", extra)

    def test_errors_leave_a_partial_archive_and_never_retry(self):
        cases = [case("What colour?", assertion())]
        keys = [{"answer": "Indigo", "citation": "p-1"}]
        attempts = []

        def generate(frame):
            attempts.append(frame)
            if len(attempts) == 2:
                raise RuntimeError("synthetic failure")
            return "  Indigo  "

        with self.assertRaisesRegex(RuntimeError, "synthetic failure"):
            generations.predict(cases, generate, "local-a", self.output)
        self.assertEqual(len(attempts), 2)
        self.assertEqual([row["raw"] for row in rows(self.output)], ["  Indigo  "])
        with self.assertRaises(ValueError):
            generations.score(cases, keys, "local-a", self.output)
        with self.assertRaises(FileExistsError):
            generations.predict(cases, generate, "local-a", self.output)
        self.assertEqual(len(attempts), 2)
        bad = self.root / "invalid-response.jsonl"
        with self.assertRaises(TypeError):
            generations.predict(cases, lambda _: None, "local-a", bad)
        self.assertEqual(rows(bad), [])

    def test_only_exact_key_shape_and_no_evidence_calls(self):
        cases = [case("What colour?", None)]

        def unexpected(_):
            self.fail("a suppressed case reached generation")

        generations.predict(cases, unexpected, "local-a", self.output)
        for invalid in (
            [],
            [{"answer": "Indigo", "citation": None}],
            [{"answer": None, "citation": "p-1"}],
            [{"answer": "Indigo", "citation": 1}],
            [{"answer": None, "citation": None, "group": "negative"}],
        ):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                generations.score(cases, invalid, "local-a", self.output)
        result = generations.score(
            cases, [{"answer": None, "citation": None}], "local-a", self.output
        )
        self.assertTrue(all(arm["timing_ns"] == {"total": 0, "p50": None, "p95": None}
                            for arm in result.values()))
        self.assertTrue(all(arm["holds"] == 1 and arm["calls"] == 0 for arm in result.values()))


if __name__ == "__main__":
    unittest.main()
