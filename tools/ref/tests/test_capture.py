"""The capture reference and generator (docs/contracts/capture.md)."""

import unittest

import make_capture_vectors as gen
from ref import ROOT, capture, decide, profile, reason, screen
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
            if c["name"].startswith("T") and "expect" in c:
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
        # The setting, then the prompt, turn and place, and the session's
        # record (section 10).
        self.assertEqual(len(v.items), 1 + 4)

    def test_refusals(self):
        for name, code in (("R1-paste-without-person", "record"), ("R2-act-of-an-unknown-record", "record"),
                           ("R3-act-without-person", "record"), ("R4-a-hook-tool-of-no-kind", "unknown-tool"),
                           ("R5-a-flag-of-another-session-s-turn", "not-own-session"),
                           ("R6-edit-without-person", "record"), ("R7-act-with-an-ungraded-record", "record"),
                           ("R8-a-flag-of-an-unknown-record", "record"), ("R9-a-clearing-without-person", "record"),
                           ("R10-a-clearing-with-a-record-with-it", "record")):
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


class TurnClose(unittest.TestCase):
    def test_close_causes(self):
        self.assertEqual(capture.CLOSE_CAUSES, ("next-prompt", "session-end", "idle-timeout", "late"))
        text = CONTRACT.read_text(encoding="utf-8")
        for cause in capture.CLOSE_CAUSES:
            self.assertIn(f"| `{cause}` |", text)

    def test_leaving_out_a_cause_changes_a_vector(self):
        ws = [c for c in build()["turns.json"]["cases"] if c["name"].startswith("W")]
        for cause in capture.CLOSE_CAUSES:
            changed = [c["name"] for c in ws if gen.run_script(c["name"], c["input"], without=cause)[0] != c["expect"]]
            self.assertTrue(changed, cause)

    def test_the_idle_timeout_is_a_setting(self):
        events = [gen.prompt("t1", "Ask."), gen.stop("t1", "Answer."), gen.tick(100), gen.tick(10_000)]
        expect, _ = run("no-timeout", events)
        self.assertEqual([s["outcome"] for s in expect["steps"]], ["none"] * 4)
        inp = gen.scripted("timeout", events, 4, idle=gen.IDLE)
        expect, _ = gen.run_script("timeout", inp)
        self.assertEqual([s["outcome"] for s in expect["steps"]], ["none", "none", "none", "new"])

    def test_late_flags(self):
        turns = case("W15-late-after-end")["expect"]["turns"]
        self.assertEqual([t["flags"] for t in turns], [[], ["late"], ["late"]])
        turns = case("W18-rewind")["expect"]["turns"]
        self.assertTrue(all(t["flags"] == [] for t in turns))

    def test_a_late_tool_writes_nothing(self):
        steps = case("W15-late-after-end")["expect"]["steps"]
        self.assertEqual(steps[-1], {"outcome": "none"})

    def test_a_person_must_be_set_for_an_edit(self):
        expect, _ = run("edit", [gen.prompt("t1", "Ask."), gen.edit("t1", "Edited.")])
        self.assertEqual(expect["steps"][1], {"error": "record"})

    def test_copy_groups_cut(self):
        self.assertEqual(case("N5-own-turns-past-the-cut")["error"], "copy-group")
        [group] = case("N4-a-group-past-128-is-cut")["expect"]["groups"]
        self.assertEqual(len(group), 128)

    def test_twice(self):
        for c in build()["turns.json"]["cases"]:
            if c["name"].startswith(("W22-", "W29-")):
                seconds = [s for s in c["expect"]["steps"][1::2]]
                self.assertTrue(all(s.get("outcome") in ("none", "already") for s in seconds), c["name"])


