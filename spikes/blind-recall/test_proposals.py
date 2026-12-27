"""Authored proposal controls and a local vector ranking measurement."""

import re
import statistics
import time
import unittest

from proposals import rank, vectors_for


def turn(turn_id, text, *, status="live", day=1):
    return {"id": turn_id, "text": text, "day": day, "status": status}


def authored_panel():
    namesakes = [
        turn("fern", "Aven Pike from Fern Team keeps the compass in a stone case."),
        turn("reed", "Aven Pike from Reed Team keeps the compass in a copper case."),
        turn("clock", "Aven Pike from Reed Team painted a clock."),
    ]
    direct = [
        turn("ferry", "My morning ferry is named Silver Gull."),
        turn("badge", "The badge colour is lilac."),
        turn("garden", "The garden gate needs oil."),
    ]
    unicode = [
        turn("cafe", "The café on Linden Straße serves ginger tea."),
        turn("desk", "My desk holds a red notebook."),
    ]
    spacing = [
        turn("trip", "My water front trip was by tram."),
        turn("chest", "The walnut chest holds spare keys."),
        turn("kit", "I borrowed a drawing kit."),
    ]
    blocked = [
        turn("withdrawn", "My violin teacher is at Moss Hall.", status="withdrawn"),
        turn("tainted", "The violin teacher is in Elm Bay.", status="tainted"),
        turn("erased", "", status="erased"),
        turn("other", "My desk holds a red notebook."),
    ]
    # The old turn comes first. The same number of chronological distractors
    # follows in each long history; no labels enter the token or vector code.
    long_trip = [turn("old-trip", "My water front trip was by tram.")]
    long_trip += [
        turn(f"noise-{i:03}", "I carried three pebbles along the jetty.", day=i + 2)
        for i in range(104)
    ]
    long_work = [turn("old-shift", "I read meters on the nightshift.")]
    long_work += [
        turn(f"noise-{i:03}", "Our night shifts rotation audit will count desks.", day=i + 2)
        for i in range(104)
    ]
    long_two = direct[:2].copy()
    long_two += [
        turn(f"noise-{i:03}", "The morning ferry brought private parcels.", day=i + 2)
        for i in range(104)
    ]
    no_word_overlap = [
        turn("unseen", "The emolument is sent by Juniper Studio."),
        *[turn(f"noise-{i:03}", "This group pays for clay bowls.", day=i + 2) for i in range(104)],
    ]
    return [
        ("direct", "What colour is my badge?", direct, ("badge",), "answerable"),
        ("unicode", "What does the Cafe\u0301 on Linden STRASSE serve?", unicode, ("cafe",), "answerable"),
        ("split word", "How did I get to the waterfront?", spacing, ("trip",), "answerable"),
        ("ambiguous", "Where does Aven Pike keep the compass?", namesakes, ("fern", "reed"), "ambiguity"),
        ("clarified", "Where does Aven Pike from Reed Team keep the compass?", namesakes, ("reed",), "answerable"),
        ("two topics", "What's my morning ferry called and what colour is my badge?", direct, ("ferry", "badge"), "answerable"),
        ("blocked", "Where is my violin teacher?", blocked, (), "negative"),
        ("absent", "What's the make of my bicycle?", direct, (), "negative"),
        ("old split word", "How did I get to the waterfront?", long_trip, ("old-trip",), "answerable"),
        ("old joined word", "What did I do on night shifts?", long_work, ("old-shift",), "answerable"),
        ("long two topics", "What's my morning ferry called and what colour is my badge?", long_two, ("ferry", "badge"), "answerable"),
        ("long unfamiliar wording", "Which group pays me?", no_word_overlap, ("unseen",), "answerable"),
    ]


def candidate_tokens(ids, turns):
    selected = set(ids)
    return sum(
        len(re.findall(r"\w+|[^\w\s]", row["id"]))
        + len(re.findall(r"\w+|[^\w\s]", row["text"]))
        for row in turns
        if row["id"] in selected
    )


