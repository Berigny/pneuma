"""The decide reference and generator (docs/contracts/decide.md)."""

import copy
import unittest

import make_decide_vectors as gen
import make_grades_vectors as grades_gen
from ref import ROOT, decide, grades, reason

CONTRACT = ROOT / "docs" / "contracts" / "decide.md"
BUILT = {}
R, R2, P1, P2, MODEL1, A1 = gen.R, gen.R2, gen.P1, gen.P2, gen.MODEL1, gen.A1
X, X2, Y, Y2, CR, W1, W2, N1 = gen.X, gen.X2, gen.Y, gen.Y2, gen.CR, gen.W1, gen.W2, gen.N1
S1, S2, S3 = gen.S1, gen.S2, gen.S3
SUP, SUP2, NOTE, NOTE2, T, T2, K1, K2 = gen.SUP, gen.SUP2, gen.NOTE, gen.NOTE2, gen.T, gen.T2, gen.K1, gen.K2
EVIDENCE = decide.load("evidence")
STANDING = decide.load("standing")
RECALL = decide.load("recall")
RC1, RC2, RC3, RC4 = gen.RC[:4]


def build():
    """The generator's files, built once for the whole module."""
    if not BUILT:
        BUILT.update(gen.build())
    return dict(BUILT)


def facts_of(b):
    return {tuple(a) for a in decide.place_facts(b)}


class LaterTest(unittest.TestCase):
    def test_seqs_compare_as_numbers(self):
        self.assertEqual(decide.later([(10, "c"), (9, "b"), (8, "a")]),
                         [("a", "b"), ("a", "c"), ("b", "c")])

    def test_one_item_has_no_pair(self):
        self.assertEqual(decide.later([(5, "a")]), [])
        self.assertEqual(decide.later([]), [])


class StoredDefaultTest(unittest.TestCase):
    def test_through_the_type_list(self):
        rs = decide.load("place")
        self.assertEqual(decide.stored_default(rs, [{"kind": "text"}], []), {"place": "b1", "also": []})
        self.assertEqual(decide.stored_default(rs, gen.IMAGE, []), {"place": "b2", "also": []})
        self.assertEqual(decide.stored_default(rs, [{"kind": "text"}, {"kind": "tool-use"}], []),
                         {"place": "b1", "also": ["b6"]})
        self.assertEqual(decide.stored_default(rs, [{"kind": "text"}, {"kind": "tool-use"}], ["b12"]),
                         {"place": "b12", "also": []})


class FactsTest(unittest.TestCase):
    def test_each_fact_of_section_3_2(self):
        b = gen.batch([gen.act(A1, 4, R, "b6"), gen.model(MODEL1, 5, R, "b7", session=gen.S2),
                       gen.person(P1, 6, R, "b3"), gen.person(P2, 7, R, "b2")], [gen.retract(8, P2)])
        self.assertEqual(facts_of(b), {
            ("default_place", R, "b1"),
            ("person_also", R, A1),
            ("model_claim", R, MODEL1, "b7"),
            ("closed", MODEL1),
            ("other_session", MODEL1),
            ("person_claim", R, P1, "b3"),
            ("person_claim", R, P2, "b2"),
            ("later_claim", P1, P2),
            ("later_also", A1, P1),
            ("later_also", A1, P2),
            ("retracted", P2),
        })
        given = {p.name for p in decide.load("place").predicates if p.given}
        self.assertEqual({a[0] for a in facts_of(b)}, given)

    def test_a_record_of_no_session_is_no_session_s_own(self):
        b = gen.batch([gen.model(MODEL1, 5, R, "b2")], records=[gen.record(R, session=None)])
        self.assertIn(("other_session", MODEL1), facts_of(b))
        b = gen.batch([gen.model(MODEL1, 5, R, "b2")])
        self.assertNotIn(("other_session", MODEL1), facts_of(b))

    def test_an_entry_not_open_closes_the_claim(self):
        b = gen.batch([gen.model(MODEL1, 5, R, "b2", "b7")])
        self.assertIn(("closed", MODEL1), facts_of(b))
        b["open"] = ["b7"]
        self.assertNotIn(("closed", MODEL1), facts_of(b))

    def test_facts_are_sorted_lists(self):
        b = gen.batch([gen.person(P2, 10, R, "b2"), gen.person(P1, 9, R, "b3")])
        got = decide.place_facts(b)
        self.assertEqual(got, sorted(got))
        self.assertIn(["later_claim", P1, P2], got)


class RefusalTest(unittest.TestCase):
    def test_every_code_is_some_case_s(self):
        codes = {c for _, _, problems in gen.REFUSALS for c, _ in problems}
        self.assertEqual(codes, set(decide.ERRORS))

    def test_each_refusal_lists_its_problems(self):
        for name, edit, problems in gen.REFUSALS:
            with self.subTest(name):
                with self.assertRaises(decide.BuildError) as got:
                    decide.place_facts(gen.changed(edit))
                self.assertEqual(got.exception.problems, problems)
                self.assertEqual(got.exception.json(), [{"code": c, "where": w} for c, w in problems])

    def test_a_refused_batch_runs_nothing(self):
        b = gen.changed(lambda b: b["claims"][0].update(seq="05"))
        with self.assertRaises(decide.BuildError):
            decide.decide_place(b)

    def test_a_batch_that_is_no_object(self):
        for value in ([], "batch", None):
            with self.subTest(value=value):
                with self.assertRaises(decide.BuildError) as got:
                    decide.place_facts(value)
                self.assertEqual(got.exception.problems, [("bad-input", "")])

    def test_lists_that_are_no_lists(self):
        b = gen.p2()
        b["records"] = {}
        with self.assertRaises(decide.BuildError) as got:
            decide.place_facts(b)
        self.assertEqual(got.exception.problems[0], ("bad-input", "/records"))

    def test_pointers_escape(self):
        self.assertEqual(decide.pointer("a/b", "c~d", 3), "/a~1b/c~0d/3")

    def test_only_build_errors(self):
        with self.assertRaises(ValueError):
            decide.BuildError([("no-such-code", "/")])
        with self.assertRaises(ValueError):
            decide.BuildError([])


