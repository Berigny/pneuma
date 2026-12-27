"""Ordered proposals from live turns in one synthetic scope."""

import hashlib
import math
import re
import unicodedata
from collections import Counter
from collections.abc import Mapping, Sequence
from numbers import Real


_LIMIT = 20
_K1 = 1.2
_B = 0.75
_RANK_OFFSET = 10
_WORD = re.compile(r"[^\W_]+")
_STOP = frozenset(
    "a an and are as at be by can could did do does for from had has have how i in "
    "is it me my of on or our please should tell that the their them there these they "
    "this to us was we were what when where which who whom whose why will with would "
    "you your".split()
)


def _terms(text):
    folded = unicodedata.normalize("NFKC", text).casefold()
    return [word for word in _WORD.findall(folded) if word not in _STOP]


def _eligible(turns):
    # An ambiguous ID cannot identify a live source, including when one
    # occurrence is withdrawn or erased. Count IDs before filtering rows.
    ids = Counter(
        turn["id"]
        for turn in turns
        if isinstance(turn, Mapping) and isinstance(turn.get("id"), str)
    )
    return {
        turn["id"]: turn["text"]
        for turn in turns
        if isinstance(turn, Mapping)
        and isinstance(turn.get("id"), str)
        and turn["id"].strip()
        and ids[turn["id"]] == 1
        and turn.get("status") == "live"
        and isinstance(turn.get("text"), str)
        and turn["text"].strip()
    }


def _ordered(scores):
    return sorted(scores, key=lambda turn_id: (-scores[turn_id], turn_id))


def _lexical(query, texts):
    counts = {turn_id: Counter(_terms(text)) for turn_id, text in texts.items()}
    lengths = {turn_id: terms.total() for turn_id, terms in counts.items()}
    average = sum(lengths.values()) / len(lengths)
    if not average:
        return []

    document_counts = Counter()
    for terms in counts.values():
        document_counts.update(terms.keys())
    # A repeated question word does not make its lexical cue stronger.
    weights = {
        term: math.log1p((len(counts) - frequency + 0.5) / (frequency + 0.5))
        for term in dict.fromkeys(query)
        if (frequency := document_counts[term])
    }
    scores = {}
    for turn_id, terms in counts.items():
        length_factor = _K1 * (1 - _B + _B * lengths[turn_id] / average)
        score = math.fsum(
            weight * frequency * (_K1 + 1) / (frequency + length_factor)
            for term, weight in weights.items()
            if (frequency := terms[term])
        )
        if score:
            scores[turn_id] = score
    return _ordered(scores)


def _unit(vector):
    if not isinstance(vector, Sequence) or isinstance(vector, (str, bytes, bytearray)):
        return None
    if not vector or any(not isinstance(value, Real) or isinstance(value, bool) for value in vector):
        return None
    try:
        coordinates = tuple(float(value) for value in vector)
    except (OverflowError, TypeError, ValueError):
        return None
    if not all(math.isfinite(value) for value in coordinates):
        return None
    # Scale before computing the norm so finite very large or small
    # directions do not overflow or underflow during normalisation.
    scale = max(map(abs, coordinates))
    if not scale:
        return None
    scaled = tuple(value / scale for value in coordinates)
    norm = math.sqrt(math.fsum(value * value for value in scaled))
    return tuple(value / norm for value in scaled)


def _vector_order(vectors, texts):
    if not isinstance(vectors, (tuple, list)) or len(vectors) != 2:
        return []
    query, by_id = vectors
    query = _unit(query)
    if query is None or not isinstance(by_id, Mapping):
        return []

    scores = {}
    for turn_id in texts:
        vector = by_id.get(turn_id)
        if not isinstance(vector, Sequence) or len(vector) != len(query):
            continue
        direction = _unit(vector)
        if direction is None:
            continue
        cosine = math.fsum(a * b for a, b in zip(query, direction, strict=True))
        if cosine > 0:
            scores[turn_id] = cosine
    return _ordered(scores)


def rank(question, turns, *, vectors=None) -> list[str]:
    """Return at most twenty IDs. A proposal grants no factual support.

    Supply vectors as (query_vector, {turn_id: turn_vector}). An absent or
    invalid query vector leaves the lexical order intact. Missing, invalid,
    zero, or differently sized turn vectors contribute no vector score.
    """
    query = _terms(question) if isinstance(question, str) else []
    if not query or not isinstance(turns, (list, tuple)):
        return []
    texts = _eligible(turns)
    if not texts:
        return []
    lexical = _lexical(query, texts)
    neighbours = _vector_order(vectors, texts)
    if not neighbours:
        return lexical[:_LIMIT]
    scores = Counter()
    for ordering in (lexical, neighbours):
        for position, turn_id in enumerate(ordering, 1):
            scores[turn_id] += 1 / (_RANK_OFFSET + position)
    return _ordered(scores)[:_LIMIT]


def character_vector(text):
    """A fixed text-only trigram sketch, with no fitted parameters."""
    folded = unicodedata.normalize("NFKC", text).casefold()
    letters = "^" + "".join(re.findall(r"[^\W_]", folded)) + "$"
    buckets = [0] * 128
    for at in range(len(letters) - 2):
        trigram = letters[at : at + 3].encode("utf-8")
        byte = hashlib.blake2s(trigram, digest_size=1).digest()[0]
        buckets[byte & 127] += 1 if byte < 128 else -1
    return buckets


def vectors_for(question, turns):
    return character_vector(question), {
        row["id"]: character_vector(row["text"])
        for row in turns
        if row["status"] == "live" and row["text"].strip()
    }
