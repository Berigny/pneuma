"""The capture reference and generator (docs/contracts/capture.md)."""

import unittest

import make_capture_vectors as gen
from ref import ROOT, capture, profile, screen
from ref.capture import CaptureError

CONTRACT = ROOT / "docs" / "contracts" / "capture.md"
BUILT = {}


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def case(name):
    for c in build()["turns.json"]["cases"]:
        if c["name"] == name:
            return c
    raise KeyError(name)


def run(name, events, batches=4):
    return gen.run_script(name, gen.scripted(name, events, batches))


class Body(unittest.TestCase):
    def test_round_trip_and_layout(self):
        parts = [("text", "text", b"ab"), ("tool-result", "json", b"")]
        body = capture.encode_body(parts)
        self.assertEqual(body, b"\x01\x01\x00\x00\x00\x02ab\x03\x02\x00\x00\x00\x00")
        self.assertEqual(capture.decode_body(body), parts)
        self.assertEqual(capture.decode_body(b""), [])

    def test_refusals(self):
        for body in (b"\x01", b"\x04\x01\x00\x00\x00\x00", b"\x01\x03\x00\x00\x00\x00",
                     b"\x01\x01\x00\x00\x00\x01"):
            with self.assertRaises(CaptureError) as e:
                capture.decode_body(body)
            self.assertEqual(e.exception.code, "bad-body")
        with self.assertRaises(CaptureError) as e:
            capture.encode_body([("attachment", "text", b"")])
        self.assertEqual(e.exception.code, "record")
        with self.assertRaises(ValueError):
            CaptureError("no-such-code")


class Screen(unittest.TestCase):
    def test_each_stream_is_redacted_and_counted(self):
        parts, counts = capture.screen_streams([("text", "text", gen.SECRET_ASSIGN),
                                                ("tool-use", "json", gen.PROVIDER_KEY)])
        self.assertEqual([p[2] for p in parts], [b"[redacted:secret-assign]", b"[redacted:provider-key]"])
        data = capture.screen_data(counts)
        self.assertEqual(data["version"], str(screen.VERSION))
        self.assertEqual(data["redacted"]["secret-assign"], "1")
        self.assertEqual(data["redacted"]["provider-key"], "1")
        self.assertTrue(all(n == "0" for n in data["leftovers"].values()))


class Batch(unittest.TestCase):
    def test_every_record_passes_the_profile_check(self):
        for c in build()["turns.json"]["cases"]:
            if c["name"].startswith("T"):
                for rec in c["expect"]["records"]:
                    profile.check(profile.to_object(rec))

    def test_order(self):
        kinds = [r["kind"] for r in case("T1-full")["expect"]["records"]]
        self.assertEqual(kinds, ["prompt", "turn", "witness", "place-claim", "prompt", "next-prompt"])
        kinds = [r["kind"] for r in case("T2-held-and-differs")["expect"]["records"]]
        self.assertEqual(kinds, ["turn", "place-claim", "turn", "place-claim", "check", "next-prompt"])
        self.assertEqual([r["kind"] for r in case("T3-prompt-alone")["expect"]["records"]], ["prompt"])
        self.assertEqual(case("T5-nothing")["expect"]["records"], [])

    def test_a_tool_places_the_reply_with_actions(self):
        place = case("T1-full")["expect"]["records"][3]["content"]["inline"]
        self.assertEqual(place, {"address": ["b1"], "also": ["b6"]})

    def test_the_witness_reads_at_the_head_before_the_batch(self):
        w = case("T1-full")["expect"]["records"][2]
        self.assertEqual(w["data"]["read"], "9")
        self.assertEqual(w["at"], profile.deterministic_at(profile.parse_at(case("T1-full")["input"]["turn"]
                                                                            ["head"]["received_at"])))


class Capturer(unittest.TestCase):
    def test_the_spine(self):
        expect = case("W1-spine")["expect"]
        self.assertEqual([(t["grade"], t["score"]) for t in expect["turns"]],
                         [("thin", "60"), ("established", "120"), ("thin", "48")])

    def test_a_second_delivery_writes_nothing(self):
        events = [gen.prompt("t1", "Ask."), gen.stop("t1", "Answer."), gen.end()]
        expect, v = run("again", events + events)
        self.assertEqual([s["outcome"] for s in expect["steps"]], ["none", "none", "new", "none", "none", "already"])
        self.assertEqual(expect["steps"][2]["records"], expect["steps"][5]["records"])
        self.assertEqual(len(v.items), 1 + 3)

    def test_refusals(self):
        for name, code in (("R1-paste", "later-step"), ("R4-unknown-tool", "unknown-tool"),
                           ("R5-taint-source", "later-step"), ("R7-other-turn", "later-step")):
            self.assertEqual(case(name)["error"], code)

    def test_a_refused_close_keeps_its_closing_prompt(self):
        expect = case("W11-refused-close")["expect"]
        steps = expect["steps"]
        self.assertEqual(steps[2], {"error": "vault"})
        self.assertEqual([s["outcome"] for s in steps[3:]], ["new", "new"])
        self.assertEqual(len(expect["turns"]), 2)

    def test_keys_and_salts_follow_the_draw_order(self):
        events = [gen.prompt("t1", "Ask."), gen.stop("t1", "Answer."), gen.end()]
        inp = gen.scripted("draws", events, 1)
        v = capture.Vault(bytes.fromhex(inp["vault_seed"]), inp["vault_clock"], gen.setting(inp["setting_at"]))
        c = capture.Capturer(v, inp["scope"], bytes.fromhex(inp["capture_seed"]), inp["capture_clock"])
        for e in events:
            c.on_event(e)
        from ref import vault
        draw = vault.Seeded(bytes.fromhex(inp["capture_seed"])).draw
        session, turn = draw(16).hex(), draw(16).hex()
        prompt_key = draw(16).hex()
        prompt = v.items[1]["record"]
        self.assertEqual(prompt["data"]["session"], session)
        self.assertEqual(prompt["data"]["turn"], turn)
        self.assertEqual(prompt["subject"]["key"], prompt_key)

    def test_same_text(self):
        self.assertTrue(capture.same_text(b"One  answer.", b"One answer."))
        self.assertTrue(capture.same_text(b"\xff", b"\xff"))
        self.assertFalse(capture.same_text(b"\xff", b"x"))


class Contract(unittest.TestCase):
    def test_the_error_codes_line(self):
        text = CONTRACT.read_text(encoding="utf-8")
        self.assertIn(", ".join(f"`{c}`" for c in capture.ERRORS), text)


if __name__ == "__main__":
    unittest.main()
