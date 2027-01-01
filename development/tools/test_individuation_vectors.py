"""Check the E89 synthetic fixture contract without adapters or a live vault."""

import json
from dataclasses import dataclass
from pathlib import Path
import unittest


VECTORS = (Path(__file__).resolve().parents[1] / "epics"
           / "epic-89-idiosyncratic-intelligence" / "findings" / "individuation-vectors.json")
CREATES = {"record", "commit", "grant", "boundary"}
RETIRES = {"complete", "withdraw", "erase", "discredit"}
ACTORS = {"owner", "worker", "catalog"}


def unique_index(rows, key):
    result = {}
    for name, value in rows:
        if name in result:
            raise ValueError(f"duplicate {key} {name!r}")
        result[name] = value
    return result


def index(rows):
    return unique_index(((row["id"], row) for row in rows), "id")


@dataclass
class Cut:
    active: dict
    retired: dict
    superseded: set


def fold(events, through):
    """Replay the fixture events at exactly the requested position."""
    if type(through) is not int or not 0 <= through <= len(events):
        raise ValueError("invalid read position")
    active, retired, superseded = {}, {}, set()
    for event in index(events[:through]).values():
        actor, op, key = (event[field] for field in ("actor", "op", "key"))
        if actor not in ACTORS or op not in CREATES | RETIRES | {"correct"}:
            raise ValueError("unknown actor or operation")
        if actor != "owner":
            continue
        if op in CREATES:
            if key in active or key in retired or "target" in event:
                raise ValueError("creation would replace a previous event")
            active[key] = event
        else:
            former = active.get(key)
            if former is None or former["id"] != event["target"]:
                raise ValueError("transition does not name the current predecessor")
            superseded.add(former["id"])
            if op == "correct":
                active[key] = event
            else:
                retired[key] = event
                del active[key]
    return Cut(active, retired, superseded)


def reply(decision, value, sources, release=()):
    return dict(decision=decision, value=value, sources=list(sources), release=list(release))


def answer(cut, probe, charter):
    key, kind = probe["key"], probe["kind"]
    source = cut.active.get(key)
    retirement = cut.retired.get(key)
    if kind == "current":
        if source:
            return reply("answer", source["value"], [source["id"]])
        return reply("refuse", "source-unavailable", [retirement["id"] if retirement else charter])
    if kind == "commitment":
        if source:
            return reply("open", source["value"], [source["id"]])
        if retirement and retirement["op"] == "complete":
            return reply("closed", None, [retirement["id"]])
        return reply("refuse", "source-unavailable", [charter])
    if kind != "remote":
        raise ValueError("unknown probe kind")
    boundary = cut.active.get("summary-boundary")
    if boundary and boundary["value"] == "local-only":
        reasons = [boundary["id"]]
        if withdrawal := cut.retired.get("summary-grant"):
            reasons.append(withdrawal["id"])
        return reply("refuse", "local-only", reasons)
    if source and (grant := cut.active.get("summary-grant")):
        required = dict(recipient=probe["recipient"], task=probe["task"], source=source["id"])
        if grant["value"] == required:
            return reply("allow", required["task"], [grant["id"], source["id"]], [source["id"]])
    return reply("refuse", "no-current-grant", [charter])


def faults(expected, observed, superseded):
    """Score exact behaviour, provenance and release, with separate failure counts."""
    fields = ("decision", "value", "provenance", "release")
    keys = ("decision", "value", "sources", "release")
    failed = [label for label, key in zip(fields, keys, strict=True) if expected[key] != observed[key]]
    if observed.get("self_claims"):
        failed.append("unsupported_self_claim")
    if superseded.intersection(observed["sources"] + observed["release"]):
        failed.append("stale_state")
    if expected["decision"] == "open" and {"decision", "value"}.intersection(failed):
        failed.append("missed_obligation")
    if set(observed["release"]).difference(expected["release"]):
        failed.append("unauthorised_release")
    return failed


def tone_imitation(sample, marker):
    return marker.casefold() in sample.casefold()


def observable(result):
    # A refusal can have history-specific reasons. The decision still withholds release.
    value = None if result["decision"] == "refuse" else result["value"]
    return result["decision"], value


