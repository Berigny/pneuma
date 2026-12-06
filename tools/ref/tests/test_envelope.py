"""The envelope checker accepts good envelopes and refuses bad ones, each
with its own code."""

import copy
import json
import unittest

from ref import canon, envelope


def good():
    return {
        "about": "docs/contracts/demo.md section 2",
        "contract": "demo",
        "version": "1",
        "cases": [
            {
                "name": "X1",
                "input": {
                    "code": "10",
                    "seq": "7",
                    "record_id": "sha256:00",
                    "codes": {"place": ["18340530"]},
                    "prime": 31,
                    "level": 3,
                    "ok": True,
                    "none": None,
                    "text": {"utf8_hex": "e28692", "note": "an arrow"},
                    "lines": {"utf8_hex": "610d0a62"},
                    "quoted": 'a "b" \\ c',
                },
                "expect": {"count": "2", "levels": [0, 1, 2, 3]},
            },
            {"name": "X1-shuffled", "input": {}, "expect": True},
            {"name": "X2", "input": {"periods": ["0", "1"]}, "error": "not-captured"},
        ],
    }


def codes(problems):
    return sorted({p.code for p in problems})


class Good(unittest.TestCase):
    def test_a_good_envelope_has_no_problems(self):
        self.assertEqual(envelope.problems(good(), "demo", errors={"not-captured"}), [])

    def test_a_good_file_has_no_problems(self):
        text = canon.dumps(good())
        self.assertEqual(envelope.check_text(text.encode("utf-8"), "demo"), [])
        self.assertEqual(envelope.check_text(text), [])

    def test_the_contract_need_not_be_given(self):
        self.assertEqual(envelope.problems(good()), [])

    def test_about_may_be_the_path_alone(self):
        value = good()
        value["about"] = "docs/contracts/demo.md"
        self.assertEqual(envelope.problems(value, "demo"), [])

    def test_a_carrier_may_hold_printable_ascii_and_an_empty_text(self):
        value = good()
        value["cases"][0]["input"]["more"] = [{"utf8_hex": "6162"}, {"utf8_hex": ""}]
        self.assertEqual(envelope.problems(value), [])

    def test_member_names_that_only_end_like_a_decimal_member_are_free(self):
        value = good()
        value["cases"][0]["input"].update({"valid": 1, "account": 2, "seqx": 3, "kind": 4})
        self.assertEqual(envelope.problems(value), [])

    def test_coordinates_and_generations_are_decimal_members(self):
        for name in ("coordinate", "coordinates", "start_coordinate", "generation", "key-generation", "generations"):
            value = good()
            value["cases"][0]["input"][name] = 7
            self.assertEqual(codes(envelope.problems(value)), ["decimal-not-string"], name)
            value["cases"][0]["input"][name] = "7"
            self.assertEqual(envelope.problems(value), [], name)
        self.assertEqual(envelope.DECIMAL_MEMBERS, ("code", "coordinate", "seq", "period", "count", "generation", "id"))

    def test_a_contract_may_add_decimal_members(self):
        value = good()
        value["cases"][0]["input"]["day"] = 3
        self.assertEqual(envelope.problems(value), [])
        self.assertEqual(codes(envelope.problems(value, decimal_members=("day",))), ["decimal-not-string"])


def mutated(change):
    value = good()
    change(value)
    return value


def case(value, i=0):
    return value["cases"][i]


