"""Focused directory controls and an explicitly invoked metadata timing trial."""

from collections import Counter
from dataclasses import FrozenInstanceError
from statistics import median
from time import perf_counter_ns
import unittest
from unittest.mock import Mock

import routing


def receipts_for(rows):
    return [(prompt, reply) for prompt, reply, _ in rows]


class DirectoryTests(unittest.TestCase):
    def test_exact_cut_keeps_unknown_and_same_field_in_order(self):
        rows = [
            ("p.9", "r.9", None),
            ("p.3", "r.3", "crate colour"),
            ("p.5", "r.5", "tray holder"),
            ("p.4", "r.4", None),
            ("p.0", "r.0", "crate finish"),
        ]
        separate = Mock(side_effect=lambda wanted, offered: offered != "crate finish")
        selected = routing.Directory(rows).select(("crate colour",), receipts_for(rows), separate)
        self.assertEqual(selected, ("p.9", "p.3", "p.4", "p.0"))
        self.assertEqual(separate.call_count, 3)
        self.assertTrue(all(call.args[1] is not None for call in separate.call_args_list))

    def test_all_readings_must_separate_and_each_pair_is_checked_once(self):
        fields = ("tray holder", "crate colour", "crate finish", "tray holder", "crate finish")
        rows = [(f"p{i}", f"r{i}", field) for i, field in enumerate(fields)]
        wanted = ("crate colour", "tray number", "crate colour")
        separable = {("crate colour", "tray holder"), ("tray number", "tray holder"),
                     ("tray number", "crate finish")}
        predicate = Mock(side_effect=lambda want, offer: (want, offer) in separable)
        directory = routing.Directory(rows)
        self.assertEqual(directory.select(wanted, receipts_for(rows), predicate), ("p1", "p2", "p4"))
        self.assertEqual(
            Counter(call.args for call in predicate.call_args_list),
            Counter((w, f) for w in set(wanted) for f in set(fields)),
        )

    def test_only_literal_true_can_exclude_and_rechecks_do_not_reuse_verdicts(self):
        rows = [("p", "r", "tray holder"), ("p2", "r2", "crate colour")]
        cut = receipts_for(rows)
        directory = routing.Directory(rows)
        predicate = Mock(return_value=True)
        self.assertEqual(directory.select(("crate colour",), cut, predicate), ("p2",))
        for uncertain in (False, None, 1, "true"):
            predicate.return_value = uncertain
            self.assertEqual(directory.select(("crate colour",), cut, predicate), ("p", "p2"))
        self.assertEqual(predicate.call_count, 10)

    def test_no_reading_checks_cut_and_never_asks_for_exclusions(self):
        rows = [("p3", "r3", "tray holder"), ("p1", "r1", None)]
        directory = routing.Directory(rows)
        predicate = Mock(side_effect=AssertionError("unexpected relation check"))
        self.assertEqual(directory.select((), receipts_for(rows), predicate), ("p3", "p1"))
        self.assertEqual(routing.Directory([]).select(("crate colour",), [], predicate), ())
        with self.assertRaises(ValueError):
            directory.select((), receipts_for(rows)[:-1], predicate)
        predicate.assert_not_called()

    def test_stale_replacement_reorder_and_malformed_pairs_refuse_before_predicate(self):
        rows = [("p1", "r1", "tray holder"), ("p2", "r2", None)]
        cut = receipts_for(rows)
        directory = routing.Directory(rows)
        predicate = Mock(return_value=True)

        class LooksEqual:
            def __eq__(self, other):
                return True

        class ShortIteration(list):
            def __iter__(self):
                return iter(self[:1])

        for invalid in (
            None, tuple(cut), [cut[0]], cut + [("p3", "r3")], cut[::-1],
            [cut[0], ("p2", "r3")], [cut[0], ("p3", "r2")],
            [cut[0], ("r2", "p2")], [cut[0], cut[0]], [cut[0], ("p2",)],
            [cut[0], ("p2", "")], [cut[0], ("p2", None)],
            [cut[0], ["p2", "r2"]], [cut[0], (LooksEqual(), "r2")], ShortIteration(cut),
        ):
            with self.subTest(invalid=invalid):
                with self.assertRaises(ValueError):
                    directory.select(("crate colour",), invalid, predicate)
        predicate.assert_not_called()

    def test_invalid_rows_and_wanted_shapes_are_rejected(self):
        good = ("p1", "r1", None)
        for invalid in (
            None, {}, (good,), [None], [("p", "r")], [["p", "r", None]],
            [("p", "r", None, "text")], [("", "r", None)], [("p", "", None)],
            [("p", None, None)], [("p", "r", 0)], [("p", "r", " ")],
            [("p", "p", None)], [good, ("p1", "r2", None)], [good, ("p2", "r1", None)],
            [good, ("r1", "r2", None)], [good, ("p2", "p1", None)],
        ):
            with self.subTest(invalid=invalid):
                with self.assertRaises(ValueError):
                    routing.Directory(invalid)
        directory = routing.Directory([good])
        predicate = Mock(return_value=True)
        for wanted in (None, "crate colour", ["crate colour"], (None,), ("",), (1,)):
            with self.subTest(wanted=wanted):
                with self.assertRaises(ValueError):
                    directory.select(wanted, receipts_for([good]), predicate)
        predicate.assert_not_called()

    def test_append_returns_a_fresh_snapshot_and_rejects_cross_column_reuse(self):
        rows = [("p1", "r1", None)]
        first = routing.Directory(rows)
        second = first.append("p0", "r0", "tray holder")
        rows[:] = [("changed", "new-reply", "crate colour")]
        prior = [("p1", "r1")]
        current = prior + [("p0", "r0")]
        never = Mock(side_effect=AssertionError("unexpected relation check"))
        self.assertEqual(first.select((), prior, never), ("p1",))
        self.assertEqual(second.select((), current, never), ("p1", "p0"))
        with self.assertRaises(ValueError):
            second.select((), prior, never)
        with self.assertRaises(ValueError):
            first.select((), current, never)
        with self.assertRaises(FrozenInstanceError):
            first._rows = ()
        for triplet in (("r1", "r2", None), ("p2", "p1", None), ("p2", "p2", None), ("p2", "", None)):
            with self.subTest(triplet=triplet):
                with self.assertRaises(ValueError):
                    first.append(*triplet)
        predicate = Mock(return_value=True)
        self.assertEqual(second.select(("crate colour",), current, predicate), ("p1",))
        predicate.assert_called_once_with("crate colour", "tray holder")

    def test_rebuilt_cut_keeps_an_unavailable_field_even_with_identical_receipts(self):
        cut = [("p1", "r1")]
        prior = routing.Directory([("p1", "r1", "tray holder")])
        current = routing.Directory([("p1", "r1", None)])
        predicate = Mock(return_value=True)
        self.assertEqual(prior.select(("crate colour",), cut, predicate), ())
        self.assertEqual(current.select(("crate colour",), cut, predicate), ("p1",))
        predicate.assert_called_once_with("crate colour", "tray holder")

    def test_predicate_failure_escapes_and_cannot_cache_a_partial_result(self):
        rows = [("p1", "r1", "tray holder"), ("p2", "r2", "crate finish")]
        cut = receipts_for(rows)
        directory = routing.Directory(rows)
        fails = Mock(side_effect=[True, RuntimeError("unavailable relation")])
        with self.assertRaisesRegex(RuntimeError, "unavailable relation"):
            directory.select(("crate colour",), cut, fails)
        later = Mock(return_value=False)
        self.assertEqual(directory.select(("crate colour",), cut, later), ("p1", "p2"))
        self.assertEqual(later.call_count, 2)

    def test_parity_on_matched_mixed_fields_and_two_readings(self):
        rows, wanted, separate = benchmark_fixture(480)
        directory = routing.Directory(rows)
        cut = receipts_for(rows)
        for words in wanted:
            with self.subTest(wanted=words):
                self.assertEqual(directory.select(words, cut, separate), direct_select(rows, words, cut, separate))


