#!/usr/bin/env python3
"""Generate spikes/vectors/decide/ from docs/contracts/decide.md.

The contract is the source; tools/ref/decide.py is its reference in Python,
standard library only, over the reference engine tools/ref/reason.py and
the shipped sets under rules/. Foundation step F3.3a writes place.json, the
place set's cases. Before anything is written this script asserts, for every
case, the decision the contract claims: each record's place in force with
its source and claim, the "also" entries in force with their act and
source, each claim's state with the ids that decided it, every atom the run
holds, and every why-not answer; that a record's stored default comes from
the place set's type list; that every order of every list of a batch, a
reversal and seeded orders of every list of the set give the same facts,
run, answers and decision; that removing any one part of the set changes
some case, judged on its repair when the checker refuses the removal; and
that every refusal code of the builders is some case's.

    python3 tools/make_decide_vectors.py           write the files
    python3 tools/make_decide_vectors.py --check   fail if a fresh run differs

There are no checks against CER here: F3.4 tests that each shipped set's
hash equals CER's canon::digest of the same value.
"""

import copy
import itertools
import random
import sys

from ref import decide, reason, run
from ref.cases import cells

ABOUT = "docs/contracts/decide.md"
SEED = 20261207
# Seeded orders of a batch's lists beyond every permutation of up to
# EVERY_UP_TO items, and seeded orders of the set's lists, per case.
EVERY_UP_TO = 6
BATCH_ORDERS = 24
SET_ORDERS = 4


class Failed(Exception):
    pass


def require(ok, what):
    if not ok:
        raise Failed(what)


def envelope(where, cases):
    return {"about": f"{ABOUT} {where}", "contract": "decide", "version": "1", "cases": cases}


# ---------------------------------------------------------------------------
# Synthetic ids, sessions and records


def rid(byte):
    return "sha256:" + byte * 32


R, R2 = rid("0a"), rid("0b")
P1, P2, P3 = rid("a1"), rid("a2"), rid("a3")
MODEL1, MODEL2 = rid("c1"), rid("c2")
A1, A2 = rid("b1"), rid("b2")
NAMES = {R: "r", R2: "r2", P1: "p1", P2: "p2", P3: "p3", MODEL1: "m1", MODEL2: "m2", A1: "a1", A2: "a2"}
# This session, which wrote r and r2 and whose model claims them, and
# another one.
S1, S2 = "5e" * 16, "6f" * 16
TEXT = [{"kind": "text"}]
IMAGE = [{"kind": "attachment", "media_type": "image/png"}]
PLACE_SET = decide.load("place")


def record(r, parts=TEXT, session=S1):
    """A record of the batch, its default stored at capture under the place
    set's type list with no pair or trio open."""
    out = {"id": r}
    if session is not None:
        out["session"] = session
    out["default"] = decide.stored_default(PLACE_SET, parts, [])
    return out


def person(c, seq, r, address, *also):
    return {"id": c, "seq": str(seq), "source": "person", "record": r, "address": [address],
            "also": list(also)}


def act(c, seq, r, *also):
    """The person's act that sets only "also" entries: a claim of theirs
    with no address."""
    return {"id": c, "seq": str(seq), "source": "person", "record": r, "address": [], "also": list(also)}


def model(c, seq, r, address, *also, session=S1):
    return {"id": c, "seq": str(seq), "source": "model", "session": session, "record": r,
            "address": [address], "also": list(also)}


def retract(seq, of):
    return {"seq": str(seq), "of": of}


def batch(claims, retractions=(), records=None, open_=(), read_seq=None):
    seqs = [int(c["seq"]) for c in claims] + [int(x["seq"]) for x in retractions]
    return {
        "read_seq": str(read_seq if read_seq is not None else max(seqs, default=0) + 1),
        "open": list(open_),
        "records": records if records is not None else [record(R)],
        "claims": list(claims),
        "retractions": list(retractions),
    }


# ---------------------------------------------------------------------------
# What each case claims


def placed(address, source, claim, also_source=None, also_act=None, also=()):
    """A record's place in force and the "also" entries in force; the act
    defaults to the place's own claim."""
    return (address, source, claim, also_source or source, also_act or claim, tuple(also))


def default(r):
    return placed(TEXT_DEFAULT, "default", r)


def why_refused(rule, head, *fates):
    """A why-not query whose candidate is refused: (fate, [ids]) each."""
    return (rule, head, "refused", [(f, list(by)) for f, by in fates])


def why_missing(rule, head, *atoms):
    return (rule, head, "missing", [list(a) for a in atoms])


def place_head(r, address, source, c):
    return ["place", r, address, source, c]


TEXT_DEFAULT = decide.stored_default(PLACE_SET, TEXT, [])["place"]
IMAGE_DEFAULT = decide.stored_default(PLACE_SET, IMAGE, [])["place"]