# Each bad envelope, and the one code it must give.
BAD = {
    "both expect and error": (
        lambda v: case(v).update(error="not-captured"), "expect-and-error"),
    "neither expect nor error": (
        lambda v: case(v).pop("expect"), "no-expect-or-error"),
    "duplicate names": (
        lambda v: case(v, 1).update(name="X1"), "duplicate-name"),
    "a JSON number for a code": (
        lambda v: case(v)["input"].update(code=10), "decimal-not-string"),
    "a JSON number for a seq": (
        lambda v: case(v)["input"].update(seq=7), "decimal-not-string"),
    "a JSON number for a count in expect": (
        lambda v: case(v)["expect"].update(count=2), "decimal-not-string"),
    "a JSON number for a record id": (
        lambda v: case(v)["input"].update(record_id=5), "decimal-not-string"),
    "a JSON number inside codes": (
        lambda v: case(v)["input"]["codes"]["place"].append(18340530), "decimal-not-string"),
    "a JSON number in a list of periods": (
        lambda v: case(v, 2)["input"]["periods"].append(2), "decimal-not-string"),
    "a boolean for a count": (
        lambda v: case(v)["expect"].update(count=True), "decimal-not-string"),
    "a float for a code": (
        lambda v: case(v)["input"].update(code=10.0), "decimal-not-string"),
    "a hyphenated decimal member": (
        lambda v: case(v)["input"].update({"read-seq": 4}), "decimal-not-string"),
    "non-ASCII text outside utf8_hex": (
        lambda v: case(v)["input"].update(word="caf\u00e9"), "not-ascii"),
    "non-ASCII text in a name": (
        lambda v: case(v, 1).update(name="X1-caf\u00e9"), ("bad-name", "not-ascii")),
    "non-ASCII text in a member name": (
        lambda v: case(v)["input"].update({"\u00e9": "a"}), "not-ascii"),
    "a control character": (
        lambda v: case(v)["input"].update(word="a\tb"), "not-ascii"),
    "a float": (
        lambda v: case(v)["input"].update(prime=31.0), "float"),
    "an integer beyond 2^53 - 1": (
        lambda v: case(v)["input"].update(prime=2 ** 53), "unsafe-integer"),
    "uppercase hex": (
        lambda v: case(v)["input"].update(text={"utf8_hex": "E28692"}), "bad-utf8-hex"),
    "hex of odd length": (
        lambda v: case(v)["input"].update(text={"utf8_hex": "e2869"}), "bad-utf8-hex"),
    "hex that is not UTF-8": (
        lambda v: case(v)["input"].update(text={"utf8_hex": "ff"}), "bad-utf8-hex"),
    "a carrier with another member": (
        lambda v: case(v)["input"]["text"].update(extra="x"), "bad-utf8-hex"),
    "a carrier whose note is not text": (
        lambda v: case(v)["input"]["text"].update(note=1), "bad-utf8-hex"),
    "a carrier whose hex is not text": (
        lambda v: case(v)["input"].update(text={"utf8_hex": 1}), "bad-utf8-hex"),
    "a missing version": (
        lambda v: v.pop("version"), "missing-member"),
    "a case with no input": (
        lambda v: case(v).pop("input"), "missing-member"),
    "a case with no name": (
        lambda v: case(v, 1).pop("name"), "missing-member"),
    "an unknown top-level member": (
        lambda v: v.update(notes="x"), "unknown-member"),
    "an unknown case member": (
        lambda v: case(v).update(why="x"), "unknown-member"),
    "a contract name that is not kebab-case": (
        lambda v: v.update(contract="Demo"), "bad-contract"),
    "a version that is a JSON number": (
        lambda v: v.update(version=1), "bad-version"),
    "a version with a leading zero": (
        lambda v: v.update(version="01"), "bad-version"),
    "about naming no contract file": (
        lambda v: v.update(about="grades section 3"), "bad-about"),
    "about that is not text": (
        lambda v: v.update(about=3), "bad-about"),
    "no cases": (
        lambda v: v.update(cases=[]), "no-cases"),
    "cases that are not a list": (
        lambda v: v.update(cases={}), "no-cases"),
    "a case that is not an object": (
        lambda v: v["cases"].append("X3"), "not-an-object"),
    "a name with a space": (
        lambda v: case(v, 1).update(name="X1 shuffled"), "bad-name"),
    "a name that is a number": (
        lambda v: case(v, 1).update(name=3), "bad-name"),
    "an empty name": (
        lambda v: case(v, 1).update(name=""), "bad-name"),
    "a name longer than 128": (
        lambda v: case(v, 1).update(name="X" * 129), "bad-name"),
    "an input that is a list": (
        lambda v: case(v, 1).update(input=[]), "input-not-object"),
    "an error that is not kebab-case": (
        lambda v: case(v, 2).update(error="NotCaptured"), "bad-error-code"),
    "an error that is not text": (
        lambda v: case(v, 2).update(error=3), "bad-error-code"),
    "a value JSON cannot hold": (
        lambda v: case(v)["input"].update(pair=(1, 2)), "not-json"),
}