def benchmark_fixture(count):
    fields = (None, "crate colour", "crate finish", "tray holder", "tray number",
              "fixture size", "fixture label", "crate shade")
    rows = [(f"p-{i}", f"r-{i}", fields[i % len(fields)]) for i in range(count)]
    wanted = (("crate colour",), ("crate colour", "tray number"), ())
    pairs = {
        ("crate colour", "tray holder"), ("crate colour", "tray number"),
        ("crate colour", "fixture size"), ("crate colour", "fixture label"),
        ("tray number", "crate colour"), ("tray number", "crate finish"),
        ("tray number", "fixture size"), ("tray number", "fixture label"),
    }

    def separate(want, offer):
        return (want, offer) in pairs

    return rows, wanted, separate


def direct_build(rows):
    # Validate the same row shape for the non-indexed comparison.
    ids = set()
    frozen = []
    for row in rows:
        prompt, reply, field = routing._row(row, ids)
        frozen.append((prompt, reply, field))
        ids.update((prompt, reply))
    return tuple(frozen), frozenset(ids)


def direct_append(frozen, row):
    rows, identifiers = frozen
    prompt, reply, field = routing._row(row, identifiers)
    return rows + ((prompt, reply, field),), identifiers.union((prompt, reply))


def direct_select(rows, wanted, receipts, separate):
    if len(rows) != len(receipts):
        raise ValueError("receipt cut differs in length")
    for (prompt, reply, _), actual in zip(rows, receipts, strict=True):
        if (
            type(actual) is not tuple or len(actual) != 2
            or not routing._identifier(actual[0]) or not routing._identifier(actual[1])
            or actual[0] != prompt or actual[1] != reply
        ):
            raise ValueError("receipt cut differs")
    if not wanted:
        return tuple(prompt for prompt, _, _ in rows)
    requested = tuple(dict.fromkeys(wanted))
    kept = []
    exclusions = {}
    for prompt, _, offered in rows:
        if offered is None:
            kept.append(prompt)
            continue
        if offered not in exclusions:
            checks = [separate(field, offered) is True for field in requested]
            exclusions[offered] = offered not in requested and all(checks)
        if not exclusions[offered]:
            kept.append(prompt)
    return tuple(kept)


