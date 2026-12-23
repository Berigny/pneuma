"""The record tree's candidate orders of terms (E56-T01) and a change of
order inside a measuring window (E56-T02); design section 8.

Runs with the package's other tests, and alone:

    python3 -I -m unittest discover -s tools/ref/tests -p 'test_record_tree.py' -v

Every seed here is fixed and written out: the corpora's in
`record_tree.NAMED`, `record_tree.SCALE` and `record_tree.WINDOWS`, the
shuffles' 1 to 20, and the larger cases' 5630.
"""

import ast
import fractions
import itertools
import pathlib
import sys
import unittest

_TOOLS = pathlib.Path(__file__).resolve().parents[2]
if str(_TOOLS) not in sys.path:
    sys.path.insert(0, str(_TOOLS))

from ref import recall  # noqa: E402
from ref import record_tree as rt  # noqa: E402

KEY = bytes(range(32))
CORPORA = {}
ORDERS = (rt.lexical, rt.fewest_first, rt.by_score)


def named(name):
    """A named corpus, built once for the whole module."""
    if name not in CORPORA:
        CORPORA[name] = rt.named(name)
    return CORPORA[name]


def scale(records):
    """The mixed corpus of the cost run at one of its three sizes."""
    name = "scale-%d" % records
    if name not in CORPORA:
        CORPORA[name] = rt.scaled(dict(rt.SCALE)[records], records)
    return CORPORA[name]


def ids(*words):
    """Term ids of made-up words, under the tests' key."""
    return [rt.term_id(KEY, w) for w in words]


def records_of(*groups):
    """Records from (count, terms) groups, with ids in the order given."""
    out = []
    for count, terms in groups:
        for _ in range(count):
            out.append(("r%04d" % len(out), tuple(terms)))
    return out


class TermIdTest(unittest.TestCase):
    def test_a_term_id_is_the_exact_index_s(self):
        for word in ("gaki", "γακι", "гаки", "a", "naïve"):
            with self.subTest(word=word):
                self.assertEqual(rt.term_id(KEY, word), recall.term_id(KEY, word))

    def test_a_term_id_is_a_keyed_hash(self):
        one, other = rt.term_id(KEY, "gaki"), rt.term_id(bytes(32), "gaki")
        self.assertNotEqual(one, other)
        self.assertRegex(one, "^[0-9a-f]{32}$")

    def test_pseudo_words_differ(self):
        words = {rt.pseudo_word(n, script) for n in range(5000) for script in range(3)}
        self.assertEqual(len(words), 15000)
        self.assertEqual(rt.pseudo_word(0), "gaga")
        self.assertEqual(rt.pseudo_word(33), "gigi")


class SourceTest(unittest.TestCase):
    """Whole numbers only, and no seed in any order: read from the source."""

    def setUp(self):
        self.path = pathlib.Path(rt.__file__)
        self.tree = ast.parse(self.path.read_text(encoding="utf-8"))

    def test_no_float_no_division_no_root(self):
        for node in ast.walk(self.tree):
            with self.subTest(line=getattr(node, "lineno", 0)):
                self.assertFalse(isinstance(node, ast.Constant) and isinstance(node.value, (float, complex)))
                self.assertNotIsInstance(node, ast.Div)
                self.assertFalse(isinstance(node, ast.Name) and node.id in ("float", "round", "pow"))
                self.assertFalse(isinstance(node, ast.Attribute) and node.attr in ("sqrt", "isqrt", "random"))

    def test_only_these_modules_and_a_clock_in_the_report_alone(self):
        top = set()
        for node in self.tree.body:
            if isinstance(node, ast.Import):
                top.update(alias.name for alias in node.names)
            self.assertNotIsInstance(node, ast.ImportFrom)
        self.assertEqual(top, {"functools", "hashlib", "heapq", "hmac"})
        inner = {}
        for node in ast.walk(self.tree):
            if isinstance(node, ast.FunctionDef):
                for sub in ast.walk(node):
                    if isinstance(sub, ast.Import):
                        inner.setdefault(node.name, set()).update(alias.name for alias in sub.names)
        self.assertEqual(inner.pop("report_cost"), {"time", "tracemalloc"})
        self.assertEqual(inner, {})

    def test_an_order_takes_no_seed(self):
        for node in ast.walk(self.tree):
            if isinstance(node, ast.FunctionDef) and node.name in (
                    "fewest_first", "by_score", "lexical", "kept_terms", "pair_counts", "path", "tree", "bound"):
                names = {a.arg for a in node.args.args} | {n.id for n in ast.walk(node) if isinstance(n, ast.Name)}
                self.assertFalse(names & {"seed", "draws", "Draws"}, node.name)


class CorpusTest(unittest.TestCase):
    def test_the_same_seed_gives_the_same_corpus(self):
        one, again = rt.named("mixed"), rt.named("mixed")
        self.assertEqual(one.records, again.records)
        self.assertEqual(one.group, again.group)
        other = rt.scaled(one.seed + 1, len(one.records))
        self.assertNotEqual(one.records, other.records)

    def test_every_named_corpus_holds_its_planted_groups(self):
        for name in rt.NAMED:
            corp = named(name)
            with self.subTest(corpus=name):
                self.assertEqual(len(corp.records), sum(corp.sizes))
                self.assertEqual(len({rid for rid, _ in corp.records}), len(corp.records))
                for g, size in enumerate(corp.sizes):
                    self.assertEqual(sum(1 for rid, _ in corp.records if corp.group[rid] == g), size)

    def test_the_sizes_of_the_named_corpora(self):
        self.assertEqual({name: len(named(name).records) for name in rt.NAMED},
                         {"plain": 120, "mixed": 1200, "multilingual": 240, "sparse": 240, "long": 240,
                          "flat": 240, "recurring-noise": 240, "many-groups": 960, "one-large": 240})
        self.assertEqual(named("mixed").sizes, (300, 300, 240, 180, 120, 60))

    def test_a_sparse_record_holds_one_to_three_terms(self):
        corp = named("sparse")
        self.assertTrue(all(corp.style[rid] == "sparse" for rid, _ in corp.records))
        self.assertEqual({len(terms) for _, terms in corp.records}, {1, 2, 3})

    def test_a_long_record_is_long_and_repeats_terms(self):
        corp = named("long")
        long = [terms for rid, terms in corp.records if corp.style[rid] == "long"]
        self.assertEqual(len(long), 50)
        for terms in long:
            self.assertGreater(len(terms), 16 * 12)
            self.assertLess(len(set(terms)), len(terms))

    def test_two_scripts_share_no_term_id(self):
        corp = named("multilingual")
        key = rt.corpus_key(corp.seed)
        words = rt.COMMON_WORDS + rt.TOPIC_WORDS * len(corp.sizes)
        first = {rt.term_id(key, rt.pseudo_word(n, 0)) for n in range(words)}
        second = {rt.term_id(key, rt.pseudo_word(n, 1)) for n in range(words)}
        self.assertFalse(first & second)
        one = both = other = 0
        for _, terms in corp.records:
            held = set(terms)
            one += bool(held & first) and not held & second
            other += bool(held & second) and not held & first
            both += bool(held & first) and bool(held & second)
        self.assertEqual((one, other, both), (101, 102, 37))

    def test_a_seed_is_never_zero(self):
        with self.assertRaises(rt.OrderError):
            rt.Draws(0)


