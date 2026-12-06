"""canon, lifted from the codes-and-walks spike, against the spike itself."""

import json
import unittest

import make_codes_walks_vectors as spike
from ref import canon

# The spike's files that its strict counterpart refuses: they predate the
# envelope's rules and stay as the spike wrote them.
PREDATE_THE_RULES = {
    "claims.json": "$.claims[0].claim",            # non-ASCII prose
    "round-trip.json": "$.export_file",            # a multi-line string
    "shared-depth.json": "$.validity[14].path[0]",  # a float, on purpose
    "walks.json": "$.cases[4].design_row",         # non-ASCII prose
}


def spike_files():
    files = {}
    for rel in sorted(spike.owned(spike.OUT)):
        files[rel] = (spike.OUT / rel).read_text(encoding="utf-8")
    return files


class SpikeFiles(unittest.TestCase):
    def setUp(self):
        self.files = spike_files()

    def test_every_spike_file_is_read(self):
        self.assertEqual(len(self.files), 11)

    def test_layout_is_byte_equal_to_the_spike_writer_on_every_spike_file(self):
        for rel, text in self.files.items():
            value = json.loads(text)
            with self.subTest(rel):
                self.assertEqual(canon.layout(value), text)
                self.assertEqual(canon.layout(value), spike.dump(value))

    def test_dumps_writes_every_spike_file_that_keeps_the_rules(self):
        for rel, text in self.files.items():
            value = json.loads(text)
            with self.subTest(rel):
                if rel in PREDATE_THE_RULES:
                    with self.assertRaises(canon.CanonError) as caught:
                        canon.dumps(value)
                    self.assertEqual(caught.exception.where, PREDATE_THE_RULES[rel])
                else:
                    self.assertEqual(canon.dumps(value), text)

    def test_canonical_bytes_equal_the_spike_canonical_form_or_both_refuse(self):
        accepted = 0
        for rel, text in self.files.items():
            value = json.loads(text)
            with self.subTest(rel):
                try:
                    want = spike.canonical(value)
                except AssertionError:
                    with self.assertRaises(canon.CanonError):
                        canon.canonical(value)
                    continue
                self.assertEqual(canon.canonical(value), want)
                accepted += 1
        self.assertEqual(accepted, 7)

    def test_digests_of_the_dictionary_files_are_their_ids_in_lattice_json(self):
        listed = json.loads(self.files["lattice.json"])["dictionaries"]
        with_files = [d for d in listed if d["file"] is not None]
        self.assertEqual(len(with_files), 3)
        for entry in with_files:
            value = json.loads(self.files[entry["file"]])
            self.assertEqual(canon.digest(value), entry["id"])
            self.assertEqual(canon.digest(value), spike.dictionary_id(value))


class Writer(unittest.TestCase):
    def test_canonical_sorts_members_and_has_no_whitespace(self):
        value = {"b": [1, True, None], "a": {"d": "x y", "c": -3}}
        self.assertEqual(canon.canonical(value), b'{"a":{"c":-3,"d":"x y"},"b":[1,true,null]}')

    def test_digest_is_sha256_of_the_canonical_bytes(self):
        self.assertEqual(
            canon.digest({}),
            "sha256:44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
        )

    def test_layout_keeps_member_order_and_ends_in_a_newline(self):
        self.assertEqual(canon.layout({"b": 1, "a": [2]}), '{\n  "b": 1,\n  "a": [\n    2\n  ]\n}\n')

    def test_the_writer_refuses_what_a_vector_file_may_not_hold(self):
        refused = {
            "non-ASCII": {"a": "caf\u00e9"},
            "a control character": {"a": "two\nlines"},
            "a non-ASCII member name": {"\u00e9": 1},
            "a float": {"a": 1.5},
            "a whole float": {"a": 1.0},
            "beyond 2^53 - 1": {"a": 2 ** 53},
            "below -(2^53 - 1)": {"a": -(2 ** 53)},
            "a tuple": {"a": (1, 2)},
            "a non-string member name": {1: "a"},
        }
        for what, value in refused.items():
            with self.subTest(what):
                with self.assertRaises(canon.CanonError):
                    canon.dumps(value)
                with self.assertRaises(canon.CanonError):
                    canon.canonical(value)

    def test_the_writer_takes_both_ends_of_its_range(self):
        value = {"a": [2 ** 53 - 1, -(2 ** 53 - 1), " ~", True, False, None]}
        self.assertEqual(json.loads(canon.dumps(value)), value)
        self.assertEqual(json.loads(canon.canonical(value)), value)

    def test_quotes_and_backslashes_are_written_but_not_made_canonical(self):
        value = {"a": 'say "x" \\ y'}
        self.assertEqual(json.loads(canon.dumps(value)), value)
        with self.assertRaises(canon.CanonError):
            canon.canonical(value)

    def test_loads_reports_duplicate_members_and_refuses_nan(self):
        value, dups = canon.loads('{"a": 1, "b": {"c": 1, "c": 2}, "a": 3}')
        self.assertEqual(sorted(dups), ["a", "c"])
        self.assertEqual(value, {"a": 3, "b": {"c": 2}})
        for text in ("NaN", '{"a": Infinity}', '[-Infinity]'):
            with self.subTest(text):
                with self.assertRaises(ValueError):
                    canon.loads(text)


if __name__ == "__main__":
    unittest.main()