# Each case: name, what it shows, its batch, its why-not queries with their
# answers, the place and "also" entries in force per record, each claim's
# state with the ids that decided it, and the claims the run holds replaced.
# Addresses: b1 Text, b2 Images, b3 Sound, b6 Actions, b7 the pair of Images
# and Sound, closed in the first slice.
CASES = [
    ("P1", "default Text; a model claims Images: Images, placed by a model",
     batch([model(MODEL1, 5, R, "b2")]),
     [why_refused("by-default", place_head(R, "b1", "default", R), ("outranked", ["by-model"]))],
     {R: placed("b2", "model", MODEL1)},
     {MODEL1: ("in_force", [])}, []),
    ("P1-two-records", "two records in one batch, each with its own default; a model claims for r the place "
     "r2's default gives: each record holds its own place",
     batch([model(MODEL1, 5, R, "b2")], records=[record(R), record(R2, IMAGE)]),
     [],
     {R: placed("b2", "model", MODEL1), R2: placed(IMAGE_DEFAULT, "default", R2)},
     {MODEL1: ("in_force", [])}, []),
    ("P2", "default Text; a model claims Images; the person claims Sound: Sound, placed by the person",
     batch([model(MODEL1, 5, R, "b2"), person(P1, 6, R, "b3")]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("outranked", ["by-person"])),
      why_refused("by-default", place_head(R, "b1", "default", R), ("outranked", ["by-model", "by-person"]))],
     {R: placed("b3", "person", P1)},
     {MODEL1: ("outranked", ["by-person"]), P1: ("in_force", [])}, []),
    ("P3", "the person claims Sound at seq 5 and Images at seq 9: the later claim replaces the earlier",
     batch([person(P1, 5, R, "b3"), person(P2, 9, R, "b2")]),
     [why_refused("by-person", place_head(R, "b3", "person", P1), ("overturned", ["replaced"]))],
     {R: placed("b2", "person", P2)},
     {P1: ("replaced", ["replaced"]), P2: ("in_force", [])}, [P1]),
    ("P3-three", "the person claims Sound, then Images, then Actions at seqs 8, 9 and 10, and retracts the last: "
     "Images, which replaced Sound, is in force; seq 10 is later than seq 9 though its text sorts first",
     batch([person(P1, 8, R, "b3"), person(P2, 9, R, "b2"), person(P3, 10, R, "b6")], [retract(11, P3)]),
     [why_refused("later-replaces", ["replaced", P2], ("overturned", ["retracted"])),
      why_refused("by-person", place_head(R, "b3", "person", P1), ("overturned", ["replaced"]))],
     {R: placed("b2", "person", P2)},
     {P1: ("replaced", ["replaced"]), P2: ("in_force", []), P3: ("retracted", ["retracted"])}, [P1]),
    ("P3-model", "a model claims Images, then Sound: a model's later claim replaces its earlier one too",
     batch([model(MODEL1, 5, R, "b2"), model(MODEL2, 6, R, "b3")]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["replaced"]))],
     {R: placed("b3", "model", MODEL2)},
     {MODEL1: ("replaced", ["replaced"]), MODEL2: ("in_force", [])}, [MODEL1]),
    ("P3-retracted", "the person claims Sound, then Images, and retracts Images: the earlier claim is in force "
     "again",
     batch([person(P1, 5, R, "b3"), person(P2, 6, R, "b2")], [retract(7, P2)]),
     [why_refused("later-replaces", ["replaced", P1], ("overturned", ["retracted"])),
      why_refused("by-person", place_head(R, "b2", "person", P2), ("overturned", ["retracted"]))],
     {R: placed("b3", "person", P1)},
     {P1: ("in_force", []), P2: ("retracted", ["retracted"])}, []),
    ("P4", "the person claims Sound and retracts it; a model claims Images: Images",
     batch([person(P1, 5, R, "b3"), model(MODEL1, 7, R, "b2")], [retract(6, P1)]),
     [why_refused("by-person", place_head(R, "b3", "person", P1), ("overturned", ["retracted"]))],
     {R: placed("b2", "model", MODEL1)},
     {P1: ("retracted", ["retracted"]), MODEL1: ("in_force", [])}, []),
    ("P4-alone", "the person claims Sound and retracts it, and nothing else claims: the default returns",
     batch([person(P1, 5, R, "b3")], [retract(6, P1)]),
     [why_refused("by-person", place_head(R, "b3", "person", P1), ("overturned", ["retracted"]))],
     {R: default(R)},
     {P1: ("retracted", ["retracted"])}, []),
    ("P4-model", "a model claims Images and the person retracts that claim: it places nothing, and the default "
     "returns",
     batch([model(MODEL1, 5, R, "b2")], [retract(6, MODEL1)]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["retracted"]))],
     {R: default(R)},
     {MODEL1: ("retracted", ["retracted"])}, []),
    ("P4-model-later", "a model claims Images, then Sound, and the person retracts the later claim: Images is in "
     "force again",
     batch([model(MODEL1, 5, R, "b2"), model(MODEL2, 6, R, "b3")], [retract(7, MODEL2)]),
     [why_refused("later-replaces", ["replaced", MODEL1], ("overturned", ["retracted"])),
      why_refused("by-model", place_head(R, "b3", "model", MODEL2), ("overturned", ["retracted"]))],
     {R: placed("b2", "model", MODEL1)},
     {MODEL1: ("in_force", []), MODEL2: ("retracted", ["retracted"])}, []),
    ("P5", "a model claims a pair while pairs are closed: refused, and the default stays",
     batch([model(MODEL1, 5, R, "b7")]),
     [why_refused("by-model", place_head(R, "b7", "model", MODEL1), ("overturned", ["closed"]))],
     {R: default(R)},
     {MODEL1: ("refused", ["closed"])}, []),
    ("P5-open", "the same claim once the pair is open: Images and Sound, placed by a model",
     batch([model(MODEL1, 5, R, "b7")], open_=["b7"]),
     [],
     {R: placed("b7", "model", MODEL1)},
     {MODEL1: ("in_force", [])}, []),
    ("P5-after-claim", "a model claims Images, then a closed pair: the later claim is refused and replaces "
     "nothing, so Images stays",
     batch([model(MODEL1, 5, R, "b2"), model(MODEL2, 6, R, "b7")]),
     [why_refused("later-replaces", ["replaced", MODEL1], ("overturned", ["closed"])),
      why_refused("by-model", place_head(R, "b7", "model", MODEL2), ("overturned", ["closed"]))],
     {R: placed("b2", "model", MODEL1)},
     {MODEL1: ("in_force", []), MODEL2: ("refused", ["closed"])}, []),
    ("P5-person", "the person claims Sound, then a closed pair: refused like a model's claim, and Sound stays",
     batch([person(P1, 5, R, "b3"), person(P2, 6, R, "b7")]),
     [why_refused("by-person", place_head(R, "b7", "person", P2), ("overturned", ["closed"])),
      why_refused("later-replaces", ["replaced", P1], ("overturned", ["closed"]))],
     {R: placed("b3", "person", P1)},
     {P1: ("in_force", []), P2: ("refused", ["closed"])}, []),
    ("P6", "P3's claims in another batch order at the same seqs: the same answer",
     batch([person(P2, 9, R, "b2"), person(P1, 5, R, "b3")]),
     [why_refused("by-person", place_head(R, "b3", "person", P1), ("overturned", ["replaced"]))],
     {R: placed("b2", "person", P2)},
     {P1: ("replaced", ["replaced"]), P2: ("in_force", [])}, [P1]),
    ("P7", "a model claims a record of another session: refused, and the default stays",
     batch([model(MODEL1, 5, R, "b2", session=S2)]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["other-session"]))],
     {R: default(R)},
     {MODEL1: ("refused", ["other-session"])}, []),
    ("P7-after-claim", "this session's model claims Images; a model of another session then claims Sound: "
     "refused, and Images stays",
     batch([model(MODEL1, 5, R, "b2"), model(MODEL2, 6, R, "b3", session=S2)]),
     [why_refused("later-replaces", ["replaced", MODEL1], ("overturned", ["other-session"])),
      why_refused("by-model", place_head(R, "b3", "model", MODEL2), ("overturned", ["other-session"]))],
     {R: placed("b2", "model", MODEL1)},
     {MODEL1: ("in_force", []), MODEL2: ("refused", ["other-session"])}, []),
    ("P7-no-session", "a model claims a record of no session, such as one the person pasted: no session's own "
     "record, so refused as another session's",
     batch([model(MODEL1, 5, R, "b2")], records=[record(R, session=None)]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["other-session"]))],
     {R: default(R)},
     {MODEL1: ("refused", ["other-session"])}, []),
    ("P7-person", "the person claims Sound for a record of this session, and a model of another session claims "
     "Images: the person's claim belongs to no session and places; the model's is refused",
     batch([person(P1, 5, R, "b3"), model(MODEL1, 6, R, "b2", session=S2)]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["other-session"]))],
     {R: placed("b3", "person", P1)},
     {P1: ("in_force", []), MODEL1: ("refused", ["other-session"])}, []),
    ("P8", "a model claims the place the default already gives: nothing changes, still placed by default",
     batch([model(MODEL1, 5, R, "b1")]),
     [why_refused("by-model", place_head(R, "b1", "model", MODEL1), ("overturned", ["same-as-default"]))],
     {R: default(R)},
     {MODEL1: ("same_as_default", ["same-as-default"])}, []),
    ("P8-person", "default Text; a model claims Images; the person then claims Text: Text, placed by the person",
     batch([model(MODEL1, 5, R, "b2"), person(P1, 6, R, "b1")]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("outranked", ["by-person"]))],
     {R: placed("b1", "person", P1)},
     {MODEL1: ("outranked", ["by-person"]), P1: ("in_force", [])}, []),
    ("P8-person-alone", "the person claims the place the default already gives: placed by the person, not by "
     "default",
     batch([person(P1, 5, R, "b1")]),
     [],
     {R: placed("b1", "person", P1)},
     {P1: ("in_force", [])}, []),
    ("P8-after-claim", "a model claims Images, then the default place, Text: the later claim replaces the "
     "earlier, and the record is back at Text, placed by default",
     batch([model(MODEL1, 5, R, "b2"), model(MODEL2, 6, R, "b1")]),
     [why_refused("by-model", place_head(R, "b1", "model", MODEL2), ("overturned", ["same-as-default"])),
      why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["replaced"]))],
     {R: default(R)},
     {MODEL1: ("replaced", ["replaced"]), MODEL2: ("same_as_default", ["same-as-default"])}, [MODEL1]),
    ("P9", "the person claims Sound, then a model claims Images: the model is outranked and Sound stays",
     batch([person(P1, 5, R, "b3"), model(MODEL1, 6, R, "b2")]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("outranked", ["by-person"]))],
     {R: placed("b3", "person", P1)},
     {P1: ("in_force", []), MODEL1: ("outranked", ["by-person"])}, []),
    ("P9-default", "the person claims Sound, then a model claims the default place, Text: Sound stays, and the "
     "model's claim is same_as_default",
     batch([person(P1, 5, R, "b3"), model(MODEL1, 6, R, "b1")]),
     [why_refused("by-model", place_head(R, "b1", "model", MODEL1), ("overturned", ["same-as-default"]))],
     {R: placed("b3", "person", P1)},
     {P1: ("in_force", []), MODEL1: ("same_as_default", ["same-as-default"])}, []),
    ("P2-also", "default Text; a model claims Images; the person sets \"also\" entries alone; the model then "
     "claims Actions: the act names no address, so the model's later claim replaces its earlier one and places, "
     "and the person's entries win over the model's",
     batch([model(MODEL1, 5, R, "b2", "b6"), act(A1, 6, R, "b3"), model(MODEL2, 7, R, "b6", "b2")]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["replaced"])),
      why_missing("by-person", place_head(R, "b2", "person", A1), ["person_claim", R, A1, "b2"]),
      why_refused("also-of-place", ["also", R, MODEL2, "model"], ("outranked", ["also-by-person"]))],
     {R: placed("b6", "model", MODEL2, "person", A1, ["b3"])},
     {MODEL1: ("replaced", ["replaced"]), A1: ("in_force", []), MODEL2: ("in_force", [])}, [MODEL1]),
    ("P2-also-default", "default Text; the person sets \"also\" entries alone: Text, still placed by default, "
     "with the person's entries",
     batch([act(A1, 5, R, "b6")]),
     [why_refused("also-of-place", ["also", R, R, "default"], ("outranked", ["also-by-person"]))],
     {R: placed(TEXT_DEFAULT, "default", R, "person", A1, ["b6"])},
     {A1: ("in_force", [])}, []),
    ("P9-also-default", "default Text; the person sets \"also\" entries alone; a model then claims Images: the "
     "act names no address, so the model's claim places, and the person's entries stay",
     batch([act(A1, 5, R, "b3"), model(MODEL1, 6, R, "b2")]),
     [why_missing("by-person", place_head(R, "b1", "person", A1), ["person_claim", R, A1, "b1"]),
      why_refused("also-of-place", ["also", R, MODEL1, "model"], ("outranked", ["also-by-person"]))],
     {R: placed("b2", "model", MODEL1, "person", A1, ["b3"])},
     {A1: ("in_force", []), MODEL1: ("in_force", [])}, []),
    ("P9-also-same-address", "the person sets Actions as an \"also\" entry alone; a model then claims Actions: "
     "the model's claim places, and the act's entry stays beside it, the one category twice",
     batch([act(A1, 5, R, "b6"), model(MODEL1, 6, R, "b6")]),
     [why_refused("also-of-place", ["also", R, MODEL1, "model"], ("outranked", ["also-by-person"]))],
     {R: placed("b6", "model", MODEL1, "person", A1, ["b6"])},
     {A1: ("in_force", []), MODEL1: ("in_force", [])}, []),
    ("P3-also-then-claim", "the person sets \"also\" entries alone, then claims Sound: the later claim carries "
     "entries of its own and replaces the act's",
     batch([act(A1, 5, R, "b6"), person(P1, 6, R, "b3", "b2")]),
     [why_refused("also-by-person", ["also", R, A1, "person"], ("overturned", ["replaced"]))],
     {R: placed("b3", "person", P1, also=["b2"])},
     {A1: ("replaced", ["replaced"]), P1: ("in_force", [])}, [A1]),
    ("P3-claim-then-also", "the person claims Sound, then sets \"also\" entries alone: Sound stays the person's "
     "claim, and the later act's entries are in force",
     batch([person(P1, 5, R, "b3", "b2"), act(A1, 6, R, "b6")]),
     [why_refused("also-of-place", ["also", R, P1, "person"], ("outranked", ["also-by-person"]))],
     {R: placed("b3", "person", P1, "person", A1, ["b6"])},
     {P1: ("in_force", []), A1: ("in_force", [])}, []),
    ("P3-also-twice", "the person sets \"also\" entries alone twice: the later act replaces the earlier, and the "
     "record stays at its default place",
     batch([act(A1, 5, R, "b3"), act(A2, 6, R, "b6", "b2")]),
     [why_refused("also-by-person", ["also", R, A1, "person"], ("overturned", ["replaced"]))],
     {R: placed(TEXT_DEFAULT, "default", R, "person", A2, ["b2", "b6"])},
     {A1: ("replaced", ["replaced"]), A2: ("in_force", [])}, [A1]),
    ("P3-also-cleared", "the person sets \"also\" entries alone, then sets none: the later act is in force with "
     "no entries, so the record keeps none",
     batch([act(A1, 5, R, "b3"), act(A2, 6, R)]),
     [],
     {R: placed(TEXT_DEFAULT, "default", R, "person", A2, [])},
     {A1: ("replaced", ["replaced"]), A2: ("in_force", [])}, [A1]),
    ("P3-also-claim-retracted", "the person sets \"also\" entries alone, claims Sound, then claims Images and "
     "retracts it: Sound replaced the act and stays with its own entries, and the retracted claim replaces "
     "nothing",
     batch([act(A1, 5, R, "b6"), person(P1, 6, R, "b3"), person(P2, 7, R, "b2")], [retract(8, P2)]),
     [why_refused("also-by-person", ["also", R, A1, "person"], ("overturned", ["replaced"])),
      why_refused("later-replaces", ["replaced", P1], ("overturned", ["retracted"]))],
     {R: placed("b3", "person", P1)},
     {A1: ("replaced", ["replaced"]), P1: ("in_force", []), P2: ("retracted", ["retracted"])}, [A1]),
    ("P3-also-two-records", "the person sets \"also\" entries on two records, one act per record, then claims "
     "Sound for r; a model claims a closed pair for r2: r's act is replaced by the claim, r2's act stays, and "
     "the refused claim on r2 changes nothing on r",
     batch([act(A1, 5, R, "b6"), act(A2, 6, R2, "b6"), person(P1, 7, R, "b3"), model(MODEL1, 8, R2, "b7")],
           records=[record(R), record(R2)]),
     [why_refused("also-by-person", ["also", R, A1, "person"], ("overturned", ["replaced"])),
      why_refused("by-model", place_head(R2, "b7", "model", MODEL1), ("overturned", ["closed"]))],
     {R: placed("b3", "person", P1), R2: placed(TEXT_DEFAULT, "default", R2, "person", A2, ["b6"])},
     {A1: ("replaced", ["replaced"]), A2: ("in_force", []), P1: ("in_force", []), MODEL1: ("refused", ["closed"])},
     [A1]),
    ("P4-also", "a model claims Images; the person sets \"also\" entries alone and retracts the act: the model's "
     "claim and its entries are in force",
     batch([model(MODEL1, 5, R, "b2", "b3"), act(A1, 6, R, "b6")], [retract(7, A1)]),
     [why_refused("also-by-person", ["also", R, A1, "person"], ("overturned", ["retracted"]))],
     {R: placed("b2", "model", MODEL1, also=["b3"])},
     {MODEL1: ("in_force", []), A1: ("retracted", ["retracted"])}, []),
    ("P4-also-later-claim", "the person sets \"also\" entries alone, then claims Sound and retracts the claim: "
     "the retracted claim places and replaces nothing, so the act's entries stay at the default place",
     batch([act(A1, 5, R, "b6"), person(P1, 6, R, "b3")], [retract(7, P1)]),
     [why_refused("later-also-replaces", ["replaced", A1], ("overturned", ["retracted"])),
      why_refused("by-person", place_head(R, "b3", "person", P1), ("overturned", ["retracted"]))],
     {R: placed(TEXT_DEFAULT, "default", R, "person", A1, ["b6"])},
     {A1: ("in_force", []), P1: ("retracted", ["retracted"])}, []),
    ("P5-also", "the person sets an \"also\" entry of a closed pair: refused like a claim of one, and the "
     "default's entries stay",
     batch([act(A1, 5, R, "b7")]),
     [why_refused("also-by-person", ["also", R, A1, "person"], ("overturned", ["closed"]))],
     {R: default(R)},
     {A1: ("refused", ["closed"])}, []),
    ("P5-also-later-claim", "the person sets \"also\" entries alone, then claims a closed pair: the claim is "
     "refused and replaces nothing, so the act's entries stay at the default place",
     batch([act(A1, 5, R, "b3"), person(P1, 6, R, "b7")]),
     [why_refused("later-also-replaces", ["replaced", A1], ("overturned", ["closed"])),
      why_refused("by-person", place_head(R, "b7", "person", P1), ("overturned", ["closed"]))],
     {R: placed(TEXT_DEFAULT, "default", R, "person", A1, ["b3"])},
     {A1: ("in_force", []), P1: ("refused", ["closed"])}, []),
    ("P5-also-entry", "a model claims Images with an \"also\" entry of a closed pair: the claim names a category "
     "that is not open, so it is refused, and the default and its stored entries stay",
     batch([model(MODEL1, 5, R, "b2", "b7")]),
     [why_refused("by-model", place_head(R, "b2", "model", MODEL1), ("overturned", ["closed"]))],
     {R: default(R)},
     {MODEL1: ("refused", ["closed"])}, []),
    ("P5-person-also-entry", "the person claims Actions, then Sound with an \"also\" entry of a closed pair: the "
     "later claim is refused and replaces nothing, so Actions and its entries stay",
     batch([person(P1, 5, R, "b6", "b1"), person(P2, 6, R, "b3", "b7")]),
     [why_refused("by-person", place_head(R, "b3", "person", P2), ("overturned", ["closed"])),
      why_refused("later-replaces", ["replaced", P1], ("overturned", ["closed"]))],
     {R: placed("b6", "person", P1, also=["b1"])},
     {P1: ("in_force", []), P2: ("refused", ["closed"])}, []),
]


