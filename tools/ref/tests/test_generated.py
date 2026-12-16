"""The generated vault's reference (docs/contracts/synth.md, section 7).

The same edges as crates/pneuma-synth/tests/generated.rs, where a vault is
not needed: the draws, the plan, its events and its shape.
"""

import math
import unittest

from ref import generated
from ref.synth import ScenarioError, Words

PLANS = {}


def plan(records):
    if records not in PLANS:
        PLANS[records] = generated.Plan(generated.SEED, records)
    return PLANS[records]


class Draws(unittest.TestCase):
    def test_roots_are_two_to_the_power_of_two_to_minus_j(self):
        for j, r in enumerate(generated.ROOTS, start=1):
            # 2^(2^-j) in Q32, within the rounding down of each square root.
            want = 2 ** (2 ** -j) * (1 << 32)
            self.assertLess(abs(r - want), j + 1, j)

    def test_pow2_whole_and_fraction(self):
        self.assertEqual(generated.pow2(0, 300), 300)
        self.assertEqual(generated.pow2(1 << 16, 300), 600)
        self.assertEqual(generated.pow2(-(1 << 16), 300), 150)
        self.assertEqual(generated.pow2(1 << 15, 300), 424)  # 300 * sqrt 2
        self.assertEqual(generated.pow2(-(1 << 15), 300), 212)
        self.assertEqual(generated.pow2(-1, 300), 299)
        self.assertEqual(generated.pow2(-20 * (1 << 16), 300), 0)

    def test_pow2_is_within_a_part_in_a_million(self):
        for e in range(-5 * (1 << 16), 5 * (1 << 16), 9973):
            got = generated.pow2(e, 1 << 20)
            want = (1 << 20) * 2 ** (e / (1 << 16))
            self.assertLessEqual(abs(got - want), want / 1_000_000 + 1, e)

    def test_a_log_normal_draw_takes_twelve_outputs_and_keeps_its_range(self):
        g, h = Words(7), Words(7)
        for _ in range(200):
            v = generated.lognormal(g, 300, 42, 1000)
            self.assertTrue(1 <= v <= 1000)
            for _ in range(12):
                h.next()
            self.assertEqual(g.x, h.x)

    def test_a_prefix_is_the_words_cut_to_its_length(self):
        self.assertEqual(generated.prefix(7, 0), b"")
        whole = generated.words(7, 40).encode()
        for n in (1, 2, 7, 30, 100):
            self.assertEqual(generated.prefix(7, n), whole[:n])


class Plans(unittest.TestCase):
    def test_a_seed_of_0_or_no_records_is_bad_decimal(self):
        for seed, records in ((0, 10), (generated.SEED, 0), (generated.SEED, 1 << 32)):
            with self.assertRaises(ScenarioError) as e:
                generated.Plan(seed, records)
            self.assertEqual(e.exception.code, "bad-decimal")

    def test_the_records_are_reached_with_at_most_four_over(self):
        for n in (1, 50, 2000, 50_000):
            p = plan(n)
            self.assertTrue(n <= p.records <= n + 4, n)
            self.assertEqual(p.records, sum(t.records for t in p.turns()))
            self.assertEqual(p.sessions[-1][-1].closed_by, "end")

    def test_a_smaller_plan_is_a_prefix_of_a_larger(self):
        def fields(t):
            return {k: v for k, v in vars(t).items() if k != "tools"}, [vars(x) for x in t.tools]

        small, large = plan(2000).turns(), plan(50_000).turns()
        for a, b in zip(small[:-1], large):
            self.assertEqual(fields(a), fields(b))

    def test_batches_and_records_follow_capture(self):
        for turns in plan(2000).sessions:
            for i, t in enumerate(turns):
                self.assertEqual(t.batch, t.reply or i == 0)
                closing = 2 if t.closed_by == "prompt" else 0
                reply = (3 if t.display else 2) if t.reply else 0
                # A session's first turn writes its prompt and the session's record.
                self.assertEqual(t.records, (2 if i == 0 else 0) + reply + closing)
                self.assertEqual(t.closed_by == "prompt", i < len(turns) - 1)
            # Only a session's last turn can lack a reply.
            self.assertTrue(all(t.reply for t in turns[:-1]))

    def test_slots_rise_and_periods_are_their_draws(self):
        p = plan(2000)
        slots = [t.slot for t in p.turns()]
        self.assertEqual(slots, sorted(set(slots)))
        counts = dict(p.periods)
        per = {}
        for t in p.turns():
            per[t.period] = per.get(t.period, 0) + 1
        for q, n in per.items():
            self.assertLessEqual(n, counts[q])
        for q, n in p.periods[:-1]:
            self.assertEqual(per[q], n)

    def test_events_carry_one_reading_per_batch(self):
        p = plan(400)
        events = p.events()
        readings = [r for r, _ in events if r is not None]
        self.assertEqual(len(readings), sum(1 for t in p.turns() if t.batch))
        self.assertEqual(readings, sorted(readings))
        self.assertEqual(sum(1 for _, e in events if e["event"] == "end"), len(p.sessions))

    def test_event_bytes_are_length_prefixed_fields(self):
        e = {"event": "prompt", "session": "s0", "turn": "t0", "text": b"ab"}
        self.assertEqual(generated.event_bytes(None, e), b"0:6:prompt2:s02:t00:2:ab")
        end = {"event": "end", "session": "s1"}
        self.assertEqual(generated.event_bytes("x", end), b"1:x3:end2:s10:0:")
        tool = {"event": "tool", "session": "s0", "turn": "t1", "kind": "shell",
                "input": ("json", b"{}"), "output": ("text", b"")}
        self.assertEqual(generated.event_bytes(None, tool), b"0:4:tool2:s02:t15:shell4:json2:{}4:text0:")


class Shapes(unittest.TestCase):
    def test_the_50000_record_plan_keeps_the_stated_shape(self):
        self.assertEqual(generated.problems(generated.shape(plan(50_000))), [])

    def test_the_2000_record_plan_is_too_small_for_it(self):
        self.assertNotEqual(generated.problems(generated.shape(plan(2000))), [])

    def test_each_bound_fails_one_past_each_end(self):
        good = generated.shape(plan(50_000))
        for name, num, den, low, high in generated.BOUNDS:
            d = int(good[den]) if den else 100
            for hundredths, holds in ((low, True), (high + 1, False)):
                v = math.ceil(hundredths * d / 100)
                s = dict(good, **{num: str(v)})
                self.assertEqual(name not in generated.problems(s), holds, name)
            s = dict(good, **{num: str(math.ceil((high + 1) * d / 100) - 1)})
            self.assertNotIn(name, generated.problems(s))
        self.assertIn("about one prompt per reply", generated.problems(dict(good, replies="0")))

    def test_quantiles(self):
        v = list(range(1, 11))
        self.assertEqual([generated.quantile(v, q) for q in (0, 10, 50, 90, 99, 100)], [1, 2, 6, 10, 10, 10])
        self.assertEqual(generated.quantile([], 50), 0)


if __name__ == "__main__":
    unittest.main()