class DecisionTest(unittest.TestCase):
    def test_states_by_fate(self):
        def cand(fate, by=()):
            key = {"overturned": "overturned_by", "outranked": "outranked_by"}.get(fate)
            return {"fate": fate, **({key: list(by)} if key else {})}

        self.assertEqual(decide.state_of(cand("held")), ("in_force", []))
        self.assertEqual(decide.state_of(cand("outranked", ["by-person"])), ("outranked", ["by-person"]))
        for by, state in ((["closed", "retracted"], "refused"), (["other-session", "replaced"], "refused"),
                          (["replaced", "retracted"], "retracted"), (["replaced", "same-as-default"], "replaced"),
                          (["same-as-default"], "same_as_default")):
            with self.subTest(by=by):
                self.assertEqual(decide.state_of(cand("overturned", by)), (state, by))
        with self.assertRaises(ValueError):
            decide.state_of(cand("undecided"))

    def test_p2(self):
        out = decide.decide_place(gen.p2())
        self.assertEqual(out["decision"]["records"], [{
            "record": R, "place": "b3", "source": "person", "claim": P1, "also": [], "also_source": "person",
            "also_act": P1}])
        self.assertEqual(out["decision"]["claims"], [
            {"claim": MODEL1, "state": "outranked", "by": ["by-person"]},
            {"claim": P1, "state": "in_force", "by": []}])
        self.assertEqual(out["decision"]["set"]["id"], "pneuma-rules-place/0")

    def test_the_default_s_entries(self):
        b = gen.batch([], records=[gen.record(R, [{"kind": "text"}, {"kind": "tool-use"}])])
        rec = decide.decide_place(b)["decision"]["records"][0]
        self.assertEqual((rec["place"], rec["source"], rec["also"], rec["also_act"]), ("b1", "default", ["b6"], R))

    def test_entries_in_category_order(self):
        b = gen.batch([gen.act(A1, 5, R, "b12", "b6", "b2")], open_=["b12"])
        self.assertEqual(decide.decide_place(b)["decision"]["records"][0]["also"], ["b2", "b6", "b12"])


class RemovalTest(unittest.TestCase):
    def test_a_refused_removal_is_repaired(self):
        rs = decide.load("place")
        self.assertTrue(reason.check(reason.without(rs, "rule:by-model")))
        cs = decide.repaired(rs, "rule:by-model")
        self.assertIn(("by-person", "by-default"), set(cs.rs.outranks))

    def test_an_idle_part_is_found(self):
        rs = decide.load("place")
        cases = [("P1", decide.place_facts(gen.batch([gen.model(MODEL1, 5, R, "b2")])))]
        idle = {p["part"] for p in decide.removals(rs, cases) if not p["changes"]}
        self.assertIn("overturn:closed", idle)
        self.assertNotIn("rule:by-model", idle)


def evidence_facts_of(b):
    return {tuple(a) for a in decide.evidence_facts(b)}


class EvidenceFactsTest(unittest.TestCase):
    def test_each_fact_of_section_4_2(self):
        b = gen.ev_batch(
            [gen.turn(X, 10, path="paste"), gen.written(N1, 11, session=S1), gen.turn(W1, 12)],
            [gen.turn(Y, 5, session=S2), gen.turn(CR, 6, session=S2), gen.turn(W2, 7, session=S2)],
            [gen.quote(X, Y), gen.cite(N1, Y)], copies=[[CR, W1, W2]], counted=[gen.counted_by(Y, S1)],
            taints=[gen.taint(S1, 8)])
        got = evidence_facts_of(b)
        given = {p.name for p in EVIDENCE.predicates if p.given}
        self.assertEqual({a[0] for a in got}, given)
        self.assertIn(("not_captured", X), got)
        self.assertIn(("unmatched_paste", X), got)
        self.assertIn(("model_written", N1), got)
        self.assertIn(("tainted", X), got)
        self.assertIn(("tainted", N1), got)
        self.assertIn(("already_counted", Y, X), got)
        self.assertIn(("same_path", CR, W1), got)
        self.assertIn(("repeat_path", W1, W2), got)
        # The log's own pair is not decided again.
        self.assertNotIn(("copy_match", CR, W2), got)

    def test_not_captured_and_model_written_never_meet(self):
        for path in gen.decide.PATHS:
            with self.subTest(path):
                got = evidence_facts_of(gen.one_use(reply=gen.turn(X, 10, path=path)))
                self.assertEqual(("not_captured", X) in got, path in ("import", "paste"))
                self.assertNotIn(("model_written", X), got)
        for kind in decide.MODEL_KINDS:
            got = evidence_facts_of(gen.one_use(reply=gen.written(X, 10, kind)))
            self.assertIn(("model_written", X), got)
            self.assertNotIn(("not_captured", X), got)

    def test_a_paste_is_matched_by_a_captured_copy_alone(self):
        def unmatched(*others):
            b = gen.ev_batch([gen.turn(X, 10, path="paste")], list(others), copies=[[X] + [o["id"] for o in others]])
            return ("unmatched_paste", X) in evidence_facts_of(b)

        self.assertTrue(unmatched(gen.turn(W1, 5, path="paste")))
        self.assertTrue(unmatched(gen.turn(W1, 5, path="import")))
        self.assertFalse(unmatched(gen.turn(W1, 5, path="card")))
        self.assertFalse(unmatched(gen.turn(W1, 5, path="import"), gen.turn(W2, 6, path="transcript")))

    def test_taint_from_an_earlier_seq_of_the_session(self):
        for seq, session, tainted in ((9, S1, True), (11, S1, False), (9, S2, False)):
            with self.subTest(seq=seq, session=session):
                got = evidence_facts_of(gen.one_use(taints=[gen.taint(session, seq)]))
                self.assertEqual(("tainted", X) in got, tainted)

    def test_already_counted_by_an_earlier_captured_use(self):
        def counted(first):
            b = gen.ev_batch([first, gen.turn(X2, 11)], [gen.Y_TURN], [gen.quote(first["id"], Y), gen.cite(X2, Y)])
            return ("already_counted", Y, X2) in evidence_facts_of(b)

        self.assertTrue(counted(gen.turn(X, 10)))
        self.assertFalse(counted(gen.turn(X, 10, session=S3)))
        self.assertFalse(counted(gen.turn(X, 10, path="paste")))
        self.assertFalse(counted(gen.written(X, 10, session=S1)))
        # A quote and an id of one record by one reply count as one use.
        b = gen.ev_batch([gen.turn(X, 10)], [gen.Y_TURN], [gen.quote(X, Y), gen.cite(X, Y)])
        self.assertNotIn(("already_counted", Y, X), evidence_facts_of(b))

    def test_verified_only_for_used_records_that_verify(self):
        b = gen.ev_batch([gen.turn(X, 10)], [gen.Y_TURN, gen.turn(Y2, 6, session=S2, verifies=False)],
                         [gen.quote(X, Y), gen.quote(X, Y2)])
        got = evidence_facts_of(b)
        self.assertIn(("verified", Y), got)
        self.assertNotIn(("verified", Y2), got)
        self.assertNotIn(("verified", X), got)