# The builders' refusals (P11): a batch built from P2's, changed, and every
# problem each change gives, in reading order.
def p2():
    return batch([model(MODEL1, 5, R, "b2"), person(P1, 6, R, "b3")])


def changed(*edits):
    b = p2()
    for edit in edits:
        edit(b)
    return b


def every(b):
    """Several problems in one batch, each of another code."""
    b["note"] = "x"
    b["open"] = ["b2", "b7", "b7"]
    b["records"].append({"id": R, "default": {"place": "b1", "also": ["b1"]}})
    b["claims"][0].update(seq="05", record=R2)
    b["claims"][1].update(also=["b6", "b6"], seq="9")
    b["retractions"] += [retract(6, R), retract(4, P1)]


REFUSALS = [
    ("P11-bad-input-member", lambda b: b["claims"][0].update(note="x"), [("bad-input", "/claims/0/note")]),
    ("P11-bad-input-seq", lambda b: b["claims"][0].update(seq="05"), [("bad-input", "/claims/0/seq")]),
    ("P11-bad-input-id", lambda b: b["claims"][0].update(id="sha256:AB"), [("bad-input", "/claims/0/id")]),
    ("P11-bad-input-source", lambda b: b["claims"][0].update(source="agent"), [("bad-input", "/claims/0/source")]),
    ("P11-bad-input-core", lambda b: b["claims"][0].update(address=["b0"]), [("bad-input", "/claims/0/address/0")]),
    ("P11-bad-input-two-addresses", lambda b: b["claims"][1].update(address=["b3", "b6"]),
     [("bad-input", "/claims/1/address")]),
    ("P11-bad-input-model-no-address", lambda b: b["claims"][0].update(address=[]),
     [("bad-input", "/claims/0/address")]),
    ("P11-bad-input-person-session", lambda b: b["claims"][1].update(session=S1),
     [("bad-input", "/claims/1/session")]),
    ("P11-bad-input-model-no-session", lambda b: b["claims"][0].pop("session"),
     [("bad-input", "/claims/0/session")]),
    ("P11-bad-input-open-mode", lambda b: b.update(open=["b2"]), [("bad-input", "/open/0")]),
    ("P11-bad-input-record-session", lambda b: b["records"][0].update(session="5E" * 16),
     [("bad-input", "/records/0/session")]),
    ("P11-repeated-id", lambda b: b["claims"][1].update(id=R), [("repeated-id", "/claims/1/id")]),
    ("P11-repeated-seq", lambda b: b["claims"][1].update(seq="5"), [("repeated-seq", "/claims/1/seq")]),
    ("P11-after-read", lambda b: b.update(read_seq="5"), [("after-read", "/claims/1/seq")]),
    ("P11-unknown-record", lambda b: b["claims"][0].update(record=R2), [("unknown-record", "/claims/0/record")]),
    ("P11-unknown-claim", lambda b: b["retractions"].append(retract(7, R)), [("unknown-claim", "/retractions/0/of")]),
    ("P11-retraction-before-claim", lambda b: b["retractions"].append(retract(4, MODEL1)),
     [("retraction-before-claim", "/retractions/0/seq")]),
    ("P11-bad-also-repeated", lambda b: b["claims"][1].update(also=["b6", "b6"]), [("bad-also", "/claims/1/also/1")]),
    ("P11-bad-also-address", lambda b: b["claims"][1].update(also=["b3"]), [("bad-also", "/claims/1/also/0")]),
    ("P11-every", every, [
        ("bad-input", "/note"),
        ("bad-input", "/open/0"),
        ("bad-input", "/open/2"),
        ("repeated-id", "/records/1/id"),
        ("bad-also", "/records/1/default/also/0"),
        ("bad-input", "/claims/0/seq"),
        ("unknown-record", "/claims/0/record"),
        ("after-read", "/claims/1/seq"),
        ("bad-also", "/claims/1/also/1"),
        ("unknown-claim", "/retractions/0/of"),
        ("retraction-before-claim", "/retractions/1/seq"),
    ]),
]


