"""The profile's reference and generator (docs/contracts/profile.md)."""

import json
import unittest

import make_profile_vectors as gen
from ref import ROOT, canon, profile

CONTRACT = ROOT / "docs" / "contracts" / "profile.md"
BUILT = {}


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def t(text):
    return profile.parse_at(text)


class TimeTest(unittest.TestCase):
    def test_parse_reads_cer_forms(self):
        self.assertEqual(t("1970-01-01T00:00:00Z"), (0, 0))
        self.assertEqual(t("1970-01-01T00:00:00.5Z"), (0, 500_000_000))
        self.assertEqual(t("1969-12-31T23:59:59.000000001Z"), (-1, 1))

    def test_parse_refuses_what_cer_refuses(self):
        for text in ("2026-02-29T00:00:00Z", "2026-13-01T00:00:00Z", "2026-12-07T24:00:00Z",
                     "2026-12-07T09:15:00.1234567890Z", "2026-12-07 09:15:00Z", "2026-12-07T09:15:60Z"):
            with self.subTest(text=text), self.assertRaises(ValueError):
                profile.parse_at(text)

    def test_civil_round_trip_at_the_edges(self):
        for days in (-719_528, -1, 0, 1, 20_794, 2_932_896):
            self.assertEqual(profile.days_from_civil(*profile.civil_from_days(days)), days)

    def test_rounding_carries(self):
        self.assertEqual(profile.ceil_millis((0, 999_999_001)), (1, 0))
        self.assertEqual(profile.ceil_millis((5, 2_000_000)), (5, 2_000_000))
        self.assertEqual(profile.truncate_millis((0, 1_999_999_999)), (1, 999_000_000))
        self.assertEqual(profile.format_millis((0, 1_000_000_000)), "1970-01-01T00:00:01.000Z")

    def test_deterministic_at_takes_the_latest(self):
        read = t("2026-12-07T09:15:00.123456Z")
        self.assertEqual(profile.deterministic_at(read), "2026-12-07T09:15:00.123Z")
        self.assertEqual(profile.deterministic_at(read, [t("2026-12-07T09:15:00.1234Z")]),
                         "2026-12-07T09:15:00.124Z")
        self.assertEqual(profile.deterministic_at(read, [t("2026-12-07T09:15:00.1Z")]), "2026-12-07T09:15:00.123Z")

    def test_period_and_day_floor(self):
        for secs, period, day in ((0, 0, 0), (345_599, 0, 3), (345_600, 1, 4), (-1, -1, -1),
                                  (-345_600, -1, -4), (-345_601, -2, -5), (86_400, 0, 1)):
            with self.subTest(secs=secs):
                self.assertEqual((profile.period_of((secs, 0)), profile.day_of((secs, 0))), (period, day))


