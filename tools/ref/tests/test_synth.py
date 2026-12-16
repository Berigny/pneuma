"""The scenario reference and generator (docs/contracts/synth.md).

The edge cases here are the ones crates/pneuma-synth/tests/vectors.rs
runs, so the two implementations refuse the same forms with the same codes.
"""

import json
import unittest

import make_synth_vectors as gen
from ref import ROOT, synth
from ref.synth import ScenarioError

BUILT = {}


def build():
    if not BUILT:
        BUILT.update(gen.build())
        BUILT["spine"] = gen.BUILT["spine"]
    return BUILT


def minimal():
    return json.loads(json.dumps(build()["forms.json"]["cases"][0]["input"]["scenario"]))


def code(f, *args):
    try:
        f(*args)
    except ScenarioError as err:
        return err.code
    return None


class Words(unittest.TestCase):
    def test_xorshift_star(self):
        w = synth.Words(1)
        # Vigna's xorshift64* from state 1, computed by hand once.
        x = 1
        x ^= x >> 12
        x ^= (x << 25) & synth.MASK
        x ^= x >> 27
        self.assertEqual(w.next(), (x * synth.MULTIPLIER) & synth.MASK)

    def test_table(self):
        self.assertEqual(len(synth.SYLLABLES), 32)
        self.assertEqual(synth.SYLLABLES[:5], ("ga", "gi", "go", "gu", "ka"))
        self.assertEqual(synth.SYLLABLES[-1], "zu")
        self.assertFalse(set(synth.CONSONANTS) & set("0123456789abcdef"))

    def test_word_lengths(self):
        w = synth.Words(99)
        lengths = {len(w.word()) for _ in range(200)}
        self.assertEqual(lengths, {4, 6, 8})

    def test_seeds(self):
        self.assertEqual(code(synth.words, 0, 1), "bad-decimal")
        self.assertEqual(code(synth.words, 1 << 64, 1), "bad-decimal")
        self.assertIsNone(code(synth.words, (1 << 64) - 1, 1))
        self.assertEqual(synth.words(7, 0), "")


class Texts(unittest.TestCase):
    def test_refused(self):
        for spec in ["tab\there", "café", "\u007f", {"utf8_hex": "ff"}, {"utf8_hex": "4"},
                     {"utf8_hex": "4A"}, {"utf8_hex": 41}, {"utf8_hex": "41", "note": 1},
                     {"utf8_hex": "41", "other": "x"}, {"words": {"seed": "1", "count": "1"}, "utf8_hex": "41"},
                     {"words": {"seed": "1", "count": "1", "more": "1"}}, {"words": "1"},
                     {"words": {"seed": "1", "other": "1"}}, ["a", ["b"]], None,
                     True]:
            self.assertEqual(code(synth.text, spec), "bad-text", spec)
        for spec in [{"words": {"seed": "0", "count": "1"}}, {"words": {"seed": "1", "count": "65536"}},
                     {"words": {"seed": "01", "count": "1"}}]:
            self.assertEqual(code(synth.text, spec), "bad-decimal", spec)

    def test_taken(self):
        self.assertEqual(synth.text(" ~"), b" ~")
        self.assertEqual(synth.text({"utf8_hex": "", "note": "empty"}), b"")
        self.assertGreater(len(synth.text({"words": {"seed": "1", "count": "65535"}})), 65535)

    def test_where(self):
        with self.assertRaises(ScenarioError) as err:
            synth.text(["ok", "tab\there"], "$.t")
        self.assertEqual(err.exception.where, "$.t[1]")


