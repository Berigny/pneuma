"""Local controls and a separate, manually invoked partition benchmark."""

from collections.abc import Mapping
from dataclasses import FrozenInstanceError
from statistics import median
from time import perf_counter_ns
import unittest
from unittest.mock import patch

import phrasing
import read_partition


def turn(identifier, text, day=1, status="live"):
    return {"id": identifier, "day": day, "status": status, "text": text}


class ParseReuse(unittest.TestCase):
    def test_collected_reports_do_not_change_the_view(self):
        reports = {}
        rows = [turn("a", "My badge colour is Gold."), turn("b", "I washed the tray."),
                turn("c", "My cup size might be Large."), Gap("d", "erased")]
        view = read_partition.View(rows, collect=reports)
        self.assertEqual(set(reports), {"a", "c"})
        self.assertEqual(reports["c"]["kind"], "doubt")
        reports.clear()
        self.assertEqual(view.lookup("What is my badge colour?"), ("a", "b", "d"))


class Gap(Mapping):
    """Expose gap metadata while trapping any attempt to access its text."""

    def __init__(self, identifier, status):
        self._metadata = {"id": identifier, "day": 2, "status": status}

    def __iter__(self):
        return iter((*self._metadata, "text"))

    def __len__(self):
        return len(self._metadata) + 1

    def __getitem__(self, key):
        if key == "text":
            raise AssertionError("a gap's text was read")
        return self._metadata[key]