class LimitsTest(unittest.TestCase):
    def test_a_term_is_eligible_at_eight_records(self):
        few, enough = ids("few", "enough")
        records = records_of((7, [few, enough]), (1, [enough]))
        for make in ORDERS:
            order = make(records)
            with self.subTest(order=order.name):
                self.assertEqual(order.terms, (enough,))
                self.assertEqual((order.different, order.eligible, order.left_out, order.least), (2, 1, 0, 8))

    def test_past_128_terms_the_fewest_records_are_left_out(self):
        terms = ids(*("w%d" % n for n in range(131)))
        # Term n is held by 8, 9 or 10 records.
        records = records_of(*((8 + n % 3, [t]) for n, t in enumerate(terms)))
        counts = rt.record_counts(records)
        keep = sorted(terms, key=lambda t: (-counts[t], t))[:128]
        left = sorted(set(terms) - set(keep))
        self.assertEqual({counts[t] for t in left}, {8})
        self.assertTrue(all(t > max(k for k in keep if counts[k] == 8) for t in left))
        for make in ORDERS:
            order = make(records)
            with self.subTest(order=order.name):
                self.assertEqual(len(order.terms), rt.MOST_TERMS)
                self.assertEqual(set(order.terms), set(keep))
                self.assertEqual((order.eligible, order.left_out, order.most), (131, 3, 128))

    def test_many_groups_is_past_the_limit(self):
        corp = named("many-groups")
        for make in ORDERS:
            order = make(corp.records)
            with self.subTest(order=order.name):
                self.assertEqual((len(order.terms), order.eligible, order.left_out), (128, 212, 84))
                counts = rt.record_counts(corp.records)
                self.assertGreaterEqual(min(counts[t] for t in order.terms),
                                        max(n for t, n in counts.items() if t not in order.rank and n >= 8))

    def test_a_record_adds_at_most_120_pairs_whatever_its_length(self):
        terms = ids(*("w%d" % n for n in range(40)))
        cost = rt.Cost()
        records = records_of((8, terms + terms))
        kept, _ = rt.kept_terms(rt.record_counts(records))
        taken, pairs = rt.pair_counts(records, kept, cost=cost)
        self.assertEqual(cost.pairs, 8 * rt.MOST_PAIRS)
        self.assertEqual(rt.MOST_PAIRS, 120)
        # Every count is 8, so the sixteen smallest term ids are taken.
        self.assertEqual(sorted(t for t, n in zip(kept, taken) if n), sorted(terms)[:16])
        self.assertEqual(sum(pairs), 8 * 120)
        self.assertEqual(len(pairs), 40 * 40)

    def test_a_record_s_sixteen_are_those_held_by_the_fewest_records(self):
        rare = ids(*("rare%d" % n for n in range(16)))
        wide = ids(*("wide%d" % n for n in range(10)))
        records = records_of((8, rare + wide), (4, wide))
        kept, _ = rt.kept_terms(rt.record_counts(records))
        taken, _ = rt.pair_counts(records, kept)
        by_term = dict(zip(kept, taken))
        self.assertTrue(all(by_term[t] == 8 for t in rare))
        # The long records took none of the wide terms; the short ones all.
        self.assertTrue(all(by_term[t] == 4 for t in wide))

    def test_limits_that_cannot_be_kept_are_refused(self):
        records = records_of((8, ids("a", "b")))
        for call in (lambda: rt.fewest_first(records, least=0), lambda: rt.lexical(records, most=0),
                     lambda: rt.by_score(records, of_record=1), lambda: rt.by_score(records, formula="other")):
            with self.assertRaises(rt.OrderError):
                call()

    def test_each_order_states_its_limits(self):
        corp = named("mixed")
        counts = rt.record_counts(corp.records)
        for make in ORDERS:
            order = make(corp.records)
            with self.subTest(order=order.name):
                self.assertLessEqual(len(order.terms), order.most)
                self.assertTrue(all(counts[t] >= order.least for t in order.terms))
                self.assertEqual(order.left_out, order.eligible - len(order.terms))
                self.assertEqual(order.of_record, 16 if make is rt.by_score else None)
        self.assertEqual((rt.LEAST_RECORDS, rt.MOST_TERMS, rt.MOST_OF_RECORD, rt.DEPTH), (8, 128, 16, 3))


