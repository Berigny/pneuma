"""The place reference and generator (docs/contracts/place.md)."""

import unittest

import make_place_vectors as gen
from ref import ROOT, place

CONTRACT = ROOT / "docs" / "contracts" / "place.md"
BUILT = {}
DRAFT = {"text_parts": ["text"], "images_parts": ["image/*"], "sound_parts": ["audio/*"],
         "actions_parts": ["tool-use", "tool-result"]}
T, U, R = {"kind": "text"}, {"kind": "tool-use"}, {"kind": "tool-result"}


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def att(media=None):
    return {"kind": "attachment", **({} if media is None else {"media_type": media})}


def placed(p, *also):
    return place.Placed(place.parse_place(p), [place.parse_place(a) for a in also])


def opened(*addresses):
    return place.parse_open(addresses)


class MediaTypeTest(unittest.TestCase):
    def test_well_formed(self):
        for text, want in (("image/png", ("image", "png")), ("IMAGE/PNG", ("image", "png")),
                           ("audio/ogg ; codecs=opus", ("audio", "ogg")), ("image/png \t", ("image", "png")),
                           ("image/svg+xml", ("image", "svg+xml")), ("a/" + "b" * 127, ("a", "b" * 127))):
            with self.subTest(text=text):
                self.assertEqual(place.media_essence(text), want)

    def test_malformed(self):
        for text in (None, "", " image/png", "image", "image/", "/png", "image/png/x", "image/pn g",
                     ";image/png", "a/" + "b" * 128, "-a/b", "a/+b", "imagé/png", "image／png", "image/*",
                     "image/png\n"):
            with self.subTest(text=text):
                self.assertIsNone(place.media_essence(text))


class TypeListTest(unittest.TestCase):
    def test_the_draft_is_accepted(self):
        tl = place.TypeList(DRAFT)
        self.assertEqual(tl.kinds, {"text": "Text", "tool-use": "Actions", "tool-result": "Actions"})
        self.assertEqual(tl.wildcard, {"image": "Images", "audio": "Sound"})
        self.assertEqual(tl.exact, {})

    def test_every_problem_in_reading_order(self):
        # Images is read before Actions whatever order the keys come in.
        with self.assertRaises(place.PlaceError) as err:
            place.TypeList({"actions_parts": ["image/png"], "images_parts": ["image/*", "Image/*"]})
        self.assertEqual(err.exception.problems, [("unknown-entry", "Images", "Image/*"),
                                                  ("overlapping-entry", "Actions", "image/png")])

    def test_one_problem_per_entry(self):
        # The first problem that applies: an unknown entry repeated is
        # unknown twice; a repeated entry under a wildcard is a repeat.
        with self.assertRaises(place.PlaceError) as err:
            place.TypeList({"text_parts": ["x", "x"]})
        self.assertEqual(err.exception.problems, [("unknown-entry", "Text", "x"), ("unknown-entry", "Text", "x")])
        with self.assertRaises(place.PlaceError) as err:
            place.TypeList({"text_parts": ["image/png"], "images_parts": ["image/png"]})
        self.assertEqual(err.exception.problems, [("repeated-entry", "Images", "image/png")])

    def test_wildcard_after_exact_overlaps(self):
        with self.assertRaises(place.PlaceError) as err:
            place.TypeList({"text_parts": ["image/png"], "images_parts": ["image/*"]})
        self.assertEqual(err.exception.problems, [("overlapping-entry", "Images", "image/*")])

    def test_exact_entries_of_other_types_do_not_overlap(self):
        tl = place.TypeList({"images_parts": ["image/*"], "motion_parts": ["imagex/png"]})
        self.assertEqual(tl.exact, {("imagex", "png"): "Motion"})

    def test_bad_shapes_are_value_errors(self):
        with self.assertRaises(ValueError):
            place.TypeList({"colour_parts": ["text"]})
        with self.assertRaises(ValueError):
            place.TypeList({"text_parts": [1]})
        with self.assertRaises(ValueError):
            place.PlaceError([("no-such-code", "Text", "x")])


