"""Audit pairing, score boundaries and citation custody on synthetic observations."""
from copy import deepcopy
import json
import unittest
from unittest.mock import patch

import cited_chat
import crossover
import switch_chat


def fixture():
    turns = [(0, "My label is Red."), (1, "What is my label?")]
    keys = {1: dict(group="test", answer="Red", citation=0)}
    assertion = dict(value="Red", evidence=dict(id="p0", quote="Red", start=12, end=15))
    history = [dict(kind="prompt", text=turns[0][1]), dict(kind="turn", text="Recorded.")]
    inputs = switch_chat.control_text(history, history[:1])
    inputs["checked"] = json.dumps(assertion, sort_keys=True)
    probe = dict(assertion=assertion, baseline=None, hits=["p0"], runs=switch_chat.measure(
        lambda request: "Red", inputs, turns[1][1], 0))
    reply, sources = cited_chat.respond(turns[1][1], assertion, "direct")
    log = []
    for i, (phase, prompt) in enumerate(turns):
        mode = switch_chat.MODES[phase]
        result = dict(provider=mode, record=dict(prompt_id=f"p{i}", reply_id=f"r{i}", written="new"),
                      reply=reply if i else "Recorded.", contextUsed=sources if i else [], cited=bool(i))
        log.append(dict(prompt=prompt, mode=mode, result=result, probe=probe if i else None))
    return (turns, keys), log


class Scores(unittest.TestCase):
    def test_live_display_requires_model_agreement_without_a_direct_fallback(self):
        panel, log = fixture()
        row = log[1]
        with patch.object(crossover.switch_panel, "panel", return_value=panel):
            row["probe"]["runs"][0]["answer"] = '"Red"'
            self.assertEqual(crossover.score(log, False, live=True)["counts"]["displayed"], {"supported": 1})
            for attempt in ("red", "Blue", "Red or Blue", "UNKNOWN"):
                row["probe"]["runs"][0]["answer"] = attempt
                row["result"].update(reply="No verified answer.", contextUsed=[], cited=False)
                scores = crossover.score(log, False, live=True)["counts"]
                self.assertEqual(scores["displayed"], {"miss": 1})
                self.assertEqual(scores["direct"], {"supported": 1})

    def test_case_and_quotes_cannot_inflate_exact_counts(self):
        for raw in ('"Red"', 'RED', 'Red.'):
            self.assertEqual(crossover.classify(raw, "Red"), "wrong")
            self.assertEqual(crossover.sensitivity(raw, "Red"), "supported")
        self.assertEqual(crossover.sensitivity("Red or Blue", "Red"), "wrong")
        self.assertEqual(crossover.classify("UNKNOWN", "Red"), "miss")
        self.assertEqual(crossover.classify("UNKNOWN", None), "hold")
        self.assertEqual(crossover.classify("", None), "unsupported")
        self.assertEqual(crossover.classify("Red", None), "unsupported")

    def test_reject_unpaired_stale_or_contaminated_output(self):
        panel, log = fixture()
        with patch.object(crossover.switch_panel, "panel", return_value=panel):
            report = crossover.score(log, False)
            self.assertEqual(report["counts"]["direct"], {"supported": 1})
            self.assertEqual(report["counts"]["baseline"], {"miss": 1})
            for change in (lambda row: row["probe"]["runs"].pop(),
                           lambda row: row["probe"]["runs"].reverse(),
                           lambda row: row["probe"]["runs"][0].update(context="other"),
                           lambda row: row["probe"]["runs"][2].update(context="other"),
                           lambda row: row["probe"]["assertion"]["evidence"].update(start=1),
                           lambda row: row["result"].update(cited=False),
                           lambda row: row.update(mode="a"),
                           lambda row: row["result"]["record"].update(prompt_id="p0")):
                bad = deepcopy(log)
                change(bad[-1])
                with self.assertRaises(ValueError):
                    crossover.score(bad, False)
            with self.assertRaises(ValueError):
                crossover.score(log[:-1], False)
