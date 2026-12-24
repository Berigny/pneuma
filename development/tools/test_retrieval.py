"""Synthetic checks for Epic 60. The full experiments are separate local measurements."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "spikes/assistant-eval"))
try:
    import retrieval
finally:
    sys.path.pop(0)


def answer(arm, hit=False):
    return dict(t="result", arm=arm, probe="q", must=["f"], abstain=False,
                hit=hit, empty=not hit, turns=["u"] if hit else [], stale=[])


def rare(age, state):
    person = [dict(t="header", seed=1, periods=500),
              dict(t="fact", id="f", kind="rare", **{"from": 3}),
              dict(t="probe", id="q", kind="rare", period=age + 3),
              dict(t="key", probe="q", must=["f"], abstain=False)]
    trace = dict(fact="f", records=[dict(hit=False, terms=1, state=state)])
    rows = [answer("vault"), answer("window", True), answer("word-order"),
            dict(t="trace", probe="q", must=[trace]),
            dict(t="order", probe="q", union=0, docs=1, rarest=1)]
    for month, threshold in (("3m", 23), ("12m", 92), ("60m", 456)):
        if age >= threshold:
            for arm in ("window", "vault"):
                rows.append(dict(t="measure", arm=arm, group="rare-after:" + month,
                                 measure="recall", n=int(arm == "window"), of=1))
    return person, rows


def read_case(person, rows, swap=False):
    def encode(data):
        return b"".join(json.dumps(r).encode() + b"\n" for r in data)
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        data = encode(person)
        (root / "plain-1-500.jsonl").write_bytes(data)
        digest = hashlib.sha256(b"" if swap else data).hexdigest()
        header = dict(t="header", person=dict(sha256=digest))
        (root / "order-1-500.jsonl").write_bytes(encode([header] + rows))
        return retrieval.read(root, "1-500", False)


class RetrievalTests(unittest.TestCase):
    def test_rare_thresholds_count_probes_once_and_compare_window(self):
        for age, groups in ((22, ()), (23, ("3m",)), (91, ("3m",)), (92, ("3m", "12m")),
                            (455, ("3m", "12m")), (456, ("3m", "12m", "60m"))):
            person, rows = rare(age, "rolled-off")
            trace = rows[3]["must"][0]["records"]
            trace.append(trace[0].copy())
            res = read_case(person, rows)
            self.assertEqual(res["causes"]["rolled"], 1)
            for group in retrieval.AGES:
                for field in ("rolled", "asked", "losses", "window"):
                    self.assertEqual(res[group][field], int(group in groups))
        person, rows = rare(23, "rolled-off")
        rows[3]["must"][0]["records"].append(dict(hit=False, terms=1, state="faded"))
        res = read_case(person, rows)
        self.assertEqual(res["3m"]["faded"], 1)
        self.assertEqual(res["3m"]["rolled"], 0)

    def test_unpaired_probes_mismatched_ages_and_swapped_people_fail(self):
        person, rows = rare(92, "faded")
        with self.assertRaisesRegex(ValueError, "different person"):
            read_case(person, rows, swap=True)
        with self.assertRaisesRegex(ValueError, "duplicate result"):
            read_case(person, rows + rows[:1])
        with self.assertRaisesRegex(ValueError, "unpaired results"):
            read_case(person, rows[1:])
        with self.assertRaisesRegex(ValueError, "incomplete trace"):
            read_case(person, [r for r in rows if r["t"] != "trace"])
        with self.assertRaisesRegex(ValueError, "age mismatch"):
            read_case(person, rows[:-1])

    def test_exact_subject_coverage_both_wordings_and_no_future_turn(self):
        one = "From day 0, Myx lives in Vale."
        other = "From day 3, Jop lives in Dale."
        for question in ("Where do Myx and Jop live now?", "Which towns are home to Myx and Jop today?"):
            self.assertFalse(retrieval.covers_subjects(question, [one, "I mentioned Jop."]))
            self.assertTrue(retrieval.covers_subjects(question, [one, other]))
        for question in ("Where did Myx live on day 3?", "Which town was home to Myx on day 3?",
                         "Where did Myx live on day 0 and where on day 3?",
                         "Which towns mark the move by Myx between day 0 and day 3?"):
            self.assertFalse(retrieval.covers_subjects(question, [one.replace("Myx", "Myxx")]))
            # Even a single, possibly stale statement passes the name-only policy.
            self.assertTrue(retrieval.covers_subjects(question, [one]))
        stream = [dict(t="probe", id="q", text=question), dict(t="turn", id="u", reply=one)]
        with self.assertRaisesRegex(ValueError, "future turn"):
            list(retrieval.at_cut(stream, {"q": ["u"]}))
        stream.reverse()
        self.assertEqual(list(retrieval.at_cut(stream, {"q": ["u"]})), [("q", True)])

    def test_one_common_word_costs_hits_and_can_prevent_false_responses(self):
        self.assertFalse(retrieval.common_only(dict(union=1, rarest=10, docs=100)))
        self.assertTrue(retrieval.common_only(dict(union=1, rarest=11, docs=100)))
        self.assertFalse(retrieval.common_only(dict(union=2, rarest=11, docs=100)))
        counts = Counter()
        window, ordered = answer("window"), answer("word-order", True)
        retrieval.pair(counts, window, ordered, True)
        retrieval.pair(counts, window, ordered, False)
        control = dict(ordered, hit=False, must=[], abstain=True)
        retrieval.pair(counts, dict(control, empty=True, turns=[]), control, False)
        self.assertEqual([counts[k] for k in ("asked", "wins", "lost", "before", "after",
                                              "controls", "false", "prevented", "still_false")],
                         [2, 1, 1, 2, 1, 1, 1, 1, 0])
