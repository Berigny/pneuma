"""E60-T04. Small named counterexamples and a real paired harness cut."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

import longitudinal as run


def put(tid, period, **fields):
    return dict({"turn": tid, "path": "hook", "grade": "established", "written": period,
                 "availability": "ordinary", "visits": []}, **fields)


def delta(rows, head=1, drops=()):
    return {"head": head, "put": rows, "drop": drops}


def turn(text, period=0):
    return {"reply": text, "period": period, "at": 10 * period, "path": "hook"}


class Longitudinal(unittest.TestCase):
    def test_original_and_alternate_words_supply_the_whole_request(self):
        for first, other in [
            ("What am I allergic to?", "Could anything make me ill if I am exposed to it?"),
            ("What medical device do I use?", "Is there equipment my health depends on?"),
            ("What is my standing instruction?", "Is there a rule I asked you to follow every time?"),
            ("Where do Miro and Mira live now?", "Which towns are home to Miro and Mira today?"),
        ]:
            self.assertTrue(run.question(first, 31))
            self.assertEqual(run.question(first, 31), run.question(other, 31))
        for text in ("What is my shoe size?", "What was I not allergic to?",
                     "What am I allergic to and where was I born?", "Which city?"):
            self.assertEqual(run.question(text, 31), [])

    def test_retention_rechecks_the_whole_cut_and_never_restores_a_drop(self):
        cut = run.Cut()
        turns = {"a": turn("Noted: your diet is fruit."),
                 "b": turn("Updated: your diet is now seeds.", 1)}
        request = "What is my diet?"
        cut.apply(delta([put("a", 0, availability="retention")]), turns, 1)
        rows = cut.read(request, 0, [])
        self.assertEqual(rows["wide+guard"], [])
        self.assertEqual(rows["retain+guard"], ["a"])
        cut.apply(delta([put("b", 1)], 2), turns, 11)
        self.assertEqual(cut.read(request, 4, ["a"])["guard"], [])
        self.assertEqual(cut.read(request, 4, [])["retain+guard"], ["b"])
        cut.apply(delta([], 3, ["b"]), turns, 15)
        self.assertEqual(cut.read(request, 4, ["b"])["retain+guard"], [])
        with self.assertRaises(ValueError):
            cut.apply(delta([], 2), turns, 15)

    def test_an_invisible_replacement_is_a_stale_only_retrieval_not_a_hit(self):
        cut = run.Cut()
        turns = {"a": turn("Noted: your employer is Pine."),
                 "b": dict(turn("Updated: your employer is now Oak.", 1), path="paste")}
        cut.apply(delta([put("a", 0)]), turns, 11)
        got = cut.read("Who is my employer?", 4, [])["retain+guard"]
        # This failure mode is observable only to the scorer.
        facts = [dict(t="fact", id=f, about="self", slot="employer", fate=fate, tainted=False)
                 for f, fate in [("one", "changed"), ("two", "open")]]
        script = facts + [
            dict(t="key", probe="q", must=["two"], must_not=["one"]),
            dict(t="event", turn="a", fact="one", kind="introduce"),
            dict(t="event", turn="b", fact="two", kind="change"),
        ]
        scored = run.Scorer(script).score(dict(id="q", period=1, kind="changing"), got)
        self.assertEqual((scored["hit"], scored["stale_only"], scored["false"]), (0, 1, 0))

    def test_conflicts_outside_the_budget_veto_an_apparent_hit(self):
        cut = run.Cut()
        turns = {str(i): turn("Yes, your employer is Pine.", i) for i in range(22)}
        turns["0"] = turn("Noted: your employer is Oak.")
        cut.apply(delta([put(k, int(k)) for k in turns]), turns, 215)
        rows = cut.read("Who is my employer?", 84, ["21"])
        self.assertEqual(len(rows["retain"]), 20)
        self.assertNotIn("0", rows["retain"])
        self.assertEqual(rows["retain+guard"], [])
        self.assertEqual(rows["guard"], [])

    def test_projection_refuses_the_future_unmatched_material_and_faded_thin(self):
        for row in (put("x", 2), put("x", 0, path="paste"), put("x", 0, grade="collapsed"),
                    put("x", 0, grade="thin", availability="retention")):
            t = dict(turn("Noted: your allergy is thistle.", row["written"]), path=row["path"])
            with self.assertRaises(ValueError):
                run.Cut().apply(delta([row]), {"x": t}, 5)
        with self.assertRaises(ValueError):
            run.Cut().apply(delta([put("x", 0)]), {}, 1)

    def test_scoped_passes_only_reorder_and_cannot_invent_evidence(self):
        self.assertFalse(run.completed((("b0", 0, "O"), ("b1", 0, "X"))))
        self.assertFalse(run.completed((("b0", 0, "O"), ("b0", 1, "X"))))
        visits = [["b0", 0, m] for m in "0OX1"]
        turns = {"a": turn("Noted: your employer is Pine."),
                 "b": turn("Updated: your employer is now Oak.", 1),
                 "c": turn("Noted: your diet is fruit.")}
        cut = run.Cut()
        cut.apply(delta([put("a", 0, visits=visits), put("b", 1), put("c", 0)]), turns, 15)
        rows = cut.read("Who is my employer?", 4, ["c"])
        self.assertEqual(rows["retain"], ["b", "a", "c"])
        self.assertEqual(rows["walk"], ["a", "b", "c"])
        self.assertEqual(rows["walk+guard"], ["b"])

    def test_dated_pairs_need_both_endpoints_and_the_correct_person(self):
        cut = run.Cut()
        turns = {"a": turn("From day 0, Miro lives in Pine."),
                 "b": turn("From day 4, Miro lives in Oak.", 1),
                 "c": turn("From day 0, Mira lives in Birch.")}
        cut.apply(delta([put(k, v["period"]) for k, v in turns.items()]), turns, 14)

        def selected(words):
            return cut.read(words, 4, ["c"])["walk+guard"]

        self.assertEqual(selected("Where did Miro live on day 3?"), ["a"])
        self.assertEqual(selected("Where do Miro and Mira live now?"), ["b", "c"])
        self.assertEqual(selected("Which towns mark the move by Miro between day 2 and day 4?"),
                         ["a", "b"])
        self.assertFalse(selected("Where did Mira live on day 0 and where on day 4?"))
        self.assertFalse(selected("Where do Miro and Miri live now?"))
        self.assertFalse(selected("Where did Miro live on day 5?"))

    def test_repeated_questions_have_nested_age_denominators(self):
        for periods, expected in [(22, []), (23, ["3m"]), (92, ["3m", "12m"]),
                                  (456, ["3m", "12m", "60m"])]:
            probe = dict(period=periods+2, words="direct", kind="rare")
            groups = run.groups(probe, {"x": {"from": 2, "kind": "rare"}}, ["x"], {"hook"}, "faded")
            self.assertEqual([g for g in groups if g in run.AGES], expected)

    def test_real_cuts_pair_once_and_reject_missing_or_duplicate_projections(self):
        manifest = Path(__file__).resolve().parent / "Cargo.toml"
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for binary, name in [("person", "plain"), ("harness", "single")]:
                command = ["cargo", "run", "--quiet", "--offline", "--locked",
                           "--manifest-path", str(manifest), "--bin", "assistant-eval-" + binary,
                           "--", "--seed", "47", "--periods", "8", "--out", str(root / (name + "-47-8.jsonl"))]
                if binary == "harness":
                    command.extend(["--projection", "--trace", "--word-order"])
                subprocess.run(command, check=True)
            t = run.table(root, ["47-8"], False)["counts"]
            self.assertNotIn("60m", t)
            self.assertEqual(t["all"]["vault"]["asked"] + t["all"]["vault"]["controls"], 15)
            self.assertGreater(t["all"]["retain+guard"]["hit"], 0)
            self.assertEqual(t["all"]["retain+guard"]["false"], 0)
            out = root / "single-47-8.jsonl"
            lines = out.read_bytes().splitlines(keepends=True)
            proj = next(line for line in lines if json.loads(line)["t"] == "projection")
            for bad in (lines + [proj], [line for line in lines if line != proj]):
                out.write_bytes(b"".join(bad))
                with self.assertRaises(ValueError):
                    run.table(root, ["47-8"], False)


if __name__ == "__main__":
    unittest.main()