class TaintEventsTest(unittest.TestCase):
    def test_one_event_per_use_of_a_listed_kind(self):
        events = decide.taint_events(EVIDENCE, gen.TOOLS)
        self.assertEqual([e["source"] for e in events], ["web-fetch", "web-search", "outside-tool"])
        self.assertEqual([e["session"] for e in events], gen.TOOL_SESSIONS[:3])
        self.assertEqual(decide.taint_events(EVIDENCE, []), [])

    def test_a_kind_outside_the_enum(self):
        with self.assertRaises(ValueError):
            decide.taint_events(EVIDENCE, [gen.tool_use(S1, 5, "browser")])
        with self.assertRaises(ValueError):
            decide.taint_events(EVIDENCE, [gen.tool_use(S1, 5, "received")])

    def test_a_changed_list_is_another_set(self):
        shipped = reason.digest(EVIDENCE)
        self.assertEqual(reason.digest(gen.with_taint_sources(EVIDENCE, reversed(decide.taint_sources(EVIDENCE)))),
                         shipped)
        self.assertNotEqual(reason.digest(gen.with_taint_sources(EVIDENCE, ["web-fetch"])), shipped)


class EvidenceRefusalTest(unittest.TestCase):
    def test_each_refusal_lists_its_problems(self):
        for name, edit, problems in gen.EVIDENCE_REFUSALS:
            with self.subTest(name):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.evidence_facts(gen.v11_changed(edit))
                self.assertEqual(caught.exception.problems, problems)

    def test_the_base_batch_is_accepted(self):
        self.assertTrue(decide.evidence_facts(gen.v11()))

    def test_a_refused_batch_runs_nothing(self):
        with self.assertRaises(decide.BuildError):
            decide.decide_evidence(gen.v11_changed(lambda b: b.update(read_seq="1")))

    def test_values_that_are_not_their_form(self):
        for value in (None, [], "x", 3):
            with self.subTest(value=value):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.evidence_facts(value)
                self.assertEqual(caught.exception.problems, [("bad-input", "")])
        b = gen.v11()
        b.update(records={}, uses="x", copies=[{}], taints=[[]])
        with self.assertRaises(decide.BuildError) as caught:
            decide.evidence_facts(b)
        self.assertEqual(caught.exception.problems, [("bad-input", "/records"), ("bad-input", "/uses"),
                                                     ("bad-input", "/copies/0"), ("bad-input", "/taints/0")])


class EvidenceDecisionTest(unittest.TestCase):
    def test_items_by_conclusion(self):
        held = [["citation", X, Y, "quote"], ["citation", X2, Y, "id"], ["later_citation", Y, X, "quote"],
                ["later_citation", Y, X2, "id"], ["quote_truth", Y, X], ["witness", CR, W1]]
        self.assertEqual(decide.items_of(held), [
            {"record": X, "gains": ["link", "truth"]},
            {"record": X2, "gains": ["link"]},
            {"record": Y, "gains": ["link", "link", "truth", "care"]},
            {"record": CR, "gains": ["truth"]},
        ])

    def test_uses_in_log_order_of_their_reply(self):
        b = gen.ev_batch([gen.turn(X2, 10), gen.turn(X, 11, session=S3)], [gen.Y_TURN],
                         [gen.cite(X, Y), gen.quote(X, Y), gen.quote(X2, Y)])
        uses = decide.decide_evidence(b)["decision"]["uses"]
        self.assertEqual([(u["reply"], u["how"]) for u in uses], [(X2, "quote"), (X, "quote"), (X, "id")])

    def test_not_verified_has_no_candidate(self):
        out = decide.decide_evidence(gen.one_use(used=gen.turn(Y, 5, session=S2, verifies=False)))
        self.assertEqual(out["run"]["held"], [])
        self.assertEqual(out["decision"]["uses"][0]["citation"], {"state": "not-verified", "by": []})
        self.assertEqual(out["decision"]["items"], [])


def standing_facts_of(b):
    return {tuple(a) for a in decide.standing_facts(b)}