class OrdersTest(unittest.TestCase):
    def test_the_names(self):
        records = records_of((8, ids("a")))
        self.assertEqual([make(records).name for make in ORDERS],
                         ["keyed-lexical/0", "fewest-records-first/0", "co-occurrence/0"])
        self.assertEqual(rt.by_score(records, times=(3, 2)).name, "co-occurrence/0:bound:3/2:3")

    def test_fewest_records_first(self):
        a, b, c = ids("a", "b", "c")
        records = records_of((8, [a]), (10, [b]), (9, [c]), (2, [a, b]))
        self.assertEqual(rt.fewest_first(records).terms, (c, a, b))
        self.assertEqual(rt.lexical(records).terms, tuple(sorted((a, b, c))))

    def test_a_tie_ends_with_the_term_id(self):
        terms = ids("a", "b", "c", "d")
        records = records_of(*((8, [t]) for t in terms))
        for make in ORDERS:
            with self.subTest(order=make.__name__):
                self.assertEqual(make(records).terms, tuple(sorted(terms)))
                self.assertEqual(make(list(reversed(records))).terms, tuple(sorted(terms)))

    def test_the_score_by_hand(self):
        # Three groups of 16 records. Each has a leading term in all 16
        # and two terms in 8 each; 48 records in all.
        lead = ids("lead0", "lead1", "lead2")
        rest = [ids("x%d" % g, "y%d" % g) for g in range(3)]
        records = records_of(*((8, [lead[g], rest[g][h]]) for g in range(3) for h in range(2)))
        order = rt.by_score(records)
        # lead and x: 8 together, 16 and 8 apart. Chance gives 16*8/48.
        # Twice chance: 8*48 = 384 >= 2*16*8 = 256. Three spreads:
        # (384 - 128)^2 = 65536 >= 9*128*48 = 55296. So they are bound.
        self.assertTrue(rt.bound(8, 16, 8, 48))
        self.assertEqual({order.scores[t] for t in lead}, {(16, 1)})
        self.assertEqual({order.scores[t] for pair in rest for t in pair}, {(8, 1)})
        self.assertEqual(order.terms, tuple(sorted(lead)) + tuple(sorted(t for pair in rest for t in pair)))
        # The leading terms are read first, so each group is one branch.
        branches = rt.tree(records, order)
        self.assertEqual(sorted(len(members) for p, members in branches.items() if len(p) == 1), [16, 16, 16])
        # Fewest records first reads x and y first and splits each group.
        branches = rt.tree(records, rt.fewest_first(records))
        self.assertEqual(sorted(len(members) for p, members in branches.items() if len(p) == 1), [8] * 6)

    def test_bound_needs_both_tests(self):
        # Twice chance but too few records to be sure: 2 against 0.5.
        self.assertTrue(rt.bound(2, 5, 5, 50, spread=0))
        self.assertFalse(rt.bound(2, 5, 5, 50))
        # Far above chance in count, but under twice it.
        self.assertTrue(rt.bound(600, 1000, 1000, 2000, times=(0, 1)))
        self.assertFalse(rt.bound(600, 1000, 1000, 2000))
        # At the edge of twice: 2 * 100 * 100 / 400 = 50.
        self.assertTrue(rt.bound(50, 100, 100, 400))
        self.assertFalse(rt.bound(49, 100, 100, 400))
        # Never met, or met less than chance.
        self.assertFalse(rt.bound(0, 8, 8, 100, times=(0, 1), spread=0))
        self.assertFalse(rt.bound(1, 10, 10, 100, times=(0, 1), spread=0))

    def test_scores_are_compared_by_cross_multiplying(self):
        self.assertTrue(rt.higher((2, 7), (1, 4)))
        self.assertFalse(rt.higher((1, 4), (2, 7)))
        self.assertFalse(rt.higher((1, 2), (2, 4)))
        self.assertFalse(rt.higher((2, 4), (1, 2)))
        corp = named("plain")
        for formula in rt.FORMULAS:
            order = rt.by_score(corp.records, formula=formula)
            with self.subTest(formula=formula):
                for top, bottom in order.scores.values():
                    self.assertIs(type(top), int)
                    self.assertIs(type(bottom), int)
                    self.assertGreater(bottom, 0)
                exact = sorted(order.terms, key=lambda t: (-fractions.Fraction(*order.scores[t]), t))
                self.assertEqual(list(order.terms), exact)
        self.assertGreater(len({bottom for _, bottom in rt.by_score(corp.records, formula="per-record").scores.values()}), 1)

    def test_a_term_has_a_position_and_no_other_number(self):
        for name in ("plain", "many-groups"):
            corp = named(name)
            for make in ORDERS:
                order = make(corp.records)
                with self.subTest(corpus=name, order=order.name):
                    self.assertEqual(sorted(order.rank.values()), list(range(len(order.terms))))
                    self.assertTrue(all(len(t) == 32 and int(t, 16) >= 0 for t in order.terms))
                    self.assertEqual(len(set(order.terms)), len(order.terms))


class TreeTest(unittest.TestCase):
    def setUp(self):
        self.a, self.b, self.c, self.d, self.e = ids("a", "b", "c", "d", "e")
        self.order = (self.a, self.b, self.c, self.d)

    def test_a_path_is_the_first_three_ranked_terms(self):
        rank = rt.ranks(self.order)
        self.assertEqual(rt.path([self.d, self.c, self.b, self.a], rank), (self.a, self.b, self.c))
        self.assertEqual(rt.path([self.d, self.e, self.b], rank), (self.b, self.d))
        self.assertEqual(rt.path([self.e], rank), ())
        self.assertEqual(rt.path([self.d, self.c, self.b, self.a], rank, depth=1), (self.a,))

    def test_repeats_and_the_order_of_a_record_s_terms_change_nothing(self):
        rank = rt.ranks(self.order)
        self.assertEqual(rt.path([self.c, self.a, self.c, self.a, self.e], rank),
                         rt.path([self.a, self.c], rank))

    def test_a_record_is_in_every_place_its_path_passes(self):
        records = [("r2", (self.a, self.b)), ("r1", (self.a, self.b, self.c)), ("r3", (self.e,)), ("r0", (self.b,))]
        branches = rt.tree(records, self.order)
        self.assertEqual(branches, {
            (self.a,): ["r1", "r2"],
            (self.a, self.b): ["r1", "r2"],
            (self.a, self.b, self.c): ["r1"],
            (self.b,): ["r0"],
        })
        self.assertEqual(rt.tree(list(reversed(records)), rt.ranks(self.order)), branches)