STEPS = [
    ({"step": "idle", "expect": {"records": []}}, None),
    ({"step": "export"}, None),
    ({"step": "expect"}, None),
    ({"step": "verify", "of": "vault"}, None),
    ({"step": "verify", "of": "export"}, None),
    ({"step": "verify", "of": "disk"}, "bad-member"),
    ({"step": "verify"}, "bad-member"),
    ({"step": "clock", "advance": "9007199254740992"}, "bad-decimal"),
    ({"step": "clock", "advance": "9007199254740991"}, None),
    ({"step": "recall", "query": {"text": "a", "place": "b1", "includes": "b0", "cites": "17",
                                  "limit": "4294967295"}}, None),
    ({"step": "recall", "query": {"text": "a", "limit": "4294967296"}}, "bad-decimal"),
    ({"step": "recall", "query": {"text": "a", "place": 1}}, "bad-member"),
    ({"step": "recall", "query": {"text": "\t"}}, "bad-text"),
    ({"step": "checkpoint"}, None),
    ({"step": "checkpoint", "size": "1"}, "bad-member"),
    ({"step": "erase", "record": "sha256:0000000000000000000000000000000000000000000000000000000000000000", "by": "human:00000000000000000000000000000000"}, None),
    ({"step": "erase", "record": "sha256:0000000000000000000000000000000000000000000000000000000000000000"}, "bad-member"),
    ({"step": "erase", "record": "sha256:000000000000000000000000000000000000000000000000000000000000000", "by": "human:00000000000000000000000000000000"}, "bad-member"),
    ({"step": "erase", "record": "sha256:000000000000000000000000000000000000000000000000000000000000000g", "by": "human:00000000000000000000000000000000"}, "bad-member"),
    ({"step": "erase", "record": "sha512:0000000000000000000000000000000000000000000000000000000000000000", "by": "human:00000000000000000000000000000000"}, "bad-member"),
    ({"step": "erase", "record": "sha256:0000000000000000000000000000000000000000000000000000000000000000", "by": "human:0000000000000000000000000000000"}, "bad-member"),
    ({"step": "paste", "session": "s", "id": "p", "text": "hi"}, None),
    ({"step": "paste", "session": "s", "id": "p"}, "bad-member"),
    ({"step": "paste", "session": 1, "id": "p", "text": "hi"}, "bad-member"),
    ({"step": "paste", "session": "s", "id": 1, "text": "hi"}, "bad-member"),
    ({"step": "paste", "session": "s", "id": "p", "text": "\t"}, "bad-text"),
    ({"step": "capture", "event": {"event": "end", "session": "s"}}, None),
    ({"step": "capture", "event": {"event": "end", "session": "s", "client": "codex"}}, None),
    ({"step": "capture", "event": {"event": "end"}}, "bad-member"),
    ({"step": "capture", "event": {"event": "end", "session": 1}}, "bad-member"),
    ({"step": "capture", "event": {"event": "prompt", "session": "s", "turn": "t", "text": "hi"}}, None),
    ({"step": "capture", "event": {"event": "stop", "session": "s", "turn": "t", "text": "hi", "event_id": "e",
                                   "labels": [], "origin": "person"}}, None),
    ({"step": "capture", "event": {"event": "display", "session": "s", "turn": "t"}}, "bad-member"),
    ({"step": "capture", "event": {"event": "prompt", "session": "s", "turn": "t", "text": "\t"}}, "bad-text"),
    ({"step": "capture", "event": {"event": "prompt", "session": "s", "turn": 2, "text": "a"}}, "bad-member"),
    ({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell",
                                   "input": {"form": "json", "text": "{}"}, "output": {"form": "text", "text": "x"}}},
     None),
    ({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell",
                                   "input": {"form": "xml", "text": "{}"}, "output": {"form": "text", "text": "x"}}},
     "bad-member"),
    ({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell",
                                   "input": {"form": "json"}, "output": {"form": "text", "text": "x"}}}, "bad-member"),
    ({"step": "capture", "event": {"event": "tool", "session": "s", "turn": "t", "kind": "shell",
                                   "input": {"form": "json", "text": "{}"}, "output": {"form": "text", "text": "\t"}}},
     "bad-text"),
]


class Form(unittest.TestCase):
    def refused(self, edit):
        s = minimal()
        edit(s)
        try:
            synth.check(s)
        except ScenarioError as err:
            return err.code, err.where
        return None

    def test_minimal(self):
        synth.check(minimal())

    def test_setup(self):
        for name in synth.SETUP:
            self.assertEqual(self.refused(lambda s: s["setup"].pop(name)), ("bad-member", "$.setup"), name)
        for name, value in [("vault_seed", "0g"), ("vault_seed", ""), ("capture_seed", "abc"),
                            ("signer_seed", "ab"), ("recovery", "07"), ("scope", "5c0b"),
                            ("scope", "5C0BE5C0BE5C0BE5C0BE5C0BE5C0BE00"), ("caller", "x"),
                            ("setting_at", "yesterday"), ("clock", "2026-12-05")]:
            self.assertEqual(self.refused(lambda s: s["setup"].__setitem__(name, value)),
                             ("bad-member", f"$.setup.{name}"), name)
        self.assertIsNone(self.refused(lambda s: s["setup"].__setitem__("person", "human:" + "0f" * 16)))
        for value in ("human:" + "0F" * 16, "human:0f", "0f" * 16, "agent:" + "0f" * 16, 7):
            self.assertEqual(self.refused(lambda s: s["setup"].__setitem__("person", value)),
                             ("bad-member", "$.setup.person"), value)
        for name in ("vault_clock", "capture_clock"):
            self.assertEqual(self.refused(lambda s: s["setup"].__setitem__(name, "x"))[1], f"$.setup.{name}")
            self.assertEqual(self.refused(lambda s: s["setup"].__setitem__(name, ["x"]))[1], f"$.setup.{name}[0]")

    def test_steps(self):
        self.assertEqual(self.refused(lambda s: s.__setitem__("steps", []))[0], "bad-step")
        self.assertEqual(self.refused(lambda s: s.__setitem__("steps", [{"no": "step"}]))[0], "bad-step")
        self.assertEqual(self.refused(lambda s: s.__setitem__("steps", [{"step": "idle", "more": "x"}])),
                         ("bad-member", "$.steps[0]"))
        for later in synth.LATER:
            self.assertEqual(self.refused(lambda s: s.__setitem__("steps", [{"step": later}]))[0], "later-step")
        for step, want in STEPS:
            got = self.refused(lambda s: s.__setitem__("steps", [step]))
            self.assertEqual(None if got is None else got[0], want, step)

    def test_plants(self):
        def plant(p):
            got = self.refused(lambda s: s.__setitem__("plants", p))
            return got
        self.assertEqual(plant({})[0], "bad-plant")
        self.assertIsNone(plant([{"plant": "blob-byte", "record": "x", "after": "1", "steps": []}]))
        self.assertIsNone(plant([{"plant": "object-row", "record": "x", "after": "0", "steps": [{"step": "idle"}]}]))
        self.assertEqual(plant([{"plant": "blob-byte", "record": "x", "after": "1", "steps": {}}])[0], "bad-plant")
        self.assertEqual(plant([{"plant": "blob-byte", "record": "x", "after": "1", "steps": [{"step": "card"}]}]),
                         ("later-step", "$.plants[0].steps[0]: card"))
        self.assertEqual(plant([{"plant": "blob-byte", "record": "x", "after": "1"}]), ("bad-member", "$.plants[0]"))


