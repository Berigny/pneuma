import unittest

import domain_check
import domain_generation
from parallel_read import FORMS, parallel
from property_read import ASPECTS, resolve


class Properties(unittest.TestCase):
    def test_development_control(self):
        self.assertEqual(set(ASPECTS), set(domain_check.DOMAIN))
        for case in domain_generation.samples("evaluation").values():
            answer, _ = resolve("p", case["job"], case["lines"], case["question"])
            self.assertEqual(answer and answer["source"], case["target"])
            self.assertEqual(answer and answer["domain"], case["domain"])

    def test_multiple_or_unknown_scopes_and_proposals(self):
        lines = ["My label colour for Blue in Garden is Gold.",
                 "My label text for Blue in Garden is Hello."]
        for request in ("Blue label colour in Garden Annex",
                        "Blue label colour in Garden or Barn",
                        "Blue label colour and lettering in Garden",
                        "Proposed label colour for Blue in Garden",
                        "Blue label colour", "Blue label in Garden"):
            self.assertIsNone(resolve("p", "retrieval", lines, request)[0])

    def test_unknown_target_is_not_the_nearest_known_participant(self):
        lines = ["My border shape for Finch in East Lab is Round."]
        for question in (
            "Using Finch as a comparison, what border shape does Lark have in East Lab?",
            "Finch has a border shape in East Lab. What is it in north lab?",
            "In East Lab, what border shape does lark have after seeing Finch?",
            "Finch at East Lab, what border shape is Lark using?",
            "Lark’s border shape beside Finch in East Lab?",
            "Lark’s border shape with Finch in East Lab?",
            "What is Finch’s border shape near west hall across from East Lab?",
            "What is Finch’s border shape near west hall in East Lab?",
        ):
            self.assertIsNone(resolve("p", "retrieval", lines, question)[0], question)

    def test_addressed_parallel_questions(self):
        books = {}
        for book in ("Aster", "Birch"):
            for chapter in (1, 2):
                for verse in (1, 2):
                    key = (book, chapter, verse)
                    value = ("Amber", "Blue", "Coral", "Dune")[2*(chapter-1)+verse-1]
                    books[key] = [f"My label colour for Nova in East is {value}.",
                                  f"My label text for Nova in East is {book}.",
                                  "My label colour for Nova in West is White."]
        for lang, forms in FORMS.items():
            for key, lines in books.items():
                for index, form in enumerate(forms):
                    question = form.format(name="Nova", place="East")
                    answer = parallel(books, key, lang, question, "3")
                    self.assertEqual(answer["project"], repr(key))
                    self.assertEqual(answer["source"], index+1)
                    self.assertEqual(answer["domain"], ("visual", "wording")[index])
                    self.assertEqual(answer["value"], lines[index].split()[-1][:-1])
                    self.assertIsNone(parallel(books, key, lang, question+"?", "1"))
                    self.assertIsNone(parallel(books, ("Birch", 2, 3), lang, question, "1"))
                    conflict = {key: lines + [lines[index].split(" is ")[0]+" is Green."]}
                    self.assertIsNone(parallel(conflict, key, lang, question, "1"))