class CheckTest(unittest.TestCase):
    def setUp(self):
        self.obj = profile.to_object(gen.TURN, gen.TABLE)

    def test_pointer_escapes(self):
        self.assertEqual(profile.pointer("ext", "pneuma/0", "a~b", 3), "/ext/pneuma~10/a~0b/3")

    def test_a_valid_object_has_no_problems(self):
        for kind, rec in gen.EXAMPLES.items():
            with self.subTest(kind=kind):
                self.assertEqual(profile.check(profile.to_object(rec, gen.TABLE), gen.TABLE), [])

    def test_type_codes(self):
        out = []
        profile.check_value(True, "decimal", "/a", out)
        profile.check_value(10, "decimal", "/b", out)
        profile.check_value(None, "decimal", "/c", out)
        profile.check_value("", "decimal", "/d", out)
        profile.check_value("010", "decimal", "/e", out)
        profile.check_value(str(2 ** 53), "decimal", "/f", out)
        profile.check_value(str(2 ** 53 - 1), "decimal", "/g", out)
        self.assertEqual(out, [("json-boolean", "/a"), ("json-number", "/b"), ("wrong-type", "/c"),
                               ("empty-value", "/d"), ("bad-decimal", "/e"), ("bad-decimal", "/f")])

    def test_fraction_in_lowest_terms(self):
        self.assertTrue(profile.FORMS["fraction"]("0/1"))
        self.assertTrue(profile.FORMS["fraction"]("3/4"))
        for bad in ("0/2", "2/4", "1/0", "01/2", "1/-2", "1"):
            with self.subTest(bad=bad):
                self.assertFalse(profile.FORMS["fraction"](bad))

    def test_long_digit_runs_are_refused_before_they_are_read(self):
        # Python reads at most 4300 digits, so the length bound comes first.
        out = []
        profile.check_value("1" * 5000, "decimal", "/x", out)
        self.assertEqual(out, [("bad-decimal", "/x")])
        for text in ("1/" + "1" * 5000, "1" * 5000 + "/7", "1/" + "1" * 17):
            with self.subTest(digits=len(text)):
                self.assertFalse(profile.FORMS["fraction"](text))

    def test_a_set_orders_its_items_by_their_canonical_bytes(self):
        set_of = {"list": "decimal", "set": True, "min": 0, "max": 9}

        def order(items):
            out = []
            profile.check_value(items, set_of, "/x", out)
            return ("list-order", "/x") in out

        # 100 and 100.0 are one number in canonical bytes: a repeat.
        self.assertTrue(order([100, 100.0]))
        # Members sort by UTF-16 code units, so U+10000 comes before U+FFFF.
        a = {"\uffff": "a", "\U00010000": "b"}
        b = {"\uffff": "b", "\U00010000": "a"}
        self.assertFalse(order([b, a]))
        self.assertTrue(order([a, b]))
        self.assertEqual(profile._order_key(a), '{"\U00010000":"b","\uffff":"a"}'.encode())
        self.assertEqual(profile._order_key({"a": '\n\x01"\\\x7f'}), b'{"a":"\\n\\u0001\\"\\\\\x7f"}')
        for x, text in ((100.0, "100"), (9e15, "9000000000000000"), (123.456, "123.456"), (1e-6, "0.000001"),
                        (1e-7, "1e-7"), (1.5e300, "1.5e+300"), (-0.0, "0"), (-2.5, "-2.5")):
            with self.subTest(x=x):
                self.assertEqual(profile._es_number(x), text)

    def test_sealed_any_writes_numbers_as_cer_does(self):
        # The same id and text as sealed() wherever that can write the object.
        self.assertEqual(profile.sealed_any(self.obj), profile.sealed(self.obj))
        self.obj["ext"][profile.PROFILE]["labels"] = [100, 1e2]
        rid, text = profile.sealed_any(self.obj)
        self.assertIn('"labels":[100,100]', text)
        self.obj["ext"][profile.PROFILE]["labels"] = [100, 100]
        self.assertEqual(profile.sealed(self.obj), (rid, text))

    def test_problems_sort_by_rule_then_pointer(self):
        self.obj["op"] = "create"
        self.obj["ext"][profile.PROFILE]["client"] = ""
        self.obj["ext"][profile.PROFILE]["turn"] = ""
        self.assertEqual(profile.check(self.obj, gen.TABLE),
                         [("not-assert", "/op"), ("empty-value", "/ext/pneuma~10/client"),
                          ("empty-value", "/ext/pneuma~10/turn")])

    def test_without_drops_only_its_rule(self):
        self.obj["op"] = "create"
        self.obj["at"] = "2026-12-07T09:15:02Z"
        self.assertEqual(profile.check(self.obj, gen.TABLE, without="at-form"), [("not-assert", "/op")])
        with self.assertRaises(profile.ProfileError):
            profile.check(self.obj, gen.TABLE, without="no-such-rule")

    def test_without_skips_the_condition_and_hands_its_value_to_no_other_rule(self):
        # A turn's prev out of order breaks prev-not-allowed and list-order
        # alike, and leaving either out leaves the other.
        self.obj["prev"] = sorted([gen.h("a"), gen.h("b")], reverse=True)
        self.assertEqual(profile.check(self.obj, gen.TABLE),
                         [("prev-not-allowed", "/prev"), ("list-order", "/prev")])
        self.assertEqual(profile.check(self.obj, gen.TABLE, without="prev-not-allowed"), [("list-order", "/prev")])
        self.assertEqual(profile.check(self.obj, gen.TABLE, without="list-order"), [("prev-not-allowed", "/prev")])
        # "" is empty-value's alone, for an enum, a form and a decimal.
        for t in ({"enum": ["a"]}, "key", "decimal"):
            with self.subTest(t=t):
                out = []
                profile.check_value("", t, "/x", out, without="empty-value")
                self.assertEqual(out, [])
        # A decimal's form is bad-decimal's alone.
        out = []
        profile.check_value("07", "decimal", "/x", out, without="bad-decimal")
        self.assertEqual(out, [])

    def test_unknown_kind_stops_early(self):
        self.obj["schema"]["ref"] = "pneuma/turn@2"
        self.obj["actor"] = dict(gen.AGT)
        self.assertEqual(profile.check(self.obj, gen.TABLE), [("unknown-kind", "/schema/ref")])

    def test_the_object_does_not_share_the_record(self):
        self.obj["ext"][profile.PROFILE]["client"] = "other"
        self.assertEqual(gen.TURN["data"]["client"], "claude-code")


