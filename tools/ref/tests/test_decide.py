"""The decide reference and generator (docs/contracts/decide.md)."""

import copy
import dataclasses
import random
import unittest
from unittest import mock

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
LINKS = decide.load("links")
LA, LB, LC, LD, LF = gen.LA, gen.LB, gen.LC, gen.LD, gen.LF
KP1, KP2, KP3 = gen.KP1, gen.KP2, gen.KP3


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


def claim_id(i):
    return "sha256:" + f"{0xe000 + i:064x}"


class ModelClaimsTest(unittest.TestCase):
    """A record takes at most MODEL_CLAIMS model claims (section 3.1;
    reading 73)."""

    def crowded(self, n, r=R, **kw):
        return [gen.model(claim_id(i), 1 + i, r, "b7", session=S2, **kw) for i in range(n)]

    def test_a_model_claim_past_the_256th_is_refused(self):
        claims = self.crowded(decide.MODEL_CLAIMS + 2)
        claims[3]["session"] = S1
        b = gen.batch(claims[:1] + [gen.person(P1, 300, R, "b3")] + claims[1:],
                      [gen.retract(301, claim_id(0))])
        with self.assertRaises(decide.BuildError) as got:
            decide.place_facts(b)
        self.assertEqual(got.exception.problems, [("bad-input", "/claims/257/record"),
                                                  ("bad-input", "/claims/258/record")])

    def test_the_bound_is_per_record_and_counts_no_person_s_claim(self):
        claims = self.crowded(decide.MODEL_CLAIMS)
        claims.append(gen.model(MODEL1, 500, R2, "b2"))
        claims += [gen.person(claim_id(1000 + i), 600 + i, R, "b3") for i in range(3)]
        b = gen.batch(claims, records=[gen.record(R), gen.record(R2)])
        self.assertIn(("model_claim", R2, MODEL1, "b2"), facts_of(b))

    def test_without_the_bound_one_record_passes_max_facts(self):
        pairs = sum(1 for _ in decide.later([(i, claim_id(i)) for i in range(448)]))
        self.assertGreater(pairs, dict(decide.load("place").limits)["max_facts"])
        with self.assertRaises(decide.BuildError):
            decide.place_facts(gen.batch(self.crowded(448)))

    def test_the_person_s_claim_wins_beside_the_most_model_claims(self):
        """256 model claims of another session, closed and retracted, and
        300 of the person's claims and acts, each closed and retracted but
        the last, which is in force: the run stays within the limits."""
        claims = self.crowded(decide.MODEL_CLAIMS)
        for i in range(299):
            seq = 1000 + i
            claims.append(gen.act(claim_id(1000 + i), seq, R, "b7") if i % 2 else
                          gen.person(claim_id(1000 + i), seq, R, "b7"))
        retractions = [gen.retract(2000 + i, c["id"]) for i, c in enumerate(claims)]
        claims.append(gen.person(P1, 3000, R, "b3"))
        out = decide.decide_place(gen.batch(claims, retractions))
        limits = dict(decide.load("place").limits)
        self.assertLessEqual(len(out["facts"]), limits["max_facts"])
        self.assertEqual([(x["place"], x["source"], x["claim"]) for x in out["decision"]["records"]],
                         [("b3", "person", P1)])


class SeqRangeTest(unittest.TestCase):
    BUILDERS = [("place", gen.p2, decide.place_facts, ("claims", 0, "seq")),
                ("evidence", gen.v11, decide.evidence_facts, ("records", 0, "seq")),
                ("standing", gen.w10, decide.standing_facts, ("records", 1, "seq")),
                ("recall", gen.l10, decide.recall_facts, ("records", 1, "seq")),
                ("links", gen.n9, decide.links_facts, ("records", 4, "seq"))]

    def problems(self, facts, b):
        with self.assertRaises(decide.BuildError) as got:
            facts(b)
        return got.exception.problems

    def test_a_seq_is_at_most_2_53_minus_1(self):
        for name, base, facts, where in self.BUILDERS:
            with self.subTest(name):
                b = base()
                b["read_seq"] = str(grades.SAFE_INT)
                facts(b)
                gen.at(b, where[:-1])[where[-1]] = str(grades.SAFE_INT + 1)
                self.assertEqual(self.problems(facts, b), [("bad-input", decide.pointer(*where))])

    def test_a_seq_too_long_to_read_is_refused_with_the_rest(self):
        for name, base, facts, where in self.BUILDERS:
            with self.subTest(name):
                b = base()
                b["read_seq"] = "9" * 5000
                b["note"] = "x"
                self.assertEqual(self.problems(facts, b), [("bad-input", "/note"), ("bad-input", "/read_seq")])

    def test_counts_periods_and_ticks_too_long_to_read(self):
        b = gen.w10()
        b["records"][1]["counts"]["intact"] = "9" * 5000
        self.assertEqual(self.problems(decide.standing_facts, b), [("bad-input", "/records/1/counts/intact")])
        b = gen.l10()
        b["now"] = "9" * 5000
        b["records"][0].update(written="9" * 5000, ticks="9" * 5000)
        self.assertEqual(self.problems(decide.recall_facts, b),
                         [("bad-input", "/now"), ("bad-input", "/records/0/written"),
                          ("bad-input", "/records/0/ticks")])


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
            taints=[gen.taint(S1, 8)], cleared=[gen.clear(N1, 13)])
        got = evidence_facts_of(b)
        given = {p.name for p in EVIDENCE.predicates if p.given}
        self.assertEqual({a[0] for a in got}, given)
        self.assertIn(("not_captured", X), got)
        self.assertIn(("unmatched_paste", X), got)
        self.assertIn(("model_written", N1), got)
        self.assertIn(("session_tainted", X), got)
        self.assertIn(("session_tainted", N1), got)
        self.assertIn(("taint_cleared", N1), got)
        self.assertNotIn(("taint_cleared", X), got)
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
                self.assertEqual(("session_tainted", X) in got, tainted)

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

    def test_copy_facts_as_section_4_2_words_them(self):
        """The builder finds a group's pairs from the batch's own turns and
        a repeat among the earliest turns of the copy's path; on seeded
        groups that gives the facts section 4.2 words, read over every pair
        and every third turn."""
        def worded(b):
            records, own, _, groups, _, _, _ = decide._read_evidence(b)
            out = set()
            for g in groups:
                for r in g:
                    for w in g:
                        if r == w or not (r in own or w in own):
                            continue
                        out.add(("copy_match", r, w))
                        if records[r]["path"] == records[w]["path"]:
                            out.add(("same_path", r, w))
                        if any(v not in (r, w) and records[v]["path"] == records[w]["path"]
                               and records[v]["seq"] < records[w]["seq"] for v in g):
                            out.add(("repeat_path", r, w))
            return out

        rnd = random.Random("copy facts")
        for trial in range(500):
            n = rnd.randint(2, 12)
            paths = decide.PATHS[:rnd.randint(1, len(decide.PATHS))]
            turns = [gen.turn(group_id(i), seq, path=rnd.choice(paths))
                     for i, seq in enumerate(rnd.sample(range(1, 100), n))]
            own = rnd.randint(1, n)
            b = gen.ev_batch(turns[:own], turns[own:], copies=[[t["id"] for t in rnd.sample(turns, n)]])
            got = {f for f in evidence_facts_of(b) if f[0] in ("copy_match", "same_path", "repeat_path")}
            self.assertEqual(got, worded(b), trial)