class ReadPartitionTests(unittest.TestCase):
    def assert_selection(self, turns, question, expected):
        self.assertEqual(read_partition.scan(turns, question), expected)
        self.assertEqual(read_partition.View(turns).lookup(question), expected)

    def test_same_field_objections_survive_at_every_scope(self):
        sources = [
            ("unscoped", "My panel colour is Mauve.", "assert"),
            ("partial", "My panel colour for Wren in North is not Mauve.", "deny"),
            ("sibling", "My panel color for Heron in Forge in North is Tan.", "assert"),
            ("descendant", "My panel colour for Wren at Shelf in Forge in North is Teal.", "assert"),
            ("exact", "My panel colour for Wren in Forge in North is Mauve.", "assert"),
            ("changed", "I changed my panel colour for Wren in Forge in North from Mauve to Teal.", "correct"),
            ("doubted", "I am not sure what my panel colour for Wren in Forge in North is.", "doubt"),
            ("confirmed", "I confirm my panel colour for Wren in Forge in North is Teal.", "confirm"),
        ]
        for _, text, kind in sources:
            parsed = phrasing.read(text)
            self.assertIsNotNone(parsed, text)
            self.assertEqual((parsed["field"], parsed["kind"]), ("panel colour", kind))
        rows = [turn(identifier, text) for identifier, text, _ in sources]
        rows.insert(3, turn("unrelated", "My panel code for Wren in Forge in North is Z81."))
        expected = tuple(identifier for identifier, _, _ in sources)
        for text in (
            "What is my panel color for Wren in Forge in North?",
            "What is my panel colour for Wren?",
            "What is my panel colour?",
        ):
            with self.subTest(text=text):
                self.assert_selection(rows, text, expected)

    def test_ambiguous_names_and_old_questions_are_retained(self):
        rows = [
            turn("field", "My panel code for Wren in Forge is Z81."),
            turn("earlier-question", "What is my clamp size in North?", 2),
            turn("unpunctuated-question", "What is my latch size for Heron", 2),
            turn("context-name", "My panel code in Wren is M12.", 2),
            turn("similar-name", "My panel code for Wren Vale in Forge is K24.", 2),
            turn("ambiguous-name", "My latch size for Wren or Wren Vale in Forge is Large.", 2),
            turn("clause", "My latch size is Small, but disregard the earlier setting.", 3),
            turn("narration", "I washed the dolly.", 3),
            turn("other", "My latch size for Heron in Forge is Small.", 3),
        ]
        self.assertEqual(phrasing.ask(rows[1]["text"])[1], "clamp size")
        self.assertIsNone(phrasing.read(rows[5]["text"]))
        self.assertIsNone(phrasing.read(rows[6]["text"]))
        self.assertEqual(phrasing.read(rows[-1]["text"])["field"], "latch size")
        expected = tuple(row["id"] for row in rows[:-1])
        self.assert_selection(rows, "What is my panel code for Wren in Forge?", expected)
        ambiguous = "What is my panel code for Wren?"
        self.assertEqual(phrasing.ask(ambiguous)[0], phrasing.read(rows[3]["text"])["path"])
        self.assert_selection(rows, ambiguous, expected)

    def test_gaps_never_supply_text_or_a_field_to_exclude(self):
        rows = [
            turn("earliest", "My panel code for Wren is Z81."),
            Gap("gone", "erased"),
            Gap("retracted", "withdrawn"),
            turn("ignored-other-field", "My clamp colour is Yellow.", 2),
            Gap("outside-text", "tainted"),
            turn("later", "My panel code for Wren is B19.", 2),
        ]
        self.assert_selection(
            rows, "What is my panel code for Wren?",
            ("earliest", "gone", "retracted", "outside-text", "later"),
        )
        self.assert_selection(
            rows, "What about the question I asked last time?",
            tuple(row["id"] for row in rows),
        )

    def test_missing_exact_question_field_preserves_all_rows(self):
        rows = [
            turn("one", "My panel code is A10."),
            turn("two", "My panel colour is Blue."),
            turn("unknown", ""),
        ]
        unsupported = "Which mark did I put there last week?"
        self.assertIsNone(phrasing.ask(unsupported))
        self.assert_selection(rows, unsupported, ("one", "two", "unknown"))
        self.assert_selection(rows, "What is my clamp size?", ("unknown",))
        self.assert_selection([], "What is my panel code?", ())

    def test_malformed_shapes_fail_instead_of_looking_like_empty_results(self):
        good = turn("one", "My panel code is A10.", 2)
        histories = (
            None, "", {}, [None], [good, dict(good)],
            [good, turn("too-early", "", 1)],
            [turn("negative", "", -1)], [turn("zero", "", 0)],
            [turn("bool", "", True)], [turn("float", "", 2.0)],
            [turn("status", "", status="retired")], [turn("status", "", status=[])],
            [turn("bytes", b"my panel code is A10")], [turn("none", None)],
            [turn("", "")], [turn(" ", "")], [turn(12, "")],
            [{"day": 1, "text": "", "status": "live"}],
        )
        for rows in histories:
            with self.subTest(rows=rows):
                with self.assertRaises(ValueError):
                    read_partition.scan(rows, "What is my panel code?")
                with self.assertRaises(ValueError):
                    read_partition.scan(rows, "Unrecognised question.")
                with self.assertRaises(ValueError):
                    read_partition.View(rows)
        for question in (None, {}, b"What is my panel code?"):
            with self.subTest(question=question):
                with self.assertRaises(ValueError):
                    read_partition.scan([good], question)
                with self.assertRaises(ValueError):
                    read_partition.View([good]).lookup(question)

    def test_rebuild_after_changes_does_not_reuse_field_or_gap_verdicts(self):
        rows = [
            turn("changes-field", "My vise number is C12."),
            turn("loses-text", "My vise number is F24."),
            turn("restored", "My vise number is X15.", status="withdrawn"),
            turn("removed", "I cannot vouch for the old report."),
        ]
        question = "What is my panel code?"
        initial = read_partition.View(rows)
        self.assertEqual(initial.lookup(question), ("restored", "removed"))

        rows[0]["text"] = "My panel code is V23."
        rows[1]["status"] = "erased"
        rows[2]["status"] = "live"
        rows.pop()
        rows.append(turn("arrived", "My panel code is not V23.", 2))

        self.assertEqual(initial.lookup(question), ("restored", "removed"))
        self.assert_selection(rows, question, ("changes-field", "loses-text", "arrived"))
        with self.assertRaises(FrozenInstanceError):
            initial._ids = ()
        with self.assertRaises(TypeError):
            initial._fields["panel code"] = ()

    def test_revisits_parse_fresh_questions_without_reparsing_the_fixed_rows(self):
        rows = [
            turn("colour", "My panel colour is Blue."),
            turn("code", "My panel code is A10."),
            turn("unknown", "I kept that one in reserve."),
        ]
        with (
            patch.object(phrasing, "read", wraps=phrasing.read) as read,
            patch.object(phrasing, "ask", wraps=phrasing.ask) as ask,
        ):
            view = read_partition.View(rows)
            self.assertEqual(read.call_count, 3)
            for _ in range(5):
                self.assertEqual(view.lookup("What is my panel colour?"), ("colour", "unknown"))
                self.assertEqual(view.lookup("What is my panel code?"), ("code", "unknown"))
            self.assertEqual(read.call_count, 3)
            self.assertEqual(read_partition.View(rows).lookup("What is my panel code?"), ("code", "unknown"))
            self.assertEqual(read.call_count, 6)
            self.assertEqual(ask.call_count, 11)

    def test_ordered_parity_across_a_varied_history(self):
        rows = benchmark_rows(400)
        view = read_partition.View(rows)
        for group in _QUESTIONS.values():
            for question in group:
                with self.subTest(question=question):
                    self.assertEqual(view.lookup(question), read_partition.scan(rows, question))


