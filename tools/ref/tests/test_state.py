"""The state reference and generator (docs/contracts/state.md)."""

import io
import os
import unittest
from pathlib import Path
from unittest import mock

import make_state_vectors as gen
from ref import ROOT, decide, profile, reason, state

CONTRACT = ROOT / "docs" / "contracts" / "state.md"


def logged(fn, name="test"):
    L = gen.Log(name)
    fn(L)
    return L


class SpineTest(unittest.TestCase):
    def test_the_spine_s_counts_scores_and_events(self):
        L = logged(gen.h1_spine)
        self.assertEqual([L.view(x)["score"] for x in ("A", "B", "C")], ["60", "120", "48"])
        self.assertEqual(L.view("B")["place"], {"place": "b1", "also": ["b6"], "source": "default"})
        self.assertEqual(L.written[-1], [("B", "promoted"), ("C", "written")])

    def test_a_fold_from_scratch_equals_the_fold_one_item_at_a_time(self):
        L = logged(gen.h15_supersession)
        for at in (5, 17, 31, len(L.items)):
            scratch = state.State.as_of(L.items, at, L.state.shipped)
            again = state.State(L.state.shipped)
            for item in L.items[:at]:
                again.apply(item)
            self.assertEqual([scratch.record(r) for r in scratch.records()],
                             [again.record(r) for r in again.records()])
            self.assertEqual(scratch.made(), again.made())


class DueTest(unittest.TestCase):
    def test_written_events_leave_none_due(self):
        L = logged(gen.h28_fade)
        st = L.state
        self.assertEqual(st.due_events(st.head_period()), [])
        self.assertEqual(st.due_events(st.head_period()), [])

    def test_due_events_read_at_the_head_with_the_deterministic_at(self):
        L = gen.Log("due")
        L.setting()
        with L.batch():
            L.prompt("Ap", "s1")
            L.turn("A", "s1", prompt="Ap")
        events = [i for i in L.items if i["record"]["kind"] == "grade"]
        self.assertEqual([i["record"]["content"]["inline"]["event"] for i in events], ["written"])
        e = events[0]["record"]
        read = int(e["data"]["read"])
        self.assertEqual(read, int(events[0]["seq"]) - 1)
        self.assertEqual(e["at"], profile.deterministic_at(profile.parse_at(L.items[read - 1]["received_at"])))
        self.assertEqual(profile.check(profile.to_object(e)), [])
        self.assertNotEqual(L.items[read - 1]["received_at"], events[0]["received_at"])

    def test_a_relink_and_its_recount_are_one_list_read_at_the_head(self):
        L = logged(gen.h26_link_retired)
        batch = [i for i in L.items if i["received_at"] == L.items[-1]["received_at"]]
        got = [(i["record"]["kind"], i["record"]["content"]["inline"].get("event")) for i in batch]
        self.assertEqual(got, [("link", None), ("grade", "demoted")])
        first = int(batch[0]["seq"])
        # Both read at the seq before the batch, so neither reads inside its
        # own write batch, and both were the one list due there.
        self.assertEqual({i["record"]["data"]["read"] for i in batch}, {str(first - 1)})
        before = state.State.as_of(L.items, first - 1, L.state.shipped)
        self.assertEqual(state.seal_all(before.due_events(before.head_period())), [i["id"] for i in batch])
        self.assertEqual(L.state.due_events(L.state.head_period()), [])

    def test_a_link_logged_after_its_record_s_write_batch_lifts_the_cap(self):
        L = logged(gen.h49_note_linked_in_its_batch)
        pair = ",".join(L.label(x) for x in sorted((L.ids["N"], L.ids["U1"])))
        self.assertEqual(L.written[-1], [("N", "written"), (pair, "confirmed"), ("U1", "promoted"),
                                         ("N", "promoted")])
        # Folded in the head's write batch, N's own, the list's link would be
        # an item of that batch and keep N capped: N's promotion would be
        # due only after the list is written.
        apply = state.State.apply
        with mock.patch.object(state.State, "apply", lambda self, item, own=False: apply(self, item)):
            with self.assertRaisesRegex(gen.Failed, "events still due after the batch of due events"):
                logged(gen.h49_note_linked_in_its_batch)

    def test_another_period_is_refused(self):
        L = logged(gen.h1_spine)
        with self.assertRaises(state.StateError) as got:
            L.state.due_events(L.state.head_period() + 1)
        self.assertEqual(got.exception.code, "bad-period")
        with self.assertRaises(state.StateError) as got:
            state.State().due_events(0)
        self.assertEqual(got.exception.code, "bad-period")