class StandingFactsTest(unittest.TestCase):
    def test_each_fact_of_section_5_2(self):
        b = gen.st_batch([gen.st_turn(T, 4, gen.THIN), gen.st_turn(T2, 5), gen.st_note(NOTE, 6, session=S1),
                          gen.st_sup(SUP, 8, T2)],
                         [gen.contra(K1, 7, NOTE, T)], [gen.retract(9, K1), gen.retract(10, SUP)],
                         [gen.taint(S1, 3)])
        self.assertEqual(standing_facts_of(b), {
            ("supersedes", SUP, T2),
            ("contradicts", NOTE, T),
            ("maker_established", NOTE),
            ("maker_established", SUP),
            ("tainted", NOTE),
            ("retracted", NOTE, T),
            ("retracted", SUP, T2),
            ("thin", T),
        })
        given = {p.name for p in STANDING.predicates if p.given}
        self.assertEqual({a[0] for a in standing_facts_of(b)}, given)

    def test_the_maker_s_own_count_is_its_copies_and_attaches(self):
        def established(c):
            b = gen.st_batch([gen.st_turn(T, 5), gen.st_sup(SUP, 8, T, c)])
            return ("maker_established", SUP) in standing_facts_of(b)

        self.assertFalse(established(gen.UNLIFTED))
        self.assertFalse(established(gen.with_counts(gen.UNLIFTED, copy=1)))
        self.assertFalse(established(gen.with_counts(gen.UNLIFTED, attach=1)))
        self.assertTrue(established(gen.with_counts(gen.UNLIFTED, copy=1, attach=1)))
        self.assertTrue(established(gen.with_counts(gen.UNLIFTED, copy=2)))
        self.assertFalse(established(gen.THIN_MAKER))
        # Three link items, as every Established count needs.
        self.assertFalse(established(gen.counts(4, 2, 1, copy=1, attach=1)))
        rec = decide.standing_records(gen.st_batch([gen.st_sup(SUP, 8, T, gen.UNLIFTED), gen.st_turn(T, 5)]))[SUP]
        self.assertEqual(decide.graded(rec), ("established", "established"))
        self.assertNotIn(decide.maker_grade(rec), ("established", "durable"))

    def test_maker_established_for_makers_only(self):
        b = gen.st_batch([gen.st_turn(T, 5), gen.st_note(NOTE, 6), gen.st_sup(SUP, 8, T)])
        got = standing_facts_of(b)
        self.assertIn(("maker_established", SUP), got)
        self.assertNotIn(("maker_established", NOTE), got)
        self.assertNotIn(("maker_established", T), got)

    def test_thin_for_every_record_counted_and_capped(self):
        b = gen.st_batch([gen.st_turn(T, 4, gen.THIN), gen.st_turn(T2, 5),
                          gen.st_note(NOTE, 6, gen.CAPPED_ESTABLISHED, cap=True),
                          gen.st_note(NOTE2, 7, gen.CAPPED_ESTABLISHED), gen.st_sup(SUP, 8, T, gen.THIN_MAKER)])
        thin = {a[1] for a in standing_facts_of(b) if a[0] == "thin"}
        self.assertEqual(thin, {T, NOTE, SUP})

    def test_taint_from_an_earlier_seq_of_the_session(self):
        for seq, session, tainted in ((6, S1, True), (9, S1, False), (6, S3, False)):
            with self.subTest(seq=seq, session=session):
                b = gen.st_batch([gen.st_turn(T, 5), gen.st_sup(SUP, 8, T, session=S1)],
                                 taints=[gen.taint(session, seq)])
                self.assertEqual(("tainted", SUP) in standing_facts_of(b), tainted)
        b = gen.st_batch([gen.st_turn(T, 5), gen.st_sup(SUP, 8, T)], taints=[gen.taint(S2, 3)])
        self.assertIn(("tainted", T), standing_facts_of(b))
        self.assertNotIn(("tainted", SUP), standing_facts_of(b))

    def test_thin_fact_under_the_three_readings(self):
        self.assertEqual(decide.READINGS, grades_gen.READINGS)
        for counted, cap, want in (("established", True, (True, False, False)), ("thin", True, (True, True, False)),
                                   ("thin", False, (True, True, True)), ("established", False, (False,) * 3),
                                   ("collapsed", True, (False,) * 3)):
            capped = grades.final_grade(counted, {"cap": cap, "demoted": False, "disputed": False})["capped"]
            with self.subTest(counted=counted, cap=cap):
                self.assertEqual(tuple(decide.thin_fact(counted, capped, cap, r) for r in decide.READINGS), want)
        with self.assertRaises(ValueError):
            decide.thin_fact("thin", "thin", False, "strict")

    def test_a_stricter_reading_drops_the_capped_mark(self):
        b = gen.st_batch([gen.st_note(T, 5, gen.CAPPED_ESTABLISHED, cap=True), gen.st_note(NOTE, 6)],
                         [gen.contra(K1, 7, NOTE, T)])
        self.assertIn(["disputed", T], decide.decide_standing(b)["run"]["held"])
        out = decide.decide_standing(b, reading="lowest-level")
        self.assertNotIn(["thin", T], out["facts"])
        self.assertEqual(out["decision"]["contradictions"][0]["state"], "stands")
        self.assertEqual(out["run"]["held"], [["contradiction_stands", NOTE, T]])