class Boundaries(unittest.TestCase):
    def test_integers_up_to_the_safe_limit_pass_and_one_beyond_fails(self):
        for n in (canon.SAFE_INT, -canon.SAFE_INT):
            value = good()
            value["cases"][0]["input"]["prime"] = n
            self.assertEqual(envelope.problems(value), [], n)
        for n in (canon.SAFE_INT + 1, -canon.SAFE_INT - 1):
            value = good()
            value["cases"][0]["input"]["prime"] = n
            self.assertEqual(codes(envelope.problems(value)), ["unsafe-integer"], n)
            with self.assertRaises(canon.CanonError):
                canon.dumps({"a": n})
        self.assertEqual(canon.SAFE_INT, 2 ** 53 - 1)

    def test_an_about_must_name_the_contract_s_file_exactly(self):
        for about, contract in (
            ("docs/contracts/demo.mdx", "demo"),
            ("docs/contracts/demo.md.bak", "demo"),
            ("docs/contracts/demo.mdx section 2", None),
            ("docs/contracts/demos.md", "demo"),
        ):
            value = good()
            value["about"] = about
            if contract is None:
                value["contract"] = "Bad Name"
            self.assertIn("bad-about", codes(envelope.problems(value, contract)), about)
        value = good()
        value["about"] = "docs/contracts/demo.md"
        self.assertEqual(envelope.problems(value, "demo"), [])

    def test_a_name_starts_with_a_letter_or_digit_and_has_at_most_128_characters(self):
        for name in (".X1", "_X1", "-X1", "X1 a", "X" * 129):
            value = good()
            value["cases"][0]["name"] = name
            self.assertEqual(codes(envelope.problems(value)), ["bad-name"], name)
        for name in ("1", "x", "X" * 128, "X1_a.b-c"):
            value = good()
            value["cases"][0]["name"] = name
            self.assertEqual(envelope.problems(value), [], name)

    def test_kebab_names_have_no_empty_part(self):
        for bad in ("demo-", "de--mo", "-demo", "Demo", "1demo"):
            value = good()
            value["contract"] = bad
            self.assertIn("bad-contract", codes(envelope.problems(value)), bad)
            value = good()
            value["cases"][2]["error"] = bad
            self.assertEqual(codes(envelope.problems(value)), ["bad-error-code"], bad)
        value = good()
        value["contract"] = "de-mo2"
        value["about"] = "docs/contracts/de-mo2.md"
        self.assertEqual(envelope.problems(value), [])


class Bad(unittest.TestCase):
    def test_each_bad_envelope_gives_its_code_and_only_that_code(self):
        for what, (change, code) in BAD.items():
            want = sorted(code) if isinstance(code, tuple) else [code]
            with self.subTest(what):
                self.assertEqual(codes(envelope.problems(mutated(change), "demo")), want)

    def test_a_case_with_both_expect_and_error_names_the_case(self):
        found = envelope.problems(mutated(BAD["both expect and error"][0]))
        self.assertEqual(found, [envelope.Problem("$.cases[0]", "expect-and-error")])

    def test_a_number_for_a_code_names_the_member(self):
        found = envelope.problems(mutated(BAD["a JSON number for a code"][0]))
        self.assertEqual(found, [envelope.Problem("$.cases[0].input.code", "decimal-not-string")])

    def test_every_problem_is_reported_not_only_the_first(self):
        value = good()
        case(value).update(error="x")
        case(value, 1).update(name="X1")
        case(value)["input"].update(code=10, word="caf\u00e9")
        self.assertEqual(
            codes(envelope.problems(value)),
            ["decimal-not-string", "duplicate-name", "expect-and-error", "not-ascii"],
        )

    def test_the_wrong_contract_and_an_unknown_error_need_the_callers_knowledge(self):
        self.assertEqual(envelope.problems(good(), "grades"), [
            envelope.Problem("$.contract", "wrong-contract"),
            envelope.Problem("$.about", "bad-about"),
        ])
        found = envelope.problems(good(), "demo", errors={"tainted"})
        self.assertEqual(found, [envelope.Problem("$.cases[2].error", "unknown-error-code")])

    def test_a_file_that_is_not_an_object(self):
        self.assertEqual(codes(envelope.problems([good()])), ["not-an-object"])

    def test_files_that_do_not_parse_or_are_not_laid_out_by_canon(self):
        text = canon.dumps(good())
        self.assertEqual(codes(envelope.check_text(b"\xff" + text.encode("utf-8"))), ["not-utf8"])
        self.assertEqual(codes(envelope.check_text(text[:-3])), ["not-json"])
        self.assertEqual(codes(envelope.check_text(text.replace('"1"', "NaN", 1))), ["not-json"])
        compact = json.dumps(good(), separators=(",", ":"))
        self.assertEqual(codes(envelope.check_text(compact)), ["not-in-layout"])
        doubled = text.replace('"version": "1",', '"version": "1",\n  "version": "1",')
        self.assertEqual(codes(envelope.check_text(doubled)), ["duplicate-member", "not-in-layout"])

    def test_every_code_has_a_failing_fixture(self):
        given = set()
        for _, code in BAD.values():
            given |= set(code) if isinstance(code, tuple) else {code}
        given |= {"wrong-contract", "unknown-error-code", "not-utf8", "not-in-layout", "duplicate-member"}
        self.assertEqual(given, set(envelope.ALL))

    def test_the_good_envelope_is_not_changed_by_the_fixtures(self):
        before = copy.deepcopy(good())
        for change, _ in BAD.values():
            mutated(change)
        self.assertEqual(good(), before)


if __name__ == "__main__":
    unittest.main()