class Spine(unittest.TestCase):
    def test_the_scenario_file_is_a_fresh_run(self):
        path = ROOT / gen.SCENARIO
        self.assertEqual(json.loads(path.read_text(encoding="utf-8")), build()["spine"])

    def test_two_runs_agree(self):
        s = build()["spine"]
        self.assertEqual(synth.outcomes(s, gen.codes), [x["expect"] for x in s["steps"]])

    def test_the_plants_name_b_only(self):
        s = build()["spine"]
        for p in s["plants"]:
            report = p["steps"][-1]["expect"]
            named = {f["record"] for f in report["findings"]
                     if f["finding"] in ("blob-altered", "log-invalid") and "record" in f}
            self.assertEqual(named, {s["names"]["b"]}, p["plant"])
            self.assertFalse(any(f.get("record") == s["names"]["a"] for f in report["findings"]))


class EraseOne(unittest.TestCase):
    def test_the_scenario_file_is_a_fresh_run(self):
        build()
        path = ROOT / gen.ERASE_ONE
        self.assertEqual(json.loads(path.read_text(encoding="utf-8")), gen.BUILT["erase-one"])

    def test_the_erasure_names_the_paste_and_the_verifier_lists_t1(self):
        build()
        s = gen.BUILT["erase-one"]
        names = s["names"]
        erased = next(x["expect"] for x in s["steps"] if x["step"] == "erase")
        self.assertEqual((erased["record"], erased["copies"]), (names["t1"], [names["x1"]]))
        for v in [x["expect"] for x in s["steps"] if x["step"] == "verify"]:
            self.assertEqual((v["passed"], v["findings"], v["erased"]), (True, [], [names["t1"]]))


class RestoreAfterErase(unittest.TestCase):
    def test_the_scenario_file_is_a_fresh_run(self):
        build()
        path = ROOT / gen.RESTORE
        self.assertEqual(json.loads(path.read_text(encoding="utf-8")), gen.BUILT["restore-after-erase"])

    def test_the_anchor_reapplies_the_erasure_and_none_cannot_check(self):
        build()
        s = gen.BUILT["restore-after-erase"]
        names = s["names"]
        restores = [x["expect"] for x in s["steps"] if x["step"] == "restore"]
        self.assertEqual([r["check"] for r in restores], ["behind", "unchecked"])
        [r] = restores[0]["reapplied"]
        self.assertEqual((r["tombstone"], r["record"], r["event"]),
                         (names["tombstone"], names["t1"], names["event"]))
        self.assertEqual((restores[1]["why"], restores[1]["reapplied"]), ("no-anchor", []))
        verified = [x["expect"]["erased"] for x in s["steps"] if x["step"] == "verify"]
        self.assertEqual(verified, [[names["t1"]], []])

    def test_a_restore_needs_a_backup_and_an_anchor_its_file(self):
        build()
        s = json.loads(json.dumps(gen.BUILT["restore-after-erase"]))
        backup = next(i for i, x in enumerate(s["steps"]) if x["step"] == "backup")
        restore = next(x for x in s["steps"] if x["step"] == "restore")
        s["steps"] = s["steps"][:backup] + [restore]
        with self.assertRaises(ScenarioError) as got:
            synth.outcomes(s, gen.codes)
        self.assertEqual(got.exception.code, "bad-step")
        s["steps"] = s["steps"][:backup + 1] + [{"step": "backup"}, restore]
        with self.assertRaises(ScenarioError) as got:
            synth.outcomes(s, gen.codes)
        self.assertEqual(got.exception.code, "bad-step")


if __name__ == "__main__":
    unittest.main()