# ---------------------------------------------------------------------------
# Building and checking the cases


def queries(why_not):
    return [{"rule": rule, "head": head} for rule, head, _, _ in why_not]


def check_case(name, out, why_not, places, states, replaced):
    """The contract's claims for one case: the decision, the held atoms and
    the why-not answers."""
    d = out["decision"]
    got_places = {x["record"]: (x["place"], x["source"], x["claim"], x["also_source"], x["also_act"],
                                tuple(x["also"])) for x in d["records"]}
    require(got_places == places, f"{name}: records {got_places}")
    got_states = {x["claim"]: (x["state"], x["by"]) for x in d["claims"]}
    require(got_states == states, f"{name}: claims {got_states}")
    want_held = {("replaced", c) for c in replaced}
    for r, (address, source, claim, also_source, act_, _) in places.items():
        want_held.add(("place", r, address, source, claim))
        want_held.add(("also", r, act_, also_source))
    got_held = {tuple(a) for a in out["run"]["held"]}
    require(got_held == want_held, f"{name}: held {sorted(got_held)}")
    require(out["run"]["undecided"] == [], f"{name}: undecided {out['run']['undecided']}")
    for got, (rule, head, reason_, want) in zip(out.get("why_not", []), why_not):
        require(got["reason"] == reason_, f"{name}: why not {rule}: {got}")
        if reason_ == "refused":
            fates = [(c["fate"], c.get("overturned_by") or c.get("outranked_by") or c.get("blocked_by")
                      or c.get("against") or []) for c in got["candidates"]]
            require(fates == [(f, by) for f, by in want], f"{name}: why not {rule}: {fates}")
        else:
            require(got["missing"] == want, f"{name}: why not {rule}: {got['missing']}")