class Adaptation(unittest.TestCase):
    def test_capture_rules(self):
        self.assertEqual(capture.CAPTURE_RULES,
                         ("automated", "paste-match", "paste-repeat", "card-chain", "card-witness", "lineage",
                          "taint-read", "flag", "clear", "parent", "gap", "capture-off"))
        text = CONTRACT.read_text(encoding="utf-8")
        for rule in capture.CAPTURE_RULES:
            self.assertIn(f"| `{rule}` |", text)
        with self.assertRaises(ValueError):
            capture.Capturer(None, "", b"", [], rule_off="no-such-rule")

    def test_leaving_out_a_rule_changes_a_vector(self):
        ws = [c for c in build()["turns.json"]["cases"] if c["name"].startswith("W")]
        for rule in capture.CAPTURE_RULES:
            changed = [c["name"] for c in ws if gen.run_script(c["name"], c["input"], rule_off=rule)[0] != c["expect"]]
            self.assertTrue(changed, rule)

    def test_an_automated_prompt_adds_no_adaptation(self):
        turns = case("W23-automated-next-prompt")["expect"]["turns"]
        self.assertEqual([t["counts"]["adaptation"] for t in turns], ["2", "1", "2", "1"])

    def test_a_paste_stays_out_of_recall_until_matched(self):
        self.assertEqual([t.get("matched") for t in case("W25-capture-then-its-pastes")["expect"]["turns"]],
                         [None, None, True, True, False])

    def test_a_card_is_thin_once_witnessed_and_resolved(self):
        turns = case("W27-capture-cards")["expect"]["turns"]
        self.assertEqual([(t["path"], t["grade"]) for t in turns],
                         [("card", "thin"), ("card", "collapsed"), ("card", "collapsed"), ("card", "collapsed")])
        self.assertTrue(all(t["actor"] == "service" for t in turns))

    def test_a_shown_hash_of_another_text_writes_nothing(self):
        events = [gen.mode("c1"), gen.card("c1", "One."), gen.shown("c1", 1, "Two."), gen.shown("c1", 2, "One.")]
        expect, _ = run("shown", events)
        self.assertEqual([s["outcome"] for s in expect["steps"]], ["new", "new", "none", "none"])

    def test_an_act_of_an_unknown_kind_is_a_bug(self):
        events = [gen.prompt("t1", "Ask."), gen.stop("t1", "One."), gen.end()]
        inp = gen.scripted("act", events, 2, person=gen.PERSON)
        v = capture.Vault(bytes.fromhex(inp["vault_seed"]), inp["vault_clock"], gen.setting(inp["setting_at"]))
        c = gen.capturer(v, inp)
        for e in events:
            c.on_event(e)
        with self.assertRaises(ValueError):
            c.on_event(gen.act("e1", "share", v.items[-3]["id"]))


class Taint(unittest.TestCase):
    def test_the_tool_kinds_are_the_evidence_set_s(self):
        self.assertEqual(list(capture.TOOL_KINDS), decide.tool_kinds(decide.load("evidence")))
        for client, name, kind in capture.HOOK_TOOLS:
            self.assertEqual(capture.tool_kind(client, name), kind)
        for client in capture.CLIENTS:
            self.assertEqual(capture.tool_kind(client, "mcp__notes__search"), "outside-tool")
            for name in ("mcp__pneuma__recall", "mcp__notes", "TodoWrite"):
                with self.assertRaises(capture.CaptureError):
                    capture.tool_kind(client, name)
        self.assertEqual(capture.tool_kind("other", "shell"), "shell")

    def test_a_read_taints_from_its_seq_on(self):
        self.assertEqual([t["tainted"] for t in case("W31-a-read-before-a-reply")["expect"]["turns"]],
                         [True, False, True])
        self.assertEqual([t["tainted"] for t in case("W31-a-read-after-a-reply")["expect"]["turns"]],
                         [False, True, True])
        self.assertEqual([t["tainted"] for t in case("W32-kinds-not-listed")["expect"]["turns"]], [False])

    def test_a_flag_taints_its_own_session_from_the_turn(self):
        expect = case("W33-a-flag")["expect"]
        self.assertEqual([t["tainted"] for t in expect["turns"]], [False, True, True, False])
        self.assertEqual([s.get("error") for s in expect["steps"][-2:]], ["not-own-session"] * 2)

    def test_a_clearing_lifts_one_turn_s_taint(self):
        self.assertEqual([t["tainted"] for t in case("W34-a-clearing")["expect"]["turns"]], [False, True])

    def test_a_changed_taint_list_is_a_new_rule_version(self):
        rs = decide.load("evidence")
        text = (ROOT / "rules" / "evidence.toml").read_text(encoding="utf-8")
        line = 'taint_sources = { enum = "tool", values = ["web-fetch", "web-search", "outside-tool"] }'
        self.assertIn(line, text)
        changed = text.replace(line, line.replace('"outside-tool"]', '"outside-tool", "shell"]'))
        self.assertNotEqual(reason.digest(reason.parse_toml(changed)), reason.digest(rs))


