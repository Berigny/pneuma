"""Candidate orders of terms for the record tree, in Python (design section 8).

Standard library only, whole numbers only: no floating point, no seed and no
clock in any order or tree. This is reference code for an experiment
(E56-T01), not a shipped rule: E46-T03 compares the orders and E30-T06
builds the one it recommends. Only the corpus generator takes a seed, and
only the report at the foot reads a clock.

    term_id(key, word)                a word's keyed id, as the exact index has it
    Corpus, corpus(seed, sizes, ...)  synthetic records in planted groups
    named(name)                       the corpora the findings report
    scaled(seed, records)             the mixed corpus at any record count
    Order                             a named order with its limits and cost
    fewest_first(records)             candidate 1: fewest records first
    by_score(records)                 candidate 2: the co-occurrence score
    lexical(records)                  the baseline: term ids in their own order
    path(terms, rank)                 the terms the tree reads for one record
    tree(records, order)              every branch of the tree with its records
    measure(corpus, order)            purity with coverage, missed groups,
                                      memory and pair count, in whole numbers

A change of order inside a measuring window (E56-T02):

    check_change(old, new)            whether the new order begins with the
                                      whole old order; anything else is refused
    extend(old, recounted)            the old order, then the terms it does
                                      not rank, in the recounted order
    moved(records, old, new)          the records a change of order moves
                                      between the branches that existed
    window(base, gained, start, end)  what a window counts under the order
                                      held at its end, and the mark it gives
    mark(gained, nothing)             saturated, clear or as it was

The limits, and what happens past each (the findings give the reasons):

    LEAST_RECORDS   a term is eligible when at least this many records hold
                    it; a term held by fewer is never ranked
    MOST_TERMS      an order ranks at most this many terms: the eligible
                    terms held by the most records, a tie going to the
                    smaller term id. The rest are left out: the tree never
                    reads them, and the order says how many there were
    MOST_OF_RECORD  the co-occurrence score counts pairs among at most this
                    many of a record's ranked terms: those held by the
                    fewest records, a tie going to the smaller term id. A
                    record's other terms add no pair, so one record adds at
                    most MOST_PAIRS pairs whatever its length
    DEPTH           the tree reads at most this many terms of a record

A record is (record id, terms). Its terms are read as a set, so neither
their order nor a repeat changes anything. Every check is explicit, never
`assert`, so `python3 -O` keeps them.
"""

import functools
import hashlib
import heapq
import hmac

# The same construction as the exact index's term ids
# (docs/contracts/recall.md, section 1.3; tools/ref/recall.py).
TERM_LABEL = b"pneuma-term/1"
TERM_ID_LEN = 16

LEAST_RECORDS = 8
MOST_TERMS = 128
MOST_OF_RECORD = 16
MOST_PAIRS = MOST_OF_RECORD * (MOST_OF_RECORD - 1) // 2
DEPTH = 3
# A branch of the tree is a candidate once it holds as many records as
# step 1 asks of a kind (design section 8). Sessions and days are not
# modelled here.
BRANCH_RECORDS = 8
# A pair of terms is bound when it is met at least TIMES as often as
# chance would give, as (numerator, denominator), and above chance by at
# least SPREAD times the square root of what chance would give (`bound`,
# below, and the findings, "The score").
TIMES = (2, 1)
SPREAD = 3

FEWEST_FIRST = "fewest-records-first/0"
BY_SCORE = "co-occurrence/0"
LEXICAL = "keyed-lexical/0"
# The other formulas the findings try the score against.
FORMULAS = ("bound", "times-only", "spread-only", "above-chance", "per-record", "all-pairs")


class OrderError(ValueError):
    """An order was asked for with limits it cannot keep."""


def term_id(key, word):
    """The first 16 bytes of HMAC-SHA256 under `key` of the label, a zero
    byte and the word's UTF-8 bytes, as 32 lowercase hex digits."""
    mac = hmac.new(key, TERM_LABEL + b"\x00" + word.encode("utf-8"), hashlib.sha256)
    return mac.digest()[:TERM_ID_LEN].hex()


# ---------------------------------------------------------------------------
# The synthetic corpus

_MASK = (1 << 64) - 1
_MULTIPLIER = 0x2545F4914F6CDD1D
# Three made-up scripts of 32 syllables each. No word here is a word of any
# language; the second and third stand for the same group written in other
# languages, so that a group's two vocabularies share no term id.
_SCRIPTS = (
    tuple(c + v for c in "gklmnrvz" for v in "aiou"),
    tuple(c + v for c in "γκλμνρβζ" for v in "αιου"),
    tuple(c + v for c in "гклмнрвз" for v in "аиоу"),
)
STYLES = ("plain", "sparse", "long")
TOPIC_WORDS = 12
COMMON_WORDS = 10