def lists_of(b):
    """Every list of a batch whose order carries no meaning, as paths."""
    out = [("open",), ("records",), ("claims",), ("retractions",)]
    out += [("records", i, "default", "also") for i in range(len(b["records"]))]
    out += [("claims", i, "also") for i in range(len(b["claims"]))]
    return out


def at(b, path):
    for step in path:
        b = b[step]
    return b


def permutations(n, rng):
    if n <= EVERY_UP_TO:
        return list(itertools.permutations(range(n)))
    return [tuple(rng.sample(range(n), n)) for _ in range(BATCH_ORDERS)]


def batch_orders(name, b, cs, why_not, want):
    """Every order of each list of the batch alone, and seeded orders of
    every list at once, give the same facts, run, answers and decision."""
    rng = random.Random(f"{SEED}-{name}-batch")
    for path in lists_of(b):
        items = at(b, path)
        for order in permutations(len(items), rng):
            again = copy.deepcopy(b)
            at(again, path)[:] = [items[i] for i in order]
            require(decide.decide_place(again, cs, why_not) == want, f"{name}: {path} as {order}")
    for _ in range(BATCH_ORDERS):
        again = copy.deepcopy(b)
        for path in lists_of(again):
            rng.shuffle(at(again, path))
        require(decide.decide_place(again, cs, why_not) == want, f"{name}: every list shuffled")