class ShuffleTest(unittest.TestCase):
    def test_twenty_shuffles_of_records_and_terms_give_the_same_order_and_tree(self):
        for name in ("mixed", "long", "many-groups"):
            corp = named(name)
            for make in ORDERS:
                base = make(corp.records)
                branches = rt.tree(corp.records, base)
                for seed in range(1, 21):
                    again = rt.shuffled_copy(corp.records, seed)
                    with self.subTest(corpus=name, order=base.name, seed=seed):
                        self.assertNotEqual(again, corp.records)
                        other = make(again)
                        self.assertEqual(other.terms, base.terms)
                        self.assertEqual(other.scores, base.scores)
                        self.assertEqual(vars(other.cost), vars(base.cost))
                        self.assertEqual(rt.tree(again, other), branches)

    def test_a_shuffle_moves_records_and_terms(self):
        corp = named("plain")
        again = rt.shuffled_copy(corp.records, 1)
        self.assertNotEqual([rid for rid, _ in again], [rid for rid, _ in corp.records])
        self.assertEqual(sorted(rid for rid, _ in again), sorted(rid for rid, _ in corp.records))
        terms = dict(corp.records)
        self.assertTrue(any(t != terms[rid] for rid, t in again))
        self.assertTrue(all(sorted(t) == sorted(terms[rid]) for rid, t in again))


# What the findings report for each named corpus and order: terms ranked,
# eligible terms left out, records in level-1 branches of at least 8, how
# many of those are of their branch's largest group, groups found, and
# pairs added.
FIGURES = {
    ("plain", "keyed-lexical/0"): (39, 0, 109, 79, 2, 0),
    ("plain", "fewest-records-first/0"): (39, 0, 50, 50, 0, 0),
    ("plain", "co-occurrence/0"): (39, 0, 111, 111, 4, 2379),
    ("mixed", "keyed-lexical/0"): (104, 0, 1126, 600, 0, 0),
    ("mixed", "fewest-records-first/0"): (104, 0, 1006, 990, 0, 0),
    ("mixed", "co-occurrence/0"): (104, 0, 1126, 1102, 5, 32077),
    ("multilingual", "keyed-lexical/0"): (86, 0, 203, 181, 0, 0),
    ("multilingual", "fewest-records-first/0"): (86, 0, 99, 99, 0, 0),
    ("multilingual", "co-occurrence/0"): (86, 0, 210, 210, 0, 7940),
    ("sparse", "keyed-lexical/0"): (17, 0, 182, 102, 0, 0),
    ("sparse", "fewest-records-first/0"): (17, 0, 215, 132, 0, 0),
    ("sparse", "co-occurrence/0"): (17, 0, 182, 102, 0, 200),
    ("long", "keyed-lexical/0"): (58, 0, 215, 156, 0, 0),
    ("long", "fewest-records-first/0"): (58, 0, 106, 101, 0, 0),
    ("long", "co-occurrence/0"): (58, 0, 201, 177, 2, 10695),
    ("flat", "keyed-lexical/0"): (58, 0, 184, 101, 0, 0),
    ("flat", "fewest-records-first/0"): (58, 0, 171, 171, 0, 0),
    ("flat", "co-occurrence/0"): (58, 0, 183, 183, 0, 6206),
    ("recurring-noise", "keyed-lexical/0"): (73, 0, 198, 171, 0, 0),
    ("recurring-noise", "fewest-records-first/0"): (73, 0, 88, 63, 0, 0),
    ("recurring-noise", "co-occurrence/0"): (73, 0, 215, 215, 4, 7664),
    ("many-groups", "keyed-lexical/0"): (128, 84, 900, 762, 9, 0),
    ("many-groups", "fewest-records-first/0"): (128, 84, 783, 783, 0, 0),
    ("many-groups", "co-occurrence/0"): (128, 84, 855, 855, 24, 15297),
    ("one-large", "keyed-lexical/0"): (46, 0, 208, 168, 0, 0),
    ("one-large", "fewest-records-first/0"): (46, 0, 147, 147, 0, 0),
    ("one-large", "co-occurrence/0"): (46, 0, 223, 223, 3, 5796),
}


class MeasureTest(unittest.TestCase):
    def test_measures_by_hand(self):
        a, b, c = ids("a", "b", "c")
        records = records_of((9, [a]), (1, [a, c]), (4, [b]), (4, [b, c]), (2, [c]), (3, []))
        group = {rid: 0 if n < 9 else 1 for n, (rid, _) in enumerate(records)}
        corp = rt.Corpus("hand", 1, records, group, {}, (9, 14))
        order = rt.Order("hand/0", (a, b, c), len(records), 3, 3, rt.Cost(), 1, 3)
        m = rt.measure(corp, order)
        self.assertEqual(m["read"], 20)
        # At level 1: a holds 10 (9 of group 0), b holds 8 (all group 1);
        # c holds 2 and is too small to count.
        self.assertEqual(m["levels"][0], {"branches": 2, "records": 18, "largest": 17})
        self.assertEqual(m["levels"][1], {"branches": 0, "records": 0, "largest": 0})
        # a is 9/10 group 0 and holds all 9 of it: found. b is all group 1
        # but holds 8 of 14, under 2/3: missed.
        self.assertEqual((m["found"], m["missed"], m["best"]), (1, 1, [9, 8]))
        self.assertEqual((m["term_counts"], m["pair_table"], m["branches"], m["pairs"]), (3, 0, 5, 0))

    def test_the_reported_figures(self):
        seen = {}
        for name in rt.NAMED:
            corp = named(name)
            for make in ORDERS:
                m = rt.measure(corp, make(corp.records))
                first = m["levels"][0]
                seen[(name, m["order"])] = (m["ranked"], m["left_out"], first["records"], first["largest"],
                                            m["found"], m["pairs"])
        self.maxDiff = None
        self.assertEqual(seen, FIGURES)

    def test_a_pure_order_can_miss_every_group(self):
        corp = named("plain")
        fewest = rt.measure(corp, rt.fewest_first(corp.records))
        scored = rt.measure(corp, rt.by_score(corp.records))
        self.assertEqual(fewest["levels"][0]["largest"], fewest["levels"][0]["records"])
        self.assertEqual((fewest["found"], fewest["missed"]), (0, 4))
        self.assertEqual(scored["levels"][0]["largest"], scored["levels"][0]["records"])
        self.assertEqual((scored["found"], scored["missed"]), (4, 0))
        self.assertGreater(scored["levels"][0]["records"], 2 * fewest["levels"][0]["records"])

    def test_how_the_result_depends_on_the_formula(self):
        found = {}
        for label, corp in (("many-groups", named("many-groups")), ("at 5,000", scale(5000))):
            for formula, times in (("bound", (2, 1)), ("times-only", (3, 2)), ("spread-only", (2, 1)),
                                   ("above-chance", (2, 1)), ("per-record", (2, 1)), ("all-pairs", (2, 1))):
                m = rt.measure(corp, rt.by_score(corp.records, formula=formula, times=times))
                found[(label, formula)] = m["found"]
        self.assertEqual(found, {
            ("many-groups", "bound"): 24, ("many-groups", "times-only"): 0, ("many-groups", "spread-only"): 24,
            ("many-groups", "above-chance"): 0, ("many-groups", "per-record"): 1, ("many-groups", "all-pairs"): 0,
            ("at 5,000", "bound"): 5, ("at 5,000", "times-only"): 5, ("at 5,000", "spread-only"): 0,
            ("at 5,000", "above-chance"): 4, ("at 5,000", "per-record"): 0, ("at 5,000", "all-pairs"): 0,
        })


