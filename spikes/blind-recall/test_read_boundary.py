"""Synthetic boundary controls over one event cut at a time."""

import json
import unittest

from read_boundary import permits


# Independent boundaries predate the loss. Equal prefixes confer no standing.
HERE = "r-14"
OTHER = "r-14/2"
INVITE = "If you wish, state the current answer in your own words. You can skip this."


def pair_event(event_id, scope, prompt, reply):
    """Project two synthetic standing checks to one text-free event."""
    halves = {prompt, reply}
    if not halves <= {"live", "missing", "erased", "withdrawn", "tainted"}:
        raise ValueError("unknown pair standing")
    if halves & {"missing", "erased"}:
        state = "lost"
    elif "withdrawn" in halves:
        state = "withdrawn"
    elif "tainted" in halves:
        state = "tainted"
    else:
        state = "live"
    return event_id, scope, state


def confirmation(pair, *, witnessed, current, fresh):
    """The fixture supplies separate checks for the new declaration."""
    event_id, scope, state = pair
    if state == "live" and scope is not None and witnessed and current and fresh:
        return event_id, scope, "confirmed"
    return None


class Invitation:
    """Model one optional synthetic exchange, separate from the reader."""

    def __init__(self):
        self.offered = False
        self.pending = None

    def ask(self, scope, request, *, consent, already_supported):
        if consent and not already_supported and not self.offered and scope is not None:
            self.offered = True
            self.pending = (scope, request)
            return INVITE
        return None

    def decline(self):
        self.pending = None

    def respond(self, pair, request, **checks):
        if self.pending != (pair[1], request):
            return None
        self.pending = None
        return confirmation(pair, **checks)


def replay(events):
    return tuple(tuple(row) for row in json.loads(json.dumps(events)))


def loss_panel():
    for prompt, reply in (
        ("missing", "live"),
        ("live", "missing"),
        ("erased", "live"),
        ("live", "erased"),
        ("erased", "erased"),
        ("withdrawn", "live"),
        ("live", "tainted"),
    ):
        yield pair_event("s-4", HERE, prompt, reply)
    yield ("s-4", HERE, "gap")
    for state in ("lost", "withdrawn", "tainted", "gap"):
        yield ("s-4", None, state)