class DefaultPlaceTest(unittest.TestCase):
    tl = place.TypeList(DRAFT)

    def test_kinds_are_read_by_kind(self):
        self.assertEqual(place.part_modes([{"kind": "tool-result", "media_type": "image/png"}], self.tl), ["Actions"])
        self.assertEqual(place.part_modes([{"kind": "tool-result", "media_type": "image/png"}], self.tl, "by-kind"),
                         ["Images"])
        # Without by-kind, a kind part with no media type is still read by kind.
        self.assertEqual(place.part_modes([R], self.tl, "by-kind"), ["Actions"])

    def test_part_modes_in_first_given_order(self):
        self.assertEqual(place.part_modes([U, att("image/png"), T, U], self.tl), ["Actions", "Images", "Text"])

    def test_unknown_kinds_are_value_errors(self):
        with self.assertRaises(ValueError):
            place.part_modes([{"kind": "image"}], self.tl)
        with self.assertRaises(ValueError):
            place.default_place([T], frozenset(), self.tl, "no-such-rule")

    def test_the_fallback(self):
        self.assertEqual(place.default_place([], frozenset(), self.tl), placed("b1"))
        self.assertIsNone(place.default_place([att("application/pdf")], frozenset(), self.tl, "fallback"))

    def test_several_modes(self):
        parts = [U, att("image/png"), T]
        self.assertEqual(place.default_place(parts, frozenset(), self.tl), placed("b1", "b2", "b6"))
        self.assertEqual(place.default_place(parts, opened("b8", "b15", "b20"), self.tl), placed("b20"))
        self.assertEqual(place.default_place([T, U], opened("b12", "b20"), self.tl), placed("b12"))
        self.assertEqual(place.default_place([T, U], opened("b12", "b20"), self.tl, "lowest-block"),
                         placed("b1", "b6"))
        self.assertEqual(place.default_place([T, U], opened("b20"), self.tl, "lowest-block"), placed("b20"))
        self.assertEqual(place.default_place([U, T], frozenset(), self.tl, "first-in-block-order"),
                         placed("b6", "b1"))
        self.assertEqual(place.default_place([U, T], frozenset(), self.tl, "also-entries"), placed("b1"))
        self.assertEqual(place.default_place([T, U], opened("b12"), self.tl, "open-blend"), placed("b1", "b6"))

    def test_kinds_are_never_a_default(self):
        self.assertEqual(place.default_place([T, U], opened("b12-s1", "b1-s1"), self.tl), placed("b1", "b6"))


class EvidencesTest(unittest.TestCase):
    def test_place_blend_and_also(self):
        self.assertTrue(place.evidences(placed("b12"), "Actions"))
        self.assertTrue(place.evidences(placed("b12-s3-s5"), "Text"))
        self.assertTrue(place.evidences(placed("b1", "b26-s1"), "Measurements"))
        self.assertFalse(place.evidences(placed("b1", "b2"), "Actions"))