class CostTest(unittest.TestCase):
    """Steps counted from 500 to 50,000 records of the mixed corpus."""

    def test_the_steps_stay_within_a_bound_that_is_linear_in_the_records(self):
        for records, _ in rt.SCALE:
            corp = scale(records)
            read = sum(len(terms) for _, terms in corp.records)
            different = len({t for _, terms in corp.records for t in terms})
            for make in (rt.fewest_first, rt.by_score):
                order = make(corp.records)
                c = order.cost
                with self.subTest(records=records, order=order.name):
                    self.assertEqual(len(corp.records), records)
                    self.assertEqual((c.reads, c.kept), (read, different))
                    self.assertLessEqual(c.pairs, rt.MOST_PAIRS * records)
                    self.assertLessEqual(c.scored, rt.MOST_TERMS * (rt.MOST_TERMS - 1))
                    self.assertLessEqual(c.total(), 2 * read + rt.MOST_PAIRS * records + 127 * 128)
                    if make is rt.fewest_first:
                        self.assertEqual((c.pairs, c.scored), (0, 0))

    def test_ten_times_the_records_cost_about_ten_times_the_steps(self):
        for make in (rt.fewest_first, rt.by_score):
            steps = [make(scale(records).records).cost.total() for records, _ in rt.SCALE]
            with self.subTest(order=make.__name__):
                for small, large in zip(steps, steps[1:]):
                    # No more than 11/10 of ten times the steps. It may be
                    # fewer: the score's fixed part is spread thinner.
                    self.assertLessEqual(10 * large, 11 * 10 * small)
                    self.assertGreater(large, 5 * small)

    def test_the_pair_table_does_not_grow_with_the_records(self):
        for records, _ in rt.SCALE:
            corp = scale(records)
            kept, _ = rt.kept_terms(rt.record_counts(corp.records))
            taken, pairs = rt.pair_counts(corp.records, kept)
            with self.subTest(records=records):
                self.assertLessEqual(len(pairs), rt.MOST_TERMS * rt.MOST_TERMS)
                self.assertEqual(len(taken), len(kept))


# ---------------------------------------------------------------------------
# E56-T02: a change of order inside a measuring window

FIVE = tuple(ids("a", "b", "c", "d", "e"))


def selections(terms):
    """Every order of every subset of `terms`."""
    return [order for size in range(len(terms) + 1) for order in itertools.permutations(terms, size)]


def subsets(terms):
    """Every set of `terms`, as a record's terms."""
    return [tuple(t for at, t in enumerate(terms) if bits >> at & 1) for bits in range(1 << len(terms))]


def starts(p):
    return [p[:cut] for cut in range(1, len(p) + 1)]


class CheckerTest(unittest.TestCase):
    def setUp(self):
        self.a, self.b, self.c, self.d, self.e = FIVE

    def test_the_same_order_and_an_extension_are_allowed(self):
        old = (self.a, self.b)
        self.assertEqual(rt.check_change(old, old), (True, "same"))
        self.assertEqual(rt.check_change(old, old + (self.c,)), (True, "extended"))
        self.assertEqual(rt.check_change(old, old + (self.d, self.c)), (True, "extended"))
        self.assertEqual(rt.check_change((), (self.a,)), (True, "extended"))
        self.assertEqual(rt.check_change((), ()), (True, "same"))

    def test_every_other_change_is_refused_with_its_reason(self):
        old = (self.a, self.b, self.c)
        for new, why in (
                ((self.a, self.b), "term-dropped"),
                ((self.a, self.b, self.d), "term-dropped"),
                ((), "term-dropped"),
                ((self.b, self.a, self.c), "term-moved"),
                ((self.a, self.c, self.b, self.d), "term-moved"),
                ((self.d, self.a, self.b, self.c), "term-put-before"),
                ((self.a, self.b, self.d, self.c), "term-put-before"),
                ((self.a, self.b, self.c, self.d, self.d), "repeated-term"),
                ((self.a, self.a, self.b, self.c), "repeated-term")):
            with self.subTest(why=why, new=len(new)):
                self.assertEqual(rt.check_change(old, new), (False, why))
        self.assertEqual(set(rt.REFUSED), {"repeated-term", "past-the-limit", "term-dropped", "term-moved",
                                           "term-put-before"})

    def test_an_extension_past_the_limit_is_refused(self):
        terms = tuple(ids(*("w%d" % n for n in range(130))))
        self.assertEqual(rt.check_change(terms[:127], terms[:128]), (True, "extended"))
        self.assertEqual(rt.check_change(terms[:127], terms[:129]), (False, "past-the-limit"))
        self.assertEqual(rt.check_change(terms[:128], terms[:128]), (True, "same"))
        self.assertEqual(rt.check_change(terms[:2], terms[:4], most=3), (False, "past-the-limit"))

    def test_extend_keeps_the_old_order_whole_and_adds_after_it(self):
        old = (self.c, self.a)
        recounted = (self.b, self.a, self.d, self.c, self.e)
        new = rt.extend(old, recounted)
        self.assertEqual(new, (self.c, self.a, self.b, self.d, self.e))
        self.assertEqual(rt.check_change(old, new), (True, "extended"))
        # A term the recount no longer ranks keeps its position.
        self.assertEqual(rt.extend(old, (self.b,)), (self.c, self.a, self.b))
        # Past the limit nothing more is added.
        self.assertEqual(rt.extend(old, recounted, most=3), (self.c, self.a, self.b))
        self.assertEqual(rt.extend(old, recounted, most=2), old)
        self.assertEqual(rt.check_change(old, rt.extend(old, recounted, most=3), most=3), (True, "extended"))

    def test_moved_by_hand(self):
        records = [("r1", (self.a, self.b)), ("r2", (self.b,))]
        # Swapping two ranked terms moves the record that holds both.
        self.assertEqual(rt.moved(records, (self.a, self.b), (self.b, self.a)), ["r1"])
        # Going deeper, into a branch that did not exist, is not a move.
        self.assertEqual(rt.moved(records, (self.a,), (self.a, self.b)), [])
        self.assertEqual(rt.tree(records, (self.a,)), {(self.a,): ["r1"]})
        self.assertEqual(rt.tree(records, (self.a, self.b)),
                         {(self.a,): ["r1"], (self.a, self.b): ["r1"], (self.b,): ["r2"]})
        # A dropped term moves its records out, and a new term put first
        # takes them from the branch they were in.
        self.assertEqual(rt.moved(records, (self.a, self.b), (self.a,)), ["r1", "r2"])
        self.assertEqual(rt.moved(records, (self.b,), (self.a, self.b)), ["r1"])