class StandingRefusalTest(unittest.TestCase):
    def test_every_code_is_some_case_s(self):
        codes = {c for _, _, problems in gen.STANDING_REFUSALS for c, _ in problems}
        self.assertEqual(codes, set(gen.STANDING_ERRORS))
        self.assertLess(codes, set(decide.ERRORS))

    def test_each_refusal_lists_its_problems(self):
        for name, edit, problems in gen.STANDING_REFUSALS:
            with self.subTest(name):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.standing_facts(gen.w10_changed(edit))
                self.assertEqual(caught.exception.problems, problems)

    def test_the_base_batch_is_accepted(self):
        self.assertTrue(decide.standing_facts(gen.w10()))

    def test_a_refused_batch_runs_nothing(self):
        with self.assertRaises(decide.BuildError):
            decide.decide_standing(gen.w10_changed(lambda b: b.update(read_seq="1")))

    def test_values_that_are_not_their_form(self):
        for value in (None, [], "x", 3):
            with self.subTest(value=value):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.standing_facts(value)
                self.assertEqual(caught.exception.problems, [("bad-input", "")])
        b = gen.w10()
        b.update(records={}, contradictions="x", retractions=[[]], taints=[{}])
        with self.assertRaises(decide.BuildError) as caught:
            decide.standing_facts(b)
        self.assertEqual(caught.exception.problems, [
            ("bad-input", "/records"), ("bad-input", "/contradictions"), ("bad-input", "/retractions/0"),
            ("bad-input", "/taints/0/session"), ("bad-input", "/taints/0/seq"), ("bad-input", "/taints/0/source")])

    def test_counts_that_are_not_their_form(self):
        for value in ("x", ["1"], 1, None):
            with self.subTest(value=value):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.standing_facts(gen.w10_changed(lambda b: b["records"][0].update(counts=value)))
                self.assertEqual(caught.exception.problems, [("bad-input", "/records/0/counts")])
        with self.assertRaises(decide.BuildError) as caught:
            decide.standing_facts(gen.w10_changed(lambda b: b["records"][0]["counts"].update(truth=1)))
        self.assertEqual(caught.exception.problems, [("bad-input", "/records/0/counts/truth")])
        top = str(grades.MAX_COUNT)
        self.assertTrue(decide.standing_facts(gen.w10_changed(
            lambda b: b["records"][0]["counts"].update(setting="0", open=top, intact=top))))
        # Care is one count, so its members together stay within one.
        with self.assertRaises(decide.BuildError) as caught:
            decide.standing_facts(gen.w10_changed(lambda b: b["records"][0]["counts"].update(open=top)))
        self.assertEqual(caught.exception.problems, [("bad-input", "/records/0/counts")])

    def test_a_bad_contradiction_is_still_a_claim(self):
        # A contradiction with a bad note keeps its id, so its retraction is not unknown beside it.
        with self.assertRaises(decide.BuildError) as caught:
            decide.standing_facts(gen.w10_changed(lambda b: b["contradictions"][0].update(note=T2),
                                                  lambda b: b["retractions"].append(gen.retract(10, K1))))
        self.assertEqual(caught.exception.problems, [("bad-input", "/contradictions/0/note")])


class StandingDecisionTest(unittest.TestCase):
    def test_states_by_fate(self):
        b = gen.st_batch([gen.st_turn(T, 4, gen.THIN), gen.st_turn(T2, 5), gen.st_note(NOTE, 6, session=S1),
                          gen.st_note(NOTE2, 7, gen.THIN_MAKER), gen.st_sup(SUP, 10, T2)],
                         [gen.contra(K1, 8, NOTE, T), gen.contra(K2, 9, NOTE2, T)], [gen.retract(11, K1)],
                         [gen.taint(S1, 3)])
        d = decide.decide_standing(b)["decision"]
        self.assertEqual(d["set"]["id"], "pneuma-rules-standing/0")
        self.assertEqual(d["supersessions"], [{"supersession": SUP, "target": T2, "state": "stands", "by": []}])
        self.assertEqual(d["contradictions"], [
            {"contradiction": K1, "note": NOTE, "target": T, "state": "refused", "by": ["retracted", "tainted"]},
            {"contradiction": K2, "note": NOTE2, "target": T, "state": "not-established", "by": []}])

    def test_each_record_s_standing(self):
        b = gen.st_batch([gen.st_turn(T, 5, gen.THIN), gen.st_note(NOTE, 6, gen.CAPPED_THIN, cap=True),
                          gen.st_sup(SUP2, 8, T)], [gen.contra(K1, 7, NOTE, T)])
        self.assertEqual(decide.decide_standing(b)["decision"]["records"], [
            {"record": SUP2, "cap": False, "demoted": False, "disputed": False},
            {"record": NOTE, "cap": True, "demoted": False, "disputed": False},
            {"record": T, "cap": False, "demoted": True, "disputed": False}])

    def test_supersessions_and_contradictions_in_log_order(self):
        b = gen.st_batch([gen.st_turn(T, 4), gen.st_note(NOTE, 5), gen.st_sup(SUP2, 6, T), gen.st_sup(SUP, 9, T)],
                         [gen.contra(K2, 7, NOTE, T)])
        d = decide.decide_standing(b)["decision"]
        self.assertEqual([x["supersession"] for x in d["supersessions"]], [SUP2, SUP])
        self.assertEqual([x["contradiction"] for x in d["contradictions"]], [K2])


def recall_facts_of(b):
    return {tuple(a) for a in decide.recall_facts(b)}