_QUESTIONS = {
    "selective": (
        "What is my panel colour for Wren in Forge?",
        "What is my cabinet code for Heron in Store?",
        "What is my clamp size in Forge?",
    ),
    "dense": (
        "What is my cabinet label for Wren in Forge?",
        "What is my cabinet label for Heron in Store?",
        "What is my cabinet label?",
    ),
}


def benchmark_rows(size):
    rows = []
    for i in range(size):
        slot = i % 25
        day = i // 60 + 1
        identifier = f"turn-{i}"
        if slot == 0:
            rows.append(turn(identifier, "", day, ("erased", "withdrawn", "tainted")[day % 3]))
            continue
        if slot == 1:
            text = "The earlier choice might no longer apply."
        elif slot == 2:
            text = "What was the old setting again?"
        elif slot == 3:
            text = "My panel colour for Wren in Forge is not Teal."
        elif slot == 4:
            text = "My cabinet code for Heron in Store is V17."
        elif slot < 21:
            text = f"My cabinet label for Wren in Forge is Shelf {i}."
        else:
            text = f"My vise number for Heron in Store is {i}."
        rows.append(turn(identifier, text, day))
    return tuple(rows)


def _classified(rows):
    return tuple(
        (identifier, read_partition._row_field(text))
        for identifier, text in read_partition._checked_turns(rows)
    )


def _scan_fields(rows, question):
    wanted = read_partition._question_field(question)
    return tuple(
        identifier for identifier, field in rows
        if wanted is None or field is None or field == wanted
    )


def _timed(operation):
    start = perf_counter_ns()
    result = operation()
    return result, perf_counter_ns() - start


def benchmark():
    """Measure locally when explicitly called, outside unittest discovery."""
    rows = benchmark_rows(12_000)
    builds = {"classified": [], "view": []}
    for round_number in range(5):
        builders = (("classified", lambda: _classified(rows)), ("view", lambda: read_partition.View(rows)))
        if round_number % 2:
            builders = builders[::-1]
        for key, build in builders:
            _, elapsed = _timed(build)
            builds[key].append(elapsed)
    classified = _classified(rows)
    view = read_partition.View(rows)
    print(f"{len(rows)} rows, {len(view._unclassified)} unclassified, {len(view._fields)} fields")
    for key, samples in builds.items():
        print(f"build {key}: {median(samples) / 1e6:.3f} ms")

    for label, questions in _QUESTIONS.items():
        expected = tuple(read_partition.scan(rows, q) for q in questions)
        print(f"{label}: kept {[len(ids) for ids in expected]}")
        readers = (
            ("direct", lambda question: read_partition.scan(rows, question)),
            ("classified scan", lambda question: _scan_fields(classified, question)),
            ("view", view.lookup),
        )
        for count, group in ((3, readers), (24, readers[1:])):
            probes = questions * (count // len(questions))
            matched = expected * (count // len(questions))
            samples = {key: [] for key, _ in group}
            for round_number in range(3):
                offset = round_number % len(group)
                for key, reader in group[offset:] + group[:offset]:
                    observed, elapsed = _timed(lambda: tuple(reader(q) for q in probes))
                    if observed != matched:
                        raise AssertionError(f"selection mismatch for {label} / {key}")
                    samples[key].append(elapsed)
            for key, durations in samples.items():
                print(f"{label} {count} reads {key}: {median(durations) / 1e6:.3f} ms")