class Draws:
    """xorshift64* over 64-bit whole numbers, as the scenario format's
    pseudo-words use (docs/contracts/synth.md, section 2.1). The seed is
    the first state and is never 0."""

    def __init__(self, seed):
        if not 0 < seed <= _MASK:
            raise OrderError("a seed is 1 to 2^64 - 1")
        self.x = seed

    def next(self):
        x = self.x
        x ^= x >> 12
        x ^= (x << 25) & _MASK
        x ^= x >> 27
        self.x = x
        return (x * _MULTIPLIER) & _MASK

    def below(self, n):
        """A whole number from 0 to n - 1, from the top 32 bits."""
        return (self.next() >> 32) % n

    def between(self, low, high):
        return low + self.below(high - low + 1)

    def shuffled(self, items):
        """A copy of `items` in a drawn order (Fisher and Yates)."""
        out = list(items)
        for i in range(len(out) - 1, 0, -1):
            j = self.below(i + 1)
            out[i], out[j] = out[j], out[i]
        return out

    def weighted(self, weights, count):
        """`count` different positions, each drawn by its whole weight
        among those left."""
        left = list(range(len(weights)))
        out = []
        for _ in range(min(count, len(left))):
            x = self.below(sum(weights[i] for i in left))
            for at, i in enumerate(left):
                if x < weights[i]:
                    out.append(left.pop(at))
                    break
                x -= weights[i]
        return out


def pseudo_word(number, script=0):
    """Word `number` of a script: its base-32 digits as syllables, at
    least two. Different numbers give different words."""
    table = _SCRIPTS[script]
    out = [table[number % 32]]
    number //= 32
    while number or len(out) < 2:
        out.append(table[number % 32])
        number //= 32
    return "".join(reversed(out))


def corpus_key(seed):
    """A corpus's term key: SHA-256 of a label, a zero byte and the seed
    in decimal."""
    return hashlib.sha256(b"pneuma-record-tree-corpus/0\x00" + str(seed).encode("ascii")).digest()


class Corpus:
    """Synthetic records with the group each was planted in.

    `records` is a list of (record id, terms); `group` and `style` map a
    record id to its planted group and to "plain", "sparse" or "long". The
    planted groups are for measuring only: no order reads them."""

    def __init__(self, name, seed, records, group, style, sizes):
        self.name = name
        self.seed = seed
        self.records = records
        self.group = group
        self.style = style
        self.sizes = tuple(sizes)