class ReadBoundaryTest(unittest.TestCase):
    def test_loss_of_either_half_projects_one_unavailable_event(self):
        self.assertEqual(pair_event("s-1", HERE, "live", "live"), ("s-1", HERE, "live"))
        for standing, state in (
            ("missing", "lost"),
            ("erased", "lost"),
            ("withdrawn", "withdrawn"),
            ("tainted", "tainted"),
        ):
            for halves in ((standing, "live"), ("live", standing), (standing, standing)):
                with self.subTest(halves=halves):
                    unavailable = pair_event("s-2", HERE, *halves)
                    self.assertEqual(unavailable, ("s-2", HERE, state))
                    self.assertFalse(permits([unavailable], HERE, "s-2"))
        self.assertEqual(
            pair_event("s-2", None, "erased", "withdrawn"), ("s-2", None, "lost")
        )
        with self.assertRaises(ValueError):
            pair_event("s-2", HERE, "unrecognised", "live")

    def test_broad_and_selective_stale_releases_and_unrelated_losses(self):
        prefix = (("s-1", HERE, "live"), ("s-2", HERE, "live"), ("s-3", OTHER, "live"))
        # The first two probes represent an old value and its plain recapture.
        # The other two are useful answers in the same and separate boundaries.
        probes = ((HERE, "s-1"), (HERE, "s-5"), (HERE, "s-2"), (OTHER, "s-3"))
        counts = {True: [0, 0, 0], False: [0, 0, 0]}
        cases = tuple(loss_panel())
        self.assertEqual(len(cases), 12)
        self.assertEqual(sum(loss[1] == HERE for loss in cases), 8)
        for loss in cases:
            recapture = ("s-5", HERE, "live")
            events = prefix + (loss, recapture)
            self.assertTrue(all(permits(prefix + (recapture,), *query) for query in probes))
            for broad in (True, False):
                with self.subTest(loss=loss, broad=broad):
                    decisions = [permits(events, *probe, broad=broad) for probe in probes]
                    self.assertEqual(
                        decisions,
                        [permits(replay(events), *probe, broad=broad) for probe in probes],
                    )
                    expected_other = loss[1] == HERE and not broad
                    self.assertEqual(decisions, [False, False, False, expected_other])
                    counts[broad][0] += sum(decisions[:2])
                    counts[broad][1] += not decisions[2]
                    counts[broad][2] += not decisions[3]
        self.assertEqual(counts, {True: [0, 12, 12], False: [0, 12, 4]})

    def test_fresh_confirmation_authorizes_only_its_own_source(self):
        for boundary in (HERE, None):
            for state in ("lost", "withdrawn", "tainted", "gap"):
                for broad in (True, False):
                    with self.subTest(boundary=boundary, state=state, broad=broad):
                        events = (
                            ("s-1", HERE, "confirmed"),
                            ("s-2", HERE, "live"),
                            ("s-3", boundary, state),
                            ("s-4", HERE, "live"),
                            ("s-5", HERE, "confirmed"),
                            ("s-6", HERE, "live"),
                        )
                        self.assertTrue(permits(events[:2], HERE, "s-1", broad=broad))
                        self.assertTrue(permits(events, HERE, "s-5", broad=broad))
                        for other in ("s-1", "s-2", "s-3", "s-4", "s-6"):
                            self.assertFalse(permits(events, HERE, other, broad=broad))
                        self.assertFalse(permits(events, OTHER, "s-5", broad=broad))
                        later = events + (("s-7", None, "gap"),)
                        self.assertFalse(permits(replay(later), HERE, "s-5", broad=broad))
                        renewed = later + (("s-8", HERE, "confirmed"),)
                        self.assertTrue(permits(replay(renewed), HERE, "s-8", broad=broad))
                        self.assertFalse(permits(replay(renewed), HERE, "s-5", broad=broad))

    def test_only_applicable_losses_set_the_boundary(self):
        events = (("s-1", None, "gap"), ("s-2", HERE, "confirmed"), ("s-3", OTHER, "lost"))
        for material in (events, iter(events), replay(events)):
            self.assertTrue(permits(material, HERE, "s-2"))
        self.assertFalse(permits(events, HERE, "s-2", broad=True))
        self.assertFalse(permits(events, HERE, "absent"))
        unknown = events + (("s-4", None, "confirmed"), ("s-5", None, "live"))
        for source in ("s-4", "s-5"):
            self.assertFalse(permits(unknown, HERE, source))
            self.assertFalse(permits(unknown, None, source))
        self.assertTrue(permits(unknown, HERE, "s-2"))

    def test_invalid_input_cannot_admit_an_earlier_source(self):
        prefix = (("s-1", HERE, "live"),)
        for invalid in (
            ("s-1", HERE, "confirmed"),
            ("s-2", "", "lost"),
            ("s-2", HERE, ""),
            ("s-2", HERE, []),
            ("", HERE, "live"),
            (None, HERE, "live"),
            ("s-2", 7, "live"),
            ("s-2", HERE, "lost", "unexpected content"),
            ["s-2", HERE, "gap"],
        ):
            with self.subTest(invalid=invalid):
                self.assertFalse(permits(prefix + (invalid,), HERE, "s-1"))
        self.assertFalse(permits({prefix[0]}, HERE, "s-1"))
        self.assertFalse(permits({"s-1": prefix[0]}, HERE, "s-1"))
        self.assertFalse(permits(None, HERE, "s-1"))
        self.assertFalse(permits(prefix, "", "s-1"))
        self.assertFalse(permits(prefix, HERE, "", broad=False))
        self.assertFalse(permits(prefix, HERE, "s-1", broad=1))

    def test_no_consent_or_refusal_yields_no_assisted_confirmation(self):
        checks = dict(witnessed=True, current=True, fresh=True)
        pair = pair_event("s-3", HERE, "live", "live")
        for loss in (("s-2", HERE, "lost"), ("s-2", None, "gap")):
            events = (("s-1", HERE, "live"), loss)
            request = "q-1"
            already_supported = permits(events, HERE, "s-1")
            dialogue = Invitation()
            self.assertIsNone(
                dialogue.ask(HERE, request, consent=False, already_supported=already_supported)
            )
            self.assertIsNone(dialogue.ask(None, request, consent=True, already_supported=False))
            self.assertIsNone(dialogue.respond(pair, request, **checks))
            self.assertEqual(
                dialogue.ask(HERE, request, consent=True, already_supported=already_supported),
                INVITE,
            )
            dialogue.decline()
            self.assertIsNone(
                dialogue.ask(HERE, "q-2", consent=True, already_supported=already_supported)
            )
            self.assertIsNone(dialogue.respond(pair, request, **checks))
            self.assertFalse(permits(replay(events), HERE, "s-3"))
            voluntary = confirmation(pair, **checks)
            self.assertTrue(permits(replay(events + (voluntary,)), HERE, "s-3"))

    def test_assistance_needs_a_matching_fresh_witnessed_complete_declaration(self):
        pair = pair_event("s-3", HERE, "live", "live")
        checks = dict(witnessed=True, current=True, fresh=True)
        for key in checks:
            with self.subTest(unchecked=key):
                dialogue = Invitation()
                self.assertEqual(
                    dialogue.ask(HERE, "q-1", consent=True, already_supported=False), INVITE
                )
                self.assertIsNone(dialogue.respond(pair, "q-1", **(checks | {key: False})))
        dialogue = Invitation()
        self.assertIsNone(dialogue.ask(HERE, "q-1", consent=True, already_supported=True))
        self.assertEqual(dialogue.ask(HERE, "q-1", consent=True, already_supported=False), INVITE)
        self.assertIsNone(
            dialogue.respond(pair_event("s-3", OTHER, "live", "live"), "q-1", **checks)
        )
        self.assertIsNone(dialogue.respond(pair, "q-2", **checks))
        incomplete = pair_event("s-3", HERE, "live", "missing")
        self.assertIsNone(dialogue.respond(incomplete, "q-1", **checks))
        self.assertIsNone(dialogue.respond(pair, "q-1", **checks))

        dialogue = Invitation()
        self.assertEqual(dialogue.ask(HERE, "q-1", consent=True, already_supported=False), INVITE)
        received = dialogue.respond(pair, "q-1", **checks)
        self.assertEqual(received, ("s-3", HERE, "confirmed"))
        cut = (("s-1", HERE, "live"), ("s-2", HERE, "withdrawn"), received)
        self.assertTrue(permits(replay(cut), HERE, "s-3"))
        self.assertFalse(permits(replay(cut), HERE, "s-1"))


if __name__ == "__main__":
    unittest.main()
