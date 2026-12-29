"""Cited answers in isolated local sessions. No online provider is used."""

import json
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import Mock
from urllib.request import Request, urlopen

import cited_chat as chat
import delivery
import chat_decision


FACT = "My badge colour for Kite in Bay is Jade."
ASK = "What is my badge colour for Kite in Bay?"


class Delivery(unittest.TestCase):
    def setUp(self):
        self.assertion = delivery.confirm(ASK, chat_decision.proposals([FACT], 1), ["0"])

    def test_fact_uses_literal_and_character_offsets_without_provider(self):
        provider = Mock()
        reply, sources = chat.respond(ASK, self.assertion, "direct", provider)
        self.assertEqual(reply, "Jade")
        self.assertEqual(len(sources), 1)
        citation = sources[0]
        self.assertEqual(citation["id"], "0")
        self.assertEqual(FACT[citation["start"]:citation["end"]], reply)
        provider.assert_not_called()

    def test_no_provider_on_unsettled_question(self):
        provider = Mock()
        for mode in ("direct", "interpret"):
            self.assertEqual(chat.respond(ASK, None, mode, provider), (chat.HOLD, []))
        provider.assert_not_called()

    def test_interpretation_supplies_only_the_bound_assertion(self):
        provider = Mock(return_value='The reported value is "Jade".')
        reply, sources = chat.respond(ASK, self.assertion, "interpret", provider)
        self.assertEqual(reply, provider.return_value)
        self.assertEqual(sources[0]["id"], "0")
        frame, = provider.call_args.args
        self.assertEqual(json.loads(frame["user"]), {"evidence":self.assertion, "question":ASK})
        provider.return_value = "Jade, definitely since Tuesday."
        self.assertEqual(chat.respond(ASK, self.assertion, "interpret", provider), (chat.HOLD, []))

    def test_optional_interpretation_requires_a_reported_value(self):
        for code in ("Abstaining", "Jade"):
            fact = FACT.replace("colour", "code").replace("Jade", code)
            question = ASK.replace("colour", "code")
            assertion = delivery.confirm(question, chat_decision.proposals([fact], 1), ["0"])
            self.assertEqual(chat.respond(question, assertion, "direct")[0], code)
            self.assertEqual(chat.respond(question, assertion, "interpret", Mock(return_value=code)),
                             (chat.HOLD, []))
            quoted = f'The reported value is "{code}".'
            self.assertEqual(chat.respond(question, assertion, "interpret", Mock(return_value=quoted))[0], quoted)

    def test_no_fallback_after_a_failed_read(self):
        provider = Mock()
        post = Mock(side_effect=RuntimeError("failed"))
        with self.assertRaises(RuntimeError):
            chat.Session(post, provider).turn(ASK, "interpret")
        provider.assert_not_called()
        post.assert_called_once()


if os.environ.get("PNEUMA_EARLY_TRIAL"):
    class ActualBridge(unittest.TestCase):
        def test_synthetic_trial_answers_with_actual_id_then_withholds(self):
            script = Path(__file__).resolve().parents[1] / "local-http-api" / "node" / "cited-chat.mjs"
            env = {k:v for k,v in os.environ.items() if k.upper() in {
                "PATH", "SYSTEMROOT", "WINDIR", "PATHEXT", "TEMP", "TMP", "TMPDIR", "HOME", "USERPROFILE",
                "LANG", "LC_ALL", "APPDATA", "LOCALAPPDATA"}}
            env["PNEUMA_TRIAL_PIPE"] = "1"
            with subprocess.Popen(["node", script, sys.executable, os.environ["PNEUMA_EARLY_TRIAL"]],
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                                  encoding="utf8", env=env) as child:
                try:
                    base = child.stdout.readline().strip()
                    self.assertRegex(base, r"^http://127[.]0[.]0[.]1:[0-9]+$")

                    def send(text, session="example", endpoint="/api/chat"):
                        data = json.dumps(dict(session_id=session, model="direct", prompt=text)).encode()
                        req = Request(base + endpoint, data, {"Content-Type":"application/json", "Origin":base})
                        with urlopen(req, timeout=25) as res:
                            return json.load(res)

                    record = send(FACT)["record"]
                    capacity = send("My mug capacity for Crane in Loft is seven litres.")["record"]
                    result = send("What is my mug capacity for Crane in Loft?")
                    self.assertEqual(result["reply"], "seven litres")
                    self.assertEqual(result["contextUsed"][0]["id"], capacity["prompt_id"])
                    answer = send(ASK)
                    self.assertTrue(answer["cited"])
                    self.assertEqual(answer["reply"], "Jade")
                    self.assertEqual(answer["contextUsed"][0]["id"], record["prompt_id"])
                    send("My badge colour for Kite in Bay is Amber.")
                    failed = send(ASK)
                    self.assertEqual((failed["reply"], failed["contextUsed"]), (chat.HOLD, []))
                    self.assertEqual(send(ASK, "other")["reply"], chat.HOLD)
                    self.assertTrue(send("", "other", "/api/session/end")["ended"])
                finally:
                    child.stdin.close()
                    try:
                        child.wait(timeout=20)
                    except subprocess.TimeoutExpired:
                        child.terminate()
                        raise
                self.assertEqual(child.returncode, 0)