class RecallFactsTest(unittest.TestCase):
    def test_each_fact_of_section_6_2(self):
        b = gen.rc_batch([gen.rc(RC1, 1, grade="thin", age=1, path="paste", erased=True, verifies=False),
                          gen.rc(RC2, 2, matches=False), gen.rc(RC3, 3, in_scope=False)],
                         gen.rc_query(place="b0", out_of_scope=True, unknown_terms=True))
        self.assertEqual(recall_facts_of(b), {
            ("in_scope", RC1),
            ("in_scope", RC2),
            ("state", RC1, "rolled-off"),
            ("state", RC1, "unmatched-paste"),
            ("state", RC1, "erased"),
            ("matches", RC1),
            ("matches", RC3),
            ("verified", RC2),
            ("verified", RC3),
            ("out_of_scope",),
            ("unknown_place",),
            ("unknown_terms",),
        })
        given = {p.name for p in RECALL.predicates if p.given}
        self.assertEqual({a[0] for a in recall_facts_of(b)}, given)

    def test_a_plain_query_writes_no_reason(self):
        b = gen.rc_batch([gen.rc(RC1, 1)])
        self.assertEqual(recall_facts_of(b), {("in_scope", RC1), ("matches", RC1), ("verified", RC1)})

    def test_the_decay_windows_edges(self):
        w = decide.decay_windows()
        for grade, age, ticks, want in (("thin", 0, 0, []), ("thin", 1, 0, ["rolled-off"]),
                                        ("disputed", 1, 0, []), ("disputed", 2, 0, ["expired"]),
                                        ("established", 9, 2, []), ("established", 9, 3, ["faded"]),
                                        ("thin", 0, 9, []), ("durable", 1000, 9, []),
                                        ("collapsed", 0, 0, ["collapsed"])):
            with self.subTest(grade=grade, age=age, ticks=ticks):
                self.assertEqual(decide.recall_states(grade, age, ticks, None, False, w), want)

    def test_every_state_that_holds_in_the_enum_s_order(self):
        w = decide.decay_windows()
        self.assertEqual(decide.recall_states("collapsed", 0, 0, False, True, w),
                         ["collapsed", "unmatched-paste", "erased"])
        self.assertEqual(decide.recall_states("thin", 1, 0, False, False, w), ["rolled-off", "unmatched-paste"])
        self.assertEqual(decide.recall_states("established", 0, 0, True, False, w), [])
        self.assertEqual(dict(RECALL.enums)["state"], gen.SKIPS)
        self.assertEqual(set(decide.GRADE_STATES.values()) | {"unmatched-paste", "erased"}, set(gen.SKIPS))

    def test_the_state_is_read_at_the_run_s_period(self):
        # A Thin record written in the run's period is in recall, and one
        # period earlier has rolled off: the age is now less the write.
        for age, want in ((0, set()), (1, {("state", RC1, "rolled-off")})):
            with self.subTest(age=age):
                got = recall_facts_of(gen.rc_batch([gen.rc(RC1, 1, grade="thin", age=age)]))
                self.assertEqual({a for a in got if a[0] == "state"}, want)

    def test_only_a_paste_or_import_is_unmatched(self):
        for path, matched, want in (("paste", False, True), ("import", False, True), ("paste", True, False),
                                    ("hook-stop", False, False)):
            with self.subTest(path=path, matched=matched):
                b = gen.rc_batch([gen.rc(RC1, 1, path=path, matched=matched)])
                self.assertEqual(("state", RC1, "unmatched-paste") in recall_facts_of(b), want)

    def test_an_unknown_place(self):
        for place_, includes, open_, want in ((None, None, [], False), ("b0", None, [], True),
                                              ("b27", None, [], True), ("x", None, [], True),
                                              ("b7", None, [], True), ("b7", None, ["b7"], False),
                                              ("b2", None, [], False), (None, "b2", [], False),
                                              (None, "b7", ["b7"], True), (None, "b0", [], True),
                                              ("b7", "b1", ["b7"], False), ("b7", "b9", ["b7"], True)):
            with self.subTest(place=place_, includes=includes, open=open_):
                b = gen.rc_batch([], gen.rc_query(place=place_, includes=includes), open_=open_)
                self.assertEqual(("unknown_place",) in recall_facts_of(b), want)


class RecallRefusalTest(unittest.TestCase):
    def test_every_code_is_some_case_s(self):
        codes = {c for _, _, problems in gen.RECALL_REFUSALS for c, _ in problems}
        self.assertEqual(codes, set(gen.RECALL_ERRORS))
        self.assertLess(codes, set(decide.ERRORS))

    def test_each_refusal_lists_its_problems(self):
        for name, edit, problems in gen.RECALL_REFUSALS:
            with self.subTest(name):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.recall_facts(gen.l10_changed(edit))
                self.assertEqual(caught.exception.problems, problems)

    def test_the_base_batch_is_accepted(self):
        self.assertTrue(decide.recall_facts(gen.l10()))

    def test_a_refused_batch_runs_nothing(self):
        with self.assertRaises(decide.BuildError):
            decide.decide_recall(gen.l10_changed(lambda b: b.update(read_seq="1")))

    def test_values_that_are_not_their_form(self):
        for value in (None, [], "x", 3):
            with self.subTest(value=value):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.recall_facts(value)
                self.assertEqual(caught.exception.problems, [("bad-input", "")])
        b = gen.l10()
        b.update(open="b7", query=[], records=[[]])
        with self.assertRaises(decide.BuildError) as caught:
            decide.recall_facts(b)
        self.assertEqual(caught.exception.problems, [
            ("bad-input", "/open"), ("bad-input", "/query"), ("bad-input", "/records/0")])

    def test_the_largest_periods(self):
        top = str(grades.SAFE_INT)
        b = gen.l10_changed(lambda b: b.update(now=top), lambda b: b["records"][0].update(written=top, ticks=top))
        self.assertTrue(decide.recall_facts(b))