class SmallTreeTest(unittest.TestCase):
    """Every case of a tree over five terms read three deep.

    The tree of all 32 records, one for each set of the five terms, has
    every branch any tree over these terms can have. A record's own
    branches depend on its terms alone, so if no record moves in that tree
    none moves in a tree of any of those records, however many of each."""

    @classmethod
    def setUpClass(cls):
        cls.orders = selections(FIVE)
        cls.records = [("r%02d" % n, terms) for n, terms in enumerate(subsets(FIVE))]
        cls.paths = {}
        for order in cls.orders:
            rank = rt.ranks(order)
            cls.paths[order] = [starts(rt.path(terms, rank)) for _, terms in cls.records]

    def extensions(self, old):
        left = [t for t in FIVE if t not in old]
        return [old + more for more in selections(left)]

    def any_moved(self, old, new):
        was, now = self.paths[old], self.paths[new]
        existing = {p for line in was for p in line}
        return any([p for p in now[i] if p in existing] != was[i] for i in range(len(was)))

    def test_the_cases(self):
        self.assertEqual(len(self.orders), 326)
        self.assertEqual(len(self.records), 32)
        self.assertEqual(sum(len(self.extensions(old)) for old in self.orders), 1631)
        self.assertEqual(rt.DEPTH, 3)

    def test_an_extension_moves_no_record_between_existing_branches(self):
        deeper = full = 0
        for old in self.orders:
            for new in self.extensions(old):
                self.assertEqual(rt.check_change(old, new)[0], True)
                self.assertEqual(rt.moved(self.records, old, new), [])
                fresh = set(new[len(old):])
                for was, now in zip(self.paths[old], self.paths[new]):
                    # Every branch the record was in, it is still in.
                    self.assertEqual(now[:len(was)], was)
                    if len(was) == 3:
                        self.assertEqual(now, was)
                        full += 1
                    elif len(now) > len(was):
                        # A record with fewer ranked terms than the tree
                        # reads splits further, by new terms only.
                        self.assertLessEqual(set(now[-1][len(was):]), fresh)
                        deeper += 1
        self.assertEqual((deeper, full), (31000, 5520))

    def test_every_other_change_is_refused_and_moves_some_record(self):
        allowed = refused = 0
        for old in self.orders:
            for new in self.orders:
                ok, why = rt.check_change(old, new)
                if ok:
                    allowed += 1
                    self.assertFalse(self.any_moved(old, new))
                else:
                    refused += 1
                    self.assertIn(why, ("term-dropped", "term-moved", "term-put-before"))
                    self.assertTrue(self.any_moved(old, new), (old, new))
        self.assertEqual((allowed, refused), (1631, 326 * 326 - 1631))

    def test_moved_agrees_on_changes_that_are_refused(self):
        for old in self.orders[::7]:
            for new in self.orders[::11]:
                with self.subTest(old=len(old), new=len(new)):
                    self.assertEqual(bool(rt.moved(self.records, old, new)), self.any_moved(old, new))

    def test_the_tree_of_every_record_stands_for_every_tree(self):
        # Checked outright on three terms: every set of the 8 records.
        three = FIVE[:3]
        kinds = subsets(three)
        for old in selections(three):
            left = [t for t in three if t not in old]
            for new in (old + more for more in selections(left)):
                for bits in range(1 << len(kinds)):
                    records = [("r%d" % n, kinds[n]) for n in range(len(kinds)) if bits >> n & 1]
                    self.assertEqual(rt.moved(records, old, new), [])


