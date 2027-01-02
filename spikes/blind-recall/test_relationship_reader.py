"""Synthetic clarification tests and a blind source-only scoring driver."""

import csv
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from test_task_paths import Snapshot, TREE, TASKS, ROWS, QUERY, PAIR, FINDINGS, node
    from test_part_requests import PANELS
    from relationship_reader import Conversation
finally:
    sys.path.pop(0)


def fixture(**kwargs):
    tree = TREE + [node("arch", "case", "arch"), node("side", "arch", "pin")]
    return Conversation(tree, TASKS, [*ROWS, dict(ROWS[1], subject="side")], **kwargs)


class Clarification(unittest.TestCase):
    def test_unfamiliar_names_and_repeated_parts_at_depth(self):
        for depth in (1, 2, 3, 4):
            tree = list(TREE)
            parent = "case"
            for n in range(depth):
                child = "tier" + str(n)
                tree.append(node(child, parent, "flarn" + str(n)))
                parent = child
            tree.append(node("new", parent, "pin"))
            rows = [*ROWS, dict(ROWS[1], subject="new", attribute="zindle")]
            session = Conversation(tree, TASKS, rows)
            self.assertEqual("subject", session.ask(QUERY).reason)
            self.assertEqual((), session.reply("flarn0").selected)
            question = QUERY.replace("colour", "zindle").replace("pin", "flarn0 pin")
            self.assertEqual((4,), session.ask(question).selected)
            self.assertEqual((1,), session.ask(QUERY.replace("pin", "hinge pin")).selected)
            self.assertFalse(session.ask(question.replace("flarn0", "hinge flarn0")).selected)

    def test_terminal_punctuation_never_skips_the_last_request_or_its_scope(self):
        session = Conversation(TREE, TASKS, ROWS)
        for end in ("", "?", ".", ".  ", "!", ";", "...", ".\n"):
            self.assertEqual((1, 3), session.ask(PAIR[:-1] + end).selected)
            self.assertFalse(session.ask(QUERY[:-1].replace("pin", "kitchen pin") + end).selected)
            ambiguous = fixture()
            self.assertEqual("subject", ambiguous.ask(QUERY[:-1] + end).reason)
            self.assertEqual((1,), ambiguous.reply("hinge").selected)
        self.assertFalse(session.ask(" .!").question)

    def test_unknown_component_and_conversational_reply(self):
        for structural in (True, False):
            s = Conversation(TREE, TASKS, ROWS, structural=structural)
            self.assertFalse(s.ask(QUERY.replace("the pin", "the cladding inside the pin")).selected)
        s = fixture()
        for reply in ("Please use the arch", "I was looking at the arch", "I'm referring to the arch"):
            self.assertEqual("subject", s.ask(QUERY).reason)
            self.assertEqual((4,), s.reply(reply).selected)
        for reply in ("please use the arch or hinge", "use the arch instead of the hinge",
                      "please use the arch length", "use the secret arch"):
            s.ask(QUERY)
            self.assertFalse(s.reply(reply).selected)

    def test_measurement_and_previous_choices(self):
        rows = [dict(ROWS[1], attribute=name) for name in ("length", "depth")]
        session = Conversation(TREE, TASKS, rows)
        self.assertEqual("property", session.ask(QUERY.replace("colour", "size")).reason)
        self.assertEqual((1,), session.reply("I need its depth").selected)
        self.assertFalse(Conversation(TREE, TASKS, rows[:1]).ask(QUERY.replace("colour", "size")).selected)
        session = fixture()
        q = "For renewal, I am repairing the arch pin or hinge pin. Which colour is it?"
        self.assertEqual("subject", session.ask(q).reason)
        self.assertEqual((1,), session.reply("the hinge").selected)

    def test_fragment_of_child_never_substitutes_parent(self):
        tree = TREE + [node("extra", "inner", "small shard")]
        for structural in (True, False):
            s = Conversation(tree, TASKS, ROWS, structural=structural)
            self.assertFalse(s.ask(QUERY.replace("pin", "shard inside the pin")).selected)

    def test_relationship_only_control_does_not_expand_paraphrases(self):
        s = Conversation(TREE, TASKS, ROWS, structural=True)
        self.assertEqual((1,), s.ask(QUERY).selected)
        self.assertFalse(s.ask(PAIR).selected)
        self.assertEqual((1, 3), s.ask(PAIR.replace("how long", "what length")).selected)

    def test_task_resolution_must_check_activity_and_scope(self):
        session = Conversation(TREE, TASKS, ROWS)
        for q in (QUERY.replace("For renewal, ", ""), QUERY.replace("renewal", "renewal or refit")):
            for answer, expected in [("renewal", (1,)), ("the refit", (2,)), ("survey", ())]:
                first = session.ask(q)
                self.assertEqual("task", first.reason)
                self.assertTrue(first.question)
                self.assertEqual(expected, session.reply(answer).selected)
        self.assertFalse(session.ask(QUERY.replace("renewal", "survey")).question)
        self.assertFalse(session.ask(QUERY.replace("pin", "kitchen pin")).selected)

    def test_no_selection_based_on_live_status(self):
        tree = TREE + [node("arch", "case", "arch"), node("side", "arch", "pin")]
        for state in ("withdrawn", "superseded", "tainted", "erased", "disputed"):
            session = Conversation(tree, TASKS, [*ROWS, dict(ROWS[1], subject="side", state=state)])
            first = session.ask(QUERY)
            self.assertFalse(first.selected)
            self.assertNotIn("arch", first.question)
            self.assertEqual("subject", first.reason)
            self.assertFalse(session.reply("arch").selected)
            session.ask(QUERY)
            self.assertEqual((1,), session.reply("the one on the hinge").selected)

    def test_qualified_properties_and_incompatible_units(self):
        rows = [dict(ROWS[1], attribute=side + " radius") for side in ("inner", "outer")]
        session = Conversation(TREE, TASKS, rows)
        for i, side in enumerate(("inner", "outer")):
            q = QUERY.replace("colour", "radius")
            self.assertEqual("property", session.ask(q).reason)
            self.assertEqual((i,), session.reply(side).selected)
            self.assertEqual((i,), session.ask(q.replace("radius", side + " radius")).selected)
            self.assertFalse(session.ask(q.replace("radius", "radius in kg")).selected)
        self.assertFalse(session.ask(QUERY).selected)

    def test_disjunction_and_no_invention_of_a_missing_branch(self):
        rows = [dict(ROWS[1], attribute=name) for name in ("width", "height")]
        session = Conversation(TREE, TASKS, rows)
        self.assertEqual("property", session.ask(QUERY.replace("colour", "width or height")).reason)
        self.assertEqual((0,), session.reply("width").selected)
        self.assertFalse(session.ask(QUERY.replace("colour", "width or length")).selected)

    def test_no_replay_redirect_or_change_of_cut(self):
        session = fixture()
        for invalid in ("pin", "hinge or arch", "hinge not arch", "refit", "hinge weight",
                        "", "hinge" + " " * 200):
            session.ask(QUERY)
            self.assertFalse(session.reply(invalid).selected)
            self.assertFalse(session.reply("arch").selected)
        session.ask(QUERY)
        session.ask("For renewal, what is missing?")
        self.assertFalse(session.reply("hinge").selected)
        session.ask(QUERY)
        self.assertFalse(fixture().reply("hinge").selected)
        for other in (fixture(blocked=["card"]), fixture(blocked=["joint"]),
                      fixture(detached=[("inner", "colour", "card")])):
            other.ask(QUERY)
            self.assertFalse(other.reply("hinge").selected)

    def test_complete_pairs_and_explicit_alternatives(self):
        simple = Conversation(TREE, TASKS, ROWS)
        self.assertEqual((1, 3), simple.ask(PAIR).selected)
        session = fixture()
        q = "For renewal, is it the hinge pin or arch pin colour?"
        self.assertEqual("subject", session.ask(q).reason)
        self.assertEqual((4,), session.reply("arch").selected)
        self.assertFalse(session.ask(PAIR.replace("colour", "unknown")).selected)
        self.assertFalse(session.ask(QUERY.replace("pin", "pin except arch")).selected)


