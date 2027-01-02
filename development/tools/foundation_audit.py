"""Finite controls for E94. No vault, external data or service is required.

Run without -O. Executable implementation checks live in the Rust tests.
"""
from collections import Counter
from itertools import combinations, product
from math import comb, prod


def path_counts():
    paths = [(block, kind, child) for block in range(1, 27)
             for kind in range(27) for child in range(27 if kind else 1)]
    # Each block and each direct kind precedes all its descendants.
    ranks = [703 * (b - 1) + (27 * (k - 1) + 1 + s if k else 0)
             for b, k, s in paths]
    assert ranks == list(range(18278))
    numbers = [29 * 29 * b + 29 * k + s for b, k, s in paths]
    assert numbers == sorted(set(numbers))
    assert numbers[-1] - numbers[0] + 1 - len(numbers) == 3528
    for r, path in zip(ranks, paths):
        b, j = divmod(r, 703)
        k, s = divmod(j - 1, 27) if j else (-1, 0)
        assert path == (b + 1, k + 1, s)
    block = [tuple(x for x in p if x) for p in paths[:703]]
    counts = Counter()
    for a, b in combinations(block, 2):
        shared = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y),
                      min(len(a), len(b)))
        counts[shared, len(a) + len(b) - 2 * shared] += 1
    assert counts == {(1, 1): 26, (1, 2): 1001, (1, 3): 16900,
                      (1, 4): 219700, (2, 1): 676, (2, 2): 8450}
    tied = comb(26, 2) * 703**2
    print("paths", len(paths), "cross-block pairs", tied, "of", comb(len(paths), 2))
    print("one block (depth, steps)", sorted(counts.items()))


def grades():
    values = [(0, 2, 4, 6), (0, 2, 4, 7), (0, 2, 5, 8)]
    levels = list(product(range(4), repeat=3))
    display = {t: prod(v[x] for x, v in zip(t, values)) for t in levels}
    inversions = [(t, display[t], u, display[u]) for t in levels for u in levels
                  if min(t) < min(u) and display[t] > display[u]]
    profiles = {tuple(sorted(t)) for t in levels}
    score = {t: 9 * t[0] + 3 * t[1] + t[2] for t in profiles}
    assert len(inversions) == 3 and len(set(score.values())) == len(profiles) == 20
    assert all(score[a] < score[b] for a in profiles for b in profiles if a[0] < b[0])
    print("display inversions", inversions)
    print("profile scores", sorted(score.values()))


def geometry():
    points = list(product((-1, 0, 1), repeat=3))
    grid = {frozenset((a, b)) for a, b in combinations(points, 2)
            if sum(abs(x - y) for x, y in zip(a, b)) == 1}
    centre = (0, 0, 0)
    routes = grid | {frozenset((centre, b)) for b in points if b != centre}
    assert (len(grid), len(routes)) == (54, 74)
    # In the route graph, two adjacent modes and their pair have a
    # centre shortcut. The pair is not two hops away from the centre.
    assert frozenset((centre, (1, 1, 0))) in routes - grid
    print("grid edges", len(grid), "routes before opening checks", len(routes))


def trails():
    # Unrolled core prefixes with both centre halves available. A multiset
    # of positions represents equal factors without using codes as numbers.
    todo = [(0,)]
    multiples = Counter()
    counts = Counter()
    while todo:
        steps = todo.pop()
        key = tuple(sorted(steps))
        multiples[key] += 1
        counts["returns"] += steps[-2:] == (3, 0)
        if len(steps) == 30:
            continue
        end = steps[-1]
        full = set(range(8)).issubset(steps)
        if end in (0, 2, 4, 6):
            moves = [8]
        elif end == 8:
            moves = [9]
        elif end == 9:
            moves = [1, 3] if steps[-3] < 4 else [5, 7]
        elif end == 3:
            moves = [0, 4] if full else [4]
        elif end == 7:
            moves = [0] if full else []
        else:
            moves = [end + 1]
        todo.extend(steps + (x,) for x in moves)
    collisions = [len(k) for k, v in multiples.items() if v > 1]
    print("prefixes", sum(multiples.values()), "ending 3 to 0", counts["returns"],
          "repeated multisets", len(collisions), "first length", min(collisions))
    assert (sum(multiples.values()), counts["returns"], len(collisions), min(collisions)) == (371, 17, 59, 21)


def tie_band():
    # Larger score wins outside the band, smaller id wins inside.
    def wins(a, b, band=4):
        return a[0] > b[0] if abs(a[0] - b[0]) > band else a[1] < b[1]

    a, b, c = (0, 1), (3, 2), (6, 3)
    assert wins(a, b) and wins(b, c) and wins(c, a)
    assert wins((0, 1), (4, 2)) and wins((5, 2), (0, 1))
    bits = (4 * 150**4 * (1 << 24)**4).bit_length()
    assert bits == 127
    print("maximum comparison bits at scale 150 for bounded counts", bits)
    print("pairwise tie band admits a cycle and a one-unit winner change")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions are required")
    path_counts()
    grades()
    geometry()
    trails()
    tie_band()