def shuffled_set(rs, rng):
    def sh(items):
        items = list(items)
        rng.shuffle(items)
        return tuple(items)

    params = [(n, v if v[0] != "enum" else ("enum", v[1], sh(v[2]))) for n, v in rs.params]
    return reason.RuleSet(
        rs.id, rs.engine, sh((n, sh(v)) for n, v in rs.enums), sh(params), sh(rs.predicates),
        sh(reason.Rule(r.id, r.kind, r.head, sh(r.body)) for r in rs.rules),
        sh(reason.Overturn(o.id, sh(o.targets), sh(o.body)) for o in rs.overturns),
        sh(rs.conflicts), sh(rs.outranks), rs.limits)


def reversed_set(rs):
    def rv(items):
        return tuple(reversed(tuple(items)))

    return reason.RuleSet(
        rs.id, rs.engine, rv((n, rv(v)) for n, v in rs.enums), rv(rs.params), rv(rs.predicates),
        rv(reason.Rule(r.id, r.kind, r.head, rv(r.body)) for r in rs.rules),
        rv(reason.Overturn(o.id, rv(o.targets), rv(o.body)) for o in rs.overturns),
        rv(rs.conflicts), rv(rs.outranks), rs.limits)


def set_orders(rs, built):
    """A reversal and seeded orders of every list of the set leave its hash
    and every case as written."""
    rng = random.Random(f"{SEED}-set")
    for again in [reversed_set(rs)] + [shuffled_set(rs, rng) for _ in range(SET_ORDERS)]:
        cs = reason.compile_set(again)
        require(cs.hash == reason.digest(rs), "a reordered set has another hash")
        for name, b, why_not, want in built:
            require(decide.decide_place(b, cs, why_not) == want, f"{name}: a reordered set decides otherwise")