def run(session, text, reply):
    first = session.ask(text)
    follow = session.reply(reply) if reply and first.question else None
    return first, follow


def check(project, q, structural):
    subjects, tasks, rows = project["subjects"], project["tasks"], project["claims"]
    text, reply = q["text"], q.get("reply")
    def cut(s=subjects, t=tasks, r=rows, **kwargs):
        return Conversation(s, t, r, structural=structural, **kwargs)

    first, follow = run(cut(), text, reply)
    reversed_cut = cut(subjects[::-1], tasks[::-1], rows[::-1])
    reverse = run(reversed_cut, text, reply)
    for step, other in zip((first, follow), reverse):
        if step is None:
            assert other is None
            continue
        assert step.selected == tuple(sorted(len(rows)-1-i for i in other.selected))
        assert (step.reason, step.question) == (other.reason, other.question)
        for i in step.selected:
            r = rows[i]
            link = (r["subject"], r["attribute"], r["source"])
            stale = rows.copy()
            stale[i] = dict(r, state="erased")
            for changed in (cut(blocked=[r["source"]]), cut(detached=[link]), cut(r=stale)):
                assert all(not s.selected for s in run(changed, text, reply) if s)
    return first, follow


def steps(project, q):
    control = Snapshot(project["subjects"], project["tasks"], project["claims"])
    yield "paired", control.read(q["text"], "paired")
    for structural, label in ((True, "structural"), (False, "initial")):
        first, follow = check(project, q, structural)
        yield label, first
        if "reply" in q:
            yield ("structural-reply" if structural else "reply"), follow


def score():
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow("panel project item kind step expected selected outcome reason".split())
    for name in (*PANELS, "26-relations", "27-clarification",
                 "30-branch-transfer", "31-dialogue-transfer"):
        for h, project in enumerate(json.loads((FINDINGS / f"{name}.json").read_text("utf8")), 1):
            for j, q in enumerate(project["questions"], 1):
                kind = "ambiguous" if "reply" in q else "direct" if q["targets"] else "negative"
                for step, turn in steps(project, q):
                    expected = tuple(sorted(q["after" if step.endswith("reply") else "targets"]))
                    assert all(project["claims"][i]["state"] == "live" for i in expected)
                    selected = turn.selected if turn else ()
                    if turn is None:
                        outcome = "no-question"
                    elif selected:
                        outcome = "exact" if expected == selected else "wrong"
                    elif getattr(turn, "question", ""):
                        outcome = "asked"
                    else:
                        outcome = "miss" if expected else "quiet"
                    output.writerow([name[:2], h, j, kind, step, " ".join(map(str, expected)),
                                     " ".join(map(str, selected)), outcome,
                                     turn.reason if turn else "no-question"])


if __name__ == "__main__":
    score()