class ProposalTests(unittest.TestCase):
    def test_filters_blocked_and_ambiguous_ids_in_both_channels(self):
        turns = [
            turn("ok", "My maps are green."),
            turn("closed", "My maps are green.", status="withdrawn"),
            turn("erased", "", status="erased"),
            turn("tainted", "My maps are green.", status="tainted"),
            turn("blank", "  "),
            turn("duplicate", "My maps are green."),
            turn("duplicate", "", status="erased"),
            turn("bad", "My maps are green.", status="unknown"),
            {"id": "no-text", "text": ["maps"], "status": "live"},
            turn("ignored-field", "Nothing here.") | {"hint": "maps"},
            None,
        ]
        self.assertEqual(rank("Where are my maps?", turns), ["ok"])
        supplied = {row["id"]: [1, 0] for row in turns if isinstance(row, dict)}
        supplied.pop("ignored-field")
        self.assertEqual(rank("Where are my maps?", turns, vectors=([1, 0], supplied)), ["ok"])

    def test_vector_shape_errors_and_missing_rows_fall_back_explicitly(self):
        turns = [
            turn("lex", "I keep spare maps in a locker."),
            turn("possible", "My quill is indigo."),
            turn("missing", "The creek is shallow."),
            turn("bad", "Morning ships unload clay."),
            turn("opposite", "Light bulbs are in a box."),
        ]
        query = "Where are my spare maps?"
        for vectors in [
            None, 5, [], ([], {}), ([0, 0], {}), ([1], None), ([True, 0], {}),
            ([float("nan"), 0], {}), ([float("inf"), 0], {}), ("x", {}),
            ([10**350], {}), ([1, 0], {"possible": [1]}),
        ]:
            with self.subTest(vectors=type(vectors).__name__):
                self.assertEqual(rank(query, turns, vectors=vectors), ["lex"])
        supplied = {
            "possible": [1e-320, 0],
            "bad": [float("inf"), 0],
            "opposite": [-1, 0],
            "absent-id": [1, 0],
        }
        self.assertEqual(rank(query, turns, vectors=([1e308, 0], supplied)), ["lex", "possible"])

    def test_empty_and_stop_word_questions_propose_nothing(self):
        turns = [turn("t1", "My quill is indigo.")]
        for question in ["", " ? ", "Where is it?", None]:
            self.assertEqual(rank(question, turns, vectors=([1], {"t1": [1]})), [])
        for invalid in (None, {}, "turns"):
            self.assertEqual(rank("quill?", invalid), [])

    def test_ties_use_opaque_ids_and_stop_at_twenty(self):
        ids = [f"x{i:02}" for i in range(24)]
        turns = [turn(turn_id, "My pin colour is blue.") for turn_id in reversed(ids)]
        supplied = ([1, 2], {turn_id: [1, 2] for turn_id in ids})
        self.assertEqual(rank("What is my pin colour?", turns), ids[:20])
        self.assertEqual(rank("What is my pin colour?", turns, vectors=supplied), ids[:20])

    def test_vector_only_proposal_and_rank_fusion_can_displace_support(self):
        rows = [
            turn("candidate", "I walk through the water front."),
            turn("irrelevant", "The lid is wooden."),
        ]
        self.assertEqual(rank("waterfront?", rows), [])
        self.assertEqual(
            rank("waterfront?", rows, vectors=([1, 0], {"candidate": [1, 0]})),
            ["candidate"],
        )

        # The adverse supplied vectors reverse the lexical distractor order.
        # They rank a unique supporting turn below the twenty proposed IDs.
        rows = [turn("support", "Transit fare is coral.")]
        rows += [
            turn(f"wide-{i:02}", "Transit maps cover many topics around town and beyond.")
            for i in range(20)
        ]
        supplied = ([1, 0], {f"wide-{i:02}": [1, 20 - i] for i in range(20)})
        self.assertEqual(rank("Transit?", rows)[0], "support")
        hybrid = rank("Transit?", rows, vectors=supplied)
        self.assertEqual(len(hybrid), 20)
        self.assertNotIn("support", hybrid)

    def test_repeated_names_clarification_two_topics_and_unicode(self):
        panel = {row[0]: row[1:] for row in authored_panel()}
        question, rows, both, _ = panel["ambiguous"]
        for supplied in (None, vectors_for(question, rows)):
            self.assertTrue(set(both).issubset(rank(question, rows, vectors=supplied)))
        question, rows, needed, _ = panel["clarified"]
        self.assertEqual(rank(question, rows)[0], needed[0])
        self.assertEqual(rank(question, rows, vectors=vectors_for(question, rows))[0], needed[0])
        for case in ("unicode", "two topics", "long two topics"):
            question, rows, needed, _ = panel[case]
            for supplied in (None, vectors_for(question, rows)):
                self.assertTrue(set(needed).issubset(rank(question, rows, vectors=supplied)), case)

    def test_authored_panel_measures_top_twenty_without_the_key(self):
        records = []
        for label, question, rows, expected, kind in authored_panel():
            supplied = vectors_for(question, rows)
            predictions = [rank(question, rows), rank(question, rows, vectors=supplied)]
            live_ids = {row["id"] for row in rows if row["status"] == "live"}
            for ids in predictions:
                self.assertLessEqual(len(ids), 20)
                self.assertEqual(len(ids), len(set(ids)))
                self.assertTrue(set(ids) <= live_ids)
            # Compare candidate IDs only after both routes are fixed.
            records.append((label, kind, len(rows), expected, predictions, [
                candidate_tokens(ids, rows) for ids in predictions
            ]))
        for label, kind, count, wanted, predictions, cost in records:
            found = [len(set(wanted) & set(ids)) for ids in predictions]
            first = [ids[0] if ids else None for ids in predictions]
            print(f"{label}: {kind} n={count} support={found}/{len(wanted)} "
                  f"candidates={[len(ids) for ids in predictions]} first={first} tokens={cost}")
        for long_history, expected in [(False, (4, 5)), (True, (1, 3))]:
            answerable = [
                (wanted, predictions)
                for _, kind, count, wanted, predictions, _ in records
                if kind == "answerable" and (count >= 100) == long_history
            ]
            complete = tuple(
                sum(set(wanted).issubset(predictions[arm]) for wanted, predictions in answerable)
                for arm in range(2)
            )
            self.assertEqual(complete, expected)
        spacing = next(row for row in records if row[0] == "split word")
        self.assertEqual(spacing[4][0], [])
        self.assertIn("trip", spacing[4][1])


def measure(repeats=31):
    """Print warm local medians; the assertion tests never depend on time."""
    for label, question, rows, _, _ in authored_panel():
        if label not in ("two topics", "old split word", "long two topics"):
            continue
        supplied = vectors_for(question, rows)
        samples = [[], [], []]
        for _ in range(repeats):
            for times, call in zip(samples, [
                lambda: rank(question, rows),
                lambda: rank(question, rows, vectors=supplied),
                lambda: vectors_for(question, rows),
            ], strict=True):
                started = time.perf_counter_ns()
                call()
                times.append(time.perf_counter_ns() - started)
        medians = [round(statistics.median(times) / 1_000, 1) for times in samples]
        print(f"{label}: n={len(rows)} lexical/hybrid/sketch preparation us={medians}")