class LargerCasesTest(unittest.TestCase):
    """A property test over larger trees, with seed 5630."""

    def test_an_extension_moves_nothing_and_any_other_change_can(self):
        draws = rt.Draws(5630)
        terms = ids(*("t%d" % n for n in range(40)))
        split = 0
        for trial in range(300):
            depth = draws.between(1, 5)
            order = draws.shuffled(terms)
            old = tuple(order[:draws.between(0, 25)])
            more = draws.shuffled(order[len(old):])
            new = old + tuple(more[:draws.below(len(more) + 1)])
            records = [("r%03d" % n, tuple(draws.shuffled(terms)[:draws.below(9)])) for n in range(80)]
            with self.subTest(trial=trial):
                self.assertEqual(rt.check_change(old, new)[0], True)
                self.assertEqual(rt.moved(records, old, new, depth), [])
                was, now = rt.tree(records, old, depth), rt.tree(records, new, depth)
                for p, members in was.items():
                    self.assertEqual(now[p], members)
                split += len(now) > len(was)
                if len(old) < 2:
                    continue
                # Three changes that are not extensions, each with a record
                # that shows the move.
                i = draws.below(len(old) - 1)
                swapped = old[:i] + (old[i + 1], old[i]) + old[i + 2:]
                both = records + [("w", (old[i], old[i + 1])), ("x", (old[i + 1],))]
                self.assertEqual(rt.check_change(old, swapped), (False, "term-moved"))
                self.assertIn("w", rt.moved(both, old, swapped, max(depth, 2)))
                dropped = old[:i] + old[i + 1:]
                self.assertEqual(rt.check_change(old, dropped), (False, "term-dropped"))
                self.assertIn("w", rt.moved(records + [("w", (old[i],))], old, dropped, depth))
                if len(old) < len(terms):
                    other = order[len(old)]
                    before = (other,) + old
                    self.assertEqual(rt.check_change(old, before), (False, "term-put-before"))
                    self.assertIn("w", rt.moved(records + [("w", (other, old[0]))], old, before, depth))
        self.assertGreater(split, 100)


class MarkTest(unittest.TestCase):
    def test_the_thresholds_in_whole_counts(self):
        self.assertEqual(rt.mark(60, 40), "saturated")
        self.assertEqual(rt.mark(60, 39, before="clear"), "clear")
        self.assertEqual(rt.mark(60, 39, before="saturated"), "saturated")
        self.assertIsNone(rt.mark(60, 39))
        self.assertEqual(rt.mark(60, 21, before="saturated"), "saturated")
        self.assertEqual(rt.mark(60, 20, before="saturated"), "clear")
        self.assertEqual(rt.mark(60, 0), "clear")
        self.assertEqual(rt.mark(60, 60), "saturated")

    def test_the_ticket_s_worked_case(self):
        # 60 gained and 50 adding nothing: 3 * 50 >= 2 * 60, saturated.
        self.assertGreaterEqual(3 * 50, 2 * 60)
        self.assertEqual(rt.mark(60, 50, before="clear"), "saturated")
        # A recount makes 16 of the 50 begin a branch: 34 add nothing,
        # 3 * 34 < 2 * 60, and the mark does not turn.
        self.assertLess(3 * (50 - 16), 2 * 60)
        self.assertGreater(3 * (50 - 16), 60)
        self.assertEqual(rt.mark(60, 50 - 16, before="clear"), "clear")

    def test_under_the_floor_the_mark_stays(self):
        self.assertEqual(rt.FLOOR, 20)
        self.assertEqual(rt.mark(19, 19, before="clear"), "clear")
        self.assertEqual(rt.mark(20, 20, before="clear"), "saturated")
        self.assertIsNone(rt.mark(0, 0, floor=0))
        self.assertEqual(rt.mark(3, 3, floor=1), "saturated")
        with self.assertRaises(rt.OrderError):
            rt.mark(3, 4)


class WindowTest(unittest.TestCase):
    def setUp(self):
        self.a, self.b, self.c, self.d, self.e = FIVE

    def test_a_window_by_hand(self):
        base = [("r1", (self.a,)), ("r2", (self.a, self.b))]
        gained = [("g1", (self.b,)), ("g2", (self.b,)), ("g3", (self.a, self.b)), ("g4", (self.c,))]
        held = rt.window(base, gained, (self.a, self.b), (self.a, self.b), floor=4)
        self.assertEqual(held["change"], (True, "same"))
        # g1 is the first record whose path begins with b. g2 follows it,
        # g3 follows r2, and g4 holds no ranked term.
        self.assertEqual((held["moved"], held["gained"], held["began"], held["new_branches"], held["nothing"]),
                         (0, 4, 1, 1, 3))
        self.assertEqual((held["began_first"], held["nothing_first"]), (1, 3))
        self.assertEqual((held["mark"], held["mark_first"]), ("saturated", "saturated"))
        wider = rt.window(base, gained, (self.a, self.b), (self.a, self.b, self.c), floor=4)
        self.assertEqual(wider["change"], (True, "extended"))
        self.assertEqual((wider["moved"], wider["began"], wider["nothing"], wider["mark"]), (0, 2, 2, "clear"))
        other = rt.window(base, gained, (self.a, self.b), (self.b, self.a), floor=4)
        self.assertEqual(other["change"], (False, "term-moved"))
        self.assertEqual((other["moved"], other["base"]), (1, 2))

    def test_a_branch_below_the_first_level_counts_in_one_reading_only(self):
        base = [("r1", (self.a,))]
        gained = [("g1", (self.a, self.b)), ("g2", (self.a, self.b))]
        w = rt.window(base, gained, (self.a, self.b), (self.a, self.b), floor=2)
        self.assertEqual((w["began"], w["nothing"], w["mark"]), (1, 1, "clear"))
        self.assertEqual((w["began_first"], w["nothing_first"], w["mark_first"]), (0, 2, "saturated"))

    def test_an_extension_moves_nothing_on_the_corpora(self):
        for name in rt.WINDOWS:
            before, gained = rt.window_case(name)
            for make in (rt.fewest_first, rt.by_score):
                start = make(before.records)
                recounted = make(before.records + gained.records)
                new = rt.extend(start.terms, recounted.terms)
                with self.subTest(window=name, order=start.name):
                    self.assertGreater(len(new), len(start.terms))
                    self.assertEqual(rt.check_change(start.terms, new), (True, "extended"))
                    self.assertEqual(rt.moved(before.records, start.terms, new), [])
                    self.assertEqual(rt.check_change(start.terms, recounted.terms)[0], False)
                    self.assertTrue(rt.moved(before.records, start.terms, recounted.terms))
                    was = rt.tree(before.records, start.terms)
                    now = rt.tree(before.records, new)
                    self.assertEqual({p: now[p] for p in was}, was)

    def test_the_window_run(self):
        seen = {}
        for name in rt.WINDOWS:
            for make in (rt.fewest_first, rt.by_score):
                for treatment in rt.TREATMENTS:
                    w = rt.window_run(name, make, treatment)
                    seen[(name, rt.ORDER_NAMES[make], treatment)] = (
                        w["change"][1], w["ranked"], w["moved"], w["gained"], w["began"], w["nothing"], w["mark"],
                        w["began_first"], w["mark_first"], w["new_group"])
        self.maxDiff = None
        self.assertEqual(seen, WINDOW_FIGURES)

    def test_a_recount_alone_can_turn_the_mark(self):
        held = rt.window_run("plain", rt.by_score, "held")
        extended = rt.window_run("plain", rt.by_score, "extended")
        recounted = rt.window_run("plain", rt.by_score, "recounted")
        self.assertEqual((held["mark"], extended["mark"], recounted["mark"]), ("clear", "clear", "saturated"))
        self.assertEqual((held["moved"], extended["moved"]), (0, 0))
        self.assertGreater(recounted["moved"], 0)