class CountsTest(unittest.TestCase):
    def test_opposite_also_modes_are_left_out(self):
        self.assertEqual(place.counted_modes(placed("b1", "b4", "b2")), ({"Text"}, {"Text", "Images"}))
        self.assertEqual(place.counted_modes(placed("b1", "b4"), "opposite-left-out"), ({"Text"}, {"Text", "Motion"}))

    def test_unmet(self):
        self.assertTrue(place.is_unmet(placed("b1", "b6"), frozenset()))
        self.assertFalse(place.is_unmet(placed("b1", "b6"), opened("b22")))
        self.assertFalse(place.is_unmet(placed("b1", "b4"), frozenset()))
        self.assertFalse(place.is_unmet(placed("b1", "b2", "b5"), frozenset()))
        self.assertTrue(place.is_unmet(placed("b1", "b2", "b5"), frozenset(), "held-by-some-blend"))
        self.assertTrue(place.is_unmet(placed("b1", "b6"), opened("b12"), "open-blend-meets"))

    def test_uncovered(self):
        self.assertTrue(place.is_uncovered(placed("b1"), opened("b1-s26")))
        self.assertFalse(place.is_uncovered(placed("b1"), opened("b1-s26"), "unfit-kinds"))
        self.assertFalse(place.is_uncovered(placed("b1-s1-s1"), opened("b1-s1-s1")))
        self.assertTrue(place.is_uncovered(placed("b1", "b6"), frozenset()))
        self.assertFalse(place.is_uncovered(placed("b1", "b6"), frozenset(), "unmet-is-uncovered"))

    def test_totals(self):
        records = [placed("b1", "b6"), placed("b1"), placed("b2", "b1")]
        self.assertEqual(place.unmet_pairs(records, frozenset()), 2)
        self.assertEqual(place.uncovered(records, opened("b1-s1")), 3)
        self.assertEqual(place.uncovered(records, opened("b1-s1"), "unfit-kinds"), 2)


class CategoryTest(unittest.TestCase):
    def test_addresses(self):
        for text, want in (("b0", (0,)), ("b26-s26-s26", (26, 26, 26)), ("b1-s1", (1, 1))):
            with self.subTest(text=text):
                self.assertEqual(place.parse_category(text), want)
                self.assertEqual(place.address(want), text)
        for text in ("b27", "b01", "b0-s1", "b1-s0", "b1-s27", "b1-s1-s1-s1", "b1-s01", "B1", 1):
            with self.subTest(text=text):
                self.assertIsNone(place.parse_category(text))
        with self.assertRaises(ValueError):
            place.parse_place("b0")
        with self.assertRaises(ValueError):
            place.parse_open(["b12", "b99"])


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual({name: len(f["cases"]) for name, f in files.items()},
                         {"defaults.json": 274, "evidences.json": 38, "counts.json": 43})
        for f in files.values():
            self.assertEqual((f["contract"], f["version"]), ("place", "1"))

    def test_the_draft_is_the_place_sets(self):
        self.assertEqual(gen.DRAFT, DRAFT)

    def test_contract_tables_match(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(gen.contract_problems(markdown, build()), [])

    def test_contract_table_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        files = build()
        plants = {
            "a part kind dropped": ("| `tool-result` | What a tool returned", "| `tool-output` | What a tool returned"),
            "the part kind table missing": ("| Part kind |", "| Kind of part |"),
            "a part whose case does not change": ("| `fallback` | `TypeRule::ALL` | `default_place_without` | "
                                                  "`P6-no-parts` |",
                                                  "| `fallback` | `TypeRule::ALL` | `default_place_without` | "
                                                  "`P1-text` |"),
            "a count rule with a type rule's seam": ("| `unfit-kinds` | `CountRule::ALL` | `is_uncovered_without` |",
                                                     "| `unfit-kinds` | `CountRule::ALL` | `default_place_without` |"),
            "a type rule under the wrong list": ("| `also-entries` | `TypeRule::ALL` |", "| `also-entries` | `CountRule::ALL` |"),
            "parts out of order": ("| `by-kind` | `TypeRule::ALL` |", "| `by-kinds` | `TypeRule::ALL` |"),
            "a code whose case gives another": ("`P11-repeated-same-list` |", "`P11-unknown-attachment` |"),
            "the code table missing": ("| Code | Meaning |", "| Error | Meaning |"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.contract_problems(markdown.replace(old, new), files))

    def test_no_float_in_any_file(self):
        def walk(value):
            if isinstance(value, float):
                self.fail(f"a float: {value}")
            if isinstance(value, dict):
                for v in value.values():
                    walk(v)
            if isinstance(value, list):
                for v in value:
                    walk(v)

        for f in build().values():
            walk(f)


if __name__ == "__main__":
    unittest.main()
