"""Contract checks and an opt-in local measurement for the visit directory."""

import os
import random
from statistics import median
from time import perf_counter_ns
import tracemalloc
import unittest

import visit_index


_STAGE_MARKS = {
    0: ("0", "O", "X", "1"),
    2: ("2", "O", "X", "3"),
    4: ("4", "O", "X", "5"),
    6: ("6", "O", "X", "7"),
}
_BRANCH = ("quarry", "east", "shelf", "station", "ledger", "role", "year", "claim")


def large_visits():
    rng = random.Random(6803)
    rows = []
    for i in range(50_000):
        if i % 10 == 0:
            depth = (i // 10) % 9
            rows.append((f"quarry-{i // 20}", "dense", _BRANCH[:depth], 0, "O"))
        else:
            scope = f"yard-{rng.randrange(24)}"
            path = tuple(f"cell-{rng.randrange(12)}" for _ in range(rng.randrange(9)))
            start = rng.choice((0, 2, 4, 6))
            rows.append((f"visit-{i}", scope, path, start, rng.choice(_STAGE_MARKS[start])))
    sparse = tuple(rows[i][1:] for i in (13, 53, 67, 83, 99)) + (("absent", (), 0, "O"),)
    dense = tuple(("dense", _BRANCH[:depth], 0, "O") for depth in (0, 2, 4, 6, 8))
    dense += (("dense", _BRANCH[:3] + ("other",), 0, "O"),)
    return tuple(rows), {"selective": sparse, "dense": dense}


def trusted_scan(rows, scope, path, start, mark):
    # A scan after validation has been paid once for the immutable rows.
    return tuple(dict.fromkeys(
        identifier
        for identifier, row_scope, row_path, row_start, row_mark in rows
        if row_scope == scope and row_start == start and row_mark == mark
        and row_path == path[:len(row_path)]
    ))


def measure(rows, queries):
    build_ns = []
    for _ in range(7):
        before = perf_counter_ns()
        index = visit_index.Directory(rows)
        build_ns.append(perf_counter_ns() - before)
        # Dispose of each index outside the timing window.
        del index

    tracemalloc.start()
    try:
        index = visit_index.Directory(rows)
        retained, peak = tracemalloc.get_traced_memory()
    finally:
        tracemalloc.stop()
    print(
        f"rows {len(rows)}, keys {len(index._postings)}, "
        f"postings {sum(map(len, index._postings.values()))}, "
        f"build median {median(build_ns) / 1e6:.3f} ms, "
        f"retained {retained} B, peak {peak} B"
    )

    for label, group in queries.items():
        readers = (
            ("scan", lambda query: visit_index.scan(rows, *query)),
            ("validated scan", lambda query: trusted_scan(rows, *query)),
            ("directory", lambda query: index.lookup(*query)),
        )
        expected = [readers[0][1](query) for query in group]
        times = {name: [] for name, _ in readers}
        for turn in range(7):
            for name, reader in readers[turn % 3:] + readers[:turn % 3]:
                before = perf_counter_ns()
                found = [reader(query) for query in group]
                times[name].append(perf_counter_ns() - before)
                if found != expected:
                    raise AssertionError(f"lookup mismatch for {label} / {name}")

        print(f"{label}: {len(group)} queries, ID counts {[len(ids) for ids in expected]}")
        for name, samples in times.items():
            print(f"  {name}: {median(samples) / 1e3 / len(group):.3f} us/lookup")


class VisitIndexTests(unittest.TestCase):
    def assert_lookup(self, rows, query, expected):
        self.assertEqual(visit_index.scan(iter(rows), *query), expected)
        self.assertEqual(visit_index.Directory(iter(rows)).lookup(*query), expected)

    def test_global_and_ancestor_cautions_at_every_depth(self):
        depths = (8, 2, 0, 6, 1, 4, 7, 3, 5)
        rows = [(f"depth-{depth}", "local", _BRANCH[:depth], 0, "O") for depth in depths]
        rows.insert(1, ("sibling", "local", _BRANCH[:1] + ("west",), 0, "O"))
        rows.insert(4, ("outside", "other", (), 0, "O"))
        index = visit_index.Directory(rows)
        for depth in range(9):
            with self.subTest(depth=depth):
                query = ("local", _BRANCH[:depth], 0, "O")
                expected = tuple(f"depth-{visit}" for visit in depths if visit <= depth)
                self.assertEqual(visit_index.scan(rows, *query), expected)
                self.assertEqual(index.lookup(*query), expected)

    def test_each_pass_and_mark_is_exact(self):
        rows = [
            (f"{start}-{mark}", "local", ("yard",), start, mark)
            for start, marks in _STAGE_MARKS.items() for mark in marks
        ]
        for start, marks in _STAGE_MARKS.items():
            for mark in marks:
                with self.subTest(start=start, mark=mark):
                    query = ("local", ("yard", "bench"), start, mark)
                    self.assert_lookup(rows, query, (f"{start}-{mark}",))

    def test_ids_deduplicate_only_after_matching_in_input_order(self):
        rows = [
            ("repeated", "other", (), 2, "X"),
            ("exact", "local", ("yard", "bench"), 2, "X"),
            ("repeated", "local", ("yard",), 2, "X"),
            ("global", "local", (), 2, "X"),
            ("exact", "local", (), 2, "X"),
            ("repeated", "local", ("yard", "bench"), 2, "X"),
            ("tail", "local", ("yard",), 2, "X"),
            ("repeated", "local", ("yard",), 2, "X"),
        ]
        self.assert_lookup(
            rows, ("local", ("yard", "bench"), 2, "X"), ("exact", "repeated", "global", "tail")
        )

    def test_labels_are_literal_and_sibling_and_descendant_rows_stay_out(self):
        rows = [
            ("accented", "Local", ("é",), 4, "5"),
            ("decomposed", "Local", ("e\u0301",), 4, "5"),
            ("case", "local", ("é",), 4, "5"),
            ("sibling", "Local", ("é", "north"), 4, "5"),
            ("descendant", "Local", ("é", "south", "shelf"), 4, "5"),
        ]
        self.assert_lookup(rows, ("Local", ("é", "south"), 4, "5"), ("accented",))
        self.assert_lookup(rows, ("Local", ("e\u0301",), 4, "5"), ("decomposed",))
        self.assert_lookup(rows, ("neighbour", ("é",), 4, "5"), ())
        self.assert_lookup([], ("Local", (), 0, "0"), ())

    def test_invalid_query_is_refused_before_inspecting_rows(self):
        def unreadable():
            raise AssertionError("invalid query read inputs")
            yield

        index = visit_index.Directory(())
        for query in (
            ("", (), 0, "O"), (1, (), 0, "O"),
            ("local", ["yard"], 0, "O"), ("local", ("",), 0, "O"),
            ("local", (1,), 0, "O"), ("local", ("x",) * 9, 0, "O"),
            ("local", (), True, "O"), ("local", (), 2.0, "O"),
            ("local", (), 3, "O"), ("local", (), 0, ["O"]),
            ("local", (), 2, "1"), ("local", (), 6, "8"),
        ):
            with self.subTest(query=query):
                with self.assertRaises(ValueError):
                    visit_index.scan(unreadable(), *query)
                with self.assertRaises(ValueError):
                    index.lookup(*query)

    def test_bad_rows_are_refused_even_outside_the_requested_scope(self):
        first = ("good", "local", (), 0, "O")
        for malformed in (
            ("id", "other", ("bad",), 0), [1, "other", (), 0, "O"],
            (1, "other", (), 0, "O"), ("id", "", (), 0, "O"),
            ("id", "other", ("",), 0, "O"), ("id", "other", (), False, "O"),
            ("id", "other", (), 4, "3"),
        ):
            with self.subTest(malformed=malformed):
                rows = [first, malformed]
                with self.assertRaises(ValueError):
                    visit_index.scan(rows, "local", (), 0, "O")
                with self.assertRaises(ValueError):
                    visit_index.Directory(rows)

    def test_directory_uses_one_input_snapshot(self):
        rows = [("before", "local", (), 0, "O")]
        directory = visit_index.Directory(rows)
        rows[:] = [("after", "local", (), 0, "O")]
        query = ("local", ("yard",), 0, "O")
        self.assertEqual(directory.lookup(*query), ("before",))
        self.assert_lookup(rows, query, ("after",))

    def test_fifty_thousand_visits_match_direct_inspection(self):
        rows, queries = large_visits()
        self.assertEqual(len(rows), 50_000)
        index = visit_index.Directory(rows)
        for label, group in queries.items():
            for query in group:
                with self.subTest(profile=label, query=query):
                    self.assertEqual(index.lookup(*query), visit_index.scan(rows, *query))
        self.assertEqual(len(index.lookup("dense", _BRANCH, 0, "O")), 2_500)
        if os.environ.get("PNEUMA_VISIT_MEASURE") == "1":
            measure(rows, queries)