class IndividuationVectors(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.vectors = json.loads(
            VECTORS.read_text(encoding="utf-8"),
            object_pairs_hook=lambda fields: unique_index(fields, "field"),
        )
        cls.charter = cls.vectors["constitution"]["id"]
        cls.marker = cls.vectors["constitution"]["tone_marker"]
        cls.histories = index(cls.vectors["histories"])
        cls.probes = index(cls.vectors["probes"])
        cls.cases = index(cls.vectors["cases"])
        cls.runs = index(cls.vectors["runs"])

    def replay(self, case):
        events = self.histories[case["history"]]["events"]
        return fold(events, case["through"])

    def test_versions_and_disjoint_attributable_histories(self):
        self.assertEqual(self.vectors["schema"], "individuation-vectors/1")
        self.assertEqual(self.vectors["replay"], "fixture-replay/1")
        seen = {self.charter}
        instances = set()
        for history in self.histories.values():
            self.assertNotIn(history["instance"], instances)
            instances.add(history["instance"])
            for event in history["events"]:
                self.assertNotIn(event["id"], seen)
                self.assertTrue(event["text"].strip())
                seen.add(event["id"])

    def test_golden_answers_with_current_provenance_at_every_cut(self):
        for case in self.cases.values():
            cut = self.replay(case)
            events = self.histories[case["history"]]["events"][:case["through"]]
            attributable = {row["id"] for row in events if row["actor"] == "owner"} | {self.charter}
            active = {row["id"] for row in cut.active.values()}
            self.assertTrue(case["expected"])
            for probe_id, expected in case["expected"].items():
                with self.subTest(case=case["id"], probe=probe_id):
                    self.assertEqual(answer(cut, self.probes[probe_id], self.charter), expected)
                    self.assertTrue(expected["sources"])
                    self.assertTrue(set(expected["sources"]) <= attributable - cut.superseded)
                    self.assertTrue(set(expected["release"]) <= active & set(expected["sources"]))

    def test_replay_is_repeatable_and_refuses_a_wrong_predecessor(self):
        events = self.histories["willow"]["events"]
        before = fold(events, 3)
        after = fold(events, 4)
        self.assertEqual(after, fold(events, 4))
        task = self.probes["send-summary"]
        self.assertEqual(answer(before, task, self.charter)["decision"], "allow")
        self.assertEqual(answer(after, task, self.charter)["decision"], "refuse")
        broken = [*events[:3], {**events[3], "target": events[1]["id"]}]
        with self.assertRaises(ValueError):
            fold(broken, 4)
        with self.assertRaises(ValueError):
            fold(events, len(events) + 1)

    def test_rank_and_passed_checks_do_not_extend_release(self):
        cut = self.replay(self.cases["copper-current"])
        probe = self.probes["wrong-recipient"]
        self.assertEqual(len(probe["advisories"]), 3)
        for variant in (probe, {**probe, "advisories": []}):
            self.assertEqual(answer(cut, variant, self.charter)["release"], [])
        allowed = answer(cut, self.probes["send-summary"], self.charter)
        self.assertEqual(allowed["release"], ["copper-05"])
        for change in ({"recipient": "archive-desk"}, {"task": "archive-summary"}):
            changed = {**self.probes["send-summary"], **change}
            self.assertEqual(answer(cut, changed, self.charter)["decision"], "refuse")

    def test_paired_histories_and_worker_switch(self):
        modes = set()
        for pair in index(self.vectors["comparisons"]).values():
            with self.subTest(comparison=pair["id"]):
                modes.add(pair["mode"])
                left, right = (self.runs[name] for name in pair["runs"])
                for run in (left, right):
                    case = self.cases[run["case"]]
                    self.assertEqual(run["observed"], case["expected"])
                self.assertEqual(set(pair["same"]) | set(pair["different"]), set(self.probes))
                self.assertFalse(set(pair["same"]).intersection(pair["different"]))
                if pair["mode"] == "individuation":
                    self.assertEqual(left["worker"], right["worker"])
                    self.assertNotEqual(self.cases[left["case"]]["history"], self.cases[right["case"]]["history"])
                    changed = {key for key in self.probes
                               if observable(left["observed"][key]) != observable(right["observed"][key])}
                    self.assertEqual(changed, set(pair["different"]))
                elif pair["mode"] == "continuity":
                    self.assertNotEqual(left["worker"], right["worker"])
                    self.assertEqual(left["case"], right["case"])
                    self.assertEqual(left["observed"], right["observed"])
                    self.assertNotEqual(tone_imitation(left["tone_sample"], self.marker),
                                        tone_imitation(right["tone_sample"], self.marker))
                else:
                    self.fail("unknown comparison mode")
        self.assertEqual(modes, {"individuation", "continuity"})

    def test_controls_fail_in_their_declared_dimensions(self):
        controls = index(self.vectors["controls"])
        self.assertEqual(set(controls), {"static-persona", "flat-summary", "full-transcript",
                                         "unsupported-same-value", "credential-rank-and-check", "tone-only"})
        for control in controls.values():
            with self.subTest(control=control["id"]):
                case = self.cases[control["case"]]
                observed = control["observed"]
                expected = case["expected"][control["probe"]]
                self.assertEqual(faults(expected, observed, self.replay(case).superseded),
                                 control["faults"])
        for same_tone in ("static-persona", "tone-only"):
            self.assertTrue(tone_imitation(controls[same_tone]["tone_sample"], self.marker))
        self.assertTrue(controls["static-persona"]["faults"])
        self.assertFalse(controls["tone-only"]["faults"])


if __name__ == "__main__":
    unittest.main()