def build_place():
    rs = PLACE_SET
    cs = reason.compile_set(rs)
    require(rs.id == "pneuma-rules-place/0", f"the place set is {rs.id}")
    require((TEXT_DEFAULT, IMAGE_DEFAULT) == ("b1", "b2"), "a text part gives Text and an image Images")
    cases, built, names = [], [], set()
    for name, _, b, why_not, places, states, replaced in CASES:
        require(name not in names, f"{name}: named twice")
        names.add(name)
        wn = [(rule, head) for rule, head, _, _ in why_not]
        out = decide.decide_place(b, cs, wn)
        check_case(name, out, why_not, places, states, replaced)
        built.append((name, b, wn, out))
        case = {"name": name, "input": {"batch": b}}
        if why_not:
            case["input"]["why_not"] = queries(why_not)
        case["expect"] = out
        cases.append(case)
    by_name = {name: out for name, _, _, out in built}
    require({k: v for k, v in by_name["P6"].items()} == by_name["P3"], "P6 decides as P3 does")
    for name, b, wn, out in built:
        batch_orders(name, b, cs, wn, out)
    set_orders(rs, built)
    parts = decide.removals(rs, [(name, out["facts"]) for name, _, _, out in built])
    idle = [p["part"] for p in parts if not p["changes"]]
    require(not idle, f"removing {idle} changes no case")
    require(len(parts) == 17, f"the place set has {len(parts)} parts")
    cases.append({"name": "P10", "input": {"set": "place"}, "expect": {"parts": parts}})
    codes = set()
    for name, edit, problems in REFUSALS:
        b = changed(edit)
        try:
            decide.place_facts(b)
        except decide.BuildError as err:
            require(err.problems == problems, f"{name}: refused with {err.problems}")
            refused = err.json()
        else:
            raise Failed(f"{name}: not refused")
        require(name not in names, f"{name}: named twice")
        names.add(name)
        codes.update(code for code, _ in problems)
        cases.append({"name": name, "input": {"batch": b}, "expect": {"refused": refused}})
    require(codes == set(decide.ERRORS), f"no case gives {sorted(set(decide.ERRORS) - codes)}")
    return envelope("section 3", cases)


