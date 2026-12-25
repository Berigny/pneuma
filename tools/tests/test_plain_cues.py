"""E51-T02. Check the wording contract and synthetic view examples separately from any UI."""
import json
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]


def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


CONTRACT = read("docs/contracts/plain-cues.md")
ROWS = [tuple(cell.strip() for cell in line.strip("|").split("|"))
        for line in CONTRACT.splitlines() if line.startswith("| ") and not line.startswith("| Group |")]
CUES = {group + "." + code: phrase for group, code, phrase in ROWS}


def names(group):
    return [code for category, code, _ in ROWS if category == group]


def codes(path, enum):
    return re.findall(r'\b' + enum + r'::\w+(?:\(_\))? => "([\w-]+)"',
                      read("crates/pneuma-" + path + ".rs"))


def fields(row):
    """Check precedence without reading the example's expected field list."""
    view = row["view"]
    if view in ("empty", "refused"):
        cue = "Abstain." if view == "empty" else "Query."
        reasons = [cue + r for r in row["reasons"]]
        return reasons + (["Source.notice"] if row.get("neighbors") else [])
    if row.get("access") is not True:
        return ["Source.unavailable"]
    skip = row.get("skip")
    if skip in {"withdrawn", "erased"}:
        return ["Skip." + skip]
    if row.get("verified") is not True or row.get("grade") not in names("Grade"):
        return ["Source.unavailable"]
    if view != "record" and (skip or row["grade"] == "collapsed"):
        return ["Skip." + (skip or "collapsed")]
    warning = row.get("warning")
    if warning == "tainted" and view in ("brief", "similar"):
        return []
    prior = ["Warning." + warning] if warning else []
    if view == "similar":
        prior.append("Source.inferred")
    first = ["quote", "client", "date", "Grade." + row["grade"], "Source.verified"]
    return prior + first + (["Skip." + skip] if skip else []) + [
        "Missing." + m for m in row.get("missing", [])]


class PlainCues(unittest.TestCase):
    def test_grade_provenance_and_refusal_tables_cover_the_source_codes(self):
        self.assertEqual(len(ROWS), len(CUES), "duplicate cue")
        for key, wording in CUES.items():
            self.assertTrue(wording.strip(), key)
        for group, path, enum in [
            ("Grade", "grade/src/grade", "Grade"),
            ("Grade error", "grade/src/error", "GradeError"),
            ("Provenance", "capture/src/event", "Label"),
            ("Capture error", "capture/src/error", "CaptureError"),
            ("Query", "recall/src/error", "Refusal"),
            ("Recall error", "recall/src/error", "RecallError"),
        ]:
            expected = codes(path, enum)
            self.assertTrue(expected, enum)
            self.assertEqual(names(group), expected)
        skips = read("crates/pneuma-recall/src/answer.rs").split("pub const SKIPS:", 1)[1]
        self.assertEqual(names("Skip"), re.findall('"([a-z-]+)"', skips.split("];", 1)[0]))
        self.assertEqual(names("Abstain"), [
            "out-of-scope", "unknown-place", "unknown-terms", "none-verified", "no-match"])
        self.assertEqual(names("Placement"), ["in_force", "same_as_default", "outranked", "refused"])

    def test_required_labels_survive_and_detail_fields_stay_out_of_first_view(self):
        design = read("docs/design.md")
        for key in ["Grade.collapsed", "Source.verified", "Source.inferred",
                    "Source.notice", "Source.setting", "Source.placed"]:
            self.assertIn(CUES[key], design, key)
        details = CONTRACT.split("Show **Details**", 1)[1].split("\n\n", 1)[0]
        for name in ["codes as decimal strings", "rule hashes", "proofs", "overturn conditions"]:
            self.assertIn(name, details)
        for text in CUES.values():
            self.assertNotRegex(text, r"(?:sha256:|[0-9a-f]{64}|overturn conditions|rule hashes)")

    def test_record_and_recall_vectors_preserve_warning_order_and_suppression(self):
        rows = json.loads(CONTRACT.split("```json", 1)[1].split("```", 1)[0])
        self.assertEqual({r["view"] for r in rows},
                         {"record", "match", "similar", "brief", "empty", "refused"})
        self.assertEqual({r["grade"] for r in rows if "grade" in r}, set(names("Grade")))
        for row in rows:
            with self.subTest(row=row):
                self.assertEqual(fields(row), row["show"])
                for key in row["show"]:
                    if key not in ("quote", "client", "date"):
                        self.assertIn(key, CUES)

    def test_no_grade_bypasses_suppression_or_the_taint_warning(self):
        for grade in names("Grade"):
            row = dict(view="record", grade=grade, warning="tainted", access=True, verified=True)
            self.assertEqual(fields(row)[0], "Warning.tainted")
            for reason in ("erased", "withdrawn"):
                self.assertEqual(fields(dict(row, skip=reason)), ["Skip." + reason])
            for view in ("similar", "brief"):
                self.assertNotIn("quote", fields(dict(row, view=view)))
            self.assertEqual(fields(dict(row, verified=False)), ["Source.unavailable"])
            self.assertEqual(fields(dict(row, access=False)), ["Source.unavailable"])
