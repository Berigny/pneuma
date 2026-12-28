"""Authored E68-T02 controls. Reader arguments are raw strings only."""

import unittest

import phrasing


class PhrasingTests(unittest.TestCase):
    def assert_reading(self, text, path, field, kind, value, old=None, start=None):
        if value is None:
            span = None
        else:
            if start is None:
                start = text.rindex(value)
            span = (start, start + len(value))
        actual = phrasing.read(text)
        self.assertEqual(
            actual,
            {
                "path": path,
                "field": field,
                "kind": kind,
                "value": value,
                "old": old,
                "span": span,
            },
        )
        if span is not None:
            self.assertEqual(text[span[0]:span[1]], actual["value"])

    def test_published_example_and_unscoped_fields(self):
        self.assertEqual(
            phrasing.ask("What is my badge colour for Cedar in West?"),
            (("west", "cedar"), "badge colour"),
        )
        self.assert_reading(
            "My badge colour for Cedar in West is Teal.",
            ("west", "cedar"), "badge colour", "assert", "Teal",
        )
        self.assertEqual(phrasing.ask("What's my locker code?"), ((), "locker code"))
        self.assert_reading("My locker code is 007.", (), "locker code", "assert", "007")
        self.assertEqual(
            phrasing.ask("What is my locker code for Loom?"), (("loom",), "locker code")
        )

    def test_paraphrases_agree_on_explicit_scope_and_field(self):
        expected = (("moor", "loom"), "badge colour")
        questions = [
            "What’s my badge color for Loom in Moor?",
            "Which colour is my badge for Loom in Moor?",
            "Which badge color do I wear for Loom in Moor?",
            "What is the color of my badge for Loom within Moor?",
            "Could you remind me what my badge colour is for Loom in Moor?",
            "In Moor, what is my current badge colour for Loom right now?",
            "In Moor, for Loom, what badge colour do I use?",
            "For Loom in Moor, what is my badge colour?",
        ]
        for text in questions:
            with self.subTest(text=text):
                self.assertEqual(phrasing.ask(text), expected)
        statements = [
            "The colour of my badge for Loom in Moor is Violet.",
            "I use Violet as my badge color for Loom in Moor.",
            "For Loom in Moor, I use Violet as my badge colour.",
            "In Moor, my current badge color for Loom is now Violet.",
        ]
        for text in statements:
            with self.subTest(text=text):
                self.assert_reading(text, *expected, "assert", "Violet")

    def test_prefix_and_postfix_nesting_and_depth_limit(self):
        expected = (("isle", "north wing", "lark"), "locker code")
        self.assertEqual(
            phrasing.ask("What is my locker code for Lark in North Wing in Isle?"), expected
        )
        self.assertEqual(
            phrasing.ask("In Isle, within North Wing, what is my locker code for Lark?"),
            expected,
        )
        self.assert_reading(
            "My locker code for Lark within North Wing at Isle is 042.",
            *expected, "assert", "042",
        )
        qualifiers = "".join(f" in Level {n}" for n in range(1, 7))
        self.assertEqual(
            phrasing.ask(f"What is my locker code for Lark{qualifiers}?"),
            (tuple(f"level {n}" for n in range(6, 0, -1)) + ("lark",), "locker code"),
        )
        self.assertIsNone(phrasing.ask(f"What is my locker code for Lark{qualifiers} in Isle?"))
        self.assertIsNone(phrasing.read(f"My locker code for Lark{qualifiers} in Isle is 042."))

    def test_explicit_correction_preserves_old_and_new_literal_bytes(self):
        cases = [
            ("I changed my badge colour for Slate in Moor from Pale  Blue to Slate.",
             ("moor", "slate"), "Pale  Blue", "Slate"),
            ("My badge colour for Loom changed from 007 to 008.", ("loom",), "007", "008"),
            ("For Loom in Moor, correction: my badge colour was Amber, now it is Blue Grey.",
             ("moor", "loom"), "Amber", "Blue Grey"),
            ("I corrected my badge colour from Pêche to Gris perle.", (), "Pêche", "Gris perle"),
        ]
        for text, path, old, new in cases:
            with self.subTest(text=text):
                self.assert_reading(text, path, "badge colour", "correct", new, old)
        for text in (
            "I changed my badge colour to Teal.",
            "I changed my badge colour from Teal to Teal.",
            "I might have changed my badge colour from Teal to Ochre.",
            "My badge colour is Slate, not Amber.",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.read(text))

    def test_denial_is_distinct_from_denying_speech(self):
        for text in (
            "My locker code for Loom isn't 004.",
            "My locker code for Loom isn’t 004.",
            "I deny that my locker code for Loom is 004.",
            "For Loom, I don't use 004 as my locker code.",
            "My locker code for Loom is not 004.",
        ):
            with self.subTest(text=text):
                self.assert_reading(text, ("loom",), "locker code", "deny", "004")
        for text in (
            "I didn't say my locker code for Loom was 004.",
            "I deny saying my locker code for Loom is 004.",
            "I did not claim that my locker code for Loom is 004.",
            "My locker code for Loom is not only 004.",
            "I confirm that my locker code is not 004.",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.read(text))

    def test_doubt_with_a_value_and_doubt_without_one(self):
        for text in (
            "I think my badge colour for Loom is Teal.",
            "I'm not sure whether my badge colour for Loom is Teal.",
            "My badge colour for Loom might be Teal.",
            "My badge colour for Loom is likely Teal.",
            "My badge colour for Loom is perhaps Teal , I believe.",
        ):
            with self.subTest(text=text):
                self.assert_reading(text, ("loom",), "badge colour", "doubt", "Teal")
        for text in (
            "For Loom, I don't know what my badge colour is.",
            "I am unsure what my badge colour is for Loom.",
        ):
            with self.subTest(text=text):
                self.assert_reading(text, ("loom",), "badge colour", "doubt", None)
        for text in (
            "My badge colour is unknown.",
            "My badge colour is not known.",
            "My badge colour is almost Teal.",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.read(text))

    def test_explicit_fresh_confirmations(self):
        for text in (
            "I confirm that my badge colour for Loom is Ochre.",
            "For Loom, I now confirm: my badge colour is Ochre.",
            "I can confirm my badge colour for Loom is now Ochre.",
        ):
            with self.subTest(text=text):
                self.assert_reading(text, ("loom",), "badge colour", "confirm", "Ochre")
        self.assert_reading(
            "My badge colour for Loom is now Ochre.",
            ("loom",), "badge colour", "assert", "Ochre",
        )
        self.assertIsNone(phrasing.read("I confirm that my badge colour is probably Ochre."))

    def test_reported_quoted_and_other_speaker_statements_declined(self):
        for text in (
            "Lee says my badge colour is Ochre.",
            "I was told that my badge colour is Ochre.",
            "My colleague said my badge colour is Ochre.",
            "My colleague's badge colour is Ochre.",
            "The colour of my colleague’s badge is Ochre.",
            "Her badge colour is Ochre.",
            '"My badge colour is Ochre."',
            "“I confirm my badge colour is Ochre.”",
            "My badge colour is Ochre per Lee.",
            "My badge colour is reportedly Ochre.",
            "According to Lee, my badge colour is Ochre.",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.read(text))

    def test_time_qualifiers_cannot_become_current_scope_or_value(self):
        for text in (
            "What was my badge colour for Loom?",
            "What is my badge colour for Loom on day 5?",
            "What is my badge colour for Loom in 2026?",
            "In February, what is my badge colour for Loom?",
            "On 2026-12-27, what is my badge colour?",
            "What is my badge colour for Loom as of yesterday?",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.ask(text))
        for text in (
            "My badge colour for Loom was Teal.",
            "My badge colour for Loom is Teal on Friday.",
            "My badge colour for Loom is Teal as of yesterday.",
            "My badge colour for Loom is Teal 2026-12-27.",
            "I changed my badge colour in May from Slate to Teal.",
            "I changed my badge colour from Slate to Teal on day 5.",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.read(text))

    def test_ambiguity_unstated_parents_and_unrecognized_utterances(self):
        for text in (
            "What is my badge colour for Loom or Loon in Moor?",
            "What is my badge colour for Loom for Loon?",
            "In Moor, what is my badge colour in Glen?",
            "What is my badge colour and locker code?",
            "What might be my badge colour?",
            "Could my badge colour be Teal?",
            "What is my colleague's badge colour?",
            "Maybe what is my badge colour?",
            "What is it?",
            "",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.ask(text))
        for text in (
            "My badge colour is Teal or Ochre.",
            "My badge colour is Teal. My locker code is 008.",
            "If my badge colour is Ochre, I will tell you.",
            "My badge colour for Loom or Loon is Teal.",
            "I changed it from Teal to Ochre.",
            "",
        ):
            with self.subTest(text=text):
                self.assertIsNone(phrasing.read(text))
        self.assertEqual(
            phrasing.ask("What is my badge colour for Loom?"),
            (("loom",), "badge colour"),
        )
        self.assertEqual(
            phrasing.read("My badge colour for Loom in Moor is Slate.")["path"],
            ("moor", "loom"),
        )

    def test_similar_names_keep_distinct_normalized_paths(self):
        names = ("Cedar", "Cedra", "Cedаr", "Lark-Bay", "Lark Bay", "Straße", "Strasse")
        paths = [
            phrasing.ask(f"What is my badge colour for {name} in Moor?")[0]
            for name in names
        ]
        self.assertEqual(len(set(paths)), len(names))
        self.assertEqual(paths[0], ("moor", "cedar"))
        self.assertEqual(paths[2], ("moor", "cedаr"))

    def test_unicode_and_spaces_preserve_the_exact_original_value_span(self):
        leading = "\u2003In Duna, for Cafe\u0301 \U00010400, I confirm: my locker code is "
        value = "Coule\u0301  ９"
        text = leading + value + ".\t"
        path = ("duna", "café \U00010428")
        self.assert_reading(text, path, "locker code", "confirm", value, start=len(leading))
        self.assertEqual(
            phrasing.ask("In Duna, what is my locker code for CAFÉ \U00010428?"),
            (path, "locker code"),
        )
        self.assert_reading(
            "My label for D’Án in Cañón is 信標.",
            ("cañón", "d’án"), "label", "assert", "信標",
        )


if __name__ == "__main__":
    unittest.main()