class IdemTest(unittest.TestCase):
    def test_layout(self):
        message = profile.idem_message(profile.prompt_fields("cursor", b"s", b"p"))
        self.assertEqual(message, b"pneuma-idem/1\x00" + b"\x00\x00\x00\x06prompt" + b"\x00\x00\x00\x06cursor"
                         + b"\x00\x00\x00\x01s" + b"\x00\x00\x00\x01p")

    def test_refusals(self):
        with self.assertRaises(profile.IdemError) as err:
            profile.idem_key(b"k" * 31, b"m")
        self.assertEqual(err.exception.code, "short-key")
        with self.assertRaises(profile.IdemError) as err:
            profile.turn_fields("other", b"s", b"t", "paste", ("witness", b"w" * 33))
        self.assertEqual(err.exception.code, "bad-witness-hash")
        self.assertEqual(len(profile.idem_key(b"k" * 32, b"m")), 64)


class SchemaTest(unittest.TestCase):
    def test_one_file_per_kind_in_layout(self):
        for kind in profile.KINDS:
            data = (profile.SCHEMAS / f"{kind}@1.json").read_bytes()
            with self.subTest(kind=kind):
                self.assertEqual(canon.layout(json.loads(data)), data.decode())
                self.assertEqual(gen.TABLE[kind].hash, canon.sha256_hex(data))

    def test_a_schema_in_another_layout_is_refused(self):
        data = (profile.SCHEMAS / "turn@1.json").read_bytes()
        with self.assertRaises(profile.ProfileError):
            profile.load_schema("turn", data.replace(b"\n", b"\r\n"))
        with self.assertRaises(profile.ProfileError):
            profile.load_schema("note", data)


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual(sorted(files), ["at.json", "bad.json", "idem.json", "lanes.json", "objects.json",
                                         "periods.json"])
        self.assertEqual(sum(len(f["cases"]) for f in files.values()), 194)

    def test_contract_tables_match(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(gen.contract_problems(markdown, build()), [])

    def test_contract_table_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        moved = markdown.replace("| 1 | `not-assert` |", "| 1 | `not-asserted` |")
        self.assertTrue(gen.contract_problems(moved, build()))
        other = markdown.replace("| `turn` | `self` | `human`, `service` |", "| `turn` | `self` | `service` |")
        self.assertTrue(gen.contract_problems(other, build()))

    def test_fields_subjects_and_actors_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        files = build()
        plants = {
            "an enum value dropped": ("`act` (`attach`, `copy`, `restore`, `reuse`, `taint-cleared`, `withdraw`)", "`act` (`attach`, `copy`, `restore`, `reuse`, `taint-cleared`)"),
            "a field the schema lacks": ("`with` (a set of records) |", "`with` (a set of records), `colour` |"),
            "a field left out": ("`also` (a set of addresses) |", "|"),
            "a list read as one value": ("`prompt` (at most one record), `previous`", "`prompt` (a record), `previous`"),
            "a set's bounds": ("(a set of one to five of", "(a set of two or more of"),
            "an object's fields": ("`counts` (`adaptation`, `constraint`, `intact`, `linked`, each a decimal)",
                                   "`counts` (`adaptation`, `intact`, `constraint`, each a decimal)"),
            "a string type": ("`kept` (at most one keyed hash)", "`kept` (at most one record)"),
            "values on top of the last": ("`grade` (those and `disputed`)", "`grade` (those and `doubted`)"),
            "a set's note left out": ("`with` (a set of records) |", "`with` |"),
            "an at-most-one list's note left out": ("`previous` (at most one record)", "`previous`"),
            "an enum's note left out": ("`origin` (`automated`, `person`)", "`origin`"),
            "another enum's note left out": ("`act` (`attach`, `copy`, `restore`, `reuse`, `taint-cleared`, `withdraw`)", "`act`"),
            "a set read as one value": ("`labels` is a set of", "`labels` is one of"),
            "one value read as a set": ("`client` is one of `claude-code`, `codex-cli`, `cursor`, `desktop` and",
                                        "`client` is a set of `claude-code`, `codex-cli`, `cursor`, `desktop` and"),
            "a set's sentence left out": ("`flags` is a set of `late`", "`flags` holds `late`"),
            "an object's fields in a sentence": ("`screen` is `{version, redacted, leftovers}`",
                                                 "`screen` is `{version, leftovers}`"),
            "no table where the schema has one": ("| `note`, `decision` | `client`, `scope`, `screen` | none |",
                                                  "| `note`, `decision` | `client`, `scope`, `screen` | empty |"),
            "a kind left out": ("| `contradiction` | empty | `note` (a record) |\n", ""),
            "the clients": ("`cursor`, `desktop` and `other`. `scope`", "`cursor` and `other`. `scope`"),
            "a screen class": ("(`bearer`, `jwt`, `private-key`", "(`bearer`, `jwt`, `private-keys`"),
            "a stamp field": ("- `model`: the similarity", "- `models`: the similarity"),
            "a subject key's length": ("| `self` | 32 lowercase hex, random |", "| `self` | 40 lowercase hex, random |"),
            "a subject type left out": ("| `set` | a rule-set id, `pneuma-rules-<name>/<n>` | a rule-set record |\n", ""),
            "the service": ("exactly `service:pneuma-ingester`", "exactly `service:pneuma-other`"),
            "a human id's length": ("- `human`: `human:<32 hex>`", "- `human`: `human:<31 hex>`"),
            "an agent's sponsor": ("with `on_behalf_of` `human:<32 hex>` always", "with `on_behalf_of` always"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.contract_problems(markdown.replace(old, new), files))

    def test_every_two_rules_that_can_meet_do(self):
        # Without the turn that breaks nearly every rule at once, some pair
        # of rules meets in no case, and the generator says which.
        specs = gen.bad_specs
        try:
            gen.bad_specs = lambda: [s for s in specs() if s[0] != "B26-turn-all"]
            with self.assertRaisesRegex(gen.Failed, "no case breaks both"):
                gen.build_bad()
        finally:
            gen.bad_specs = specs
        self.assertTrue(gen.apart("unknown-kind", "subject-type"))
        self.assertFalse(gen.apart("unknown-kind", "ext-keys"))
        self.assertTrue(gen.apart("rules-mismatch", "list-size"))
        self.assertFalse(gen.apart("subject-type", "subject-key"))

    def test_four_negative_cases(self):
        bad = {c["name"]: [p["error"] for p in c["expect"]["problems"]] for c in build()["bad.json"]["cases"]}
        self.assertEqual(bad["B17-boolean-count"], ["json-boolean"])
        self.assertEqual(bad["B16-number-seq"], ["json-number"])
        self.assertEqual(bad["B18-wrong-type"], ["wrong-type"])
        self.assertEqual(bad["B19-empty-value"], ["empty-value"])


if __name__ == "__main__":
    unittest.main()
