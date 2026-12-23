#!/usr/bin/env python3
"""The fingerprint of term ids, a second time, and its vectors (E57-T02).

Standard library only, with no floating point. It writes vectors.json, which
the spike's Rust tests read: the Rust crate is one implementation and this
file the other.

    python3 -I spikes/term-fingerprint/ref/fingerprint.py           write vectors.json
    python3 -I spikes/term-fingerprint/ref/fingerprint.py --check   fail if it differs

A term's id is the first 16 bytes of HMAC-SHA256 under the term key of
"pneuma-term/1", a zero byte and the term (docs/contracts/recall.md, section
1.3). The texts here hold only ASCII letters, digits and single spaces, so
their terms are their words in lowercase, with no rule of the term
normaliser left to read. Every word is made up or plain.
"""

import hashlib
import hmac
import json
import sys
from pathlib import Path

FORMAT = "pneuma-term-fingerprint-vectors/0"
HERE = Path(__file__).resolve().parent.parent
LABEL = b"pneuma-term/1"
POSITIONS = 64
KEY = b"term-fingerprint spike, made up."
OTHER_KEY = bytes(range(32))


def terms(text):
    """The terms of a text of ASCII letters, digits and single spaces."""
    if text and not all(word.isascii() and word.isalnum() for word in text.split(" ")):
        raise ValueError(f"{text!r} is not words of ASCII letters and digits, one space apart")
    return [word.lower() for word in text.split(" ") if word]


def term_id(key, term):
    return hmac.new(key, LABEL + b"\0" + term.encode("ascii"), hashlib.sha256).digest()[:16]


def fingerprint(votes):
    """The fingerprint of votes, one for each distinct term id: the id's
    first eight bytes as a number, the first byte highest. For each of the
    64 positions, add 1 for each vote whose bit is set and subtract 1
    otherwise; the bit is set where the sum is above 0. None for no votes."""
    votes = list(votes)
    if not votes:
        return None
    bits = 0
    for position in range(POSITIONS):
        total = sum(1 if vote >> position & 1 else -1 for vote in votes)
        if total > 0:
            bits |= 1 << position
    return bits


def of_text(key, text):
    ids = sorted({term_id(key, term) for term in terms(text)})
    return ids, fingerprint(int.from_bytes(i[:8], "big") for i in ids)


def hexed(bits):
    return None if bits is None else f"{bits:016x}"


def differing(a, b):
    return bin(a ^ b).count("1")


def votes_case(name, heads):
    return {"name": name, "votes": heads, "fingerprint": hexed(fingerprint(int(h, 16) for h in heads))}


def text_case(name, text, key=KEY):
    ids, bits = of_text(key, text)
    return {"name": name, "key_hex": key.hex(), "text": text, "terms": len(terms(text)),
            "ids": [i.hex() for i in ids], "fingerprint": hexed(bits)}


def build():
    votes = [
        votes_case("no-votes", []),
        votes_case("one-vote-is-itself", ["ffff0000ffff0000"]),
        votes_case("two-votes-a-tie-clears", ["f0f0f0f0f0f0f0f0", "ff00ff00ff00ff00"]),
        votes_case("three-votes-two-of-three", ["f0f0f0f0f0f0f0f0", "ff00ff00ff00ff00", "0ff00ff00ff00ff0"]),
        votes_case("four-votes-need-three", ["ffffffffffffffff", "ffffffff00000000", "ffff0000ffff0000",
                                              "ff00ff00ff00ff00"]),
        votes_case("the-same-vote-twice-counts-twice", ["8000000000000001", "8000000000000001",
                                                        "0000000000000000"]),
        votes_case("all-clear", ["0000000000000000", "0000000000000000", "0000000000000000"]),
        votes_case("the-lowest-and-highest-positions", ["8000000000000001"]),
    ]
    want = {"no-votes": None, "one-vote-is-itself": "ffff0000ffff0000", "two-votes-a-tie-clears": "f000f000f000f000",
            "three-votes-two-of-three": "fff0fff0fff0fff0", "four-votes-need-three": "ffffff00ff000000",
            "the-same-vote-twice-counts-twice": "8000000000000001", "all-clear": "0000000000000000",
            "the-lowest-and-highest-positions": "8000000000000001"}
    for case in votes:
        if case["fingerprint"] != want[case["name"]]:
            raise SystemExit(f"{case['name']}: worked out by hand as {want[case['name']]}, not {case['fingerprint']}")
    texts = [
        text_case("no-words", ""),
        text_case("one-word", "zorvex"),
        text_case("two-words", "zorvex quilplo"),
        text_case("six-words", "the ferret sat on a crate"),
        text_case("a-repeat-counts-once", "the ferret sat on a crate the the crate"),
        text_case("another-order", "crate a on sat ferret the"),
        text_case("another-case", "The Ferret SAT on a Crate"),
        text_case("one-word-changed", "the ferret sat on a barrel"),
        text_case("twelve-words", "my sister dravmyx keeps a parrot called thalkesh in zorvex vale now"),
        text_case("twelve-words-one-changed", "my sister dravmyx keeps a parrot called thalkesh in zorvex ford now"),
        text_case("another-key", "the ferret sat on a crate", OTHER_KEY),
    ]
    named = {case["name"]: case for case in texts}
    same = [named[n]["fingerprint"] for n in ("six-words", "a-repeat-counts-once", "another-order", "another-case")]
    if len(set(same)) != 1 or named["no-words"]["fingerprint"] is not None:
        raise SystemExit("a repeat, another order or another case changed a fingerprint, or no words gave one")
    if named["another-key"]["fingerprint"] == named["six-words"]["fingerprint"]:
        raise SystemExit("another key gave the same fingerprint")
    if named["one-word"]["fingerprint"] != named["one-word"]["ids"][0][:16]:
        raise SystemExit("one word's fingerprint is not its id's first eight bytes")
    pairs = [("six-words", "another-order"), ("six-words", "one-word-changed"),
             ("twelve-words", "twelve-words-one-changed"), ("six-words", "twelve-words"),
             ("six-words", "another-key")]
    differ = [{"a": a, "b": b, "bits": differing(int(named[a]["fingerprint"], 16), int(named[b]["fingerprint"], 16))}
              for a, b in pairs]
    # Three fingerprints that no tree holds: the first and third differ by
    # more than either differs from the second.
    triple = ["0000000000000000", "0000000000000001", "0000000000000003"]
    sides = [differing(int(triple[0], 16), int(triple[1], 16)), differing(int(triple[1], 16), int(triple[2], 16)),
             differing(int(triple[0], 16), int(triple[2], 16))]
    if sides != [1, 1, 2]:
        raise SystemExit(f"the triple's sides are {sides}")
    return {"format": FORMAT, "votes": votes, "texts": texts, "differing_bits": differ,
            "no_tree": {"fingerprints": triple, "bits": sides}}


def main(argv):
    if argv not in ([], ["--check"]):
        sys.stderr.write("usage: fingerprint.py [--check]\n")
        return 2
    text = json.dumps(build(), indent=2, ensure_ascii=True) + "\n"
    path = HERE.joinpath("vectors.json")
    if argv:
        if not path.is_file() or path.read_text(encoding="ascii") != text:
            sys.stderr.write("term-fingerprint: vectors.json differs from a fresh run\n")
            return 1
        sys.stderr.write("term-fingerprint: vectors.json matches a fresh run\n")
        return 0
    path.write_text(text, encoding="ascii")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
