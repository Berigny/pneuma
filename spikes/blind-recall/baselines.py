"""Local recent-context and searchable-notes baselines for E67-T01."""

import json
import math
import re
import unicodedata
from collections import Counter
from collections.abc import Callable, Iterable, Sequence
from typing import TypedDict


class _Turn(TypedDict):
    id: str
    text: str
    day: int
    status: str


_TOKENS = re.compile(r"\w+|[^\w\s]")
_WORDS = re.compile(r"\w+")
_BACKTICKS = re.compile(r"`+")
_K1 = 1.2
_B = 0.75


def tokens(text: str) -> int:
    """Count Unicode words and punctuation in the original string."""
    return len(_TOKENS.findall(text))


def _live(turns: Sequence[_Turn]) -> list[_Turn]:
    identified = [
        turn
        for turn in turns
        if isinstance(turn, dict) and isinstance(turn.get("id"), str)
    ]
    counts = Counter(turn["id"] for turn in identified)
    return [
        turn
        for turn in identified
        if counts[turn["id"]] == 1
        and turn.get("status") == "live"
        and type(turn.get("day")) is int
        and isinstance(turn.get("text"), str)
        and turn["text"].strip()
    ]


def _cost(turn: _Turn) -> int:
    return tokens(turn["text"]) + tokens(turn["id"])


def _trailing(
    turns: Sequence[_Turn], budget: int, cost: Callable[[_Turn], int]
) -> list[str]:
    picked = []
    for turn in reversed(_live(turns)):
        used = cost(turn)
        if used > budget:
            break
        picked.append(turn["id"])
        budget -= used
    return picked


def window(turns: Sequence[_Turn], budget: int) -> list[str]:
    """Return the whole-turn suffix of the live history, newest first."""
    return _trailing(turns, budget, _cost)


def historic_window(turns: Sequence[_Turn], budget: int = 1024) -> list[str]:
    """Use the old text-only UTF-8 byte estimate and oldest-first order."""
    picked = _trailing(
        turns, budget, lambda turn: (len(turn["text"].encode("utf-8")) + 3) // 4
    )
    picked.reverse()
    return picked


def pack(ids: Iterable[str], turns: Sequence[_Turn], budget: int) -> list[str]:
    """Pack live, distinct IDs in input order, skipping turns that cannot fit."""
    available = {turn["id"]: turn for turn in _live(turns)}
    picked = []
    for candidate in ids:
        if not isinstance(candidate, str):
            continue
        turn = available.pop(candidate, None)
        if turn is None:
            continue
        used = _cost(turn)
        if used <= budget:
            picked.append(candidate)
            budget -= used
    return picked


def _session(turns: Sequence[_Turn]) -> tuple[str, list[tuple[str, slice]]]:
    """Render a session file and locate each literal turn body."""
    chunks = ["# Session notes\n"]
    bodies = []
    position = len(chunks[0])
    for turn in _live(turns):
        text = turn["text"]
        width = max((len(run) for run in _BACKTICKS.findall(text)), default=2)
        fence = "`" * max(3, width + 1)
        meta = json.dumps({"id": turn["id"], "day": turn["day"]}, ensure_ascii=True)
        prefix = f"\n## Turn\n\n{fence}text\n{meta}\n"
        suffix = f"\n{fence}\n"
        start = position + len(prefix)
        end = start + len(text)
        bodies.append((turn["id"], slice(start, end)))
        chunks.extend((prefix, text, suffix))
        position = end + len(suffix)
    return "".join(chunks), bodies


def session_notes(turns: Sequence[_Turn]) -> str:
    """Render chronological Markdown for this cut without writing a file."""
    return _session(turns)[0]


def _words(text: str) -> list[str]:
    return _WORDS.findall(unicodedata.normalize("NFC", text.casefold()))


def bm25(question: str, turns: Sequence[_Turn]) -> list[str]:
    """Rank positive lexical matches before packing, newest first on ties."""
    query = sorted(set(_words(question)))
    if not query:
        return []

    notes, bodies = _session(turns)
    documents = [Counter(_words(notes[span])) for _, span in bodies]
    lengths = [doc.total() for doc in documents]
    total_terms = sum(lengths)
    if total_terms == 0:
        return []

    count = len(documents)
    average = total_terms / count
    weights = {}
    for term in query:
        frequency = sum(term in doc for doc in documents)
        if frequency:
            weights[term] = math.log1p((count - frequency + 0.5) / (frequency + 0.5))

    ranked = []
    for offset, (doc, length) in enumerate(zip(documents, lengths)):
        norm = _K1 * (1 - _B + _B * length / average)
        score = math.fsum(
            weight * doc[term] * (_K1 + 1) / (doc[term] + norm)
            for term, weight in weights.items()
            if term in doc
        )
        if score:
            ranked.append((-score, -offset, bodies[offset][0]))
    ranked.sort()
    return [turn_id for _, _, turn_id in ranked]


def markdown(question: str, turns: Sequence[_Turn], budget: int) -> list[str]:
    """Pack the Markdown ranking using the common whole-turn token cap."""
    return pack(bm25(question, turns), turns, budget)