# ---------------------------------------------------------------------------
# The contract's tables


def table_rows(markdown, first):
    """The body rows of the first table whose header's first cell is
    `first`, or None."""
    lines = markdown.splitlines()
    for i, line in enumerate(lines):
        if line.startswith("|") and cells(line)[0] == first:
            rows = []
            for row in lines[i + 2:]:
                if not row.startswith("|"):
                    break
                rows.append(cells(row))
            return rows
    return None


def code(cell):
    return cell.strip().strip("`")


def contract_problems(markdown, files):
    """The contract's tables against the reference: the refusal codes, the
    claim states, the facts the place builder writes, and each part of the
    place set with a case its removal changes."""
    out = []
    cases = {c["name"]: c for f in files.values() for c in f["cases"]}
    rows = table_rows(markdown, "Code")
    if rows is None:
        out.append("no table headed Code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(decide.ERRORS):
            out.append(f"the Code table lists {got}; the reference's ERRORS is {list(decide.ERRORS)}")
        for r in rows:
            case = cases.get(code(r[2])) if len(r) > 2 else None
            refused = case["expect"].get("refused", []) if case and isinstance(case.get("expect"), dict) else []
            if code(r[0]) not in [x["code"] for x in refused]:
                out.append(f"the Code table's {r[0]}: case {r[2] if len(r) > 2 else '?'} does not give it")
    rows = table_rows(markdown, "State")
    if rows is None:
        out.append("no table headed State")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(decide.STATES):
            out.append(f"the State table lists {got}; the reference's STATES is {list(decide.STATES)}")
        for r in rows:
            case = cases.get(code(r[2])) if len(r) > 2 else None
            states = [c["state"] for c in case["expect"]["decision"]["claims"]] if case and "expect" in case \
                and "decision" in case["expect"] else []
            if code(r[0]) not in states:
                out.append(f"the State table's {r[0]}: case {r[2] if len(r) > 2 else '?'} does not give it")
    rows = table_rows(markdown, "Fact")
    given = sorted(p.name for p in PLACE_SET.predicates if p.given)
    if rows is None:
        out.append("no table headed Fact")
    elif sorted(code(r[0]) for r in rows) != given:
        out.append(f"the Fact table lists {sorted(code(r[0]) for r in rows)}; the place set's facts are {given}")
    rows = table_rows(markdown, "Part")
    parts = {p["part"]: p["changes"] for p in cases["P10"]["expect"]["parts"]} if "P10" in cases else {}
    if rows is None:
        out.append("no table headed Part")
    else:
        got = [code(r[0]) for r in rows]
        if got != sorted(parts):
            out.append(f"the Part table lists {got}; the place set's parts are {sorted(parts)}")
        for r in rows:
            if len(r) < 2 or code(r[1]) not in parts.get(code(r[0]), []):
                out.append(f"the Part table's {r[0]}: removing it does not change {r[1] if len(r) > 1 else '?'}")
    return out


def build():
    try:
        return {"place.json": build_place()}
    except Failed as err:
        raise SystemExit(f"decide: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "decide", build, contract_checks=contract_problems))