def measure(arms, count=9):
    samples = {label: [] for label, _ in arms}
    for index in range(count):
        offset = index % len(arms)
        for label, operation in arms[offset:] + arms[:offset]:
            start = perf_counter_ns()
            result = operation()
            samples[label].append(perf_counter_ns() - start)
            del result
    return {label: round(median(values) / 1e6, 3) for label, values in samples.items()}


def benchmark():
    """Benchmark using authored metadata only, outside test discovery."""
    rows, wanted, separate = benchmark_fixture(10_000)
    receipts = receipts_for(rows)
    directory = routing.Directory(rows)
    frozen = direct_build(rows)
    added = ("extra-prompt", "extra-reply", "frame size")
    extended = directory.append(*added)
    self_check = extended.select((), receipts + [added[:2]], separate)
    if self_check[-1] != added[0]:
        raise AssertionError("append parity")
    expected = tuple(direct_select(frozen[0], request, receipts, separate) for request in wanted)
    observed = tuple(directory.select(request, receipts, separate) for request in wanted)
    if expected != observed:
        raise AssertionError("selection parity")
    print(f"rows {len(rows)}; kept {list(map(len, expected))}")
    print("build ms", measure((
        ("direct", lambda: direct_build(rows)),
        ("directory", lambda: routing.Directory(rows)),
    )))
    print("append ms", measure((
        ("direct", lambda: direct_append(frozen, added)),
        ("directory", lambda: directory.append(*added)),
    )))
    queries = wanted * 4
    print("12 selections ms", measure((
        ("direct", lambda: tuple(direct_select(frozen[0], request, receipts, separate) for request in queries)),
        ("directory", lambda: tuple(directory.select(request, receipts, separate) for request in queries)),
    )))