class ErasedTest(unittest.TestCase):
    """A record erased inside the window: the order is held, the record
    leaves its branches, and the counts are those of the records left."""

    def setUp(self):
        self.a, self.b, self.c, self.d, self.e = FIVE
        self.order = (self.a, self.b)
        self.base = [("r1", (self.a,)), ("r2", (self.b,)), ("r3", (self.a, self.b))]
        self.gained = [("g1", (self.a, self.c)), ("g2", (self.b, self.a)), ("g3", (self.b, self.a))]

    def test_no_other_record_s_path_changes(self):
        rank = rt.ranks(self.order)
        records = self.base + self.gained
        was = {rid: rt.path(terms, rank) for rid, terms in records}
        for gone in ("r1", "r3", "g2"):
            left = [r for r in records if r[0] != gone]
            with self.subTest(erased=gone):
                self.assertEqual({rid: rt.path(terms, rank) for rid, terms in left},
                                 {rid: p for rid, p in was.items() if rid != gone})
                self.assertEqual(rt.moved(left, self.order, self.order), [])

    def test_the_counts_are_those_of_the_records_left(self):
        whole = rt.window(self.base, self.gained, self.order, self.order, floor=1)
        self.assertEqual((whole["gained"], whole["began"], whole["nothing"]), (3, 0, 3))
        for gone in (("g1",), ("r3",), ("r3", "g2"), ("r1", "r2", "r3")):
            with self.subTest(erased=gone):
                got = rt.window(self.base, self.gained, self.order, self.order, floor=1, erased=gone)
                want = rt.window([r for r in self.base if r[0] not in gone],
                                 [r for r in self.gained if r[0] not in gone], self.order, self.order, floor=1)
                self.assertEqual(got, want)

    def test_erasing_the_record_that_held_a_branch_lets_the_next_begin_it(self):
        # r3 alone held the branch a then b before the window.
        w = rt.window(self.base, self.gained, self.order, self.order, floor=1, erased=("r3",))
        self.assertEqual((w["gained"], w["began"], w["nothing"], w["mark"]), (3, 1, 2, "saturated"))
        # With g2 erased as well, g3 is the one that began it.
        w = rt.window(self.base, self.gained, self.order, self.order, floor=1, erased=("r3", "g2"))
        self.assertEqual((w["gained"], w["began"], w["nothing"], w["mark"]), (2, 1, 1, "clear"))

    def test_a_recount_after_erasure_is_another_order_and_can_move_a_record(self):
        rare, wide = ids("rare", "wide")
        base = records_of((8, [rare, wide]), (8, [wide]))
        start = rt.fewest_first(base)
        self.assertEqual(start.terms, (rare, wide))
        left = base[1:]
        recounted = rt.fewest_first(left)
        self.assertEqual(recounted.terms, (wide,))
        self.assertEqual(rt.check_change(start.terms, recounted.terms), (False, "term-dropped"))
        self.assertEqual(len(rt.moved(left, start.terms, recounted.terms)), 7)
        # Held, nothing moves and the branch keeps its seven records.
        self.assertEqual(rt.moved(left, start.terms, start.terms), [])
        self.assertEqual(len(rt.tree(left, start.terms)[(rare,)]), 7)


# What the findings report for each window, order and treatment: the
# checker's verdict, terms ranked at the end, base records moved, records
# gained, how many began a branch at any level, how many added nothing, the
# mark, the same at the first level only, and the new group's best branch.
WINDOW_FIGURES = {
    ("plain", "fewest-records-first/0", "held"): ("same", 37, 0, 60, 33, 27, "clear", 4, "saturated", (0, 12)),
    ("plain", "fewest-records-first/0", "extended"): ("extended", 46, 0, 60, 33, 27, "clear", 4, "saturated", (0, 12)),
    ("plain", "fewest-records-first/0", "recounted"): ("term-moved", 46, 64, 60, 50, 10, "clear", 3, "saturated", (8, 12)),
    ("plain", "co-occurrence/0", "held"): ("same", 37, 0, 60, 21, 39, "clear", 6, "saturated", (8, 12)),
    ("plain", "co-occurrence/0", "extended"): ("extended", 46, 0, 60, 22, 38, "clear", 6, "saturated", (8, 12)),
    ("plain", "co-occurrence/0", "recounted"): ("term-moved", 46, 21, 60, 19, 41, "saturated", 4, "saturated", (10, 12)),
    ("mixed", "fewest-records-first/0", "held"): ("same", 104, 0, 120, 47, 73, "clear", 0, "saturated", (0, 20)),
    ("mixed", "fewest-records-first/0", "extended"): ("extended", 109, 0, 120, 54, 66, "clear", 1, "saturated", (0, 20)),
    ("mixed", "fewest-records-first/0", "recounted"): ("term-moved", 109, 97, 120, 55, 65, "clear", 3, "saturated", (8, 20)),
    ("mixed", "co-occurrence/0", "held"): ("same", 104, 0, 120, 26, 94, "saturated", 1, "saturated", (0, 20)),
    ("mixed", "co-occurrence/0", "extended"): ("extended", 109, 0, 120, 33, 87, "saturated", 2, "saturated", (0, 20)),
    ("mixed", "co-occurrence/0", "recounted"): ("term-moved", 109, 65, 120, 28, 92, "saturated", 4, "saturated", (14, 20)),
}


if __name__ == "__main__":
    unittest.main()