class RecallDecisionTest(unittest.TestCase):
    def test_results_by_fate(self):
        b = gen.rc_batch([gen.rc(RC1, 1), gen.rc(RC2, 2, matches=False), gen.skipped_rc(RC3, 3, "erased"),
                          gen.rc(RC4, 4, in_scope=False)])
        d = decide.decide_recall(b)["decision"]
        self.assertEqual(d["set"]["id"], "pneuma-rules-recall/0")
        self.assertEqual(d["records"], [
            {"record": RC1, "result": "hit", "by": []},
            {"record": RC2, "result": "eligible", "by": []},
            {"record": RC3, "result": "skipped", "by": ["erased"]},
            {"record": RC4, "result": "out-of-scope", "by": []}])
        self.assertEqual((d["abstain"], d["reasons"]), (None, []))

    def test_reasons_in_the_set_s_order(self):
        b = gen.rc_batch([gen.rc(RC1, 1, verifies=False)],
                         gen.rc_query(place="b7", out_of_scope=True, unknown_terms=True))
        d = decide.decide_recall(b)["decision"]
        self.assertEqual((d["abstain"], d["reasons"]), ("out-of-scope", list(gen.ABSTAIN_ORDER)))
        order = list(reversed(gen.ABSTAIN_ORDER))
        cs = reason.compile_set(gen.with_abstain_order(RECALL, order))
        d = decide.decide_recall(b, cs)["decision"]
        self.assertEqual((d["abstain"], d["reasons"]), ("no-match", order))

    def test_several_none_verified_candidates_are_one_reason(self):
        b = gen.rc_batch([gen.rc(RC1, 1, verifies=False), gen.rc(RC2, 2, verifies=False)])
        d = decide.decide_recall(b)["decision"]
        self.assertEqual((d["abstain"], d["reasons"]), ("none-verified", ["none-verified", "no-match"]))
        self.assertEqual([x["result"] for x in d["records"]], ["eligible", "eligible"])

    def test_a_skipped_match_is_no_reason(self):
        b = gen.rc_batch([gen.skipped_rc(RC1, 1, "faded", verifies=False)])
        d = decide.decide_recall(b)["decision"]
        self.assertEqual((d["abstain"], d["reasons"]), ("no-match", ["no-match"]))


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual(list(files), ["place.json", "evidence.json", "standing.json", "recall.json"])
        cases = files["place.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 42)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 20)
        self.assertEqual(len(cases), 63)
        cases = files["evidence.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 42)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 26)
        self.assertEqual(sum("hash" in c["expect"] for c in cases), 9)
        self.assertEqual(sum("taints" in c["expect"] for c in cases), 3)
        self.assertEqual(len(cases), 81)
        cases = files["standing.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 25)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 33)
        self.assertEqual(sum("parts" in c["expect"] for c in cases), 1)
        self.assertEqual(len(cases), 59)
        cases = files["recall.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 47)
        self.assertEqual(sum(len(c["input"].get("why_not", [])) for c in cases), 28)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 29)
        self.assertEqual(sum("parts" in c["expect"] for c in cases), 1)
        self.assertEqual(sum("hash" in c["expect"] for c in cases), 6)
        self.assertEqual(len(cases), 83)

    def test_v9_is_v1(self):
        cases = {c["name"]: c for c in build()["evidence.json"]["cases"]}
        self.assertEqual(cases["V9"]["expect"], cases["V1"]["expect"])
        self.assertEqual(cases["V9"]["input"], cases["V1"]["input"])

    def test_a_wrong_outcome_fails_the_build(self):
        saved = copy.deepcopy(gen.EVIDENCE_CASES)
        try:
            name, about, b, why_not, uses, copies, items = gen.EVIDENCE_CASES[0]
            key = next(iter(uses))
            gen.EVIDENCE_CASES[0] = (name, about, b, why_not, {key: (gen.ADMITTED, gen.refused("tainted"),
                                                                     gen.refused("tainted"))}, copies, None)
            with self.assertRaises(gen.Failed):
                gen.build_evidence()
        finally:
            gen.EVIDENCE_CASES[:] = saved

    def test_a_wrong_standing_fails_the_build(self):
        saved = copy.deepcopy(gen.STANDING_CASES)
        try:
            name, about, b, why_not, sups, contras, marks, finals = gen.STANDING_CASES[0]
            gen.STANDING_CASES[0] = (name, about, b, why_not, sups, contras, marks, {T: ("established", "thin")})
            with self.assertRaises(gen.Failed):
                gen.build_standing()
        finally:
            gen.STANDING_CASES[:] = saved

    def test_a_wrong_result_fails_the_build(self):
        saved = copy.deepcopy(gen.RECALL_CASES)
        try:
            name, about, b, why_not, results, abstain, reasons = gen.RECALL_CASES[0]
            gen.RECALL_CASES[0] = (name, about, b, why_not, dict(results, **{RC1: gen.HIT}), abstain, reasons)
            with self.assertRaises(gen.Failed):
                gen.build_recall()
        finally:
            gen.RECALL_CASES[:] = saved

    def test_a_wrong_abstain_fails_the_build(self):
        saved = copy.deepcopy(gen.RECALL_CASES)
        try:
            i = next(i for i, c in enumerate(gen.RECALL_CASES) if c[0] == "L7-none-verified")
            name, about, b, why_not, results, abstain, reasons = gen.RECALL_CASES[i]
            gen.RECALL_CASES[i] = (name, about, b, why_not, results, "no-match", reasons)
            with self.assertRaises(gen.Failed):
                gen.build_recall()
        finally:
            gen.RECALL_CASES[:] = saved

    def test_an_order_the_set_does_not_give_fails_the_build(self):
        saved = list(gen.ABSTAIN_ORDERS)
        try:
            name, order = gen.ABSTAIN_ORDERS[0]
            gen.ABSTAIN_ORDERS[0] = (name, gen.swapped(order, 0))
            with self.assertRaises(gen.Failed):
                gen.build_recall()
        finally:
            gen.ABSTAIN_ORDERS[:] = saved

    def test_a_switch_unlike_the_grades_one_fails_the_build(self):
        saved = grades_gen.thin_fact
        try:
            grades_gen.thin_fact = lambda counted, capped, cap, reading="default": counted == "thin"
            with self.assertRaises(gen.Failed):
                gen.build_standing()
        finally:
            grades_gen.thin_fact = saved

    def test_p6_is_p3(self):
        cases = {c["name"]: c for c in build()["place.json"]["cases"]}
        self.assertEqual(cases["P6"]["expect"], cases["P3"]["expect"])
        self.assertNotEqual(cases["P6"]["input"], cases["P3"]["input"])

    def test_a_wrong_claim_fails_the_build(self):
        saved = copy.deepcopy(gen.CASES)
        try:
            name, about, b, why_not, places, states, replaced = gen.CASES[0]
            gen.CASES[0] = (name, about, b, why_not, places, {MODEL1: ("refused", ["closed"])}, replaced)
            with self.assertRaises(gen.Failed):
                gen.build_place()
        finally:
            gen.CASES[:] = saved

    def test_contract_tables_match(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        self.assertEqual(gen.contract_problems(markdown, build()), [])

    def test_contract_table_drift_is_caught(self):
        markdown = CONTRACT.read_text(encoding="utf-8")
        files = build()
        plants = {
            "a code dropped": ("| `bad-also` | An \"also\" entry", "| `bad-entry` | An \"also\" entry"),
            "a code whose case gives another": ("| P11-repeated-seq |", "| P11-repeated-id |"),
            "the code table missing": ("| Code | Meaning |", "| Error | Meaning |"),
            "states out of order": ("| `replaced` | Overturned by `replaced`", "| `superseded` | Overturned by"),
            "a state whose case does not give it": ("| `retracted` | Overturned by `retracted`, and by neither "
                                                    "refusal | P4 |",
                                                    "| `retracted` | Overturned by `retracted`, and by neither "
                                                    "refusal | P1 |"),
            "the state table missing": ("| State | Meaning |", "| Status | Meaning |"),
            "a fact dropped": ("| `other_session` | claim |", "| `session_of` | claim |"),
            "the fact table missing": ("| Fact | Arguments |", "| Atom | Arguments |"),
            "a part whose case does not change": ("| `overturn:same-as-default` | P8 |",
                                                  "| `overturn:same-as-default` | P9 |"),
            "a part dropped": ("| `rule:later-replaces` | P3 | none |\n", ""),
            "the part table missing": ("| Part | A case", "| Piece | A case"),
            "an evidence code dropped": ("| `repeated-seq` | A seq another record or taint event",
                                         "| `bad-seq` | A seq another record or taint event"),
            "an evidence code whose case gives another": ("| V11-after-read |", "| V11-repeated-seq |"),
            "the evidence code table missing": ("| Evidence code |", "| Evidence error |"),
            "an evidence fact dropped": ("| `repeat_path` | reply, copy |", "| `path_repeat` | reply, copy |"),
            "the evidence fact table missing": ("| Evidence fact |", "| Evidence atom |"),
            "outcomes out of order": ("| `refused` | Overturned, `by` naming every overturn condition that matched "
                                      "| V3 |",
                                      "| `overturned` | Overturned, `by` naming every overturn condition that "
                                      "matched | V3 |"),
            "an outcome whose case does not give it": ("| `outranked` | Outranked, `by` naming the rules that "
                                                       "outranked it: an id beside a quote of the same record | "
                                                       "V1-and-id |",
                                                       "| `outranked` | Outranked, `by` naming the rules that "
                                                       "outranked it: an id beside a quote of the same record | "
                                                       "V1 |"),
            "the outcome table missing": ("| Outcome | Meaning |", "| Fate | Meaning |"),
            "an evidence part whose case does not change": ("| `overturn:tainted` | V3 |",
                                                            "| `overturn:tainted` | V4 |"),
            "an evidence part dropped": ("| `rule:copy-witnesses` | V7 | none |\n", ""),
            "the evidence part table missing": ("| Evidence part |", "| Evidence piece |"),
            "a standing code dropped": ("| `unknown-claim` | A retraction of no supersession",
                                        "| `unknown-retraction` | A retraction of no supersession"),
            "a standing code whose case gives another": ("| W10-after-read |", "| W10-repeated-seq |"),
            "the standing code table missing": ("| Standing code |", "| Standing error |"),
            "a standing fact dropped": ("| `maker_established` | maker |", "| `maker_counted` | maker |"),
            "the standing fact table missing": ("| Standing fact |", "| Standing atom |"),
            "standing states out of order": ("| `not-established` | No candidate", "| `unestablished` | No candidate"),
            "a standing state whose case does not give it": ("matched, `tainted` and `retracted` | W8 |",
                                                             "matched, `tainted` and `retracted` | W1 |"),
            "the standing state table missing": ("| Standing state |", "| Standing fate |"),
            "a stricter reading's grade changed": ("| `W5-capped-thin` | `disputed` | `disputed` | `thin` |",
                                                   "| `W5-capped-thin` | `disputed` | `thin` | `thin` |"),
            "a stricter reading's case dropped": ("| `W5-capped` | `disputed` | `thin` | `thin` |\n", ""),
            "the standing case table missing": ("| Standing case |", "| Standing reading |"),
            "a standing part whose case does not change": ("| `overturn:retracted` | W3 |",
                                                           "| `overturn:retracted` | W8 |"),
            "a standing part dropped": ("| `rule:demote` | W1 | none |\n", ""),
            "the standing part table missing": ("| Standing part |", "| Standing piece |"),
            "a recall code dropped": ("| `repeated-id` | An id another record of the batch has | L10-repeated-id |",
                                      "| `bad-id` | An id another record of the batch has | L10-repeated-id |"),
            "a recall code whose case gives another": ("| L10-repeated-seq |", "| L10-repeated-id |"),
            "the recall code table missing": ("| Recall code |", "| Recall error |"),
            "a recall fact dropped": ("| `unknown_terms` | none |", "| `unknown_words` | none |"),
            "the recall fact table missing": ("| Recall fact |", "| Recall atom |"),
            "results out of order": ("| `hit` | Held eligible, and the run holds", "| `found` | Held eligible, and "
                                     "the run holds"),
            "a result whose case does not give it": ("or does not verify | L7-none-verified |",
                                                     "or does not verify | L1 |"),
            "the result table missing": ("| Recall result |", "| Recall fate |"),
            "abstain reasons out of order": ("| `out-of-scope` | The query names a scope the caller cannot read | "
                                             "L7-out-of-scope |\n| `unknown-place` | The query's place or mode is "
                                             "unknown (6.2) | L7-unknown-place |",
                                             "| `unknown-place` | The query's place or mode is unknown (6.2) | "
                                             "L7-unknown-place |\n| `out-of-scope` | The query names a scope the "
                                             "caller cannot read | L7-out-of-scope |"),
            "an abstain reason whose case does not give it": ("does not know | L7-unknown-terms |",
                                                              "does not know | L7-unknown-place |"),
            "the abstain reason table missing": ("| Abstain reason |", "| Abstain cause |"),
            "a recall part whose case does not change": ("| `overturn:erased` | L6 |", "| `overturn:erased` | L5 |"),
            "a recall part dropped": ("| `rule:hit` | L7-hit | `unknown-predicate` |\n", ""),
            "the recall part table missing": ("| Recall part |", "| Recall piece |"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.contract_problems(markdown.replace(old, new), files))


if __name__ == "__main__":
    unittest.main()