class RefusalTest(unittest.TestCase):
    def test_every_refusal_but_a_failed_run_is_a_case_s(self):
        cases = gen.refused_cases()
        self.assertEqual({c["error"] for c in cases}, set(state.ERRORS) - {"run-failed"})

    def test_a_refused_item_leaves_the_fold_as_it_was(self):
        L = logged(gen.h1_spine)
        before = [L.state.record(r) for r in L.state.records()]
        rec = dict(L.items[-1]["record"])
        item = {"seq": str(len(L.items) + 1), "received_at": L.now(), "id": profile.seal(rec)[0], "record": rec}
        with self.assertRaises(state.StateError) as got:
            L.state.apply(item)
        self.assertEqual(got.exception.code, "bad-record")
        self.assertEqual([L.state.record(r) for r in L.state.records()], before)
        self.assertEqual(L.state.head, len(L.items))

    def test_an_erasure_names_a_graded_record_or_a_prompt(self):
        # Reading 56: the person may erase a prompt's text as well, and the
        # fold takes its erasure, which counts nothing; an erasure of any
        # other kind is refused.
        L = logged(gen.h1_spine)
        before = [L.state.record(r) for r in L.state.records()]
        L.erase("Ap")
        self.assertIn(L.ids["Ap"], L.state._erased())
        self.assertEqual([L.state.record(r) for r in L.state.records()], before)
        rec = {"kind": "erasure", "subject": {"type": "record", "key": L.items[-1]["id"]},
               "actor": {"kind": "human", "id": gen.PERSON}, "at": L.now(), "prev": [],
               "content": {"inline": {"generation": "1", "remains": ["entry", "object"], "removed": ["blob"],
                                      "copies": [], "kept": []}}, "data": {}}
        item = {"seq": str(len(L.items) + 1), "received_at": L.now(), "id": profile.seal(rec)[0], "record": rec}
        with self.assertRaises(state.StateError) as got:
            L.state.apply(item)
        self.assertEqual(got.exception.code, "unknown-record")

    def test_an_erasure_reapplied_event_names_an_erasure(self):
        # Reading 60: an erasure-reapplied event names a tombstone, and an
        # event naming any other record is refused.
        L = logged(gen.h1_spine)
        L.erase("Ap")
        tombstone = L.items[-1]["id"]

        def reapplied(subject):
            rec = {"kind": "erasure-reapplied", "subject": {"type": "record", "key": subject},
                   "actor": {"kind": "service", "id": profile.SERVICE}, "at": L.now(), "prev": [],
                   "content": {"inline": {"seq": "1", "size": "1"}}, "data": {}}
            return {"seq": str(len(L.items) + 1), "received_at": L.now(), "id": profile.seal(rec)[0], "record": rec}

        with self.assertRaises(state.StateError) as got:
            L.state.apply(reapplied(L.ids["B"]))
        self.assertEqual(got.exception.code, "unknown-record")
        L.state.apply(reapplied(tombstone))


class ReadingTest(unittest.TestCase):
    def test_a_stricter_reading_drops_the_capped_mark(self):
        L = logged(gen.h21_capped_marked)
        n2 = L.ids["N2"]
        grades_of = {}
        for reading in decide.READINGS:
            st = state.State.as_of(L.items, len(L.items), state.Shipped(reading=reading))
            grades_of[reading] = st.record(n2)["grade"]
        self.assertEqual(grades_of, {"default": "disputed", "lowest-level": "thin", "cap-wins": "thin"})

    def test_removing_an_item_never_counts_it(self):
        L = logged(gen.h1_spine)
        st = state.State.as_of(L.items, len(L.items), state.Shipped(without="next-prompt"))
        self.assertEqual([n for n, _ in st.record(L.ids["A"])["items"]["adaptation"]], ["setting"])
        with self.assertRaises(ValueError):
            state.Shipped(without="no-such-item")


