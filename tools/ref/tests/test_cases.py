"""Case ids from a contract's case tables, and coverage by vector cases."""

import unittest

from ref import ROOT, cases

CONTRACT = """\
# Demo: contract

Prose naming V1-V9 is not read.

| Case | Setup | Expected |
|---|---|---|
| X1 | a `|` pipe in a later cell | held |
| X2 | b | refused |

| Rule | Statement |
|---|---|
| R1 | not a case table |

```
| Case | An example |
|---|---|
| X9 | inside a fenced block |
```

| Case | Setup |
|:--|--:|
| X10 | c |
| T1 | d |
"""


class CaseIds(unittest.TestCase):
    def test_ids_come_from_every_case_table_in_order(self):
        self.assertEqual(cases.case_ids(CONTRACT), ["X1", "X2", "X10", "T1"])

    def test_a_text_with_no_case_table_has_no_ids(self):
        self.assertEqual(cases.case_ids("# Notes\n\n| Rule | x |\n|---|---|\n| R1 | y |\n"), [])

    def test_a_table_right_after_a_fence_closes_is_read(self):
        text = "~~~~\n| Case | x |\n~~~\n~~~~\n| Case | x |\n|---|---|\n| X3 | y |\n"
        self.assertEqual(cases.case_ids(text), ["X3"])

    def test_a_row_that_is_not_one_id_is_an_error(self):
        for cell in ("X1-X3", "x1", "X01", "`X1`", "**X1**", "X", "1", "X1, X2", ""):
            with self.subTest(cell):
                text = f"| Case | x |\n|---|---|\n| {cell} | y |\n"
                with self.assertRaises(cases.CaseTableError) as caught:
                    cases.case_ids(text)
                self.assertEqual(caught.exception.problems,
                                 ["line 3: a case table row whose first cell is not one case id"])

    def test_an_id_two_rows_give_is_an_error(self):
        text = "| Case | x |\n|---|---|\n| X1 | a |\n\n| Case | x |\n|---|---|\n| X1 | b |\n"
        with self.assertRaises(cases.CaseTableError) as caught:
            cases.case_ids(text)
        self.assertEqual(caught.exception.problems, ["line 7: case X1 is also on line 3"])

    def test_a_header_with_no_delimiter_row_is_an_error(self):
        for text in ("| Case | x |\n| X1 | y |\n", "| Case | x |\n", "| Case | x |\n|---|\n| X1 | y |\n"):
            with self.subTest(text):
                with self.assertRaises(cases.CaseTableError):
                    cases.case_ids(text)

    def test_every_problem_is_listed(self):
        text = "| Case | x |\n|---|---|\n| X1 | a |\n| X1 | b |\n| y | c |\n\n| Case |\n| X2 |\n"
        with self.assertRaises(cases.CaseTableError) as caught:
            cases.case_ids(text)
        self.assertEqual(len(caught.exception.problems), 3)

    def test_escaped_pipes_do_not_split_a_cell(self):
        self.assertEqual(cases.cells("| X1 | a \\| b | c |"), ["X1", "a \\| b", "c"])

    def test_a_row_ending_in_an_escaped_pipe_keeps_it(self):
        self.assertEqual(cases.cells("| X1 | a \\|"), ["X1", "a \\|"])
        self.assertEqual(cases.cells("| X1 | a \\||"), ["X1", "a \\|"])

    def test_a_backtick_fence_is_not_closed_by_tildes(self):
        text = "```\n~~~\n| Case | x |\n|---|---|\n| X1 | y |\n```\n| Case | x |\n|---|---|\n| X2 | y |\n"
        self.assertEqual(cases.case_ids(text), ["X2"])
        text = "~~~\n```\n| Case | x |\n|---|---|\n| X1 | y |\n~~~\n"
        self.assertEqual(cases.case_ids(text), [])

    def test_rows_after_a_fenced_block_start_a_new_table(self):
        text = "| Case | x |\n|---|---|\n| X1 | y |\n```\n| X2 | z |\n```\n| X3 | w |\n"
        self.assertEqual(cases.case_ids(text), ["X1"])


class Coverage(unittest.TestCase):
    def test_a_name_covers_its_id_alone_or_followed_by_a_hyphen(self):
        self.assertTrue(cases.covers("X1", "X1"))
        self.assertTrue(cases.covers("X1", "X1-shuffled"))
        self.assertFalse(cases.covers("X1", "X10"))
        self.assertFalse(cases.covers("X1", "X10-a"))
        self.assertFalse(cases.covers("X1", "x1"))
        self.assertFalse(cases.covers("X1", "AX1"))
        self.assertFalse(cases.covers("X1", "X1_a"))

    def test_uncovered_ids_are_listed_in_table_order(self):
        ids = cases.case_ids(CONTRACT)
        self.assertEqual(cases.uncovered(ids, ["X2", "X1-a", "X1-b"]), ["X10", "T1"])
        self.assertEqual(cases.uncovered(ids, ["X1", "X2", "X10-a", "T1"]), [])
        self.assertEqual(cases.uncovered(ids, iter(["T1", "X10"])), ["X1", "X2"])


class Template(unittest.TestCase):
    def setUp(self):
        self.text = (ROOT / "docs" / "contracts" / "TEMPLATE.md").read_text(encoding="utf-8")

    def test_the_template_has_a_case_table_that_parses(self):
        self.assertEqual(cases.case_ids(self.text), ["A1", "A2"])

    def test_the_template_has_every_section_a_contract_keeps(self):
        headings = [line for line in self.text.splitlines() if line.startswith("## ")]
        for section in ("Cases", "Claims", "Conformance", "Ablation", "Mutants",
                        "How this was checked", "Readings", "Done when"):
            with self.subTest(section):
                self.assertIn(f"## {section}", headings)


if __name__ == "__main__":
    unittest.main()