def group_id(i):
    return "sha256:" + f"{0xf000 + i:064x}"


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
                                                     ("bad-input", "/copies/0"), ("bad-input", "/taints/0"),
                                                     ("unknown-record", "/cleared/0/record")])


def log_turn(i, seq, path):
    return {"id": group_id(i), "seq": str(seq), "path": path}


class CopyGroupTest(unittest.TestCase):
    """A copy group lists at most COPY_GROUP turns, by plain code's cut
    (section 4.1; reading 74)."""

    def group(self, n, path="hook-stop", own_path="hook-stop", own=1):
        """A batch of n of the log's turns by one path and `own` of its own,
        all in one group."""
        log = [gen.turn(group_id(i), 1 + i, path=path, session=S2) for i in range(n)]
        mine = [gen.turn(group_id(n + i), 1 + n + i, path=own_path) for i in range(own)]
        return gen.ev_batch(mine, log, copies=[[t["id"] for t in log + mine]])

    def test_a_group_past_the_bound_is_refused(self):
        self.assertTrue(decide.evidence_facts(self.group(decide.COPY_GROUP - 1)))
        b = self.group(decide.COPY_GROUP)
        b["copies"][0][3] = N1
        with self.assertRaises(decide.BuildError) as got:
            decide.evidence_facts(b)
        self.assertEqual(got.exception.problems, [("unknown-record", "/copies/0/3"), ("bad-input", "/copies/0")])

    def test_without_the_bound_one_turn_passes_max_facts(self):
        """G of the log's turns and the batch's own, all by one path, give
        6G - 1 facts, so a turn equal to 16,667 earlier ones would pass the
        set's max_facts."""
        with mock.patch.object(decide, "COPY_GROUP", 1000):
            for n in (10, 100, 500):
                self.assertEqual(len(decide.evidence_facts(self.group(n))), 6 * n - 1)
        self.assertGreater(6 * 16667 - 1, dict(EVIDENCE.limits)["max_facts"])

    def test_a_group_at_the_bound_stays_within_the_limits(self):
        """At the bound, a group all of the batch's own pastes, of one
        tainted session, writes three facts at most for each pair and each
        turn, under half the set's max_facts; and a paste of the batch's
        own beside the log's others runs and decides each of its copies:
        the paste and each turn it copies witness each other."""
        limits, n = dict(EVIDENCE.limits), decide.COPY_GROUP
        b = self.group(0, own_path="paste", own=n)
        b["taints"] = [gen.taint(S1, 0)]
        facts = decide.evidence_facts(b)
        self.assertEqual(sum(f[0] == "copy_match" for f in facts), n * (n - 1))
        self.assertEqual({f[0] for f in facts}, {"copy_match", "same_path", "repeat_path", "not_captured",
                                                 "unmatched_paste", "session_tainted"})
        self.assertLessEqual(len(facts), 3 * n * (n - 1) + 3 * n)
        self.assertLessEqual(3 * n * (n - 1) + 3 * n, limits["max_facts"] // 2)
        self.assertLessEqual(n * (n - 1), min(limits["max_candidates"], limits["max_held"]))
        out = decide.decide_evidence(self.group(decide.COPY_GROUP - 1, own_path="paste"))
        self.assertEqual(len(out["decision"]["copies"]), 2 * (decide.COPY_GROUP - 1))
        self.assertEqual(out["decision"]["items"], [{"record": group_id(i), "gains": ["constraint"]}
                                                    for i in range(decide.COPY_GROUP)])

    def test_the_cut_keeps_the_batch_s_own_and_two_of_each_path(self):
        log = [log_turn(i, 10 + i, "hook-stop") for i in range(300)]
        log += [log_turn(300 + i, 400 + i, "paste") for i in range(3)]
        own = [log_turn(400, 900, "display-hook")]
        got = decide.copy_group(own, list(reversed(log)))
        self.assertEqual(len(got), decide.COPY_GROUP)
        self.assertEqual(got, [group_id(i) for i in range(decide.COPY_GROUP - 3)]
                         + [group_id(300), group_id(301), group_id(400)])
        self.assertEqual(decide.copy_group(own, log[:5]), [group_id(i) for i in range(5)] + [group_id(400)])
        crowd = [log_turn(500 + i, 1000 + i, "card") for i in range(decide.COPY_GROUP - 3)]
        with self.assertRaises(ValueError):
            decide.copy_group(crowd, log)
        self.assertEqual(len(decide.copy_group(crowd[1:], log)), decide.COPY_GROUP)

    def test_the_cut_keeps_every_pair_of_the_turns_it_lists(self):
        """On seeded groups past the bound, the cut group's facts are the
        whole group's facts of the turns it lists, and its run decides each
        copy it lists, and gives each turn it lists the items, as the whole
        group's run does."""
        rnd = random.Random("copy group cut")
        for trial in range(4):
            # Most of the log's turns by one path, early on; a few by each
            # other path, later; and the batch's own last, the first by a
            # path that has two or more of those later turns, so that the
            # cut keeps the second of them only as one of the two earliest
            # of its path.
            common, *rare = rnd.sample(decide.PATHS, len(decide.PATHS))
            n = rnd.randint(decide.COPY_GROUP, 2 * decide.COPY_GROUP)
            listed = [(common, seq) for seq in rnd.sample(range(1, 1000), n)]
            late = [p for i, p in enumerate(rare) for _ in range(rnd.randint(2 if i == 0 else 0, 3))]
            listed += zip(late, rnd.sample(range(1000, 1500), len(late)))
            listed += [(p, 2000 + i) for i, p in enumerate([rare[0]] + rnd.choices(decide.PATHS, k=rnd.randint(0, 2)))]
            turns = [gen.turn(group_id(i), seq, path=p, session=rnd.choice((S1, S2)))
                     for i, (p, seq) in enumerate(listed)]
            own, log = turns[n + len(late):], turns[:n + len(late)]
            kept = decide.copy_group(own, log)
            self.assertEqual(len(kept), decide.COPY_GROUP)
            whole = gen.ev_batch(own, log, copies=[[t["id"] for t in turns]])
            cut = gen.ev_batch(own, [t for t in log if t["id"] in kept], copies=[kept],
                               read_seq=int(whole["read_seq"]))
            with mock.patch.object(decide, "COPY_GROUP", 1000):
                want = decide.decide_evidence(whole)
            got = decide.decide_evidence(cut)
            listed = set(kept)
            self.assertEqual(got["facts"], [f for f in want["facts"] if listed.issuperset(f[1:])], trial)
            self.assertEqual(got["decision"]["copies"], [c for c in want["decision"]["copies"]
                                                         if c["reply"] in listed and c["copy"] in listed], trial)
            self.assertEqual(got["decision"]["items"], [x for x in want["decision"]["items"]
                                                        if x["record"] in listed], trial)
            self.assertLess(len(got["decision"]["copies"]), len(want["decision"]["copies"]), trial)


class EvidenceDecisionTest(unittest.TestCase):
    def test_items_by_conclusion(self):
        held = [["citation", X, Y, "quote"], ["citation", X2, Y, "id"], ["later_citation", Y, X, "quote"],
                ["later_citation", Y, X2, "id"], ["quote_constraint", Y, X], ["witness", CR, W1]]
        self.assertEqual(decide.items_of(held), [
            {"record": X, "gains": ["link", "constraint"]},
            {"record": X2, "gains": ["link"]},
            {"record": Y, "gains": ["link", "link", "constraint", "adaptation"]},
            {"record": CR, "gains": ["constraint"]},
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
        # Established or better: a Durable maker counts too.
        durable = decide.standing_records(gen.st_batch([gen.st_sup(SUP, 8, T, gen.DURABLE_MAKER),
                                                         gen.st_turn(T, 5)]))[SUP]
        self.assertEqual(decide.maker_grade(durable), "durable")
        self.assertTrue(established(gen.DURABLE_MAKER))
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
            decide.standing_facts(gen.w10_changed(lambda b: b["records"][0]["counts"].update(constraint=1)))
        self.assertEqual(caught.exception.problems, [("bad-input", "/records/0/counts/constraint")])
        top = str(grades.MAX_COUNT)
        self.assertTrue(decide.standing_facts(gen.w10_changed(
            lambda b: b["records"][0]["counts"].update(setting="0", open=top, intact=top))))
        # Adaptation is one count, so its members together stay within one.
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
                self.assertEqual(decide.recall_states(grade, age, ticks, None, False, False, w), want)

    def test_every_state_that_holds_in_the_enum_s_order(self):
        w = decide.decay_windows()
        self.assertEqual(decide.recall_states("collapsed", 0, 0, False, True, True, w),
                         ["collapsed", "unmatched-paste", "erased", "withdrawn"])
        self.assertEqual(decide.recall_states("thin", 1, 0, False, False, False, w), ["rolled-off", "unmatched-paste"])
        self.assertEqual(decide.recall_states("established", 0, 0, True, False, False, w), [])
        self.assertEqual(decide.recall_states("established", 0, 0, None, False, True, w), ["withdrawn"])
        self.assertEqual(dict(RECALL.enums)["state"], gen.SKIPS)
        self.assertEqual(set(decide.GRADE_STATES.values()) | {"unmatched-paste", "erased", "withdrawn"}, set(gen.SKIPS))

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
                                              ("b7", "b1", ["b7"], False), ("b7", "b9", ["b7"], True),
                                              (None, "b1-s3", [], True), (None, "b2-s1-s4", [], True)):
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


def links_facts_of(b):
    return {tuple(a) for a in decide.links_facts(b)}


class LinksFactsTest(unittest.TestCase):
    def test_each_fact_of_section_7_2(self):
        b = gen.ln_batch([gen.nr(LA, KP1), gen.nr(LB, KP2), gen.n_note(LC), gen.nr(LD)], [(LB, LA)],
                         links=[gen.link_event((LD, LA), 20)], moves=[gen.move(LD, 30)], uses=[gen.cites(LC, LB)],
                         joint_uses=[gen.attach(40, LD, LA)], taints=[gen.taint(gen.S2, 5)])
        self.assertEqual(links_facts_of(b), {
            ("proposed", LA, LB),
            ("proposed", LA, LD),
            ("in_force", LA, LD),
            ("moved", LA, LD),
            ("verified_between", LB, LC, LC),
            ("joint_use", LA, LD),
            ("shared_kind", LA, LB),
            ("tainted", LB),
            ("model_written", LC),
        })
        given = {p.name for p in LINKS.predicates if p.given}
        self.assertEqual({a[0] for a in links_facts_of(b)}, given)

    def test_a_plain_proposal_writes_only_itself(self):
        b = gen.ln_batch([gen.nr(LA), gen.nr(LB)], [(LA, LB)])
        self.assertEqual(links_facts_of(b), {("proposed", LA, LB)})

    def test_every_pair_is_written_lower_id_first(self):
        b = gen.ln_batch([gen.nr(LA), gen.nr(LB)], [(LB, LA)], uses=[gen.cites(LB, LA)],
                         joint_uses=[gen.attach(40, LB, LA)])
        self.assertEqual(links_facts_of(b), {("proposed", LA, LB), ("verified_between", LA, LB, LB),
                                             ("joint_use", LA, LB)})

    def test_the_shared_depth(self):
        for a, b, want in (("b1", "b1", 1), ("b1", "b2", 0), ("b12", "b12-s3", 1), (KP1, KP1, 2),
                           (KP2, KP2, 3), (KP1, KP2, 2), (KP1, KP3, 1), ("b12-s3-s5", "b12-s3-s6", 2),
                           ("b12-s3", "b13-s3", 0)):
            with self.subTest(a=a, b=b):
                self.assertEqual(decide.shared_depth(a, b), want)
                self.assertEqual(decide.shared_depth(b, a), want)

    def test_no_first_slice_place_shares_a_kind(self):
        for a in gen.FIRST_SLICE_PLACES:
            for b in gen.FIRST_SLICE_PLACES:
                self.assertLess(decide.shared_depth(a, b), decide.KIND_DEPTH)

    def test_a_moved_link_in_force_is_proposed_again(self):
        for state, seq, want in (("confirmed", 30, {("proposed", LA, LB), ("in_force", LA, LB), ("moved", LA, LB)}),
                                 ("confirmed", 15, {("in_force", LA, LB)}),
                                 ("retired", 30, {("moved", LA, LB)}),
                                 ("proposed", 30, {("moved", LA, LB)})):
            with self.subTest(state=state, seq=seq):
                b = gen.ln_batch([gen.nr(LA), gen.nr(LB)], links=[gen.link_event((LA, LB), 20, state)],
                                 moves=[gen.move(LA, seq)])
                self.assertEqual(links_facts_of(b), want)

    def test_a_move_moves_only_the_links_before_it(self):
        b = gen.ln_batch([gen.nr(LA), gen.nr(LB), gen.nr(LC)],
                         links=[gen.link_event((LA, LC), 20), gen.link_event((LA, LB), 25)], moves=[gen.move(LA, 22)])
        self.assertEqual({a for a in links_facts_of(b) if a[0] in ("moved", "proposed")},
                         {("moved", LA, LC), ("proposed", LA, LC)})

    def test_taint_before_the_record_only(self):
        for session, seq, want in ((gen.S1, 5, {("tainted", LA)}), (gen.S1, 15, set()), (gen.S3, 5, set())):
            with self.subTest(session=session, seq=seq):
                b = gen.ln_batch([gen.nr(LA), gen.nr(LB)], [(LA, LB)], taints=[gen.taint(session, seq)])
                self.assertEqual({a for a in links_facts_of(b) if a[0] == "tainted"}, want)

    def test_a_joint_use_gives_each_proposed_pair_it_names(self):
        b = gen.ln_batch([gen.nr(LA), gen.nr(LB), gen.nr(LC), gen.nr(LD)], [(LA, LB), (LB, LC), (LC, LD)],
                         joint_uses=[gen.attach(40, LC, LA, LB)])
        self.assertEqual({a for a in links_facts_of(b) if a[0] == "joint_use"},
                         {("joint_use", LA, LB), ("joint_use", LB, LC)})

    def test_a_shared_kind_only_of_a_pair_the_run_decides(self):
        b = gen.ln_batch([gen.nr(LA, KP1), gen.nr(LB, KP2), gen.nr(LC, KP1), gen.nr(LD, KP2)], [(LA, LB)],
                         links=[gen.link_event((LC, LD), 20)], moves=[gen.move(LA, 30)],
                         joint_uses=[gen.attach(40, LA, LB, LC, LD)])
        self.assertEqual({a for a in links_facts_of(b) if a[0] in ("shared_kind", "joint_use")},
                         {("shared_kind", LA, LB), ("joint_use", LA, LB)})
        b["moves"].append(gen.move(LC, 31))
        self.assertEqual({a for a in links_facts_of(b) if a[0] in ("shared_kind", "joint_use")},
                         {("shared_kind", LA, LB), ("joint_use", LA, LB), ("shared_kind", LC, LD),
                          ("joint_use", LC, LD)})

    def test_facts_grow_with_the_proposals_not_the_records(self):
        many = ["sha256:" + f"{0xf000 + i:064x}" for i in range(400)]
        b = gen.ln_batch([gen.nr(r, KP1, kind="note", seq=1 + i) for i, r in enumerate(many)], [(many[0], many[1])],
                         joint_uses=[gen.attach(1000, *many[:300]), gen.attach(1001, *many[100:])])
        self.assertEqual(sorted(a for a in links_facts_of(b) if a[0] != "model_written"),
                         [("joint_use", many[0], many[1]), ("proposed", many[0], many[1]),
                          ("shared_kind", many[0], many[1])])


class LinksRefusalTest(unittest.TestCase):
    def test_every_code_is_some_case_s(self):
        codes = {c for _, _, problems in gen.LINKS_REFUSALS for c, _ in problems}
        self.assertEqual(codes, set(gen.LINKS_ERRORS))
        self.assertLess(codes, set(decide.ERRORS))

    def test_each_refusal_lists_its_problems(self):
        for name, edit, problems in gen.LINKS_REFUSALS:
            with self.subTest(name):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.links_facts(gen.n9_changed(edit))
                self.assertEqual(caught.exception.problems, problems)

    def test_the_base_batch_is_accepted(self):
        self.assertTrue(decide.links_facts(gen.n9()))

    def test_a_refused_batch_runs_nothing(self):
        with self.assertRaises(decide.BuildError):
            decide.decide_links(gen.n9_changed(lambda b: b.update(read_seq="1")))

    def test_values_that_are_not_their_form(self):
        for value in (None, [], "x", 3):
            with self.subTest(value=value):
                with self.assertRaises(decide.BuildError) as caught:
                    decide.links_facts(value)
                self.assertEqual(caught.exception.problems, [("bad-input", "")])
        b = gen.n9()
        b.update(links=[[]], proposed=["x"], joint_uses=[{"seq": "41", "records": "x"}])
        with self.assertRaises(decide.BuildError) as caught:
            decide.links_facts(b)
        self.assertEqual(caught.exception.problems, [
            ("bad-input", "/links/0"), ("bad-input", "/proposed/0"), ("bad-input", "/joint_uses/0/records")])


class LinksDecisionTest(unittest.TestCase):
    def test_states_by_pair(self):
        b = gen.ln_batch([gen.n_note(LA, KP1), gen.nr(LB), gen.nr(LC), gen.nr(LD, KP2)], [(LA, LB), (LA, LD)],
                         links=[gen.link_event((LC, LD), 20)], moves=[gen.move(LC, 30)],
                         joint_uses=[gen.attach(40, LA, LB)])
        d = decide.decide_links(b)["decision"]
        self.assertEqual(d["set"]["id"], "pneuma-rules-links/0")
        self.assertEqual(d["links"], [
            {"pair": [LA, LB], "state": "confirmed", "by": ["confirm-by-joint-use"]},
            {"pair": [LA, LD], "state": "confirmed", "by": ["confirm-by-shared-kind"]},
            {"pair": [LC, LD], "state": "retired", "by": ["retire-after-move"]}])

    def test_a_refusal_names_every_condition_that_matched(self):
        b = gen.ln_batch([gen.nr(LA), gen.nr(LB)], [(LA, LB)], uses=[gen.cites(LA, LB)],
                         joint_uses=[gen.attach(40, LA, LB)], taints=[gen.taint(gen.S1, 5), gen.taint(gen.S2, 6)])
        d = decide.decide_links(b)["decision"]
        self.assertEqual(d["links"], [{"pair": [LA, LB], "state": "refused",
                                       "by": ["first-tainted", "second-tainted"]}])

    def test_by_names_only_the_rules_that_held(self):
        class Run:
            def __init__(self, held, candidates):
                self._held, self.trace = held, [{"candidates": candidates}]

            def held(self):
                return self._held

        head = ["confirmed", LA, LB]
        r = Run([tuple(head)], [{"rule": "confirm-by-quote", "head": head, "fate": "overturned",
                                 "overturned_by": ["model-written-citation"]},
                                {"rule": "confirm-by-joint-use", "head": head, "fate": "held"}])
        self.assertEqual(decide.link_state(r, (LA, LB)), {"state": "confirmed", "by": ["confirm-by-joint-use"]})
        b = gen.ln_batch([gen.n_note(LA), gen.nr(LB)], [(LA, LB)], uses=[gen.cites(LA, LB)],
                         joint_uses=[gen.attach(40, LA, LB)])
        self.assertEqual(decide.decide_links(b)["decision"]["links"],
                         [{"pair": [LA, LB], "state": "confirmed", "by": ["confirm-by-joint-use"]}])

    def test_each_model_written_kind_s_citation_is_refused(self):
        for kind in ("note", "decision", "supersession"):
            with self.subTest(kind=kind):
                b = gen.ln_batch([gen.nr(LA, kind=kind), gen.nr(LB)], [(LA, LB)], uses=[gen.cites(LA, LB)])
                out = decide.decide_links(b)
                self.assertIn(["model_written", LA], out["facts"])
                self.assertEqual(out["decision"]["links"], [{"pair": [LA, LB], "state": "refused",
                                                             "by": ["model-written-citation"]}])

    def test_a_moved_link_still_confirmed_stays(self):
        b = gen.ln_batch([gen.nr(LA), gen.nr(LB)], links=[gen.link_event((LA, LB), 20)], moves=[gen.move(LA, 30)],
                         uses=[gen.cites(LA, LB)], joint_uses=[gen.attach(40, LA, LB)])
        d = decide.decide_links(b)["decision"]
        self.assertEqual(d["links"], [{"pair": [LA, LB], "state": "confirmed",
                                       "by": ["confirm-by-joint-use", "confirm-by-quote"]}])

    def test_only_proposals_and_moved_links_are_decided(self):
        b = gen.ln_batch([gen.nr(LA, KP1), gen.nr(LB, KP2), gen.nr(LC)], links=[gen.link_event((LA, LC), 20)],
                         uses=[gen.cites(LA, LB)])
        self.assertEqual(decide.decide_links(b)["decision"]["links"], [])


class NearMissTest(unittest.TestCase):
    """D28's near misses (docs/contracts/decide.md, section 9.6) through the
    reference, with the inputs and answers of pneuma-decide's D28 test of
    them in tests/vectors.rs: each changes one case's batch a step past, or
    a step short of, a bound its reader checks."""

    TABLES = {"place": gen.CASES, "evidence": gen.EVIDENCE_CASES, "standing": gen.STANDING_CASES,
              "recall": gen.RECALL_CASES, "links": gen.LINKS_CASES}
    DECIDE = {"place": decide.decide_place, "evidence": decide.decide_evidence, "standing": decide.decide_standing,
              "recall": decide.decide_recall, "links": decide.decide_links}

    def changed(self, kind, name, edit):
        [batch] = [c[2] for c in self.TABLES[kind] if c[0] == name]
        batch = copy.deepcopy(batch)
        edit(batch)
        return batch

    def refused_with(self, kind, batch):
        with self.assertRaises(decide.BuildError) as got:
            self.DECIDE[kind](batch)
        return got.exception.json()

    def test_an_id_a_digit_short_or_in_capitals(self):
        no_record = [{"code": "bad-input", "where": "/records/0/id"}] + [
            {"code": "unknown-record", "where": f"/claims/{i}/record"} for i in range(3)]
        for rid in ("sha256:" + ("0a" * 32)[:63], "sha256:" + "0A" * 32):
            with self.subTest(rid):
                b = self.changed("place", "P3-three", lambda b: b["records"][0].update(id=rid))
                self.assertEqual(self.refused_with("place", b), no_record)

    def test_a_flag_from_its_own_seq(self):
        """A flag's `from` may be its own seq (reading 88): it is read, and
        taints no record of V3-flag's batch, which are all before it."""
        def at_the_flag(b):
            b["taints"][0]["from"] = b["taints"][0]["seq"]

        got = decide.decide_evidence(self.changed("evidence", "V3-flag", at_the_flag))
        want = decide.decide_evidence(self.changed("evidence", "V3-flag", lambda b: b.update(taints=[])))
        self.assertEqual(got["decision"], want["decision"])

    def test_a_retraction_at_the_seq_of_what_it_retracts(self):
        for kind, name, made in (("place", "P3-three", "claims"), ("standing", "W3", "records")):
            def edit(b):
                of = b["retractions"][0]["of"]
                b["retractions"][0]["seq"] = next(c["seq"] for c in b[made] if c["id"] == of)
            with self.subTest(name):
                self.assertEqual(self.refused_with(kind, self.changed(kind, name, edit)),
                                 [{"code": "repeated-seq", "where": "/retractions/0/seq"}])

    def test_a_pair_or_trio_may_be_open_and_a_mode_may_not(self):
        want = decide.decide_place(self.changed("place", "P5-open", lambda b: None))["decision"]
        for under in ("b2-s3", "b6-s1-s2"):
            with self.subTest(under):
                b = self.changed("place", "P5-open", lambda b: b.update(open=["b7", under]))
                self.assertEqual(decide.decide_place(b)["decision"], want)
        for mode in ("b6", "b0"):
            with self.subTest(mode):
                b = self.changed("place", "P5-open", lambda b: b.update(open=["b7", mode]))
                self.assertEqual(self.refused_with("place", b), [{"code": "bad-input", "where": "/open/1"}])

    def test_adaptation_counts_of_two_to_the_32_less_one_and_one_more(self):
        def adaptation(setting, nxt):
            def edit(b):
                counts = b["records"][0]["counts"]
                for name in ("copy", "open", "attach", "quoted-later-citation"):
                    counts[name] = "0"
                counts["setting"] = setting
                counts["next-prompt"] = nxt
            return self.changed("standing", "W1", edit)
        decide.decide_standing(adaptation("4294967295", "0"))
        self.assertEqual(self.refused_with("standing", adaptation("4294967294", "2")),
                         [{"code": "bad-input", "where": "/records/0/counts"}])

    def test_a_seq_period_or_tick_count_of_two_to_the_53_less_one(self):
        most = str(2 ** 53 - 1)
        for kind, name, at in (("place", "P1", (("claims", 0, "seq"),)),
                               ("evidence", "V1", (("records", 0, "seq"),)),
                               ("standing", "W1", (("records", 1, "seq"),)),
                               ("links", "N1", (("records", 1, "seq"),)),
                               ("recall", "L4-durable", (("records", 0, "seq"), ("now",), ("records", 0, "written"),
                                                         ("records", 0, "ticks")))):
            def edit(b):
                b["read_seq"] = most
                for path in at:
                    *inside, last = path
                    target = b
                    for step in inside:
                        target = target[step]
                    target[last] = most
            with self.subTest(name):
                want = self.DECIDE[kind](self.changed(kind, name, lambda b: None))["decision"]
                self.assertEqual(self.DECIDE[kind](self.changed(kind, name, edit))["decision"], want)

    def test_a_turn_names_a_known_path(self):
        def other_path(b):
            b["records"][0].update(path="nowhere", matched=False)
        for edit in (lambda b: b["records"][0].pop("path"), other_path):
            with self.subTest(edit):
                self.assertEqual(self.refused_with("recall", self.changed("recall", "L1", edit)),
                                 [{"code": "bad-input", "where": "/records/0/path"}])


def set_lists(rs):
    """Each list the generator's set orders change, by a label no order
    moves: the set's lists, and each list inside one of their items."""
    out = {"enums": [n for n, _ in rs.enums], "params": [n for n, _ in rs.params],
           "predicates": [p.name for p in rs.predicates], "rules": [r.id for r in rs.rules],
           "overturns": [o.id for o in rs.overturns], "conflicts": [c.id for c in rs.conflicts],
           "outranks": list(rs.outranks)}
    out.update((f"enum {n}", list(v)) for n, v in rs.enums)
    out.update((f"param {n}", list(v[2])) for n, v in rs.params if v[0] == "enum")
    out.update((f"rule {r.id}", list(r.body)) for r in rs.rules)
    out.update((f"overturn {o.id} targets", list(o.targets)) for o in rs.overturns)
    out.update((f"overturn {o.id} body", list(o.body)) for o in rs.overturns)
    return out


def with_two_atoms(rs):
    """No shipped overturn condition's body has two atoms; the set with its
    first given a second, to be ordered only."""
    if not rs.overturns:
        return rs
    first, *rest = rs.overturns
    first = reason.Overturn(first.id, first.targets, first.body + (("shuffled", "?z"),))
    return dataclasses.replace(rs, overturns=(first, *rest))


class OrderHelpersTest(unittest.TestCase):
    """The generator's orders are orders: each keeps every list's items and
    moves each list of two or more out of its order."""

    def test_the_at_once_orders_of_a_batch_move_every_list(self):
        b = gen.batch([gen.person(P1, 5, R, "b3", "b2", "b4"), gen.person(P2, 9, R, "b2"),
                       gen.model(MODEL1, 6, R2, "b4")], [gen.retract(10, P1), gen.retract(11, MODEL1)],
                      records=[gen.record(R), gen.record(R2)], open_=["b7", "b2-s3"])
        seen = []

        def spy(again, cs, why_not):
            seen.append(copy.deepcopy(again))
            return "decided"

        def kept(x):
            # The batch with every list in one order: its items.
            if isinstance(x, list):
                return sorted((kept(y) for y in x), key=repr)
            if isinstance(x, dict):
                return {k: kept(v) for k, v in x.items()}
            return x

        def orders(x):
            # Each list's order, by a label no order moves.
            out = {"open": x["open"], "records": [r["id"] for r in x["records"]],
                   "claims": [c["id"] for c in x["claims"]], "retractions": [r["seq"] for r in x["retractions"]]}
            out.update((f"also of {c['id']}", c["also"]) for c in x["claims"])
            return out

        gen.batch_orders("orders", b, None, [], "decided", decide_fn=spy)
        at_once = seen[-gen.AT_ONCE:]
        for again in at_once:
            self.assertEqual(kept(again), kept(b))
        moved = [label for label, items in orders(b).items() if len(set(items)) > 1]
        self.assertEqual(len(moved), 5)
        for label in moved:
            self.assertTrue(any(orders(again)[label] != orders(b)[label] for again in at_once), label)

    def test_a_set_reversed_and_shuffled(self):
        rng = random.Random("orders")
        kinds = set()
        for name in decide.SETS:
            rs = with_two_atoms(decide.load(name))
            before = set_lists(rs)
            again = gen.reversed_set(rs)
            self.assertEqual(reason.digest(again), reason.digest(rs), name)
            self.assertEqual(set_lists(again), {k: v[::-1] for k, v in before.items()}, name)
            shuffled = [gen.shuffled_set(rs, rng) for _ in range(8)]
            for again in shuffled:
                self.assertEqual(reason.digest(again), reason.digest(rs), name)
                got = set_lists(again)
                self.assertEqual(got.keys(), before.keys(), name)
                for label, items in before.items():
                    self.assertEqual(sorted(map(repr, got[label])), sorted(map(repr, items)), (name, label))
            for label, items in before.items():
                if len(set(map(repr, items))) > 1:
                    kinds.add(label.split(" ")[0] + (" " + label.split(" ")[-1] if " " in label else ""))
                    self.assertTrue(any(set_lists(x)[label] != items for x in shuffled), (name, label))
        self.assertTrue({"enums", "params", "predicates", "rules", "overturns", "conflicts", "outranks",
                         "overturn targets", "overturn body"} <= kinds, kinds)


class GeneratorTest(unittest.TestCase):
    def test_files_and_case_counts(self):
        files = build()
        self.assertEqual(list(files), ["place.json", "evidence.json", "standing.json", "recall.json", "links.json",
                                       "sets.json"])
        cases = files["place.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 45)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 22)
        self.assertEqual(len(cases), 68)
        cases = files["evidence.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 53)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 34)
        self.assertEqual(sum("hash" in c["expect"] for c in cases), 9)
        self.assertEqual(sum("taints" in c["expect"] for c in cases), 3)
        self.assertEqual(len(cases), 100)
        cases = files["standing.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 27)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 35)
        self.assertEqual(sum("parts" in c["expect"] for c in cases), 1)
        self.assertEqual(len(cases), 63)
        cases = files["recall.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 51)
        self.assertEqual(sum(len(c["input"].get("why_not", [])) for c in cases), 30)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 31)
        self.assertEqual(sum("parts" in c["expect"] for c in cases), 1)
        self.assertEqual(sum("hash" in c["expect"] for c in cases), 6)
        self.assertEqual(len(cases), 89)
        cases = files["links.json"]["cases"]
        self.assertEqual(sum("facts" in c["expect"] for c in cases), 42)
        self.assertEqual(sum(len(c["input"].get("why_not", [])) for c in cases), 32)
        self.assertEqual(sum("refused" in c["expect"] for c in cases), 36)
        self.assertEqual(sum("parts" in c["expect"] for c in cases), 1)
        self.assertEqual(len(cases), 79)
        cases = files["sets.json"]["cases"]
        self.assertEqual([c["name"] for c in cases], ["U1", "U2-thin-rolloff-2", "U2-thin-rolloff-0",
                                                      "U2-disputed-expiry-3", "U2-disputed-expiry-1",
                                                      "U2-fade-out-4", "U2-fade-out-2"])

    def test_the_six_sets_together(self):
        c1 = build()["sets.json"]["cases"][0]["expect"]
        self.assertEqual([e["set"] for e in c1["sets"]], list(decide.SETS))
        self.assertEqual([e["removal"] for e in c1["sets"]], ["P10", "V10", "W9", "L9", "N8", None])
        self.assertEqual(sum(len(e["parts"]) for e in c1["sets"]), 74)
        self.assertEqual([e["parts"] for e in c1["sets"]], [reason.parts(decide.load(n)) for n in decide.SETS])
        self.assertEqual(c1["parts"], "74")
        decay = c1["sets"][-1]
        self.assertEqual(decay["params"], sorted(gen.DECAY_PARAMS))
        self.assertEqual(decay["hash"], reason.compile_set(decide.load("decay")).hash)

    def test_a_removal_case_that_leaves_out_a_part_fails_the_build(self):
        files = copy.deepcopy(build())
        removal = next(c for c in files["links.json"]["cases"] if c["name"] == "N8")
        removal["expect"]["parts"].pop()
        with self.assertRaises(gen.Failed):
            gen.the_six_sets(files)

    def test_a_part_that_changes_no_named_case_fails_the_build(self):
        for changes in ([], ["N99"]):
            with self.subTest(changes=changes):
                files = copy.deepcopy(build())
                removal = next(c for c in files["links.json"]["cases"] if c["name"] == "N8")
                removal["expect"]["parts"][0]["changes"] = changes
                with self.assertRaises(gen.Failed):
                    gen.the_six_sets(files)

    def test_a_set_with_rules_and_no_removal_case_fails_the_build(self):
        files, saved = build(), gen.REMOVALS
        try:
            gen.REMOVALS = {k: v for k, v in saved.items() if k != "links"}
            with self.assertRaises(gen.Failed) as got:
                gen.the_six_sets(files)
            self.assertEqual(str(got.exception), "links: holds more than parameters")
        finally:
            gen.REMOVALS = saved

    def test_a_decay_set_with_a_rule_fails_the_build(self):
        # The shipped parameters, and one rule with the predicates it reads
        # and concludes: the set the checker passes, with parts to remove.
        text = (decide.ROOT / "rules" / "decay.toml").read_text(encoding="utf-8") + """
[[predicate]]
name = "faded"
args = ["record"]
origin = "checked"

[[predicate]]
name = "gone"
args = ["record"]
origin = "derived"

[[rule]]
id = "gone-when-faded"
kind = "default"
head = ["gone", "?r"]
body = [["faded", "?r"]]
"""
        planted = reason.parse_toml(text)
        self.assertEqual(reason.check(planted), [])
        self.assertEqual(dict(planted.params), dict(decide.load("decay").params))
        files, load = build(), decide.load
        with mock.patch.object(decide, "load", lambda name, *a: planted if name == "decay" else load(name, *a)):
            with self.assertRaises(gen.Failed) as got:
                gen.the_six_sets(files)
        self.assertEqual(str(got.exception), "decay: holds more than parameters")

    def test_with_param_moves_one_parameter(self):
        moved = gen.with_param(gen.DECAY_SET, "fade_out", 4)
        self.assertEqual(dict(moved.params)["fade_out"], ("integer", 4))
        self.assertEqual({n: v for n, v in moved.params if n != "fade_out"},
                         {n: v for n, v in gen.DECAY_SET.params if n != "fade_out"})
        with self.assertRaises(gen.Failed):
            gen.with_param(gen.DECAY_SET, "fade_in", 4)

    def test_a_window_move_unlike_the_table_fails_the_build(self):
        # A move by two, a move that leaves its edge case, and fade_every
        # claimed to change a recall case.
        files = build()
        for move in (("thin_rolloff", 3, "L2"), ("fade_out", 4, "L4-two-ticks"), ("fade_every", 8, "L4")):
            with self.subTest(move=move):
                saved = list(gen.DECAY_MOVES)
                try:
                    gen.DECAY_MOVES.append(move)
                    with self.assertRaises(gen.Failed):
                        gen.window_moves(files)
                finally:
                    gen.DECAY_MOVES[:] = saved

    def test_a_window_said_to_reach_no_recall_case_fails_the_build(self):
        files, saved = build(), gen.RECALL_WINDOWS
        try:
            gen.RECALL_WINDOWS = ("thin_rolloff", "disputed_expiry")
            with self.assertRaises(gen.Failed):
                gen.window_moves(files)
        finally:
            gen.RECALL_WINDOWS = saved

    def test_a_window_that_moves_more_than_a_state_fails_the_build(self):
        files, saved = build(), decide.recall_facts
        try:
            def recall_facts(batch, decay=None):
                facts = saved(batch, decay)
                # Only a moved thin_rolloff writes a fact other than a state.
                if decay is not None and dict(decay.params)["thin_rolloff"] != ("integer", 1):
                    facts = facts + [["unknown_terms"]]
                return facts
            decide.recall_facts = recall_facts
            with self.assertRaises(gen.Failed):
                gen.window_moves(files)
        finally:
            decide.recall_facts = saved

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

    def test_a_wrong_link_state_fails_the_build(self):
        saved = copy.deepcopy(gen.LINKS_CASES)
        try:
            name, about, b, why_not, states = gen.LINKS_CASES[0]
            gen.LINKS_CASES[0] = (name, about, b, why_not, {pair: gen.RETIRED for pair in states})
            with self.assertRaises(gen.Failed):
                gen.build_links()
        finally:
            gen.LINKS_CASES[:] = saved

    def test_a_shared_mode_that_confirms_fails_the_build(self):
        # Two places that share a mode would share a kind at depth 1, so
        # first-slice places would confirm by it: the dormancy checks fail.
        saved = decide.KIND_DEPTH
        try:
            decide.KIND_DEPTH = 1
            with self.assertRaises(gen.Failed):
                gen.build_links()
        finally:
            decide.KIND_DEPTH = saved

    def test_a_depth_unlike_the_spike_s_fails_the_build(self):
        saved = decide.shared_depth
        try:
            decide.shared_depth = lambda a, b: 3 if a == b else saved(a, b)
            with self.assertRaises(gen.Failed):
                gen.build_links()
        finally:
            decide.shared_depth = saved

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

    def test_batch_orders_follow_foundation_2_5(self):
        # Each list alone in every order up to 8 items, else 2,000 seeded
        # orders; then 64 seeded orders of every list at once.
        for n, alone in ((8, 40320), (9, 2000)):
            with self.subTest(n=n):
                tried = []

                def decide_fn(b, cs, why_not):
                    tried.append(tuple(b["items"]))
                    return "same"

                gen.batch_orders("order", {"items": list(range(n))}, None, (), "same", decide_fn,
                                 lambda b: [("items",)])
                self.assertEqual(len(tried), alone + 64)
                if n == 8:
                    self.assertEqual(len(set(tried[:alone])), alone)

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
            "an evidence code dropped": ("| `repeated-seq` | A seq another record, taint event or clearing",
                                         "| `bad-seq` | A seq another record, taint event or clearing"),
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
            "a links code dropped": ("| `unknown-record` | A link event, move", "| `unknown-pair` | A link event, move"),
            "a links code whose case gives another": ("| N9-after-read |", "| N9-repeated-seq |"),
            "the links code table missing": ("| Links code |", "| Links error |"),
            "a links fact dropped": ("| `joint_use` | record, record |", "| `used_together` | record, record |"),
            "the links fact table missing": ("| Links fact |", "| Links atom |"),
            "link states out of order": ("| `refused` | Every candidate of a confirming rule",
                                         "| `blocked` | Every candidate of a confirming rule"),
            "a link state whose case does not give it": ("the pair stays proposed | N4 |",
                                                         "the pair stays proposed | N1 |"),
            "the link state table missing": ("| Link state |", "| Link fate |"),
            "a links part whose case does not change": ("| `overturn:second-tainted` | N3-second |",
                                                        "| `overturn:second-tainted` | N3-first |"),
            "a links part dropped": ("| `rule:retire-after-move` | N5 | none |\n", ""),
            "the links part table missing": ("| Links part |", "| Links piece |"),
            "a set's count changed": ("| standing | `pneuma-rules-standing/0` | 4 | 2 | 1 | 0 | 2 | none | W9 |",
                                      "| standing | `pneuma-rules-standing/0` | 4 | 2 | 1 | 1 | 2 | none | W9 |"),
            "a set's parameter dropped": ("`sound_parts`, `text_parts` | P10 |", "`text_parts` | P10 |"),
            "a set dropped": ("| decay | `pneuma-rules-decay/0` |", "| decays | `pneuma-rules-decay/0` |"),
            "the set table missing": ("| Set | Id |", "| Rule set | Id |"),
            "a window's shipped value changed": ("| `fade_out` | 3 | 2 | L4-two-ticks |",
                                                 "| `fade_out` | 4 | 2 | L4-two-ticks |"),
            "a case the move does not change": ("| `thin_rolloff` | 1 | 0 | L2-age-0 |",
                                                "| `thin_rolloff` | 1 | 0 | L2 |"),
            "a move the cases do not make": ("| `disputed_expiry` | 2 | 1 | L3-age-1 |",
                                             "| `disputed_expiry` | 2 | 0 | L3-age-1 |"),
            "the decay window table missing": ("| Decay window |", "| Decay param |"),
        }
        for what, (old, new) in plants.items():
            with self.subTest(what):
                self.assertEqual(markdown.count(old), 1, old)
                self.assertTrue(gen.contract_problems(markdown.replace(old, new), files))


if __name__ == "__main__":
    unittest.main()