def _weights(count, skewed):
    """Whole weights for a vocabulary: 12, 6, 4, 3, 2, 2, 1, ... when
    skewed, so a few words lead as they do in real text; all 1 when flat."""
    if not skewed:
        return [1] * count
    return [max(1, count // (j + 1)) for j in range(count)]


def corpus(seed, sizes, name="corpus", two_scripts=(), sparse_in=0, long_in=0, skewed=True,
           noise_pool=None, start=0, key_seed=None):
    """Synthetic records in len(sizes) planted groups.

    A plain record holds 3 to 6 of its group's 12 words, 2 to 4 of 10 words
    every group shares, and 0 to 2 noise words from a pool of `noise_pool`
    (one a record by default, so few noise words are eligible). One record
    in `sparse_in` is sparse, with 1 to 3 terms; one in `long_in` is long,
    with its group's whole vocabulary, words of two other groups, every
    shared word and 200 to 300 words no other record holds, some repeated.
    A group listed in `two_scripts` is written in two made-up scripts, a
    record in one or the other and one record in eight in both; its two
    vocabularies and their shared words have no term id in common.

    The term key is SHA-256 of a label and the seed, so term ids are keyed
    hashes and say nothing of the words. Record ids count from `start`.
    With `key_seed`, the key is another corpus's, so that records gained
    later share its term ids: a group at the same position in `sizes` has
    the same words in both, and a size of 0 keeps a group's words unused.
    """
    draws = Draws(seed)
    key = corpus_key(seed if key_seed is None else key_seed)
    total = sum(sizes)
    if noise_pool is None:
        noise_pool = max(1, total)
    ids = {}

    def tid(number, script=0):
        got = ids.get((number, script))
        if got is None:
            got = ids[(number, script)] = term_id(key, pseudo_word(number, script))
        return got

    # Word numbers: the shared words, each group's words, the noise pool,
    # then the words only one long record holds.
    first_noise = COMMON_WORDS + TOPIC_WORDS * len(sizes)
    fresh = [first_noise + noise_pool]
    topic_weights = _weights(TOPIC_WORDS, skewed)
    common_weights = _weights(COMMON_WORDS, skewed)

    def topic_word(g, j, script):
        return tid(COMMON_WORDS + TOPIC_WORDS * g + j, script)

    def one(g):
        scripts = (0,)
        if g in two_scripts:
            scripts = (0, 1) if draws.below(8) == 0 else (draws.below(2),)
        style = "plain"
        if long_in and draws.below(long_in) == 0:
            style = "long"
        elif sparse_in and draws.below(sparse_in) == 0:
            style = "sparse"
        terms = []
        if style == "sparse":
            want = draws.between(1, 3)
            if draws.below(4):
                terms += [topic_word(g, j, scripts[0]) for j in draws.weighted(topic_weights, 1)]
            terms += [tid(j, scripts[0]) for j in draws.weighted(common_weights, want - len(terms))]
        elif style == "long":
            for s in scripts:
                terms += [topic_word(g, j, s) for j in range(TOPIC_WORDS)]
                terms += [tid(j, s) for j in range(COMMON_WORDS)]
            for step in (1, 2):
                other = (g + step) % len(sizes)
                terms += [topic_word(other, j, 0) for j in draws.weighted(topic_weights, 3)]
            for _ in range(draws.between(200, 300)):
                terms.append(tid(fresh[0]))
                fresh[0] += 1
            terms += terms[: draws.between(5, 20)]
        else:
            for s in scripts:
                terms += [topic_word(g, j, s) for j in draws.weighted(topic_weights, draws.between(3, 6))]
                terms += [tid(j, s) for j in draws.weighted(common_weights, draws.between(2, 4))]
            terms += [tid(first_noise + draws.below(noise_pool)) for _ in range(draws.below(3))]
        return style, draws.shuffled(terms)

    planted = draws.shuffled([g for g, size in enumerate(sizes) for _ in range(size)])
    records, group, style = [], {}, {}
    for at, g in enumerate(planted):
        rid = "r%07d" % (start + at)
        style[rid], terms = one(g)
        group[rid] = g
        records.append((rid, tuple(terms)))
    return Corpus(name, seed, records, group, style, sizes)


def scaled(seed, records, name="mixed"):
    """The mixed corpus at any record count: six groups in the shares 5, 5,
    4, 3, 2 and 1 of 20, the third written in two scripts, one record in
    ten sparse and one in forty long."""
    shares = (5, 5, 4, 3, 2, 1)
    sizes = [records * s // 20 for s in shares]
    sizes[0] += records - sum(sizes)
    return corpus(seed, sizes, name=name, two_scripts=(2,), sparse_in=10, long_in=40)


# The corpora the findings report, each with its fixed seed.
NAMED = {
    "plain": lambda: corpus(5601, (30, 30, 30, 30), name="plain"),
    "mixed": lambda: scaled(5602, 1200),
    "multilingual": lambda: corpus(5603, (60, 60, 60, 60), name="multilingual", two_scripts=(0, 1, 2, 3)),
    "sparse": lambda: corpus(5604, (60, 60, 60, 60), name="sparse", sparse_in=1),
    "long": lambda: corpus(5605, (60, 60, 60, 60), name="long", long_in=4),
    "flat": lambda: corpus(5606, (60, 60, 60, 60), name="flat", skewed=False),
    "recurring-noise": lambda: corpus(5607, (60, 60, 60, 60), name="recurring-noise", noise_pool=24),
    "many-groups": lambda: corpus(5608, (40,) * 24, name="many-groups"),
    "one-large": lambda: corpus(5609, (150, 30, 30, 30), name="one-large"),
}
# The seeds of the mixed corpus at the three sizes of the cost run.
SCALE = ((500, 5612), (5000, 5613), (50000, 5614))


def named(name):
    """One of the corpora the findings report."""
    return NAMED[name]()


# ---------------------------------------------------------------------------
# The orders

class Cost:
    """What working out an order did, in whole numbers.

    `reads` counts each term of each record once as it is counted, `kept`
    each different term looked at when the ranked terms are chosen, `pairs`
    each pair added, and `scored` each pair of ranked terms the score
    looks at."""

    def __init__(self):
        self.reads = 0
        self.kept = 0
        self.pairs = 0
        self.scored = 0

    def total(self):
        return self.reads + self.kept + self.pairs + self.scored


class Order:
    """A named order of term ids, with its limits and what it left out."""

    def __init__(self, name, terms, records, different, eligible, cost, least, most, of_record=None,
                 scores=None):
        self.name = name
        self.terms = tuple(terms)
        self.rank = {t: i for i, t in enumerate(self.terms)}
        self.records = records
        # How many different terms were counted, how many were eligible and
        # how many of those the limit left out.
        self.different = different
        self.eligible = eligible
        self.left_out = eligible - len(self.terms)
        self.cost = cost
        # The limits it was worked out under; `of_record` is None for an
        # order that counts no pairs.
        self.least = least
        self.most = most
        self.of_record = of_record
        self.scores = scores


def record_counts(records, cost=None):
    """How many records hold each term. A repeat inside a record counts
    once; every term read counts toward the cost."""
    counts = {}
    for _, terms in records:
        if cost is not None:
            cost.reads += len(terms)
        for t in set(terms):
            counts[t] = counts.get(t, 0) + 1
    return counts


def _limits(least, most):
    if least < 1 or most < 1:
        raise OrderError("the least record count and the most terms are at least 1")


def kept_terms(counts, least=LEAST_RECORDS, most=MOST_TERMS, cost=None):
    """The eligible terms an order may rank, fewest records first with a
    tie going to the smaller term id, and how many terms were eligible.

    Past `most`, the eligible terms held by the fewest records are left
    out, the larger term id first among those tied."""
    _limits(least, most)
    if cost is not None:
        cost.kept += len(counts)
    eligible = [(-n, t) for t, n in counts.items() if n >= least]
    kept = heapq.nsmallest(most, eligible)
    return [t for _, t in sorted((-n, t) for n, t in kept)], len(eligible)


def fewest_first(records, least=LEAST_RECORDS, most=MOST_TERMS):
    """Candidate 1: the kept terms, fewest records first, a tie going to
    the smaller term id."""
    cost = Cost()
    counts = record_counts(records, cost)
    kept, eligible = kept_terms(counts, least, most, cost)
    return Order(FEWEST_FIRST, kept, len(records), len(counts), eligible, cost, least, most)


def lexical(records, least=LEAST_RECORDS, most=MOST_TERMS):
    """The baseline the design names: the kept terms in the order of their
    own ids, which are keyed hashes and so mean nothing."""
    cost = Cost()
    counts = record_counts(records, cost)
    kept, eligible = kept_terms(counts, least, most, cost)
    return Order(LEXICAL, sorted(kept), len(records), len(counts), eligible, cost, least, most)


def pair_counts(records, kept, of_record=MOST_OF_RECORD, cost=None):
    """For the kept terms, in their fewest-first order: how many records
    took each term, and how many took each pair.

    A record takes at most `of_record` of its kept terms, those held by the
    fewest records. `pairs[a * len(kept) + b]`, a < b, counts the records
    that took both; the table's size is fixed by `kept`, never by the
    record count."""
    if of_record < 2:
        raise OrderError("a record must offer at least two terms to make a pair")
    width = len(kept)
    position = {t: i for i, t in enumerate(kept)}
    taken = [0] * width
    pairs = [0] * (width * width)
    added = 0
    for _, terms in records:
        mine = sorted({position[t] for t in terms if t in position})[:of_record]
        for x, a in enumerate(mine):
            taken[a] += 1
            row = a * width
            for b in mine[x + 1:]:
                pairs[row + b] += 1
            added += len(mine) - x - 1
    if cost is not None:
        cost.pairs += added
    return taken, pairs


def bound(both, a, b, records, times=TIMES, spread=SPREAD):
    """Whether two terms are bound: `both` records took the pair, `a` and
    `b` took each term, of `records` in all. Chance would give the pair
    a * b / records. The pair is bound when both of these hold:

    - it was met at least `times` as often as chance, `times` a
      (numerator, denominator) pair: both / (a*b/records) >= n / d;
    - its count is above chance by at least `spread` times the square root
      of what chance would give: (both - a*b/records)^2 >=
      spread^2 * a*b/records.

    Each is cross-multiplied into whole numbers, the first by d * a * b
    and the second by records^2, so nothing is divided and no root is
    taken. `times` (0, 1) or `spread` 0 switches that test off."""
    over = both * records - a * b
    return (over > 0 and times[1] * both * records >= times[0] * a * b
            and over * over >= spread * spread * a * b * records)


def _score(formula, a, taken, both, records, times, spread):
    """Term `a`'s score as (numerator, denominator), both whole.

    `both(a, b)` is the number of records that took both terms. "bound" is
    the score; the rest are what the findings try it against."""
    if formula not in FORMULAS:
        raise OrderError("unknown formula: " + formula)
    if formula == "times-only":
        spread = 0
    elif formula == "spread-only":
        times = (0, 1)
    top = 0
    for b in range(len(taken)):
        if b == a:
            continue
        c = both(a, b)
        if formula == "above-chance":
            top += max(0, c * records - taken[a] * taken[b])
        elif formula == "all-pairs":
            top += c
        elif bound(c, taken[a], taken[b], records, times, spread):
            top += c
    if formula == "above-chance":
        return top, max(1, records)
    if formula == "per-record":
        return top, max(1, taken[a])
    return top, 1


def higher(x, y):
    """Whether score x is higher than score y, by cross-multiplying. Both
    denominators are positive, so nothing is divided."""
    return x[0] * y[1] > y[0] * x[1]


def by_score(records, least=LEAST_RECORDS, most=MOST_TERMS, of_record=MOST_OF_RECORD,
             formula="bound", times=TIMES, spread=SPREAD):
    """Candidate 2: the kept terms, highest co-occurrence score first, a
    tie going to the smaller term id.

    A term's score is the number of times it was taken together with a
    term it is bound to, summed over those terms (`bound`, above). Scores
    are (numerator, denominator) pairs compared by cross-multiplying; this
    formula's denominator is 1. The other formulas and settings are for
    the findings' comparison only."""
    cost = Cost()
    counts = record_counts(records, cost)
    kept, eligible = kept_terms(counts, least, most, cost)
    taken, pairs = pair_counts(records, kept, of_record, cost)
    width = len(kept)

    def both(a, b):
        return pairs[a * width + b] if a < b else pairs[b * width + a]

    scores = [_score(formula, a, taken, both, len(records), times, spread) for a in range(width)]
    cost.scored += width * (width - 1)

    def compare(a, b):
        if higher(scores[a], scores[b]):
            return -1
        if higher(scores[b], scores[a]):
            return 1
        return -1 if kept[a] < kept[b] else 1

    ranked = sorted(range(width), key=functools.cmp_to_key(compare))
    name = BY_SCORE
    if formula != "bound" or tuple(times) != TIMES or spread != SPREAD:
        name = "%s:%s:%d/%d:%d" % (BY_SCORE, formula, times[0], times[1], spread)
    return Order(name, [kept[a] for a in ranked], len(records), len(counts), eligible, cost, least, most,
                 of_record=of_record, scores={kept[a]: scores[a] for a in range(width)})


ORDERS = {FEWEST_FIRST: fewest_first, BY_SCORE: by_score, LEXICAL: lexical}
ORDER_NAMES = {make: name for name, make in ORDERS.items()}


# ---------------------------------------------------------------------------
# The tree

def ranks(order):
    """A term's position in an order, given as an Order, as {term id:
    position} or as term ids in order."""
    if isinstance(order, Order):
        return order.rank
    if isinstance(order, dict):
        return order
    return {t: i for i, t in enumerate(order)}


def path(terms, rank, depth=DEPTH):
    """The terms the tree reads for a record: its ranked terms in the
    order's own order, at most `depth` of them. A record with no ranked
    term has the empty path and stays at the top."""
    mine = sorted((rank[t], t) for t in set(terms) if t in rank)
    return tuple(t for _, t in mine[:depth])


def tree(records, order, depth=DEPTH):
    """Every branch of the tree, as {path: record ids in order}. A record is
    in each branch its path passes through; the empty path is not a branch.
    The record ids are sorted, so a tie between records goes to the
    smaller id, and neither the order records arrive in nor the order of a
    record's terms changes the tree."""
    rank = ranks(order)
    branches = {}
    for rid, terms in records:
        p = path(terms, rank, depth)
        for cut in range(1, len(p) + 1):
            branches.setdefault(p[:cut], []).append(rid)
    for members in branches.values():
        members.sort()
    return branches


# ---------------------------------------------------------------------------
# Measures

def measure(corp, order, depth=DEPTH, branch_records=BRANCH_RECORDS):
    """Purity with coverage, missed groups, memory and pair count.

    At each level, over the branches that hold at least `branch_records`
    records: how many there are, how many records they hold (coverage) and
    how many of those are of their branch's largest planted group (purity).
    A group is found when one such branch, at any level, has at least 4/5
    of its records in the group and holds at least 2/3 of the group; it is
    missed otherwise, and `best` gives the largest share of each group any
    branch 4/5 its own holds. Every figure is a whole number."""
    branches = tree(corp.records, order, depth)
    levels = []
    for level in range(1, depth + 1):
        count = held = largest = 0
        for p, members in branches.items():
            if len(p) != level or len(members) < branch_records:
                continue
            tally = {}
            for rid in members:
                tally[corp.group[rid]] = tally.get(corp.group[rid], 0) + 1
            count += 1
            held += len(members)
            largest += max(tally.values())
        levels.append({"branches": count, "records": held, "largest": largest})
    best = [0] * len(corp.sizes)
    for p, members in branches.items():
        if len(members) < branch_records:
            continue
        tally = {}
        for rid in members:
            tally[corp.group[rid]] = tally.get(corp.group[rid], 0) + 1
        for g, n in tally.items():
            if 5 * n >= 4 * len(members) and n > best[g]:
                best[g] = n
    found = sum(1 for g, n in enumerate(best) if corp.sizes[g] and 3 * n >= 2 * corp.sizes[g])
    planted = sum(1 for size in corp.sizes if size)
    read = sum(len(members) for p, members in branches.items() if len(p) == 1)
    return {
        "order": order.name,
        "records": len(corp.records),
        "read": read,
        "levels": levels,
        "groups": planted,
        "found": found,
        "missed": planted - found,
        "best": best,
        "ranked": len(order.terms),
        "left_out": order.left_out,
        # Memory, as the number of whole numbers held: one count for each
        # different term, the pair table, and one list for each branch.
        "term_counts": order.different,
        "pair_table": len(order.terms) * len(order.terms) if order.of_record else 0,
        "branches": len(branches),
        "pairs": order.cost.pairs,
        "cost": order.cost.total(),
    }


# ---------------------------------------------------------------------------
# A change of order inside a measuring window (E56-T02)

# Why a change is allowed, and why one is refused.
ALLOWED = ("same", "extended")
REFUSED = ("repeated-term", "past-the-limit", "term-dropped", "term-moved", "term-put-before")
MARKS = ("saturated", "clear")
# The fewest gained records a mark is judged on. The design leaves the
# floor to calibration (section 12, item 4); 20 is a stand-in for the runs
# here and nothing more.
FLOOR = 20


def check_change(old, new, most=MOST_TERMS):
    """Whether order `new` may replace order `old` inside a measuring
    window, as (allowed, why). Both are term ids in order.

    It may only when it begins with the whole old order: the same terms in
    the same positions, with any new terms after every one of them. Then
    `why` is "same" or "extended". Anything else is a new order, to be
    taken only between windows as a logged change of rule version, and
    `why` says what it did: repeated a term, passed the limit, dropped a
    ranked term, moved one, or put a new term before one."""
    old, new = tuple(old), tuple(new)
    if len(set(new)) != len(new):
        return False, "repeated-term"
    if len(new) > most and len(new) > len(old):
        return False, "past-the-limit"
    if new[:len(old)] == old:
        return True, "same" if len(new) == len(old) else "extended"
    ranked = set(old)
    if ranked - set(new):
        return False, "term-dropped"
    if tuple(t for t in new if t in ranked) != old:
        return False, "term-moved"
    return False, "term-put-before"


def extend(old, recounted, most=MOST_TERMS):
    """The old order, then each term of `recounted` it does not rank, in
    the recounted order's own order, up to `most` terms in all.

    Past the limit nothing more is added: a term that finds no room stays
    unranked until the next window. A term the recount no longer ranks
    keeps its position, since the old order is kept whole."""
    old = tuple(old)
    ranked = set(old)
    room = max(0, most - len(old))
    return old + tuple(t for t in recounted if t not in ranked)[:room]


def _starts(p):
    """Every branch a path passes through."""
    return [p[:cut] for cut in range(1, len(p) + 1)]


def moved(records, old, new, depth=DEPTH):
    """The ids of the records a change of order moves between existing
    branches, in order.

    The existing branches are those of the tree of `records` under `old`.
    A record has moved when the set of existing branches it is in differs
    under `new`: it left one, or joined one it was not in. A record that
    only goes deeper, into a branch that did not exist, has not moved."""
    old_rank, new_rank = ranks(old), ranks(new)
    before = {rid: _starts(path(terms, old_rank, depth)) for rid, terms in records}
    existing = {p for starts in before.values() for p in starts}
    out = []
    for rid, terms in records:
        after = [p for p in _starts(path(terms, new_rank, depth)) if p in existing]
        if after != before[rid]:
            out.append(rid)
    return sorted(out)


def mark(gained, nothing, floor=FLOOR, before=None):
    """A category's saturation mark for a window (design section 8): of
    `gained` records, `nothing` added nothing.

    Saturated when 3 * nothing >= 2 * gained, clear when 3 * nothing <=
    gained, and as it was (`before`: "saturated", "clear" or None for
    never marked) in between or under the floor."""
    if not 0 <= nothing <= gained:
        raise OrderError("the records that add nothing are among those gained")
    if gained < floor or gained == 0:
        return before
    if 3 * nothing >= 2 * gained:
        return "saturated"
    if 3 * nothing <= gained:
        return "clear"
    return before


def window(base, gained, start, end, depth=DEPTH, floor=FLOOR, before="clear", erased=()):
    """What a measuring window counts under the order `end` held at its
    end, having begun under the order `start`.

    `base` is the records before the window and `gained` those gained
    inside it, in log order. A gained record began a branch when it is the
    first record, in that order, in some branch of the tree under `end`.
    The design does not say at which level a new branch counts, so both
    readings are counted: a branch at any level, and a first-level branch
    only. This run has no replies and no levels of a grade, so a gained
    record that began no branch added nothing. Records whose ids are in
    `erased` are left out as if never written; the orders are not
    recounted for them.

    Returns the verdict of `check_change`, the base records moved between
    existing branches, the gained records, and under each reading how many
    began a branch, how many added nothing and the mark; with the number
    of branches begun at any level."""
    gone = set(erased)
    base = [r for r in base if r[0] not in gone]
    gained = [r for r in gained if r[0] not in gone]
    rank = ranks(end)
    existing = {p for _, terms in base for p in _starts(path(terms, rank, depth))}
    began = began_first = new = 0
    for _, terms in gained:
        fresh = [p for p in _starts(path(terms, rank, depth)) if p not in existing]
        if fresh:
            began += 1
            began_first += len(fresh[0]) == 1
            new += len(fresh)
            existing.update(fresh)
    start_terms = start.terms if isinstance(start, Order) else tuple(start)
    end_terms = end.terms if isinstance(end, Order) else tuple(end)
    count = len(gained)
    return {
        "change": check_change(start_terms, end_terms),
        "ranked": len(end_terms),
        "base": len(base),
        "moved": len(moved(base, start_terms, end_terms, depth)),
        "gained": count,
        "began": began,
        "new_branches": new,
        "nothing": count - began,
        "mark": mark(count, count - began, floor, before),
        "began_first": began_first,
        "nothing_first": count - began_first,
        "mark_first": mark(count, count - began_first, floor, before),
    }


# The windows the findings report: records before the window, then skewed
# records gained inside it, most of them of the first group and the rest of
# a group whose words no earlier record holds. Each seed is fixed.
WINDOWS = {
    "plain": (lambda: corpus(5621, (30, 30, 30, 30, 0), name="plain, before"),
              lambda: corpus(5622, (48, 0, 0, 0, 12), name="plain, gained", key_seed=5621, start=120)),
    "mixed": (lambda: corpus(5623, (300, 300, 240, 180, 120, 60, 0), name="mixed, before", two_scripts=(2,),
                             sparse_in=10, long_in=40),
              lambda: corpus(5624, (100, 0, 0, 0, 0, 0, 20), name="mixed, gained", key_seed=5623, start=1200,
                             sparse_in=10)),
}
TREATMENTS = ("held", "extended", "recounted")


def window_case(name):
    """The records before one of the findings' windows, and those gained."""
    before, gained = WINDOWS[name]
    return before(), gained()


def window_run(name, make, treatment):
    """One row of the findings' window table: the order `make` taken at
    the window's start, then held, extended or recounted at its end. With
    the counts of `window`, `new_group` is the largest share of the group
    first seen inside the window that one branch 4/5 its own holds, and
    that group's size."""
    if treatment not in TREATMENTS:
        raise OrderError("unknown treatment: " + treatment)
    before, gained = window_case(name)
    start = make(before.records)
    recounted = make(before.records + gained.records)
    if treatment == "held":
        end = start.terms
    elif treatment == "extended":
        end = extend(start.terms, recounted.terms)
    else:
        end = recounted.terms
    out = window(before.records, gained.records, start, end)
    sizes = [a + b for a, b in zip(before.sizes, gained.sizes)]
    group = dict(before.group)
    group.update(gained.group)
    both = Corpus(name, before.seed, before.records + gained.records, group, {}, sizes)
    held = Order(treatment, end, len(both.records), recounted.different, recounted.eligible, Cost(),
                 recounted.least, recounted.most)
    newest = max(g for g, size in enumerate(gained.sizes) if size)
    out["new_group"] = (measure(both, held)["best"][newest], sizes[newest])
    return out

# ---------------------------------------------------------------------------
# The report the findings quote: python3 -I tools/ref/record_tree.py

def shuffled_copy(records, seed):
    """The same records in a drawn order, each with its terms in a drawn
    order."""
    draws = Draws(seed)
    return [(rid, tuple(draws.shuffled(terms))) for rid, terms in draws.shuffled(records)]


def _share(part, whole):
    """`part` of `whole` with its whole percentage, rounded down."""
    return "%d of %d (%d%%)" % (part, whole, 100 * part // whole if whole else 0)


def _row(corp, order):
    m = measure(corp, order)
    first = m["levels"][0]
    return "| %s | %s | %d | %d | %d | %s | %s | %d of %d | %d | %d + %d + %d |" % (
        corp.name, m["order"], m["records"], m["ranked"], m["left_out"],
        _share(first["records"], m["records"]), _share(first["largest"], first["records"]),
        m["found"], m["groups"], m["pairs"], m["term_counts"], m["pair_table"], m["branches"])


def report_orders(out):
    out("| Corpus | Order | Records | Ranked | Left out | Covered at level 1 | Purity at level 1 "
        "| Groups found | Pairs | Memory: counts + pair table + branches |")
    out("|---|---|---|---|---|---|---|---|---|---|")
    for name in NAMED:
        corp = named(name)
        for make in (lexical, fewest_first, by_score):
            out(_row(corp, make(corp.records)))


def report_levels(out):
    out("| Corpus | Order | Level | Branches | Records | Largest group | Best share of each group |")
    out("|---|---|---|---|---|---|---|")
    for name in ("plain", "mixed"):
        corp = named(name)
        for make in (lexical, fewest_first, by_score):
            m = measure(corp, make(corp.records))
            for at, level in enumerate(m["levels"]):
                best = ", ".join("%d of %d" % (n, size) for n, size in zip(m["best"], corp.sizes)) if not at else ""
                out("| %s | %s | %d | %d | %d | %d | %s |" % (
                    name, m["order"], at + 1, level["branches"], level["records"], level["largest"], best))


def report_best(out):
    out("| Corpus | Order | Largest share of each planted group that one branch, 4/5 its own, holds |")
    out("|---|---|---|")
    for name in NAMED:
        corp = named(name)
        for make in (lexical, fewest_first, by_score):
            m = measure(corp, make(corp.records))
            if len(corp.sizes) > 8:
                shares = "from %d to %d of %d" % (min(m["best"]), max(m["best"]), corp.sizes[0])
            else:
                shares = ", ".join("%d of %d" % (n, size) for n, size in zip(m["best"], corp.sizes))
            out("| %s | %s | %s |" % (name, m["order"], shares))


def report_formulas(out):
    corpora = [named(n) for n in ("plain", "mixed", "many-groups", "one-large", "multilingual", "long")]
    corpora.append(scaled(SCALE[1][1], SCALE[1][0], name="mixed at 5,000"))
    base = {"formula": "bound", "times": TIMES, "spread": SPREAD, "of_record": MOST_OF_RECORD, "most": MOST_TERMS,
            "least": LEAST_RECORDS}
    changes = [{}, {"times": (3, 2)}, {"times": (3, 1)}, {"spread": 2}, {"spread": 4},
               {"formula": "times-only"}, {"formula": "times-only", "times": (3, 2)}, {"formula": "spread-only"},
               {"formula": "above-chance"}, {"formula": "per-record"}, {"formula": "all-pairs"},
               {"of_record": 4}, {"of_record": 8}, {"of_record": 32}, {"most": 32}, {"most": 64}, {"most": 256},
               {"least": 4}, {"least": 16}]
    out("| Formula | Times | Spread | Terms of a record | Most terms | Least records | "
        + " | ".join(c.name for c in corpora) + " |")
    out("|---|---|---|---|---|---|" + "---|" * len(corpora))
    for change in changes:
        to = dict(base, **change)
        cells = []
        for corp in corpora:
            m = measure(corp, by_score(corp.records, **to))
            first = m["levels"][0]
            cells.append("%d of %d; %d of %d" % (m["found"], m["groups"], first["largest"], first["records"]))
        out("| %s | %d/%d | %d | %d | %d | %d | %s |" % (
            to["formula"], to["times"][0], to["times"][1], to["spread"], to["of_record"], to["most"], to["least"],
            " | ".join(cells)))


def report_cost(out):
    import time
    import tracemalloc

    out("| Records | Order | Terms read | Different terms | Pairs | Pairs scored | All steps | Steps a record "
        "| Most pairs allowed | Milliseconds | Peak bytes |")
    out("|---|---|---|---|---|---|---|---|---|---|---|")
    for records, seed in SCALE:
        corp = scaled(seed, records)
        for make in (lexical, fewest_first, by_score):
            began = time.perf_counter_ns()
            order = make(corp.records)
            took = time.perf_counter_ns() - began
            # The peak is read in a second pass, since tracing slows the first.
            tracemalloc.start()
            make(corp.records)
            peak = tracemalloc.get_traced_memory()[1]
            tracemalloc.stop()
            c = order.cost
            hundredths = c.total() * 100 // records
            out("| %d | %s | %d | %d | %d | %d | %d | %d.%02d | %d | %d | %d |" % (
                records, order.name, c.reads, c.kept, c.pairs, c.scored, c.total(), hundredths // 100,
                hundredths % 100, MOST_PAIRS * records, took // 1000000, peak))


def report_shuffles(out):
    out("| Corpus | Order | Shuffles | Same order of terms | Same tree |")
    out("|---|---|---|---|---|")
    for name in ("mixed", "long", "many-groups"):
        corp = named(name)
        for make in (lexical, fewest_first, by_score):
            base = make(corp.records)
            branches = tree(corp.records, base)
            same_terms = same_tree = 0
            for seed in range(1, 21):
                again = shuffled_copy(corp.records, seed)
                other = make(again)
                same_terms += other.terms == base.terms
                same_tree += tree(again, other) == branches
            out("| %s | %s | 20 | %d | %d |" % (name, base.name, same_terms, same_tree))


def report_window(out):
    out("| Window | Order at the start | At the end | Allowed | Terms ranked | Base records moved | Gained "
        "| Began a branch, any level | Branches begun | Added nothing | Mark | Began a first-level branch "
        "| Added nothing | Mark | New group in one branch |")
    out("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for name in WINDOWS:
        for make in (fewest_first, by_score):
            for treatment in TREATMENTS:
                w = window_run(name, make, treatment)
                allowed, why = w["change"]
                out("| %s | %s | %s | %s: %s | %d | %d of %d | %d | %d | %d | %d | %s | %d | %d | %s | %d of %d |" % (
                    name, ORDER_NAMES[make], treatment, "yes" if allowed else "no", why, w["ranked"], w["moved"],
                    w["base"], w["gained"], w["began"], w["new_branches"], w["nothing"], w["mark"],
                    w["began_first"], w["nothing_first"], w["mark_first"], w["new_group"][0], w["new_group"][1]))


REPORTS = {"orders": report_orders, "levels": report_levels, "best": report_best, "formulas": report_formulas,
           "cost": report_cost, "shuffles": report_shuffles, "window": report_window}


def main(argv):
    wanted = argv or list(REPORTS)
    for name in wanted:
        if name not in REPORTS:
            print("unknown report: %s; one of %s" % (name, ", ".join(REPORTS)))
            return 2
    for name in wanted:
        print("## " + name)
        print()
        REPORTS[name](print)
        print()
    return 0


if __name__ == "__main__":
    import sys

    sys.exit(main(sys.argv[1:]))