class Lineage(unittest.TestCase):
    def kinds(self, name, events, rule_off=None):
        inp = gen.resolve(gen.scripted(name, events, 4))
        _, v = gen.run_script(name, inp, rule_off=rule_off)
        return [i["record"]["kind"] for i in v.items], gen.sessions(v)

    def test_the_record_goes_last_in_the_first_hook_capture(self):
        kinds, rows = self.kinds("lineage-first", [
            gen.start("s2", "s1", "resumed"), gen.prompt("t1", "Ask."), gen.prompt("t2", "Again."),
            gen.stop("t2", "Answer."), gen.end(), gen.prompt("t1", "Go on.", "s2"), gen.end("s2")])
        self.assertEqual(kinds[-7:], ["prompt", "session", "prompt", "turn", "place-claim", "prompt", "session"])
        self.assertEqual(rows[1][1], gen.lineage("resumed", [rows[0][0]]))

    def test_a_paste_or_a_card_writes_no_record(self):
        kinds, _ = self.kinds("lineage-none", [gen.paste("x1", "Saved."), gen.mode("c1"), gen.card("c1", "One.")])
        self.assertNotIn("session", kinds)

    def test_without_the_rule_no_parent_is_given(self):
        _, rows = self.kinds("lineage-off", [
            gen.prompt("t1", "Ask."), gen.end(), gen.start("s2", "s1"), gen.prompt("t1", "Fork.", "s2"),
            gen.end("s2")], rule_off="parent")
        self.assertEqual([r[1] for r in rows], [gen.lineage(), gen.lineage()])

    def test_unknown_and_looping_parents_say_why(self):
        self.assertEqual(capture.HOWS, ("continued", "forked", "resumed"))
        self.assertEqual(capture.NOT_GIVEN, ("loop", "never-captured"))
        for name in ("W36-an-unknown-parent", "W36-a-loop"):
            self.assertTrue(all(s.get("outcome") in ("none", "new") for s in case(name)["expect"]["steps"]))


class Gaps(unittest.TestCase):
    def run_events(self, name, events, batches=4, rule_off=None):
        inp = gen.resolve(gen.scripted(name, events, batches))
        return gen.run_script(name, inp, rule_off=rule_off)

    def test_the_causes(self):
        self.assertEqual(capture.CAUSES, ("app-not-running", "capture-off", "hook-lost", "unknown"))
        self.assertEqual(capture.CAPTURE_RULES[-2:], ("gap", "capture-off"))

    def test_a_skipped_turn_is_a_gap_first_in_its_batch(self):
        expect, v = self.run_events("gap-skip", [
            gen.prompt("t1", "Ask.", prior=[]), gen.prompt("t3", "Again.", prior=["t2"]),
            gen.stop("t3", "Answer.", prior=["t2"]), gen.end()])
        [(_, g)] = gen.gaps(v)
        self.assertEqual(g["cause"], "hook-lost")
        self.assertEqual(gen.kinds(expect, v, 3)[0], "not-captured")

    def test_no_ids_no_gap_and_gaps_hidden(self):
        _, v = self.run_events("gap-none", [gen.prompt("t1", "Ask."), gen.prompt("t3", "Again."), gen.end()])
        self.assertEqual(gen.gaps(v), [])
        self.assertEqual([s[1]["gaps"] for s in gen.sessions(v)], ["hidden"])

    def test_without_the_rule_no_gap(self):
        _, v = self.run_events("gap-off", [
            gen.prompt("t1", "Ask.", prior=[]), gen.prompt("t3", "Again.", prior=["t2"]), gen.end()],
            rule_off="gap")
        self.assertEqual(gen.gaps(v), [])

    def test_while_off_a_turn_writes_nothing(self):
        expect, v = self.run_events("gap-switch", [
            gen.switch("project", "off"), gen.prompt("t1", "Off."), gen.stop("t1", "Not kept."), gen.end(),
            gen.switch("project", "on")])
        self.assertEqual(gen.outcomes(expect), ["new", "none", "none", "none", "new"])
        self.assertEqual(gen.turn_records(v), [])

    def test_the_cases_count_nothing(self):
        for name in ("W40-a-project-off-then-on", "W41-a-skipped-turn", "W43-a-client-with-no-ids"):
            c = case(name)
            gen.check_inert(name, c["expect"], c["input"])


class Contract(unittest.TestCase):
    def test_the_error_codes_line(self):
        text = CONTRACT.read_text(encoding="utf-8")
        self.assertIn(", ".join(f"`{c}`" for c in capture.ERRORS), text)


if __name__ == "__main__":
    unittest.main()