class DayTest(unittest.TestCase):
    """The fold counts "once per record per day" by the profile's day_of,
    so a shipped evidence set whose day_secs is another day, or none, is
    refused (decide.md, reading 69)."""

    def shipped_with(self, line):
        text = (ROOT / "rules" / "evidence.toml").read_text(encoding="utf-8")
        self.assertEqual(text.count("day_secs = 86400\n"), 1)
        planted = reason.parse_toml(text.replace("day_secs = 86400\n", line))
        load = decide.load
        with mock.patch.object(decide, "load", lambda name, *a: planted if name == "evidence" else load(name, *a)):
            return state.Shipped()

    def test_the_evidence_set_s_day_is_the_profile_s(self):
        self.assertEqual(dict(self.shipped_with("day_secs = 86400\n").sets["evidence"].rs.params)["day_secs"],
                         ("integer", profile.DAY_SECS))
        for line in ("day_secs = 86401\n", "day_secs = 86399\n", "day_secs = 0\n", 'day_secs = "86400"\n', ""):
            with self.subTest(line), self.assertRaises(ValueError):
                self.shipped_with(line)


class FilesTest(unittest.TestCase):
    """The only files the reference reads are the shipped sets under rules/
    and the schema files under schemas/pneuma/, and its docstring and the
    contract's Files row say so."""

    def test_the_fold_reads_only_the_files_its_docstring_names(self):
        L = logged(gen.h1_spine)
        opened, listed = [], []
        real = io.open

        def noted(file, *args, **kwargs):
            opened.append(Path(os.fspath(file)).resolve().relative_to(ROOT).as_posix())
            return real(file, *args, **kwargs)

        with mock.patch("builtins.open", noted), mock.patch("io.open", noted):
            st = state.State(state.Shipped())
            for item in L.items:
                st.apply(item)
                listed += st.due_events(st.head_period())
        self.assertTrue(listed)
        want = {f"rules/{n}.toml" for n in decide.SETS} | {f"schemas/pneuma/{k}@1.json" for k in profile.KINDS}
        self.assertEqual(len(want), 6 + 25)
        self.assertEqual(set(opened), want)
        row = next(line for line in CONTRACT.read_text(encoding="utf-8").splitlines()
                   if line.startswith("| `tools/ref/state.py` |"))
        for folder in sorted({f.rsplit("/", 1)[0] + "/" for f in opened}):
            with self.subTest(folder):
                self.assertIn(folder, state.__doc__)
                self.assertIn(f"`{folder}`", row)


class ContractTest(unittest.TestCase):
    def test_the_contract_s_tables_match_and_a_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        files = {"refused.json": gen.envelope("section 3.2", gen.refused_cases())}
        gen.BUILT["readings"] = [["H21-capped-marked", "N2", "disputed", "thin", "thin"]]
        gen.BUILT["ablation"] = [[f"{f}: {n}", c] for f, n, c in (
            (r[0].split(": ")[0], r[0].split(": ")[1], r[1]) for r in
            ([gen.code(x) for x in row[:2]] for row in gen.table_rows(markdown, "Part")))]
        self.assertEqual(gen.contract_problems(markdown, files), [])
        drifted = markdown.replace("| `seq-order` |", "| `bad-record` |", 1)
        self.assertEqual(len(gen.contract_problems(drifted, files)), 2)
        drifted = markdown.replace("| `H21-capped-marked` | `N2` |", "| `H21-capped-marked` | `N` |")
        self.assertEqual(len(gen.contract_problems(drifted, files)), 1)


if __name__ == "__main__":
    unittest.main()
