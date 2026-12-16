"""Generate spikes/vectors/decide/ from docs/contracts/decide.md.

The contract is the source; tools/ref/decide.py is its reference in Python,
standard library only, over the reference engine tools/ref/reason.py and the
shipped sets under rules/. Foundation step F3.3a writes place.json, the
place set's cases, F3.3b evidence.json, the evidence set's, F3.3c
standing.json, the standing set's, F3.3d recall.json, the recall set's,
F3.3e links.json, the links set's, and F3.3f sets.json, the six sets
together. Before anything is written this script
asserts, for every case, the decision the contract claims: for the place
set, each record's place in force with its source and claim, the "also"
entries in force with their act and source, and each claim's state with the
ids that decided it, a record's stored default coming from the place set's
type list; for the evidence set, each use's and copy's outcome with the ids
that decided it, and the items each record gains; for the standing set,
each supersession's and contradiction's state with the ids that decided it,
each record's standing and the final grades it gives through the grades
reference; for the recall set, each record's result with the skip reasons
that decided it, the abstain reason and every reason that applied, in the
set's order; for the links set, each pair's state with the ids that decided
it, every pair written lower id first; and for all five, every atom the run
holds and every why-not answer. It asserts that each list of a batch
alone, in every order when it has up to 8 items and in 2,000 seeded orders
otherwise (foundation 2.5), 64 seeded orders of every list at once, a
reversal and seeded orders of every list of the set give the same facts,
run, answers and decision; that each record of a place batch naming
several decides as the batch of that record alone does; that removing any
one part of a set changes some case, judged on its repair when the checker refuses the
removal; that every refusal code of the builders is some case's; that a
changed taint_sources list changes the evidence set's hash and the taint
events capture writes; that the standing builder's thin(t) is the grades
generator's under each reading of question 5's sixth, with the cases a
stricter one changes; that no recall decision reads the match or verify
result of a record that is not an eligible match; that each abstain order
written as the recall set's outranking pairs gives its own hash and puts
the reasons in that order; and that the links builder's shared depth is the
codes-and-walks spike's, that no two first-slice places share a kind, and
that every links case with its places cut to their blocks writes no shared
kind and forms no candidate of the shared-kind rule. For the six sets
together it asserts that rules/ holds exactly the six, that each removal
case lists every part of its set and each part changes some named case of
its file, that the decay set holds parameters only, 73 parts in all; and
that each decay window the recall builder reads, moved by one each way,
gives its own hash and changes only the state facts of the recall cases it
names, each of which then runs otherwise, while fade_every and period_secs,
moved, change no recall case.

    python3 tools/make_decide_vectors.py           write the files
    python3 tools/make_decide_vectors.py --check   fail if a fresh run differs

There are no checks against CER here: pneuma-decide's tests (F3.4) check
that each shipped set's hash equals CER's canon::digest of the same value.
"""

import copy
import itertools
import json
import random
import sys
from dataclasses import replace

import make_codes_walks_vectors as walks
import make_grades_vectors as grades_gen
from ref import decide, grades, reason, run
from ref import place as place_ref
from ref.cases import cells

ABOUT = "docs/contracts/decide.md"
SEED = 20261207
# Every order of a batch's list of up to EVERY_UP_TO items, else
# BATCH_ORDERS seeded ones (foundation 2.5); AT_ONCE seeded orders of every
# list of the batch at once; and seeded orders of the set's lists, per case.
EVERY_UP_TO = 8
BATCH_ORDERS = 2000
AT_ONCE = 64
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
    ("P4-replaced-and-retracted", "the person claims Sound, then Images, and retracts the earlier claim: it is "
     "overturned by both the later claim and the retraction, and its state is retracted, the person's own act "
     "on it; Images stays",
     batch([person(P1, 5, R, "b3"), person(P2, 9, R, "b2")], [retract(10, P1)]),
     [why_refused("by-person", place_head(R, "b3", "person", P1), ("overturned", ["replaced", "retracted"]))],
     {R: placed("b2", "person", P2)},
     {P1: ("retracted", ["replaced", "retracted"]), P2: ("in_force", [])}, [P1]),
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
    ("P5-retracted-closed", "a model claims a closed pair and the person retracts the claim: overturned by both, "
     "it is refused, a refusal whatever else applies, and the default stays",
     batch([model(MODEL1, 5, R, "b7")], [retract(6, MODEL1)]),
     [why_refused("by-model", place_head(R, "b7", "model", MODEL1), ("overturned", ["closed", "retracted"]))],
     {R: default(R)},
     {MODEL1: ("refused", ["closed", "retracted"])}, []),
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
    ("P8-replaced", "a model claims the default place, Text, then Sound: the earlier claim is overturned by both "
     "the later claim and same-as-default, and its state is replaced; Sound, placed by a model",
     batch([model(MODEL1, 5, R, "b1"), model(MODEL2, 6, R, "b3")]),
     [why_refused("by-model", place_head(R, "b1", "model", MODEL1), ("overturned", ["replaced", "same-as-default"]))],
     {R: placed("b3", "model", MODEL2)},
     {MODEL1: ("replaced", ["replaced", "same-as-default"]), MODEL2: ("in_force", [])}, [MODEL1]),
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


# Decimals out of range (section 2.1): 5,000 digits, more than Python reads
# as a number by default, and 2^53, one past the largest seq.
LONG = "9" * 5000
TOO_LARGE = str(grades.SAFE_INT + 1)


def out_of_range(*where):
    """A batch's read_seq of 5,000 digits, and 2^53 as the seq at where."""
    def edit(b):
        b["read_seq"] = LONG
        at(b, where[:-1])[where[-1]] = TOO_LARGE
    return edit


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


def crowded(b):
    """A model's 256 more claims on r, of either session, so that r holds
    one past the most model claims a record takes, the first of them
    retracted (reading 73)."""
    for i in range(decide.MODEL_CLAIMS):
        b["claims"].append(model("sha256:" + f"{0xd000 + i:064x}", 7 + i, R, "b6" if i % 2 else "b2",
                                 session=S2 if i % 2 else S1))
    b["retractions"].append(retract(7 + decide.MODEL_CLAIMS, MODEL1))
    b["read_seq"] = str(8 + decide.MODEL_CLAIMS)


REFUSALS = [
    ("P11-bad-input-member", lambda b: b["claims"][0].update(note="x"), [("bad-input", "/claims/0/note")]),
    ("P11-bad-input-seq", lambda b: b["claims"][0].update(seq="05"), [("bad-input", "/claims/0/seq")]),
    ("P11-bad-input-seq-out-of-range", out_of_range("claims", 0, "seq"),
     [("bad-input", "/read_seq"), ("bad-input", "/claims/0/seq")]),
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
    ("P11-bad-input-model-claims", crowded, [("bad-input", "/claims/257/record")]),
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


def batch_orders(name, b, cs, why_not, want, decide_fn=decide.decide_place, lists=lists_of):
    """Each list of the batch alone, in every order up to EVERY_UP_TO items
    and BATCH_ORDERS seeded orders beyond, and AT_ONCE seeded orders of
    every list at once, give the same facts, run, answers and decision."""
    rng = random.Random(f"{SEED}-{name}-batch")
    for path in lists(b):
        items = at(b, path)
        for order in permutations(len(items), rng):
            again = copy.deepcopy(b)
            at(again, path)[:] = [items[i] for i in order]
            require(decide_fn(again, cs, why_not) == want, f"{name}: {path} as {order}")
    for _ in range(AT_ONCE):
        again = copy.deepcopy(b)
        for path in lists(again):
            rng.shuffle(at(again, path))
        require(decide_fn(again, cs, why_not) == want, f"{name}: every list shuffled")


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

    params = [(n, v if v[0] != "enum" else ("enum", v[1], rv(v[2]))) for n, v in rs.params]
    return reason.RuleSet(
        rs.id, rs.engine, rv((n, rv(v)) for n, v in rs.enums), rv(params), rv(rs.predicates),
        rv(reason.Rule(r.id, r.kind, r.head, rv(r.body)) for r in rs.rules),
        rv(reason.Overturn(o.id, rv(o.targets), rv(o.body)) for o in rs.overturns),
        rv(rs.conflicts), rv(rs.outranks), rs.limits)


def set_orders(rs, built, decide_fn=decide.decide_place, seed="set"):
    """A reversal and seeded orders of every list of the set leave its hash
    and every case as written."""
    rng = random.Random(f"{SEED}-{seed}")
    for again in [reversed_set(rs)] + [shuffled_set(rs, rng) for _ in range(SET_ORDERS)]:
        cs = reason.compile_set(again)
        require(cs.hash == reason.digest(rs), "a reordered set has another hash")
        for name, b, why_not, want in built:
            require(decide_fn(b, cs, why_not) == want, f"{name}: a reordered set decides otherwise")


def one_record_each(name, b, cs, want):
    """Each record of a batch decides as the batch of that record alone
    does, with its own claims and acts and their retractions, since plain
    code runs the place set once per record (reading 73)."""
    for rec in b["records"]:
        mine = [c for c in b["claims"] if c["record"] == rec["id"]]
        ids = {c["id"] for c in mine}
        alone = dict(b, records=[rec], claims=mine, retractions=[x for x in b["retractions"] if x["of"] in ids])
        got = decide.decide_place(alone, cs)["decision"]
        require(got["records"] == [x for x in want["decision"]["records"] if x["record"] == rec["id"]]
                and got["claims"] == [x for x in want["decision"]["claims"] if x["claim"] in ids],
                f"{name}: {NAMES.get(rec['id'], rec['id'])} alone decides otherwise")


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
    several = [(name, b, out) for name, b, _, out in built if len(b["records"]) > 1]
    require(len(several) == 2, f"{len(several)} place cases name several records")
    for name, b, out in several:
        one_record_each(name, b, cs, out)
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
# The evidence set's cases (section 4)

EVIDENCE_SET = decide.load("evidence")


def schema_enum(name, *path):
    """An enum of a profile schema: the taint event's sources, a turn's
    capture paths."""
    doc = json.loads((decide.ROOT / "schemas" / "pneuma" / f"{name}.json").read_text(encoding="utf-8"))
    for step in path:
        doc = doc[step]
    return doc["enum"]


TAINT_SOURCE_ENUM = schema_enum("taint@1", "inline", "source")
TURN_PATH_ENUM = schema_enum("turn@1", "ext", "path")
# Replies and the records they use; a reply copied, and its copies; a note
# and two other records a model writes.
X, X2, X3, X4, X5, X6 = (rid(b) for b in ("d1", "d2", "d3", "d4", "d5", "d6"))
Y, Y2, Y3 = rid("e1"), rid("e2"), rid("e3")
CR, W1, W2, W3 = rid("f0"), rid("f1"), rid("f2"), rid("f3")
N1, D1, D2 = rid("c5"), rid("c6"), rid("c7")
# Sessions beside S1 and S2, and one per tool kind for V3-tool-kinds.
S3, S4 = "7a" * 16, "8b" * 16
TOOL_SESSIONS = ["9c" * 16, "ad" * 16, "be" * 16, "cf" * 16, "d0" * 16, "e1" * 16]


def turn(r, seq, path="hook-stop", session=S1, verifies=True, family=None):
    out = {"id": r, "seq": str(seq), "kind": "turn", "verifies": verifies, "path": path, "session": session}
    if family is not None:
        out["family"] = family
    return out


def written(r, seq, kind="note", session=None, verifies=True):
    """A record a model wrote through its write tools: a note, a decision or
    a supersession."""
    out = {"id": r, "seq": str(seq), "kind": kind, "verifies": verifies}
    if session is not None:
        out["session"] = session
    return out


def quote(x, y):
    return {"reply": x, "record": y, "how": "quote"}


def cite(x, y):
    return {"reply": x, "record": y, "how": "id"}


def taint(session, seq, source="web-fetch"):
    return {"session": session, "seq": str(seq), "source": source}


def flag(session, seq, start):
    """A model's flag of a turn of its own session at seq `start`, written
    at `seq`: the session tainted from that turn on."""
    return {"session": session, "seq": str(seq), "source": "flag", "from": str(start)}


def clear(record, seq):
    """The person's clearing of a record's taint at seq."""
    return {"record": record, "seq": str(seq)}


def counted_by(y, session):
    return {"record": y, "session": session}


def tool_use(session, seq, kind):
    return {"session": session, "seq": str(seq), "kind": kind}


def ev_batch(records, earlier=(), uses=(), copies=(), counted=(), taints=(), read_seq=None, cleared=()):
    """A batch of its own copies of the records and entries given, which
    cases share."""
    seqs = [int(x["seq"]) for x in list(records) + list(earlier) + list(taints) + list(cleared)]
    return copy.deepcopy({
        "read_seq": str(read_seq if read_seq is not None else max(seqs) + 1),
        "records": list(records),
        "earlier": list(earlier),
        "uses": list(uses),
        "copies": [list(g) for g in copies],
        "counted": list(counted),
        "taints": list(taints),
        "cleared": list(cleared),
    })


ADMITTED = ("admitted", [])
NOT_VERIFIED = ("not-verified", [])


def refused(*by):
    return ("refused", sorted(by))


def outranked(*by):
    return ("outranked", sorted(by))


def use(x, y, how, citation=ADMITTED, later=ADMITTED, constraint=None):
    """A use's outcomes: its citation, its later citation and, for a quote,
    its constraint item, which defaults to the later citation's."""
    if how == "quote":
        return (x, y, how), (citation, later, constraint or later)
    require(constraint is None, "an id adds no constraint item")
    return (x, y, how), (citation, later, None)


def later_head(y, x, how):
    return ["later_citation", y, x, how]


# The records most cases share: a reply x of this session at seq 10, and the
# record y it uses, a turn of another session already in the log.
Y_TURN = turn(Y, 5, session=S2)
Y2_TURN = turn(Y2, 6, session=S2)


def one_use(how="quote", reply=None, used=None, **kw):
    """A batch of one reply's use of y."""
    reply = reply or turn(X, 10)
    used = used or Y_TURN
    return ev_batch([reply], [used], [quote(reply["id"], used["id"]) if how == "quote"
                                     else cite(reply["id"], used["id"])], **kw)


TOOLS = [tool_use(s, 10 + i, kind) for i, (s, kind) in enumerate(zip(TOOL_SESSIONS, decide.tool_kinds(EVIDENCE_SET)))]
REPLIES = [X, X2, X3, X4, X5, X6]

# Each case: name, what it shows, its batch, its why-not queries with their
# answers, each use's outcomes by (reply, record, how), each copy's by
# (reply, copy), and, where the case names them, the items each record
# gains as (link, constraint, adaptation). Ids: x to x6 replies, y to y3 the records
# they use, cr a reply and w1 to w3 its copies, n1 a note, d1 and d2 a
# decision and a supersession.
EVIDENCE_CASES = [
    ("V1", "a verified quote: link and constraint to both records, adaptation to the used one",
     one_use(),
     [why_missing("cite-by-id", ["citation", X, Y, "id"], ["id_match", X, Y])],
     dict([use(X, Y, "quote")]), {},
     {X: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V1-and-id", "a reply that quotes a record and cites its id: one use, by quote; the id is outranked",
     ev_batch([turn(X, 10)], [Y_TURN], [quote(X, Y), cite(X, Y)]),
     [why_refused("cite-by-id", ["citation", X, Y, "id"], ("outranked", ["cite-by-quote"])),
      why_refused("used-by-id", later_head(Y, X, "id"), ("outranked", ["used-by-quote"]))],
     dict([use(X, Y, "quote"), use(X, Y, "id", outranked("cite-by-quote"), outranked("used-by-quote"))]), {},
     {X: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V1-several", "a reply quotes two records, and a reply of another session quotes one of them: each use "
     "counts on its own",
     ev_batch([turn(X, 10), turn(X2, 11, session=S3)], [Y_TURN, Y2_TURN], [quote(X, Y), quote(X, Y2), quote(X2, Y)]),
     [],
     dict([use(X, Y, "quote"), use(X, Y2, "quote"), use(X2, Y, "quote")]), {},
     {X: ("2", "2", "0"), X2: ("1", "1", "0"), Y: ("2", "2", "2"), Y2: ("1", "1", "1")}),
    ("V2", "an id alone, the record verified: a link item to each, nothing more",
     one_use("id"),
     [why_missing("quote-adds-constraint", ["quote_constraint", Y, X], ["quote_match", X, Y])],
     dict([use(X, Y, "id")]), {},
     {X: ("1", "0", "0"), Y: ("1", "0", "0")}),
    ("V2-two", "a reply cites one record by id while another reply quotes a second: each use is of its own record",
     ev_batch([turn(X, 10), turn(X2, 11, session=S3)], [Y_TURN, Y2_TURN], [cite(X, Y), quote(X2, Y2)]),
     [],
     dict([use(X, Y, "id"), use(X2, Y2, "quote")]), {},
     {X: ("1", "0", "0"), X2: ("1", "1", "0"), Y: ("1", "0", "0"), Y2: ("1", "1", "1")}),
    ("V2-unverified", "an id alone, the record failing to verify at the reply's write: nothing",
     one_use("id", used=turn(Y, 5, session=S2, verifies=False)),
     [why_missing("cite-by-id", ["citation", X, Y, "id"], ["verified", Y])],
     dict([use(X, Y, "id", NOT_VERIFIED, NOT_VERIFIED)]), {},
     {}),
    ("V2-unverified-beside", "an id of a record that fails to verify, beside another reply's verified quote: the "
     "id gives nothing",
     ev_batch([turn(X, 10), turn(X2, 11, session=S3)], [turn(Y, 5, session=S2, verifies=False), Y2_TURN],
              [cite(X, Y), quote(X2, Y2)]),
     [why_missing("used-by-id", later_head(Y, X, "id"), ["verified", Y])],
     dict([use(X, Y, "id", NOT_VERIFIED, NOT_VERIFIED), use(X2, Y2, "quote")]), {},
     {X2: ("1", "1", "0"), Y2: ("1", "1", "1")}),
    ("V2-unverified-quote", "a quote of a record that fails to verify at the reply's write: nothing, as for an id",
     one_use(used=turn(Y, 5, session=S2, verifies=False)),
     [why_missing("cite-by-quote", ["citation", X, Y, "quote"], ["verified", Y]),
      why_missing("quote-adds-constraint", ["quote_constraint", Y, X], ["verified", Y])],
     dict([use(X, Y, "quote", NOT_VERIFIED, NOT_VERIFIED)]), {},
     {}),
    ("V3", "a tainted reply's quote: its session fetched a web page before it, so neither record gains anything, "
     "the reply's own citation refused with the used record's gains",
     one_use(taints=[taint(S1, 8)]),
     [why_refused("cite-by-quote", ["citation", X, Y, "quote"], ("overturned", ["tainted"])),
      why_refused("used-by-quote", later_head(Y, X, "quote"), ("overturned", ["tainted"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y, X], ("overturned", ["tainted"]))],
     dict([use(X, Y, "quote", refused("tainted"), refused("tainted"))]), {},
     {}),
    ("V3-id", "a tainted reply's citation by id: neither record gains anything either",
     one_use("id", taints=[taint(S1, 8, "web-search")]),
     [why_refused("cite-by-id", ["citation", X, Y, "id"], ("overturned", ["tainted"])),
      why_refused("used-by-id", later_head(Y, X, "id"), ("overturned", ["tainted"]))],
     dict([use(X, Y, "id", refused("tainted"), refused("tainted"))]), {},
     {}),
    ("V3-after", "a taint event of the reply's session after the reply: the reply is not tainted, and the use "
     "counts",
     one_use(taints=[taint(S1, 12)]),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V3-received", "a reply whose session received a tainted record in hits[] or from get before it: tainted",
     one_use(taints=[taint(S1, 8, "received")]),
     [],
     dict([use(X, Y, "quote", refused("tainted"), refused("tainted"))]), {},
     None),
    ("V3-other-session", "a taint event of another session: the reply is not tainted",
     one_use(taints=[taint(S3, 8, "outside-tool")]),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V3-tool-kinds", "six sessions, each using one tool kind before its reply quotes y: capture writes a taint "
     "event for the shipped taint sources alone, so the replies after a web fetch, a web search and an outside "
     "tool are tainted, and those after a shell, a file read and a file edit count",
     ev_batch([turn(x, 20 + i, session=s) for i, (x, s) in enumerate(zip(REPLIES, TOOL_SESSIONS))], [Y_TURN],
              [quote(x, Y) for x in REPLIES], taints=decide.taint_events(EVIDENCE_SET, TOOLS)),
     [why_refused("used-by-quote", later_head(Y, X3, "quote"), ("overturned", ["tainted"]))],
     dict([use(x, Y, "quote", refused("tainted"), refused("tainted")) for x in REPLIES[:3]]
          + [use(x, Y, "quote") for x in REPLIES[3:]]), {},
     {**{x: ("1", "1", "0") for x in REPLIES[3:]}, Y: ("3", "3", "3")}),
    ("V3-flag", "a model's flag of the reply's own turn: its session is tainted from the flagged turn on, the "
     "reply included, so neither record gains anything",
     one_use(taints=[flag(S1, 12, 10)]),
     [why_refused("cite-by-quote", ["citation", X, Y, "quote"], ("overturned", ["tainted"]))],
     dict([use(X, Y, "quote", refused("tainted"), refused("tainted"))]), {},
     {}),
    ("V3-flag-earlier", "a flag of an earlier turn of the reply's session: the reply after it is tainted",
     one_use(taints=[flag(S1, 12, 8)]),
     [],
     dict([use(X, Y, "quote", refused("tainted"), refused("tainted"))]), {},
     {}),
    ("V3-flag-later", "a flag of a later turn of the reply's session: the reply before it is not tainted, and the "
     "use counts",
     one_use(taints=[flag(S1, 12, 11)]),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V3-flag-other-session", "a flag in another session: the reply is not tainted",
     one_use(taints=[flag(S3, 12, 8)]),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V3-cleared", "V3 read again after the person cleared the reply's taint: the clearing overturns its taint, "
     "so at this recount the use counts",
     one_use(taints=[taint(S1, 8)], cleared=[clear(X, 12)]),
     [why_refused("taint-of-session", ["tainted", X], ("overturned", ["cleared"]))],
     dict([use(X, Y, "quote")]), {},
     {X: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V3-cleared-flag", "a flag's taint cleared by the person: lifted as any other",
     one_use(taints=[flag(S1, 12, 10)], cleared=[clear(X, 13)]),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V3-cleared-one-turn", "two replies of a tainted session, the person clearing the first: the second stays "
     "tainted",
     ev_batch([turn(X, 10), turn(X2, 11)], [Y_TURN, Y2_TURN], [quote(X, Y), quote(X2, Y2)],
              taints=[taint(S1, 8)], cleared=[clear(X, 12)]),
     [why_refused("used-by-quote", later_head(Y2, X2, "quote"), ("overturned", ["tainted"]))],
     dict([use(X, Y, "quote"), use(X2, Y2, "quote", refused("tainted"), refused("tainted"))]), {},
     {X: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V3-cleared-passed-on", "a reply cleared by the person after it passed its taint on: the reply of another "
     "session that received it stays tainted until it is cleared too",
     ev_batch([turn(X, 10), turn(X2, 12, session=S3)], [Y_TURN, Y2_TURN], [quote(X, Y), quote(X2, Y2)],
              taints=[taint(S1, 8), taint(S3, 11, "received")], cleared=[clear(X, 13)]),
     [why_refused("cite-by-quote", ["citation", X2, Y2, "quote"], ("overturned", ["tainted"]))],
     dict([use(X, Y, "quote"), use(X2, Y2, "quote", refused("tainted"), refused("tainted"))]), {},
     {X: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V4", "a reply the person pasted, not a captured turn, quotes y: neither record gains anything",
     one_use(reply=turn(X, 10, path="paste")),
     [why_refused("cite-by-quote", ["citation", X, Y, "quote"], ("overturned", ["not-captured"])),
      why_refused("used-by-quote", later_head(Y, X, "quote"), ("overturned", ["not-captured"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y, X], ("overturned", ["not-captured"]))],
     dict([use(X, Y, "quote", refused("not-captured"), refused("not-captured"))]), {},
     {}),
    ("V4-id", "a pasted reply's citation by id: neither record gains anything either",
     one_use("id", reply=turn(X, 10, path="paste")),
     [why_refused("cite-by-id", ["citation", X, Y, "id"], ("overturned", ["not-captured"])),
      why_refused("used-by-id", later_head(Y, X, "id"), ("overturned", ["not-captured"]))],
     dict([use(X, Y, "id", refused("not-captured"), refused("not-captured"))]), {},
     {}),
    ("V4-import", "an imported reply's quote: an import is the person's copy too",
     one_use(reply=turn(X, 10, path="import")),
     [],
     dict([use(X, Y, "quote", refused("not-captured"), refused("not-captured"))]), {},
     None),
    ("V4-card", "a reply captured by a card: the app's own capture, so the use counts",
     one_use(reply=turn(X, 10, path="card")),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V4-paste-of-capture", "a paste whose bytes equal a hook capture in the log quotes y: the paste is still the "
     "person's copy, so its quote gives neither it nor y anything, and the two witness each other",
     ev_batch([turn(X, 10, path="paste")], [turn(CR, 7), Y_TURN], [quote(X, Y)], copies=[[CR, X]]),
     [],
     dict([use(X, Y, "quote", refused("not-captured"), refused("not-captured"))]),
     {(CR, X): ADMITTED, (X, CR): ADMITTED},
     {X: ("0", "1", "0"), CR: ("0", "1", "0")}),
    ("V5", "a note a model wrote cites y by id: the cited record gains nothing",
     one_use("id", reply=written(N1, 10)),
     [why_refused("used-by-id", later_head(Y, N1, "id"), ("overturned", ["model-written"]))],
     dict([use(N1, Y, "id", later=refused("model-written"))]), {},
     {N1: ("1", "0", "0")}),
    ("V5-quote", "a model-written note quotes y: the quoted record gains nothing either",
     one_use(reply=written(N1, 10)),
     [why_refused("used-by-quote", later_head(Y, N1, "quote"), ("overturned", ["model-written"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y, N1], ("overturned", ["model-written"]))],
     dict([use(N1, Y, "quote", later=refused("model-written"))]), {},
     None),
    ("V5-kinds", "a decision and a supersession, each written by a model, quote y: model-written as a note is",
     ev_batch([written(D1, 10, "decision"), written(D2, 11, "supersession")], [Y_TURN], [quote(D1, Y), quote(D2, Y)]),
     [],
     dict([use(D1, Y, "quote", later=refused("model-written")), use(D2, Y, "quote", later=refused("model-written"))]),
     {},
     None),
    ("V5-session", "a note of this session quotes y, then a captured reply of the session quotes it: the note "
     "counts for nothing, so the reply's use is the session's first and counts",
     ev_batch([written(N1, 10, session=S1), turn(X, 11)], [Y_TURN], [quote(N1, Y), quote(X, Y)]),
     [],
     dict([use(N1, Y, "quote", later=refused("model-written")), use(X, Y, "quote")]), {},
     {N1: ("1", "1", "0"), X: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V6", "a reply of a session whose use of y the log already counted: nothing more to y",
     one_use(counted=[counted_by(Y, S1)]),
     [why_refused("used-by-quote", later_head(Y, X, "quote"), ("overturned", ["already-counted"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y, X], ("overturned", ["already-counted"]))],
     dict([use(X, Y, "quote", later=refused("already-counted"))]), {},
     {X: ("1", "1", "0")}),
    ("V6-id", "a second use by id from a session the log already counted for y: nothing more to it either",
     one_use("id", counted=[counted_by(Y, S1)]),
     [why_refused("used-by-id", later_head(Y, X, "id"), ("overturned", ["already-counted"]))],
     dict([use(X, Y, "id", later=refused("already-counted"))]), {},
     None),
    ("V6-two-records", "a reply quotes a record its session already counted for and another it did not: the "
     "other still counts",
     ev_batch([turn(X, 10)], [Y_TURN, Y2_TURN], [quote(X, Y), quote(X, Y2)], counted=[counted_by(Y, S1)]),
     [why_refused("used-by-quote", later_head(Y, X, "quote"), ("overturned", ["already-counted"]))],
     dict([use(X, Y, "quote", later=refused("already-counted")), use(X, Y2, "quote")]), {},
     {X: ("2", "2", "0"), Y2: ("1", "1", "1")}),
    ("V6-same-batch", "two versions of one reply in one batch quote y: the session counts once, from the earlier "
     "version",
     ev_batch([turn(X, 10), turn(X2, 11)], [Y_TURN], [quote(X, Y), quote(X2, Y)]),
     [why_refused("used-by-quote", later_head(Y, X2, "quote"), ("overturned", ["already-counted"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y, X2], ("overturned", ["already-counted"]))],
     dict([use(X, Y, "quote"), use(X2, Y, "quote", later=refused("already-counted"))]), {},
     {X: ("1", "1", "0"), X2: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V6-other-session", "the log counted another session's use of y, and the person pasted y in this batch: "
     "neither is this session's use, so x's first use counts; the person's paste is adaptation plain code counts once "
     "per record per day, and it and y witness each other",
     ev_batch([turn(W1, 9, path="paste", session=S3), turn(X, 10)], [Y_TURN], [quote(X, Y)], copies=[[Y, W1]],
              counted=[counted_by(Y, S2)]),
     [],
     dict([use(X, Y, "quote")]), {(Y, W1): ADMITTED, (W1, Y): ADMITTED},
     {X: ("1", "1", "0"), Y: ("1", "2", "1"), W1: ("0", "1", "0")}),
    ("V6-own-session", "a later reply of y's own session, the first of it to quote y: y's own items from its "
     "session are no use, so the use counts",
     one_use(used=turn(Y, 5)),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V6-after-paste", "a paste of this session quotes y, then a captured reply of the session quotes it: the "
     "paste counts for nothing, so the captured reply's use is the session's first",
     ev_batch([turn(X, 10, path="paste"), turn(X2, 11)], [Y_TURN], [quote(X, Y), quote(X2, Y)]),
     [],
     dict([use(X, Y, "quote", refused("not-captured"), refused("not-captured")), use(X2, Y, "quote")]), {},
     None),
    ("V6-family", "a fork's reply quotes y, its family the session whose use of y the log counted: nothing more "
     "to y (reading 90)",
     one_use(reply=turn(X, 10, session=S2, family=S1), counted=[counted_by(Y, S1)]),
     [why_refused("used-by-quote", later_head(Y, X, "quote"), ("overturned", ["already-counted"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y, X], ("overturned", ["already-counted"]))],
     dict([use(X, Y, "quote", later=refused("already-counted"))]), {},
     {X: ("1", "1", "0")}),
    ("V6-family-same-batch", "a reply of s1 and a later one of its fork quote y in one batch: the family counts "
     "once, from the earlier (reading 90)",
     ev_batch([turn(X, 10), turn(X2, 11, session=S2, family=S1)], [Y_TURN], [quote(X, Y), quote(X2, Y)]),
     [why_refused("used-by-quote", later_head(Y, X2, "quote"), ("overturned", ["already-counted"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y, X2], ("overturned", ["already-counted"]))],
     dict([use(X, Y, "quote"), use(X2, Y, "quote", later=refused("already-counted"))]), {},
     {X: ("1", "1", "0"), X2: ("1", "1", "0"), Y: ("1", "1", "1")}),
    ("V6-family-other", "the log counted s1's use of y, and a reply of s2, whose family is s3, quotes y: "
     "another family's use counts (reading 90)",
     one_use(reply=turn(X, 10, session=S2, family=S3), counted=[counted_by(Y, S1)]),
     [],
     dict([use(X, Y, "quote")]), {},
     None),
    ("V7", "a reply cr and two copies of it, w1 by its own capture path and w2 by another: a repeat by the "
     "reply's own path is no witness, and a copy by another path is one",
     ev_batch([turn(W1, 11), turn(W2, 12, path="display-hook")], [turn(CR, 10)], copies=[[CR, W1, W2]]),
     [why_refused("copy-witnesses", ["witness", CR, W1], ("overturned", ["same-path"]))],
     {}, {(CR, W1): refused("same-path"), (W1, CR): refused("same-path"), (CR, W2): ADMITTED, (W2, CR): ADMITTED,
          (W1, W2): ADMITTED, (W2, W1): refused("repeat-path")},
     {CR: ("0", "1", "0"), W1: ("0", "1", "0"), W2: ("0", "1", "0")}),
    ("V7-second-paste", "a hook-captured reply pasted twice in one batch: the first paste is a witness, the second "
     "a repeat by its path; the capture witnesses each paste, and the pastes are no witness of each other",
     ev_batch([turn(W1, 11, path="paste"), turn(W2, 12, path="paste")], [turn(CR, 10)], copies=[[CR, W1, W2]]),
     [why_refused("copy-witnesses", ["witness", CR, W2], ("overturned", ["repeat-path"])),
      why_refused("copy-witnesses", ["witness", W1, W2], ("overturned", ["same-path"])),
      why_refused("copy-witnesses", ["witness", W2, W1], ("overturned", ["same-path"]))],
     {}, {(CR, W1): ADMITTED, (W1, CR): ADMITTED, (CR, W2): refused("repeat-path"), (W2, CR): ADMITTED,
          (W1, W2): refused("same-path"), (W2, W1): refused("same-path")},
     {CR: ("0", "1", "0"), W1: ("0", "1", "0"), W2: ("0", "1", "0")}),
    ("V7-later-paste", "the same second paste in a later batch, the first already in the log: no witness to the "
     "reply, and the log's copies are not decided again",
     ev_batch([turn(W2, 12, path="paste")], [turn(CR, 10), turn(W1, 11, path="paste")], copies=[[CR, W1, W2]]),
     [why_refused("copy-witnesses", ["witness", CR, W2], ("overturned", ["repeat-path"]))],
     {}, {(CR, W2): refused("repeat-path"), (W2, CR): ADMITTED, (W1, W2): refused("same-path"),
          (W2, W1): refused("same-path")},
     {W2: ("0", "1", "0")}),
    ("V7-beside-uses", "one batch holds uses and copies: each refusal refuses only its own use or copy, and the "
     "uses every refusal applies to, of a tainted paste and a tainted note, give neither record anything",
     ev_batch([turn(X, 20), turn(X2, 21, session=S2), turn(X4, 22, path="paste", session=S4),
               written(X5, 23, session=S4), turn(CR, 14), turn(W1, 15, path="paste"), turn(W2, 16),
               turn(W3, 17, path="paste")],
              [Y_TURN, turn(Y2, 6, session=S3), turn(Y3, 7, path="paste", session=S3)],
              [quote(X, Y), cite(X2, Y2), quote(X4, Y3), quote(X5, Y3)],
              copies=[[CR, W1, W2, W3]], counted=[counted_by(Y3, S4)], taints=[taint(S4, 19, "web-search")]),
     [why_refused("quote-adds-constraint", ["quote_constraint", Y3, X4],
                  ("overturned", ["already-counted", "not-captured", "tainted", "unmatched-paste"])),
      why_refused("quote-adds-constraint", ["quote_constraint", Y3, X5],
                  ("overturned", ["already-counted", "model-written", "tainted", "unmatched-paste"])),
      why_refused("copy-witnesses", ["witness", CR, W2], ("overturned", ["same-path"])),
      why_refused("copy-witnesses", ["witness", CR, W3], ("overturned", ["repeat-path"]))],
     dict([use(X, Y, "quote"), use(X2, Y2, "id"),
           use(X4, Y3, "quote", refused("not-captured", "tainted"),
               refused("already-counted", "not-captured", "tainted"),
               refused("already-counted", "not-captured", "tainted", "unmatched-paste")),
           use(X5, Y3, "quote", refused("tainted"), refused("already-counted", "model-written", "tainted"),
               refused("already-counted", "model-written", "tainted", "unmatched-paste"))]),
     {(CR, W1): ADMITTED, (W1, CR): ADMITTED, (CR, W2): refused("same-path"), (W2, CR): refused("same-path"),
      (CR, W3): refused("repeat-path"), (W3, CR): ADMITTED, (W1, W2): refused("repeat-path"), (W2, W1): ADMITTED,
      (W1, W3): refused("same-path"), (W3, W1): refused("same-path"), (W2, W3): refused("repeat-path"),
      (W3, W2): refused("repeat-path")},
     {X: ("1", "1", "0"), X2: ("1", "0", "0"), Y: ("1", "1", "1"), Y2: ("1", "0", "0"), CR: ("0", "1", "0"),
      W1: ("0", "1", "0"), W2: ("0", "1", "0"), W3: ("0", "1", "0")}),
    ("V8", "a quote of an unmatched paste: no constraint item to it; the link and adaptation stay",
     one_use(used=turn(Y3, 5, path="paste", session=S3)),
     [why_refused("quote-adds-constraint", ["quote_constraint", Y3, X], ("overturned", ["unmatched-paste"]))],
     dict([use(X, Y3, "quote", constraint=refused("unmatched-paste"))]), {},
     {X: ("1", "1", "0"), Y3: ("1", "0", "1")}),
    ("V8-id", "a citation by id of an unmatched paste: the link stays on both sides, as for a quote",
     one_use("id", used=turn(Y3, 5, path="paste", session=S3)),
     [],
     dict([use(X, Y3, "id")]), {},
     {X: ("1", "0", "0"), Y3: ("1", "0", "0")}),
    ("V8-import", "a quote of an unmatched import: an import is the person's copy as a paste is",
     one_use(used=turn(Y3, 5, path="import", session=S3)),
     [],
     dict([use(X, Y3, "quote", constraint=refused("unmatched-paste"))]), {},
     None),
    ("V8-matched", "a quote of a paste whose bytes equal a capture by another path in the log: matched, so the "
     "quote adds constraint; a group of the log's records alone is not decided again",
     ev_batch([turn(X, 10)], [turn(CR, 4, session=S2), turn(Y3, 5, path="paste", session=S3)], [quote(X, Y3)],
              copies=[[CR, Y3]]),
     [],
     dict([use(X, Y3, "quote")]), {},
     {X: ("1", "1", "0"), Y3: ("1", "1", "1")}),
    ("V8-matched-in-batch", "the paste and the reply quoting it in one batch, the paste's capture in the log: "
     "matched in the same batch, and the paste and the capture witness each other",
     ev_batch([turn(Y3, 9, path="paste", session=S3), turn(X, 10)], [turn(CR, 4, session=S2)], [quote(X, Y3)],
              copies=[[CR, Y3]]),
     [],
     dict([use(X, Y3, "quote")]), {(CR, Y3): ADMITTED, (Y3, CR): ADMITTED},
     {X: ("1", "1", "0"), Y3: ("1", "2", "1"), CR: ("0", "1", "0")}),
    ("V8-pasted-twice", "a quote of a paste whose only copy is a second paste: still unmatched",
     ev_batch([turn(X, 10)], [turn(Y3, 5, path="paste", session=S3), turn(W1, 6, path="paste", session=S3)],
              [quote(X, Y3)], copies=[[Y3, W1]]),
     [],
     dict([use(X, Y3, "quote", constraint=refused("unmatched-paste"))]), {},
     None),
    ("V8-paste-and-import", "a quote of a paste whose only copy is the person's import of it: neither is the app's "
     "capture, so still unmatched",
     ev_batch([turn(X, 10)], [turn(Y3, 5, path="paste", session=S3), turn(W1, 6, path="import", session=S3)],
              [quote(X, Y3)], copies=[[Y3, W1]]),
     [],
     dict([use(X, Y3, "quote", constraint=refused("unmatched-paste"))]), {},
     None),
    ("V9", "a record returned only in inferred[] and quoted: admitted as any quote is. The batch names no list a "
     "record was returned in (V11-bad-input-list), so plain code writes V1's quote match and verify result, and "
     "the case decides as V1 does",
     one_use(),
     [why_missing("cite-by-id", ["citation", X, Y, "id"], ["id_match", X, Y])],
     dict([use(X, Y, "quote")]), {},
     {X: ("1", "1", "0"), Y: ("1", "1", "1")}),
]


# The evidence builder's refusals (V11): a batch with every list in use,
# changed, and every problem each change gives, in reading order.
def v11():
    return ev_batch([turn(X, 10), turn(W1, 11, path="paste")], [Y_TURN, written(N1, 6)], [quote(X, Y)],
                    copies=[[Y, W1]], counted=[counted_by(Y, S3)], taints=[taint(S3, 7)], cleared=[clear(X, 12)])


def v11_changed(*edits):
    b = v11()
    for edit in edits:
        edit(b)
    return b


def v11_every(b):
    """Several problems in one batch, of every code but repeated-seq."""
    b["note"] = "x"
    b["records"][0]["seq"] = "010"
    b["records"].append(turn(X, 9))
    b["uses"][0]["how"] = "link"
    b["copies"][0].append(N1)
    b["counted"][0]["record"] = Y2
    b["taints"][0]["seq"] = "14"


def crowded_copies(b):
    """Y's group one turn past the most a copy group lists: the log's 127
    more turns equal to it, by each capture path in turn (reading 74)."""
    for i in range(decide.COPY_GROUP - 1):
        t = turn("sha256:" + f"{0xc000 + i:064x}", 100 + i, path=decide.PATHS[i % len(decide.PATHS)], session=S2)
        b["earlier"].append(t)
        b["copies"][0].append(t["id"])
    b["read_seq"] = str(100 + decide.COPY_GROUP)


EVIDENCE_REFUSALS = [
    ("V11-bad-input-member", lambda b: b.update(note="x"), [("bad-input", "/note")]),
    ("V11-bad-input-list", lambda b: b["uses"][0].update(list="inferred"), [("bad-input", "/uses/0/list")]),
    ("V11-bad-input-id", lambda b: b["earlier"][1].update(id="sha256:AB"), [("bad-input", "/earlier/1/id")]),
    ("V11-bad-input-seq", lambda b: b["records"][0].update(seq="010"), [("bad-input", "/records/0/seq")]),
    ("V11-bad-input-seq-out-of-range", out_of_range("records", 0, "seq"),
     [("bad-input", "/read_seq"), ("bad-input", "/records/0/seq")]),
    ("V11-bad-input-kind", lambda b: b["records"][0].update(kind="reply"), [("bad-input", "/records/0/kind")]),
    ("V11-bad-input-verifies", lambda b: b["earlier"][0].update(verifies="true"),
     [("bad-input", "/earlier/0/verifies")]),
    ("V11-bad-input-path", lambda b: b["records"][0].update(path="hook"), [("bad-input", "/records/0/path")]),
    ("V11-bad-input-turn-no-session", lambda b: b["records"][0].pop("session"),
     [("bad-input", "/records/0/session")]),
    ("V11-bad-input-note-path", lambda b: b["earlier"][1].update(path="paste"), [("bad-input", "/earlier/1/path")]),
    ("V11-bad-input-how", lambda b: b["uses"][0].update(how="link"), [("bad-input", "/uses/0/how")]),
    ("V11-bad-input-own-record", lambda b: b["uses"][0].update(record=X), [("bad-input", "/uses/0/record")]),
    ("V11-bad-input-use-twice", lambda b: b["uses"].append(quote(X, Y)), [("bad-input", "/uses/1")]),
    ("V11-bad-input-copy-of-note", lambda b: b["copies"][0].append(N1), [("bad-input", "/copies/0/2")]),
    ("V11-bad-input-copy-twice", lambda b: b["copies"].append([W1, X]), [("bad-input", "/copies/1/0")]),
    ("V11-bad-input-copy-alone", lambda b: b["copies"][0].pop(), [("bad-input", "/copies/0")]),
    ("V11-bad-input-copy-many", crowded_copies, [("bad-input", "/copies/0")]),
    ("V11-bad-input-counted-twice", lambda b: b["counted"].append(counted_by(Y, S3)), [("bad-input", "/counted/1")]),
    ("V11-bad-input-source", lambda b: b["taints"][0].update(source="browser"), [("bad-input", "/taints/0/source")]),
    ("V11-bad-input-session", lambda b: b["taints"][0].update(session="7A" * 16),
     [("bad-input", "/taints/0/session")]),
    ("V11-repeated-id", lambda b: b["earlier"][1].update(id=X), [("repeated-id", "/earlier/1/id")]),
    ("V11-repeated-seq", lambda b: b["taints"][0].update(seq="5"), [("repeated-seq", "/taints/0/seq")]),
    ("V11-after-read", lambda b: b.update(read_seq="10"),
     [("after-read", "/records/1/seq"), ("after-read", "/cleared/0/seq")]),
    ("V11-unknown-record", lambda b: b["uses"][0].update(record=Y2), [("unknown-record", "/uses/0/record")]),
    ("V11-unknown-reply", lambda b: b["uses"][0].update(reply=Y), [("unknown-record", "/uses/0/reply")]),
    ("V11-unknown-copy", lambda b: b["copies"][0].append(Y2), [("unknown-record", "/copies/0/2")]),
    ("V11-unknown-counted", lambda b: b["counted"][0].update(record=Y2), [("unknown-record", "/counted/0/record")]),
    ("V11-bad-input-flag-without-from", lambda b: b["taints"][0].update(source="flag"), [("bad-input", "/taints/0")]),
    ("V11-bad-input-from-not-a-flag", lambda b: b["taints"][0].update({"from": "6"}),
     [("bad-input", "/taints/0/from")]),
    ("V11-bad-input-from-after-the-flag", lambda b: b["taints"][0].update({"source": "flag", "from": "8"}),
     [("bad-input", "/taints/0/from")]),
    ("V11-bad-input-cleared-member", lambda b: b["cleared"][0].update(by="agent"), [("bad-input", "/cleared/0/by")]),
    ("V11-repeated-seq-cleared", lambda b: b["cleared"][0].update(seq="7"), [("repeated-seq", "/cleared/0/seq")]),
    ("V11-unknown-cleared", lambda b: b["cleared"][0].update(record=Y2), [("unknown-record", "/cleared/0/record")]),
    ("V11-every", v11_every, [
        ("bad-input", "/note"),
        ("bad-input", "/records/0/seq"),
        ("repeated-id", "/records/2/id"),
        ("bad-input", "/uses/0/how"),
        ("bad-input", "/copies/0/2"),
        ("unknown-record", "/counted/0/record"),
        ("after-read", "/taints/0/seq"),
    ]),
]

# The codes the evidence builder gives (section 4.1), in ERRORS order.
EVIDENCE_ERRORS = ("bad-input", "repeated-id", "repeated-seq", "after-read", "unknown-record")

SHIPPED_SOURCES = ["web-fetch", "web-search", "outside-tool"]
# V12: the set's hash under each taint_sources list, and the taint events
# capture writes under some. Each list is the shipped one, reordered, or
# with one kind added or dropped.
V12_HASHES = [
    ("V12-shipped", SHIPPED_SOURCES),
    ("V12-reordered", ["outside-tool", "web-fetch", "web-search"]),
    ("V12-add-shell", SHIPPED_SOURCES + ["shell"]),
    ("V12-add-file-read", SHIPPED_SOURCES + ["file-read"]),
    ("V12-add-file-edit", SHIPPED_SOURCES + ["file-edit"]),
    ("V12-drop-web-fetch", ["web-search", "outside-tool"]),
    ("V12-drop-web-search", ["web-fetch", "outside-tool"]),
    ("V12-drop-outside-tool", ["web-fetch", "web-search"]),
    ("V12-every-kind", list(decide.tool_kinds(EVIDENCE_SET))),
]
V12_EVENTS = [
    ("V12-events-shipped", SHIPPED_SOURCES),
    ("V12-events-add-shell", SHIPPED_SOURCES + ["shell"]),
    ("V12-events-drop-outside-tool", ["web-fetch", "web-search"]),
]


def with_taint_sources(rs, sources):
    """The evidence set with another taint_sources list."""
    params = tuple((n, ("enum", v[1], tuple(sources)) if n == "taint_sources" else v) for n, v in rs.params)
    return replace(rs, params=params)


def check_why_not(name, out, why_not):
    for got, (rule, head, reason_, want) in zip(out.get("why_not", []), why_not):
        require(got["reason"] == reason_, f"{name}: why not {rule}: {got}")
        if reason_ == "refused":
            fates = [(c["fate"], c.get("overturned_by") or c.get("outranked_by") or c.get("blocked_by")
                      or c.get("against") or []) for c in got["candidates"]]
            require(fates == [(f, by) for f, by in want], f"{name}: why not {rule}: {fates}")
        else:
            require(got["missing"] == want, f"{name}: why not {rule}: {got['missing']}")


def check_evidence_case(name, out, why_not, uses, copies, want_items):
    """The contract's claims for one evidence case: each use's and copy's
    outcome, the held atoms they give and nothing else, the items, and the
    why-not answers."""
    d = out["decision"]
    keys = ("citation", "later_citation", "quote_constraint")
    got_uses = {(u["reply"], u["record"], u["how"]): tuple((u[k]["state"], u[k]["by"]) if k in u else None
                                                           for k in keys) for u in d["uses"]}
    require(got_uses == uses, f"{name}: uses {got_uses}")
    got_copies = {(c["reply"], c["copy"]): (c["witness"]["state"], c["witness"]["by"]) for c in d["copies"]}
    require(got_copies == copies, f"{name}: copies {got_copies}")
    want_held, counts = set(), {}

    def add(r, k):
        counts.setdefault(r, [0, 0, 0])[k] += 1

    for (x, y, how), (citation, later_, constraint) in uses.items():
        if citation == ADMITTED:
            want_held.add(("citation", x, y, how))
            add(x, 0)
            if how == "quote":
                add(x, 1)
        if later_ == ADMITTED:
            want_held.add(("later_citation", y, x, how))
            add(y, 0)
            if how == "quote":
                add(y, 2)
        if constraint == ADMITTED:
            want_held.add(("quote_constraint", y, x))
            add(y, 1)
    for (r, w), witness in copies.items():
        if witness == ADMITTED:
            want_held.add(("witness", r, w))
            add(r, 1)
    # Taint: each record its session's taint reaches and the person has not
    # cleared.
    facts = {tuple(a) for a in out["facts"]}
    want_held.update(("tainted", f[1]) for f in facts
                     if f[0] == "session_tainted" and ("taint_cleared", f[1]) not in facts)
    got_held = {tuple(a) for a in out["run"]["held"]}
    require(got_held == want_held, f"{name}: held {sorted(got_held)}")
    require(out["run"]["undecided"] == [], f"{name}: undecided {out['run']['undecided']}")
    got_items = {i["record"]: tuple(str(i["gains"].count(k)) for k in decide.ITEMS) for i in d["items"]}
    for i in d["items"]:
        require(i["gains"] == sorted(i["gains"], key=decide.ITEMS.index), f"{name}: gains order {i}")
    require(got_items == {r: tuple(str(n) for n in c) for r, c in counts.items()}, f"{name}: items {got_items}")
    if want_items is not None:
        require(got_items == want_items, f"{name}: items {got_items}")
    check_why_not(name, out, why_not)


def evidence_lists_of(b):
    """Every list of an evidence batch whose order carries no meaning."""
    out = [("records",), ("earlier",), ("uses",), ("copies",), ("counted",), ("taints",), ("cleared",)]
    return out + [("copies", i) for i in range(len(b["copies"]))]


def build_evidence():
    rs = EVIDENCE_SET
    cs = reason.compile_set(rs)
    require(rs.id == "pneuma-rules-evidence/0", f"the evidence set is {rs.id}")
    require(sorted(decide.tool_kinds(rs) + [decide.RECEIVED, decide.FLAG]) == TAINT_SOURCE_ENUM,
            "the set's tool kinds, received and flag are the taint event's sources")
    require(list(decide.PATHS) == TURN_PATH_ENUM, "the builder's capture paths are the turn's")
    require(decide.taint_sources(rs) == SHIPPED_SOURCES, f"the shipped taint sources are {decide.taint_sources(rs)}")
    cases, built, names = [], [], set()
    for name, _, b, why_not, uses, copies, want_items in EVIDENCE_CASES:
        require(name not in names, f"{name}: named twice")
        names.add(name)
        wn = [(rule, head) for rule, head, _, _ in why_not]
        out = decide.decide_evidence(b, cs, wn)
        check_evidence_case(name, out, why_not, uses, copies, want_items)
        built.append((name, b, wn, out))
        case = {"name": name, "input": {"batch": b}}
        if name == "V3-tool-kinds":
            require(b["taints"] == decide.taint_events(rs, TOOLS), f"{name}: the taints capture writes")
            case["input"] = {"tools": TOOLS, "batch": b}
        if why_not:
            case["input"]["why_not"] = queries(why_not)
        case["expect"] = out
        cases.append(case)
    by_name = {name: out for name, _, _, out in built}
    require(by_name["V9"] == by_name["V1"], "V9 decides as V1 does")
    for name, b, wn, out in built:
        batch_orders(name, b, cs, wn, out, decide.decide_evidence, evidence_lists_of)
    set_orders(rs, built, decide.decide_evidence, "evidence-set")
    parts = decide.removals(rs, [(name, out["facts"]) for name, _, _, out in built])
    idle = [p["part"] for p in parts if not p["changes"]]
    require(not idle, f"removing {idle} changes no case")
    require(len(parts) == 19, f"the evidence set has {len(parts)} parts")
    cases.append({"name": "V10", "input": {"set": "evidence"}, "expect": {"parts": parts}})
    codes = set()
    for name, edit, problems in EVIDENCE_REFUSALS:
        b = v11_changed(edit)
        try:
            decide.evidence_facts(b, rs)
        except decide.BuildError as err:
            require(err.problems == problems, f"{name}: refused with {err.problems}")
            refused_ = err.json()
        else:
            raise Failed(f"{name}: not refused")
        require(name not in names, f"{name}: named twice")
        names.add(name)
        codes.update(code for code, _ in problems)
        cases.append({"name": name, "input": {"batch": b}, "expect": {"refused": refused_}})
    require(codes == set(EVIDENCE_ERRORS), f"the evidence refusals give {sorted(codes)}")
    hashes = {}
    for name, sources in V12_HASHES:
        h = reason.digest(with_taint_sources(rs, sources))
        hashes[name] = h
        cases.append({"name": name, "input": {"set": "evidence", "taint_sources": sources}, "expect": {"hash": h}})
    require(hashes["V12-shipped"] == cs.hash == hashes["V12-reordered"], "the shipped list gives the set's hash")
    others = [h for n, h in hashes.items() if n not in ("V12-shipped", "V12-reordered")]
    require(len(set(others)) == len(others) and cs.hash not in others, "a changed list changes the hash")
    for name, sources in V12_EVENTS:
        events = decide.taint_events(with_taint_sources(rs, sources), TOOLS)
        require([e["source"] for e in events] == [k for k in decide.tool_kinds(rs) if k in sources],
                f"{name}: one event per tool use of a taint source")
        cases.append({"name": name, "input": {"set": "evidence", "taint_sources": sources, "tools": TOOLS},
                      "expect": {"taints": events}})
    return envelope("section 4", cases)


# ---------------------------------------------------------------------------
# The standing set's cases (section 5)

STANDING_SET = decide.load("standing")
# Supersession records, notes that contradict, the records they name, three
# versions of one record, and the contradictions themselves.
SUP, SUP2, SUP3 = rid("5a"), rid("5b"), rid("5c")
NOTE, NOTE2 = rid("6a"), rid("6b")
T, T2, T3 = rid("7a"), rid("7b"), rid("7c")
V1, V2, V3 = rid("9a"), rid("9b"), rid("9c")
K1, K2 = rid("8a"), rid("8b")


def counts(intact, linked, constraint, **adaptation):
    """A record's counts as of the run's seq: intact, linked and constraint, then
    each adaptation member, 0 unless named (next_prompt for next-prompt, and so
    on)."""
    out = {"intact": str(intact), "linked": str(linked), "constraint": str(constraint)}
    for name in decide.ADAPTATION:
        out[name] = str(adaptation.pop(name.replace("-", "_"), 0))
    require(not adaptation, f"no adaptation member {sorted(adaptation)}")
    return out


# A turn counted Established, (3, 2, 2), and one counted Thin, (3, 1, 1).
ESTABLISHED = counts(6, 3, 1, setting=1, next_prompt=1)
THIN = counts(6, 2, 1, setting=1)
# A model-written maker the person's copy and attach lift: its own count for
# standing is (2, 2, 2), Established.
LIFTED = counts(4, 3, 1, copy=1, attach=1)
# A maker whose own count stays Thin, (2, 1, 1), and one whose adaptation comes
# only from the acts and facts standing leaves out: counted Established,
# (2, 2, 2), with constraint-and-adaptation 0 for standing.
THIN_MAKER = counts(4, 1, 1, copy=1)
# A maker whose own count is Durable, (3, 3, 3): Established or better.
DURABLE_MAKER = counts(6, 6, 2, copy=2, attach=2)
UNLIFTED = counts(4, 3, 1, setting=1, next_prompt=1, open=1, quoted_later_citation=1)
# Model-written records no item has reached since their write, so capped:
# counted Established, (2, 2, 2), and counted Thin, (2, 1, 1).
CAPPED_ESTABLISHED = counts(4, 3, 2, setting=1)
CAPPED_THIN = counts(4, 1, 1, setting=1)


def st_turn(r, seq, c=ESTABLISHED, session=S2):
    return {"id": r, "seq": str(seq), "kind": "turn", "session": session, "counts": c}


def st_written(r, seq, kind, c, target=None, session=None, cap=False):
    out = {"id": r, "seq": str(seq), "kind": kind}
    if target is not None:
        out["target"] = target
    if session is not None:
        out["session"] = session
    out["cap"] = cap
    out["counts"] = c
    return out


def st_sup(r, seq, target, c=LIFTED, **kw):
    """A supersession record, which a model writes with record_supersession."""
    return st_written(r, seq, "supersession", c, target, **kw)


def st_note(r, seq, c=LIFTED, **kw):
    return st_written(r, seq, "note", c, **kw)


def contra(c, seq, note, target):
    """A note's citation of target marked contradicts."""
    return {"id": c, "seq": str(seq), "note": note, "target": target}


def st_batch(records, contradictions=(), retractions=(), taints=(), read_seq=None):
    seqs = [int(x["seq"]) for x in list(records) + list(contradictions) + list(retractions) + list(taints)]
    return copy.deepcopy({
        "read_seq": str(read_seq if read_seq is not None else max(seqs) + 1),
        "records": list(records),
        "contradictions": list(contradictions),
        "retractions": list(retractions),
        "taints": list(taints),
    })


STANDS = ("stands", [])
NOT_ESTABLISHED = ("not-established", [])


def st_refused(*by):
    return ("refused", sorted(by))


def with_counts(base, **more):
    """base's counts with more added to the members named."""
    out = dict(base)
    for k, v in more.items():
        k = k.replace("_", "-")
        out[k] = str(int(out[k]) + v)
    return out


# Each case: name, what it shows, its batch, its why-not queries with their
# answers, each supersession's and each contradiction's state by id, the
# records the run demotes or marks Disputed, and each named record's
# (counted, final) grade through pneuma-grade's final grade. Ids: SUP to
# SUP3 supersession records, NOTE and NOTE2 notes, T to T3 the records they
# name, V1 to V3 three versions, K1 and K2 contradictions.
STANDING_CASES = [
    ("W1", "a supersession by an Established maker stands and demotes its target one step",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T)]),
     [],
     {SUP: STANDS}, {}, {T: "demoted"},
     {T: ("established", "disputed")}),
    ("W1-durable-maker", "a supersession by a Durable maker stands too: its maker is Established or better by "
     "count",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, DURABLE_MAKER)]),
     [],
     {SUP: STANDS}, {}, {T: "demoted"},
     {T: ("established", "disputed"), SUP: ("durable", "durable")}),
    ("W2", "a supersession by a Thin maker does not stand",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, THIN_MAKER)]),
     [why_missing("supersession-stands", ["supersession_stands", SUP, T], ["maker_established", SUP]),
      why_missing("demote", ["demoted", T], ["supersession_stands", "?s", T])],
     {SUP: NOT_ESTABLISHED}, {}, {},
     {T: ("established", "established"), SUP: ("thin", "thin")}),
    ("W2-contradiction", "a contradiction by a Thin maker does not stand either, so its Thin target is not "
     "Disputed",
     st_batch([st_turn(T, 5, THIN), st_note(NOTE, 6, THIN_MAKER)], [contra(K1, 7, NOTE, T)]),
     [why_missing("contradiction-stands", ["contradiction_stands", NOTE, T], ["maker_established", NOTE])],
     {}, {K1: NOT_ESTABLISHED}, {},
     {T: ("thin", "thin")}),
    ("W3", "three versions, the newest's supersession retracted: v2 still supersedes v1, and v2 keeps its grade",
     st_batch([st_turn(V1, 5), st_sup(V2, 6, V1), st_sup(V3, 7, V2)], retractions=[retract(9, V3)]),
     [why_refused("supersession-stands", ["supersession_stands", V3, V2], ("overturned", ["retracted"]))],
     {V2: STANDS, V3: st_refused("retracted")}, {}, {V1: "demoted"},
     {V1: ("established", "disputed"), V2: ("established", "established")}),
    ("W3-chain", "three versions, none retracted: v1 and v2 each sit one grade lower, since being superseded "
     "does not cancel v2's own supersession, whose standing reads v2's count before any demotion",
     st_batch([st_turn(V1, 5), st_sup(V2, 6, V1), st_sup(V3, 7, V2)]),
     [],
     {V2: STANDS, V3: STANDS}, {}, {V1: "demoted", V2: "demoted"},
     {V1: ("established", "disputed"), V2: ("established", "disputed"), V3: ("established", "established")}),
    ("W4", "two standing supersessions of one record give one step",
     st_batch([st_turn(T, 5), st_sup(SUP, 7, T), st_sup(SUP2, 8, T)]),
     [],
     {SUP: STANDS, SUP2: STANDS}, {}, {T: "demoted"},
     {T: ("established", "disputed")}),
    ("W4-one-retracted", "two supersessions of one record, one retracted: the other still stands, and the step "
     "stays",
     st_batch([st_turn(T, 5), st_sup(SUP, 7, T), st_sup(SUP2, 8, T)], retractions=[retract(9, SUP2)]),
     [why_refused("supersession-stands", ["supersession_stands", SUP2, T], ("overturned", ["retracted"]))],
     {SUP: STANDS, SUP2: st_refused("retracted")}, {}, {T: "demoted"},
     {T: ("established", "disputed")}),
    ("W5", "a standing contradiction of a Thin record marks it Disputed",
     st_batch([st_turn(T, 5, THIN), st_note(NOTE, 6)], [contra(K1, 7, NOTE, T)]),
     [],
     {}, {K1: STANDS}, {T: "disputed"},
     {T: ("thin", "disputed")}),
    ("W5-superseded", "a Thin record with a standing supersession and a standing contradiction: demoted, not "
     "Disputed",
     st_batch([st_turn(T, 5, THIN), st_note(NOTE, 6), st_sup(SUP2, 8, T)], [contra(K1, 7, NOTE, T)]),
     [why_refused("mark-disputed", ["disputed", T], ("blocked", ["demote"]))],
     {SUP2: STANDS}, {K1: STANDS}, {T: "demoted"},
     {T: ("thin", "collapsed")}),
    ("W5-two-targets", "W5 beside a Thin record nothing contradicts: only the contradicted one is Disputed",
     st_batch([st_turn(T2, 4, THIN), st_turn(T, 5, THIN), st_note(NOTE, 6)], [contra(K1, 7, NOTE, T)]),
     [why_missing("mark-disputed", ["disputed", T2], ["contradiction_stands", "?s", T2])],
     {}, {K1: STANDS}, {T: "disputed"},
     {T: ("thin", "disputed"), T2: ("thin", "thin")}),
    ("W5-other-target", "one recount: a standing supersession of t2 and a standing contradiction of Thin t: t2 "
     "is demoted and t Disputed",
     st_batch([st_turn(T2, 4), st_turn(T, 5, THIN), st_note(NOTE2, 6), st_sup(SUP, 8, T2)],
              [contra(K1, 7, NOTE2, T)]),
     [],
     {SUP: STANDS}, {K1: STANDS}, {T2: "demoted", T: "disputed"},
     {T2: ("established", "disputed"), T: ("thin", "disputed")}),
    ("W5-capped", "a model-written record counted Established and still capped, so Thin after the cap: a "
     "standing contradiction marks it Disputed (question 5's sixth reading, the owner's decision)",
     st_batch([st_note(T, 5, CAPPED_ESTABLISHED, cap=True), st_note(NOTE, 6)], [contra(K1, 7, NOTE, T)]),
     [],
     {}, {K1: STANDS}, {T: "disputed"},
     {T: ("established", "disputed")}),
    ("W5-capped-thin", "a model-written record counted Thin and still capped: a standing contradiction marks it "
     "Disputed, where DSS's cap would win",
     st_batch([st_note(T, 5, CAPPED_THIN, cap=True), st_note(NOTE, 6)], [contra(K1, 7, NOTE, T)]),
     [],
     {}, {K1: STANDS}, {T: "disputed"},
     {T: ("thin", "disputed")}),
    ("W6", "a standing contradiction of an Established record changes no grade",
     st_batch([st_turn(T, 5), st_note(NOTE, 6)], [contra(K1, 7, NOTE, T)]),
     [why_missing("mark-disputed", ["disputed", T], ["thin", T])],
     {}, {K1: STANDS}, {},
     {T: ("established", "established")}),
    ("W6-two-targets", "a standing contradiction of an Established record beside a Thin record nothing "
     "contradicts: no grade changes",
     st_batch([st_turn(T2, 4, THIN), st_turn(T, 5), st_note(NOTE, 6)], [contra(K1, 7, NOTE, T)]),
     [],
     {}, {K1: STANDS}, {},
     {T: ("established", "established"), T2: ("thin", "thin")}),
    ("W7-before", "a model-written supersession counted Established by the project setting, the next prompt, "
     "an opening and a later quoted citation, none of them the person's copy or attach: it does not stand",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, UNLIFTED)]),
     [why_missing("supersession-stands", ["supersession_stands", SUP, T], ["maker_established", SUP])],
     {SUP: NOT_ESTABLISHED}, {}, {},
     {T: ("established", "established"), SUP: ("established", "established")}),
    ("W7-after", "the same once the person's copy and attach lift its maker: it stands",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, with_counts(UNLIFTED, copy=1, attach=1))]),
     [],
     {SUP: STANDS}, {}, {T: "demoted"},
     {T: ("established", "disputed")}),
    ("W7-copy-only", "the same with a copy alone: constraint-and-adaptation 2 for standing, level 1, so it does not stand",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, with_counts(UNLIFTED, copy=1))]),
     [why_missing("supersession-stands", ["supersession_stands", SUP, T], ["maker_established", SUP])],
     {SUP: NOT_ESTABLISHED}, {}, {},
     {T: ("established", "established")}),
    ("W7-copies-two-days", "the same with copies on two days, two copy items: it stands",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, with_counts(UNLIFTED, copy=2))]),
     [],
     {SUP: STANDS}, {}, {T: "demoted"},
     {T: ("established", "disputed")}),
    ("W8", "a tainted maker's supersession never stands: its session fetched a web page before it",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, session=S1)], taints=[taint(S1, 6)]),
     [why_refused("supersession-stands", ["supersession_stands", SUP, T], ("overturned", ["tainted"]))],
     {SUP: st_refused("tainted")}, {}, {},
     {T: ("established", "established")}),
    ("W8-contradiction", "a tainted maker's contradiction, and a contradiction the person retracted, do not "
     "stand either",
     st_batch([st_turn(T, 4, THIN), st_note(NOTE, 6, session=S1), st_note(NOTE2, 7)],
              [contra(K1, 8, NOTE, T), contra(K2, 9, NOTE2, T)], [retract(10, K2)], [taint(S1, 5)]),
     [why_refused("contradiction-stands", ["contradiction_stands", NOTE, T], ("overturned", ["tainted"])),
      why_refused("contradiction-stands", ["contradiction_stands", NOTE2, T], ("overturned", ["retracted"]))],
     {}, {K1: st_refused("tainted"), K2: st_refused("retracted")}, {},
     {T: ("thin", "thin")}),
    ("W8-one-of-two", "a note contradicts two Thin records and the person retracts one contradiction: the other "
     "still stands",
     st_batch([st_turn(T, 4, THIN), st_turn(T2, 5, THIN), st_note(NOTE, 6)],
              [contra(K1, 7, NOTE, T), contra(K2, 8, NOTE, T2)], [retract(9, K1)]),
     [why_refused("contradiction-stands", ["contradiction_stands", NOTE, T], ("overturned", ["retracted"]))],
     {}, {K1: st_refused("retracted"), K2: STANDS}, {T2: "disputed"},
     {T: ("thin", "thin"), T2: ("thin", "disputed")}),
    ("W8-after", "the maker's session fetched a web page after the supersession: the maker is not tainted, so "
     "it stands",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, session=S1)], taints=[taint(S1, 9)]),
     [],
     {SUP: STANDS}, {}, {T: "demoted"},
     {T: ("established", "disputed")}),
    ("W8-received", "the maker's session received a tainted record before the supersession: it does not stand",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, session=S1)], taints=[taint(S1, 6, "received")]),
     [why_refused("supersession-stands", ["supersession_stands", SUP, T], ("overturned", ["tainted"]))],
     {SUP: st_refused("tainted")}, {}, {},
     {T: ("established", "established")}),
    ("W8-retracted", "a tainted maker's supersession that the person also retracts: refused, by both",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, session=S1)], retractions=[retract(9, SUP)],
              taints=[taint(S1, 6)]),
     [why_refused("supersession-stands", ["supersession_stands", SUP, T], ("overturned", ["retracted", "tainted"]))],
     {SUP: st_refused("retracted", "tainted")}, {}, {},
     {T: ("established", "established")}),
    ("W8-other-session", "another session fetched a web page before the supersession: the maker is not "
     "tainted, so it stands",
     st_batch([st_turn(T, 5), st_sup(SUP, 8, T, session=S1)], taints=[taint(S3, 6)]),
     [],
     {SUP: STANDS}, {}, {T: "demoted"},
     {T: ("established", "disputed")}),
]


# The standing builder's refusals (W10): a batch with every list in use,
# changed, and every problem each change gives, in reading order.
def w10():
    return st_batch([st_turn(T, 4, THIN), st_turn(T2, 5), st_sup(SUP, 6, T), st_note(NOTE, 7)],
                    [contra(K1, 8, NOTE, T)], [retract(9, SUP)], [taint(S3, 3)])


def w10_changed(*edits):
    b = w10()
    for edit in edits:
        edit(b)
    return b


def w10_every(b):
    """Several problems in one batch, of every code but repeated-seq."""
    b["note"] = "x"
    b["records"][1]["seq"] = "05"
    b["records"].append(st_note(T, 10))
    b["records"][2]["target"] = T3
    b["contradictions"].append(contra(K2, 1, NOTE, T))
    b["retractions"].append(retract(2, T2))
    b["retractions"].append(retract(0, K1))
    b["taints"][0]["seq"] = "13"


STANDING_REFUSALS = [
    ("W10-bad-input-member", lambda b: b["records"][0].update(note="x"), [("bad-input", "/records/0/note")]),
    ("W10-bad-input-id", lambda b: b["records"][1].update(id="sha256:AB"), [("bad-input", "/records/1/id")]),
    ("W10-bad-input-seq", lambda b: b["records"][1].update(seq="05"), [("bad-input", "/records/1/seq")]),
    ("W10-bad-input-seq-out-of-range", out_of_range("records", 1, "seq"),
     [("bad-input", "/read_seq"), ("bad-input", "/records/1/seq")]),
    ("W10-bad-input-kind", lambda b: b["records"][1].update(kind="reply"), [("bad-input", "/records/1/kind")]),
    ("W10-bad-input-count", lambda b: b["records"][1]["counts"].update(intact="06"),
     [("bad-input", "/records/1/counts/intact")]),
    ("W10-bad-input-count-too-large", lambda b: b["records"][1]["counts"].update(linked="4294967296"),
     [("bad-input", "/records/1/counts/linked")]),
    ("W10-bad-input-count-long", lambda b: b["records"][1]["counts"].update(intact=LONG),
     [("bad-input", "/records/1/counts/intact")]),
    ("W10-bad-input-adaptation-too-large", lambda b: b["records"][1]["counts"].update(setting=str(grades.MAX_COUNT)),
     [("bad-input", "/records/1/counts")]),
    ("W10-bad-input-count-reuse", lambda b: b["records"][1]["counts"].update(reuse="1"),
     [("bad-input", "/records/1/counts/reuse")]),
    ("W10-bad-input-count-missing", lambda b: b["records"][1]["counts"].pop("attach"),
     [("bad-input", "/records/1/counts/attach")]),
    ("W10-bad-input-turn-cap", lambda b: b["records"][1].update(cap=False), [("bad-input", "/records/1/cap")]),
    ("W10-bad-input-turn-no-session", lambda b: b["records"][1].pop("session"),
     [("bad-input", "/records/1/session")]),
    ("W10-bad-input-turn-target", lambda b: b["records"][1].update(target=T), [("bad-input", "/records/1/target")]),
    ("W10-bad-input-no-cap", lambda b: b["records"][3].pop("cap"), [("bad-input", "/records/3/cap")]),
    ("W10-bad-input-cap", lambda b: b["records"][3].update(cap="true"), [("bad-input", "/records/3/cap")]),
    ("W10-bad-input-note-target", lambda b: b["records"][3].update(target=T), [("bad-input", "/records/3/target")]),
    ("W10-bad-input-no-target", lambda b: b["records"][2].pop("target"), [("bad-input", "/records/2/target")]),
    ("W10-bad-input-own-target", lambda b: b["records"][2].update(target=SUP), [("bad-input", "/records/2/target")]),
    ("W10-bad-input-session", lambda b: b["records"][3].update(session="6F" * 16),
     [("bad-input", "/records/3/session")]),
    ("W10-bad-input-contradiction-member", lambda b: b["contradictions"][0].update(why="x"),
     [("bad-input", "/contradictions/0/why")]),
    ("W10-bad-input-contradiction-by-turn", lambda b: b["contradictions"][0].update(note=T2),
     [("bad-input", "/contradictions/0/note")]),
    ("W10-bad-input-contradiction-of-itself", lambda b: b["contradictions"][0].update(target=NOTE),
     [("bad-input", "/contradictions/0/target")]),
    ("W10-bad-input-contradiction-twice", lambda b: b["contradictions"].append(contra(K2, 10, NOTE, T)),
     [("bad-input", "/contradictions/1")]),
    ("W10-bad-input-source", lambda b: b["taints"][0].update(source="browser"), [("bad-input", "/taints/0/source")]),
    ("W10-repeated-id", lambda b: b["contradictions"][0].update(id=T2), [("repeated-id", "/contradictions/0/id")]),
    ("W10-repeated-seq", lambda b: b["taints"][0].update(seq="4"), [("repeated-seq", "/taints/0/seq")]),
    ("W10-after-read", lambda b: b.update(read_seq="8"), [("after-read", "/retractions/0/seq")]),
    ("W10-unknown-record", lambda b: b["records"][2].update(target=T3), [("unknown-record", "/records/2/target")]),
    ("W10-unknown-note", lambda b: b["contradictions"][0].update(note=NOTE2),
     [("unknown-record", "/contradictions/0/note")]),
    ("W10-unknown-target", lambda b: b["contradictions"][0].update(target=T3),
     [("unknown-record", "/contradictions/0/target")]),
    ("W10-unknown-claim", lambda b: b["retractions"][0].update(of=T2), [("unknown-claim", "/retractions/0/of")]),
    ("W10-unknown-claim-missing", lambda b: b["retractions"][0].update(of=SUP2),
     [("unknown-claim", "/retractions/0/of")]),
    ("W10-retraction-before-claim", lambda b: b["retractions"].append(retract(2, K1)),
     [("retraction-before-claim", "/retractions/1/seq")]),
    ("W10-every", w10_every, [
        ("bad-input", "/note"),
        ("bad-input", "/records/1/seq"),
        ("repeated-id", "/records/4/id"),
        ("unknown-record", "/records/2/target"),
        ("bad-input", "/contradictions/1"),
        ("unknown-claim", "/retractions/1/of"),
        ("retraction-before-claim", "/retractions/2/seq"),
        ("after-read", "/taints/0/seq"),
    ]),
]

# The codes the standing builder gives (section 5.1), in ERRORS order.
STANDING_ERRORS = ("bad-input", "repeated-id", "repeated-seq", "after-read", "unknown-record", "unknown-claim",
                   "retraction-before-claim")


def check_standing_case(name, out, why_not, sups, contras, marks, finals, b):
    """The contract's claims for one standing case: each supersession's and
    contradiction's state, the held atoms they give and nothing else, each
    record's standing, the final grades named, and the why-not answers."""
    d = out["decision"]
    got = {s["supersession"]: (s["state"], s["by"]) for s in d["supersessions"]}
    require(got == {k: (s, list(by)) for k, (s, by) in sups.items()}, f"{name}: supersessions {got}")
    got = {c["contradiction"]: (c["state"], c["by"]) for c in d["contradictions"]}
    require(got == {k: (s, list(by)) for k, (s, by) in contras.items()}, f"{name}: contradictions {got}")
    want_held = set()
    for s in d["supersessions"]:
        if s["state"] == "stands":
            want_held.add(("supersession_stands", s["supersession"], s["target"]))
    for c in d["contradictions"]:
        if c["state"] == "stands":
            want_held.add(("contradiction_stands", c["note"], c["target"]))
    want_held.update((mark, r) for r, mark in marks.items())
    got_held = {tuple(a) for a in out["run"]["held"]}
    require(got_held == want_held, f"{name}: held {sorted(got_held)}")
    require(out["run"]["undecided"] == [], f"{name}: undecided {out['run']['undecided']}")
    records = {rec["id"]: rec for rec in b["records"]}
    standing = decide.standing_records(b)
    require([x["record"] for x in d["records"]] == sorted(records), f"{name}: the records decided")
    for x in d["records"]:
        r = x["record"]
        require((x["demoted"], x["disputed"]) == (marks.get(r) == "demoted", marks.get(r) == "disputed"),
                f"{name}: {r}'s standing {x}")
        require(x["cap"] == records[r].get("cap", False), f"{name}: {r}'s cap")
        counted, _ = decide.graded(standing[r])
        final = grades.final_grade(counted, {k: x[k] for k in ("cap", "demoted", "disputed")})
        if r in finals:
            require((counted, final["grade"]) == finals[r], f"{name}: {r} graded {counted}, {final['grade']}")
    check_why_not(name, out, why_not)


def standing_lists_of(b):
    """Every list of a standing batch whose order carries no meaning."""
    return [("records",), ("contradictions",), ("retractions",), ("taints",)]


def reading_grades(b, cs):
    """Each record's final grade under each of decide.READINGS, for those
    whose grade a stricter reading changes: {record: [grade, ...]}."""
    out = {}
    records = decide.standing_records(b)
    for rid, rec in records.items():
        row = []
        for reading in decide.READINGS:
            d = decide.decide_standing(b, cs, reading=reading)["decision"]
            x = next(x for x in d["records"] if x["record"] == rid)
            counted, _ = decide.graded(rec)
            row.append(grades.final_grade(counted, {k: x[k] for k in ("cap", "demoted", "disputed")})["grade"])
        if len(set(row)) > 1:
            out[rid] = row
    return out


def build_standing():
    rs = STANDING_SET
    cs = reason.compile_set(rs)
    require(rs.id == "pneuma-rules-standing/0", f"the standing set is {rs.id}")
    require(decide.READINGS == grades_gen.READINGS, "the readings are grades.md 4.4's")
    for counted in grades.COUNTED:
        for cap in (False, True):
            capped = grades.final_grade(counted, {"cap": cap, "demoted": False, "disputed": False})["capped"]
            for reading in decide.READINGS:
                require(decide.thin_fact(counted, capped, cap, reading)
                        == grades_gen.thin_fact(counted, capped, cap, reading),
                        f"thin({counted}, cap {cap}) under {reading}: the builder's switch is the grades one")
    cases, built, names = [], [], set()
    for name, _, b, why_not, sups, contras, marks, finals in STANDING_CASES:
        require(name not in names, f"{name}: named twice")
        names.add(name)
        wn = [(rule, head) for rule, head, _, _ in why_not]
        out = decide.decide_standing(b, cs, wn)
        check_standing_case(name, out, why_not, sups, contras, marks, finals, b)
        built.append((name, b, wn, out))
        case = {"name": name, "input": {"batch": b}}
        if why_not:
            case["input"]["why_not"] = queries(why_not)
        case["expect"] = out
        cases.append(case)
    for name, b, wn, out in built:
        batch_orders(name, b, cs, wn, out, decide.decide_standing, standing_lists_of)
    set_orders(rs, built, decide.decide_standing, "standing-set")
    parts = decide.removals(rs, [(name, out["facts"]) for name, _, _, out in built])
    idle = [p["part"] for p in parts if not p["changes"]]
    require(not idle, f"removing {idle} changes no case")
    require(len(parts) == 7, f"the standing set has {len(parts)} parts")
    cases.append({"name": "W9", "input": {"set": "standing"}, "expect": {"parts": parts}})
    codes = set()
    for name, edit, problems in STANDING_REFUSALS:
        b = w10_changed(edit)
        try:
            decide.standing_facts(b)
        except decide.BuildError as err:
            require(err.problems == problems, f"{name}: refused with {err.problems}")
            refused_ = err.json()
        else:
            raise Failed(f"{name}: not refused")
        require(name not in names, f"{name}: named twice")
        names.add(name)
        codes.update(code for code, _ in problems)
        cases.append({"name": name, "input": {"batch": b}, "expect": {"refused": refused_}})
    require(codes == set(STANDING_ERRORS), f"the standing refusals give {sorted(codes)}")
    return envelope("section 5", cases)


# ---------------------------------------------------------------------------
# The recall set's cases (section 6)

RECALL_SET = decide.load("recall")
# Design 7's order, step 8, as question 15's default keeps it: the set's
# outranking pairs give it, and the generator checks the runs against it.
ABSTAIN_ORDER = ("out-of-scope", "unknown-place", "unknown-terms", "none-verified", "no-match")
SKIPS = ("collapsed", "rolled-off", "expired", "faded", "unmatched-paste", "erased", "withdrawn")
# Records of one query: rc1 and rc2 as most cases use them, and rc3 to rc9,
# one skipped for each reason.
RC = [rid(b) for b in ("31", "32", "33", "34", "35", "36", "37", "38", "39")]
RC1, RC2 = RC[0], RC[1]
# The run's period: each record is written this many periods before it.
NOW = 5197


def rc(r, seq, grade="established", age=0, ticks=0, kind="turn", path="hook-stop", matched=False, erased=False,
       withdrawn=False, in_scope=True, matches=True, verifies=True):
    """A searched record: by default an Established turn captured by a hook
    in this period, in scope, matching the query and verifying."""
    out = {"id": r, "seq": str(seq), "kind": kind}
    if kind == "turn":
        out["path"] = path
        if path in decide.COPY_PATHS:
            out["matched"] = matched
    out.update({"written": str(NOW - age), "grade": grade, "ticks": str(ticks), "erased": erased,
                "withdrawn": withdrawn, "in_scope": in_scope, "matches": matches, "verifies": verifies})
    return out


# What makes a record skipped for each reason, under the decay set's
# windows: Thin rolls off at age 1, Disputed expires at age 2, Established
# fades at 3 ticks (design 5).
STATE_OF = {
    "collapsed": {"grade": "collapsed"},
    "rolled-off": {"grade": "thin", "age": 1},
    "expired": {"grade": "disputed", "age": 2},
    "faded": {"ticks": 3},
    "unmatched-paste": {"path": "paste"},
    "erased": {"erased": True},
    "withdrawn": {"withdrawn": True},
}


def skipped_rc(r, seq, state, **kw):
    return rc(r, seq, **dict(STATE_OF[state], **kw))


def rc_query(place=None, includes=None, out_of_scope=False, unknown_terms=False):
    out = {"out_of_scope": out_of_scope, "unknown_terms": unknown_terms}
    if place is not None:
        out["place"] = place
    if includes is not None:
        out["includes"] = includes
    return out


def rc_batch(records=(), query=None, open_=(), read_seq=None):
    seqs = [int(r["seq"]) for r in records]
    return {"read_seq": str(read_seq if read_seq is not None else max(seqs, default=0) + 1), "now": str(NOW),
            "open": list(open_), "query": query or rc_query(), "records": list(records)}


# The query-level reasons as a query gives them: a scope the caller cannot
# read; a place that is no open category (b7, a pair, closed in the first
# slice); a term the index does not know.
OUT_OF_SCOPE = {"out_of_scope": True}
UNKNOWN_PLACE = {"place": "b7"}
UNKNOWN_TERMS = {"unknown_terms": True}
# Every skipped record of the every-skip cases: rc3 to rc9, one per reason.
EVERY_SKIP = [skipped_rc(r, 3 + i, s) for i, (r, s) in enumerate(zip(RC[2:], SKIPS))]
EVERY_SKIP_RESULTS = {r: ("skipped", [s]) for r, s in zip(RC[2:], SKIPS)}
HIT = ("hit", [])
ELIGIBLE = ("eligible", [])
NOT_IN_SCOPE = ("out-of-scope", [])


def skipped(*by):
    return ("skipped", list(by))


def overturned(*by):
    return [("overturned", list(by))]


def query_of(*parts):
    q = {}
    for p in parts:
        q.update(p)
    return rc_query(**q)


def eligible_head(r):
    return ["eligible", r]


def abstain_head(reason_):
    return ["abstain", reason_]


def one_skip(state):
    """L1 to L6 and L12: rc1 skipped for one reason beside rc2, a hit."""
    return (rc_batch([skipped_rc(RC1, 1, state), rc(RC2, 2)]),
            [("eligible", eligible_head(RC1), "refused", overturned(state))],
            {RC1: skipped(state), RC2: HIT}, None, [])


def alone(*query_parts, records=(), results=None, why_not=()):
    return rc_batch(records, query_of(*query_parts)), list(why_not), results or {}


def pair_case(first, second):
    """L8: two of the first four reasons, the earlier holding; a query with
    an eligible match that fails to verify gives none-verified."""
    reasons = {"out-of-scope": OUT_OF_SCOPE, "unknown-place": UNKNOWN_PLACE, "unknown-terms": UNKNOWN_TERMS}
    parts = [reasons[x] for x in (first, second) if x in reasons]
    records = [rc(RC1, 1, verifies=False)] if second == "none-verified" else []
    results = {RC1: ELIGIBLE} if records else {}
    b = rc_batch(records, query_of(*parts))
    wn = [(f"abstain-{second}", abstain_head(second), "refused", [("outranked", [f"abstain-{first}"])])]
    return b, wn, results, first, [first, second, "no-match"]


# Each case: name, what it shows, its batch, its why-not queries with their
# answers, each record's result with the skip reasons that decided it, the
# abstain reason and every reason that applied. Ids: rc1 and rc2 records of
# the query, rc3 to rc9 one skipped for each reason.
RECALL_CASES = [
    ("L1", "a collapsed record is skipped with its reason; another record is a hit", *one_skip("collapsed")),
    ("L2", "a rolled-off record is skipped with its reason", *one_skip("rolled-off")),
    ("L2-age-0", "a Thin record in the period of its write is in recall",
     rc_batch([rc(RC1, 1, grade="thin")]), [], {RC1: HIT}, None, []),
    ("L3", "an expired record is skipped with its reason", *one_skip("expired")),
    ("L3-age-1", "a Disputed record one period after its write is in recall",
     rc_batch([rc(RC1, 1, grade="disputed", age=1)]), [], {RC1: HIT}, None, []),
    ("L4", "a faded record is skipped with its reason", *one_skip("faded")),
    ("L4-two-ticks", "an Established record two fade ticks on is in recall",
     rc_batch([rc(RC1, 1, ticks=2)]), [], {RC1: HIT}, None, []),
    ("L4-durable", "a Durable record never fades or rolls off",
     rc_batch([rc(RC1, 1, grade="durable", age=1000, ticks=5)]), [], {RC1: HIT}, None, []),
    ("L5", "an unmatched paste is skipped with its reason", *one_skip("unmatched-paste")),
    ("L5-import", "an unmatched import is skipped as an unmatched paste",
     rc_batch([rc(RC1, 1, path="import"), rc(RC2, 2)]),
     [("eligible", eligible_head(RC1), "refused", overturned("unmatched-paste"))],
     {RC1: skipped("unmatched-paste"), RC2: HIT}, None, []),
    ("L5-matched", "a paste the log has matched to a capture is in recall",
     rc_batch([rc(RC1, 1, path="paste", matched=True)]), [], {RC1: HIT}, None, []),
    ("L5-rolled-off", "an unmatched paste that has also rolled off is skipped for both reasons",
     rc_batch([rc(RC1, 1, path="paste", grade="thin", age=1), rc(RC2, 2)]),
     [("eligible", eligible_head(RC1), "refused", overturned("rolled-off", "unmatched-paste"))],
     {RC1: skipped("rolled-off", "unmatched-paste"), RC2: HIT}, None, []),
    ("L6", "an erased record is skipped with its reason", *one_skip("erased")),
    ("L12", "a record the person withdrew is skipped with its reason", *one_skip("withdrawn")),
    ("L12-erased", "a withdrawn record that is also erased is skipped for both reasons",
     rc_batch([rc(RC1, 1, erased=True, withdrawn=True), rc(RC2, 2)]),
     [("eligible", eligible_head(RC1), "refused", overturned("erased", "withdrawn"))],
     {RC1: skipped("erased", "withdrawn"), RC2: HIT}, None, []),
    ("L7-hit", "an eligible record that matches and verifies is a hit, and the query does not abstain",
     rc_batch([rc(RC1, 1)]),
     [("abstain-none-verified", abstain_head("none-verified"), "refused", overturned("has-hit")),
      ("abstain-no-match", abstain_head("no-match"), "refused", overturned("has-hit"))],
     {RC1: HIT}, None, []),
    ("L7-hit-unknown-terms", "a query with an unknown term still hits on its known terms, and does not abstain",
     *alone(UNKNOWN_TERMS, records=[rc(RC1, 1)], results={RC1: HIT},
            why_not=[("abstain-unknown-terms", abstain_head("unknown-terms"), "refused", overturned("has-hit"))]),
     None, []),
    ("L7-hit-every-reason", "every query-level reason applies and a hit survives: no abstain reason holds",
     *alone(OUT_OF_SCOPE, UNKNOWN_PLACE, UNKNOWN_TERMS, records=[rc(RC1, 1)], results={RC1: HIT},
            why_not=[("abstain-out-of-scope", abstain_head("out-of-scope"), "refused", overturned("has-hit")),
                     ("abstain-unknown-place", abstain_head("unknown-place"), "refused", overturned("has-hit"))]),
     None, []),
    ("L7-out-of-scope", "the query names a scope the caller cannot read",
     *alone(OUT_OF_SCOPE), "out-of-scope", ["out-of-scope", "no-match"]),
    ("L7-record-out-of-scope", "a record outside the caller's read scope is never a hit, and the query is not "
     "out of scope",
     *alone(records=[rc(RC1, 1, in_scope=False)], results={RC1: NOT_IN_SCOPE},
            why_not=[("eligible", eligible_head(RC1), "missing", [["in_scope", RC1]])]),
     "no-match", ["no-match"]),
    ("L7-unknown-place", "the query names a place that is no open category: a pair, closed",
     *alone(UNKNOWN_PLACE), "unknown-place", ["unknown-place", "no-match"]),
    ("L7-unknown-place-core", "the query names the core",
     *alone({"place": "b0"}), "unknown-place", ["unknown-place", "no-match"]),
    ("L7-unknown-place-no-category", "the query names a place that is no category",
     *alone({"place": "b27"}), "unknown-place", ["unknown-place", "no-match"]),
    ("L7-unknown-place-includes", "the query's includes names no mode",
     *alone({"includes": "b7"}), "unknown-place", ["unknown-place", "no-match"]),
    ("L7-unknown-place-includes-kind", "the query's includes names a kind path of a mode's block, which is no "
     "mode either",
     *alone({"includes": "b1-s3"}), "unknown-place", ["unknown-place", "no-match"]),
    ("L7-place-open", "a place of an open pair and a mode in includes are known, and the query hits",
     rc_batch([rc(RC1, 1)], rc_query(place="b7", includes="b2"), open_=["b7"]), [], {RC1: HIT}, None, []),
    ("L7-unknown-terms", "the query holds a term the index does not know",
     *alone(UNKNOWN_TERMS), "unknown-terms", ["unknown-terms", "no-match"]),
    ("L7-none-verified", "an eligible record matches and fails to verify",
     *alone(records=[rc(RC1, 1, verifies=False)], results={RC1: ELIGIBLE},
            why_not=[("hit", ["hit", RC1], "missing", [["verified", RC1]]),
                     ("abstain-no-match", abstain_head("no-match"), "refused",
                      [("outranked", ["abstain-none-verified"])])]),
     "none-verified", ["none-verified", "no-match"]),
    ("L7-no-match", "an eligible record that does not match",
     *alone(records=[rc(RC1, 1, matches=False, verifies=False)], results={RC1: ELIGIBLE}),
     "no-match", ["no-match"]),
    ("L7-no-match-verified", "an eligible record that verifies but does not match is no hit",
     *alone(records=[rc(RC1, 1, matches=False)], results={RC1: ELIGIBLE},
            why_not=[("hit", ["hit", RC1], "missing", [["matches", RC1]])]),
     "no-match", ["no-match"]),
    ("L7-all-skipped", "the only matching record is skipped: no eligible record matched",
     *alone(records=[skipped_rc(RC1, 1, "faded")], results={RC1: skipped("faded")}), "no-match", ["no-match"]),
    ("L7-hit-beside-unverified", "one eligible match fails to verify and another is a hit: a hit survives, so "
     "the query does not abstain",
     *alone(records=[rc(RC1, 1, verifies=False), rc(RC2, 2)], results={RC1: ELIGIBLE, RC2: HIT},
            why_not=[("hit", ["hit", RC1], "missing", [["verified", RC1]]),
                     ("abstain-none-verified", abstain_head("none-verified"), "refused",
                      overturned("has-hit") * 2)]),
     None, []),
    ("L7-skipped-beside-eligible", "the only matching record is skipped, and an eligible record does not match: "
     "no eligible record matched",
     *alone(records=[skipped_rc(RC1, 1, "faded"), rc(RC2, 2, matches=False)],
            results={RC1: skipped("faded"), RC2: ELIGIBLE},
            why_not=[("eligible", eligible_head(RC1), "refused", overturned("faded"))]),
     "no-match", ["no-match"]),
] + [
    (f"L7-all-skipped-{s}", f"the only matching record is skipped as {s}: no eligible record matched",
     *alone(records=[skipped_rc(RC1, 1, s)], results={RC1: skipped(s)}), "no-match", ["no-match"])
    for s in SKIPS if s != "faded"
] + [
    (f"L7-{x}-every-skip", "the query's reason beside seven matching records, one skipped for each reason: the "
     "skips refuse no abstain reason",
     *alone(part, records=EVERY_SKIP, results=EVERY_SKIP_RESULTS), x, [x, "no-match"])
    for x, part in (("out-of-scope", OUT_OF_SCOPE), ("unknown-place", UNKNOWN_PLACE),
                    ("unknown-terms", UNKNOWN_TERMS))
] + [
    ("L7-none-verified-every-skip", "an eligible match that fails to verify beside seven matching records, one "
     "skipped for each reason: none verified",
     *alone(records=[rc(RC1, 1, verifies=False)] + EVERY_SKIP,
            results=dict({RC1: ELIGIBLE}, **EVERY_SKIP_RESULTS)),
     "none-verified", ["none-verified", "no-match"]),
] + [
    (f"L8-{a}-{b}", f"both apply: the earlier, {a}", *pair_case(a, b))
    for a, b in itertools.combinations(ABSTAIN_ORDER[:4], 2)
] + [
    ("L8-every-reason", "out-of-scope, unknown-place, unknown-terms and no-match all apply: the first, "
     "out-of-scope",
     *alone(OUT_OF_SCOPE, UNKNOWN_PLACE, UNKNOWN_TERMS,
            why_not=[("abstain-no-match", abstain_head("no-match"), "refused",
                      [("outranked", ["abstain-out-of-scope", "abstain-unknown-place", "abstain-unknown-terms"])])]),
     "out-of-scope", ["out-of-scope", "unknown-place", "unknown-terms", "no-match"]),
    ("L8-all-five", "every reason applies, the core named as the place and an eligible match unverified: the "
     "first, out-of-scope, and every reason in the order",
     *alone(OUT_OF_SCOPE, {"place": "b0"}, UNKNOWN_TERMS, records=[rc(RC1, 1, verifies=False)],
            results={RC1: ELIGIBLE},
            why_not=[("abstain-no-match", abstain_head("no-match"), "refused",
                      [("outranked", ["abstain-none-verified", "abstain-out-of-scope", "abstain-unknown-place",
                                      "abstain-unknown-terms"])])]),
     "out-of-scope", list(ABSTAIN_ORDER)),
]


# The recall builder's refusals (L10): a batch with every member in use,
# changed, and every problem each change gives, in reading order.
def l10():
    return rc_batch([rc(RC1, 4), rc(RC2, 5, path="paste", matched=True), rc(RC[2], 6, kind="note")],
                    rc_query(place="b7", includes="b1"), open_=["b7"])


def l10_changed(*edits):
    b = l10()
    for edit in edits:
        edit(b)
    return b


def l10_every(b):
    """Several problems in one batch, of every code."""
    b["note"] = "x"
    b["open"].append("b7")
    b["query"]["place"] = 2
    b["records"][0]["written"] = str(NOW + 1)
    b["records"][1]["seq"] = "4"
    b["records"][2]["grade"] = "good"
    b["records"].append(rc(RC1, 9))


RECALL_REFUSALS = [
    ("L10-bad-input-member", lambda b: b["records"][0].update(note="x"), [("bad-input", "/records/0/note")]),
    ("L10-bad-input-no-now", lambda b: b.pop("now"), [("bad-input", "/now")]),
    ("L10-bad-input-now", lambda b: b.update(now="05"), [("bad-input", "/now")]),
    ("L10-bad-input-now-too-large", lambda b: b.update(now=str(grades.SAFE_INT + 1)), [("bad-input", "/now")]),
    ("L10-bad-input-long-decimals", lambda b: (b.update(now=LONG), b["records"][0].update(written=LONG, ticks=LONG)),
     [("bad-input", "/now"), ("bad-input", "/records/0/written"), ("bad-input", "/records/0/ticks")]),
    ("L10-bad-input-open-mode", lambda b: b["open"].append("b2"), [("bad-input", "/open/1")]),
    ("L10-bad-input-open-repeated", lambda b: b["open"].append("b7"), [("bad-input", "/open/1")]),
    ("L10-bad-input-query-member", lambda b: b["query"].update(near="b2"), [("bad-input", "/query/near")]),
    ("L10-bad-input-query-missing", lambda b: b["query"].pop("out_of_scope"),
     [("bad-input", "/query/out_of_scope")]),
    ("L10-bad-input-query-place", lambda b: b["query"].update(place=2), [("bad-input", "/query/place")]),
    ("L10-bad-input-query-flag", lambda b: b["query"].update(unknown_terms="true"),
     [("bad-input", "/query/unknown_terms")]),
    ("L10-bad-input-id", lambda b: b["records"][1].update(id="sha256:AB"), [("bad-input", "/records/1/id")]),
    ("L10-bad-input-seq", lambda b: b["records"][1].update(seq="05"), [("bad-input", "/records/1/seq")]),
    ("L10-bad-input-seq-out-of-range", out_of_range("records", 1, "seq"),
     [("bad-input", "/read_seq"), ("bad-input", "/records/1/seq")]),
    ("L10-bad-input-kind", lambda b: b["records"][1].update(kind="reply"), [("bad-input", "/records/1/kind")]),
    ("L10-bad-input-path", lambda b: b["records"][0].update(path="browser"), [("bad-input", "/records/0/path")]),
    ("L10-bad-input-paste-no-matched", lambda b: b["records"][1].pop("matched"),
     [("bad-input", "/records/1/matched")]),
    ("L10-bad-input-capture-matched", lambda b: b["records"][0].update(matched=True),
     [("bad-input", "/records/0/matched")]),
    ("L10-bad-input-matched", lambda b: b["records"][1].update(matched="yes"),
     [("bad-input", "/records/1/matched")]),
    ("L10-bad-input-note-path", lambda b: b["records"][2].update(path="hook-stop"),
     [("bad-input", "/records/2/path")]),
    ("L10-bad-input-written", lambda b: b["records"][0].update(written="-1"), [("bad-input", "/records/0/written")]),
    ("L10-bad-input-grade", lambda b: b["records"][0].update(grade="good"), [("bad-input", "/records/0/grade")]),
    ("L10-bad-input-ticks", lambda b: b["records"][0].update(ticks="1.5"), [("bad-input", "/records/0/ticks")]),
    ("L10-bad-input-ticks-too-large", lambda b: b["records"][0].update(ticks=str(grades.SAFE_INT + 1)),
     [("bad-input", "/records/0/ticks")]),
    ("L10-bad-input-flag", lambda b: b["records"][0].update(erased="false"), [("bad-input", "/records/0/erased")]),
    ("L10-bad-input-flag-missing", lambda b: b["records"][2].pop("verifies"),
     [("bad-input", "/records/2/verifies")]),
    ("L10-repeated-id", lambda b: b["records"][1].update(id=RC1), [("repeated-id", "/records/1/id")]),
    ("L10-repeated-seq", lambda b: b["records"][1].update(seq="4"), [("repeated-seq", "/records/1/seq")]),
    ("L10-after-read", lambda b: b.update(read_seq="5"), [("after-read", "/records/2/seq")]),
    ("L10-after-now", lambda b: b["records"][0].update(written=str(NOW + 1)),
     [("after-read", "/records/0/written")]),
    ("L10-every", l10_every, [
        ("bad-input", "/note"),
        ("bad-input", "/open/1"),
        ("bad-input", "/query/place"),
        ("after-read", "/records/0/written"),
        ("repeated-seq", "/records/1/seq"),
        ("bad-input", "/records/2/grade"),
        ("repeated-id", "/records/3/id"),
        ("after-read", "/records/3/seq"),
    ]),
]

# The codes the recall builder gives (section 6.1), in ERRORS order.
RECALL_ERRORS = ("bad-input", "repeated-id", "repeated-seq", "after-read")


def abstain_rules(order):
    return [f"abstain-{x}" for x in order]


def with_abstain_order(rs, order):
    """The recall set with its outranking pairs giving another abstain
    order: each reason over the next."""
    rules = abstain_rules(order)
    return replace(rs, outranks=tuple(zip(rules, rules[1:])))


def swapped(order, i):
    out = list(order)
    out[i], out[i + 1] = out[i + 1], out[i]
    return out


# L11: the abstain order as data. The shipped order, its reverse, and each
# order one swap of neighbours away, written as the set's outranking pairs,
# each over L8-all-five's facts, where every reason applies.
ABSTAIN_ORDERS = [
    ("L11-shipped", list(ABSTAIN_ORDER)),
    ("L11-reversed", list(reversed(ABSTAIN_ORDER))),
] + [(f"L11-{swapped(ABSTAIN_ORDER, i)[i]}-before-{ABSTAIN_ORDER[i]}", swapped(ABSTAIN_ORDER, i))
     for i in range(len(ABSTAIN_ORDER) - 1)]


def check_recall_case(name, out, why_not, results, abstain, reasons):
    """The contract's claims for one recall case: each record's result with
    the reasons that decided it, the abstain reason and every reason that
    applied, the held atoms they give and nothing else, and the why-not
    answers."""
    d = out["decision"]
    got = {x["record"]: (x["result"], x["by"]) for x in d["records"]}
    require(got == {r: (res, list(by)) for r, (res, by) in results.items()}, f"{name}: records {got}")
    require((d["abstain"], d["reasons"]) == (abstain, reasons), f"{name}: abstains {d['abstain']}, {d['reasons']}")
    require(reasons == sorted(reasons, key=ABSTAIN_ORDER.index), f"{name}: reasons out of order")
    require(abstain == (reasons[0] if reasons else None), f"{name}: the abstain reason is not the first")
    require((abstain is None) == any(res == "hit" for res, _ in results.values()),
            f"{name}: abstains only when no hit survives")
    want_held = set()
    for r, (res, _) in results.items():
        if res in ("hit", "eligible"):
            want_held.add(("eligible", r))
        if res == "hit":
            want_held.add(("hit", r))
    if abstain is not None:
        want_held.add(("abstain", abstain))
    got_held = {tuple(a) for a in out["run"]["held"]}
    require(got_held == want_held, f"{name}: held {sorted(got_held)}")
    require(out["run"]["undecided"] == [], f"{name}: undecided {out['run']['undecided']}")
    check_why_not(name, out, why_not)


def flips(b, results):
    """Batches that change a record's match or verify result where the
    decision must not read it: a record skipped or out of scope, and an
    eligible record that does not match."""
    for i, rec in enumerate(b["records"]):
        res = results[rec["id"]][0]
        names = ("matches", "verifies") if res in ("skipped", "out-of-scope") else \
            ("verifies",) if res == "eligible" and not rec["matches"] else ()
        for flag in names:
            again = copy.deepcopy(b)
            again["records"][i][flag] = not rec[flag]
            yield f"{rec['id']} {flag}", again


def recall_lists_of(b):
    """Every list of a recall batch whose order carries no meaning."""
    return [("open",), ("records",)]


def build_recall():
    rs = RECALL_SET
    cs = reason.compile_set(rs)
    require(rs.id == "pneuma-rules-recall/0", f"the recall set is {rs.id}")
    enums = dict(rs.enums)
    require(tuple(enums["state"]) == SKIPS, f"the set's skip reasons are {enums['state']}")
    require(sorted(enums["reason"]) == sorted(ABSTAIN_ORDER), f"the set's abstain reasons are {enums['reason']}")
    require(set(decide.GRADE_STATES.values()) | {"unmatched-paste", "erased", "withdrawn"} == set(SKIPS),
            "the builder writes every skip reason")
    cases, built, names = [], [], set()
    for name, _, b, why_not, results, abstain, reasons in RECALL_CASES:
        require(name not in names, f"{name}: named twice")
        names.add(name)
        wn = [(rule, head) for rule, head, _, _ in why_not]
        out = decide.decide_recall(b, cs, wn)
        check_recall_case(name, out, why_not, results, abstain, reasons)
        for what, again in flips(b, results):
            require(decide.decide_recall(again, cs)["decision"] == out["decision"],
                    f"{name}: {what} changes the decision")
        built.append((name, b, wn, out))
        case = {"name": name, "input": {"batch": b}}
        if why_not:
            case["input"]["why_not"] = queries(why_not)
        case["expect"] = out
        cases.append(case)
    decisions = [out["decision"] for *_, out in built]
    for x in ABSTAIN_ORDER:
        alone_ = [x] if x == "no-match" else [x, "no-match"]
        require(any(d["reasons"] == alone_ for d in decisions), f"no case gives {x} alone")
    for a, b in itertools.combinations(ABSTAIN_ORDER, 2):
        require(any(set(d["reasons"]) - {"no-match"} == {a, b} - {"no-match"} and d["abstain"] == a
                    for d in decisions), f"no case gives {a} and {b} alone")
    for s in SKIPS:
        require(any(r["by"] == [s] for d in decisions for r in d["records"]), f"no case skips for {s} alone")
    for name, b, wn, out in built:
        batch_orders(name, b, cs, wn, out, decide.decide_recall, recall_lists_of)
    set_orders(rs, built, decide.decide_recall, "recall-set")
    parts = decide.removals(rs, [(name, out["facts"]) for name, _, _, out in built])
    idle = [p["part"] for p in parts if not p["changes"]]
    require(not idle, f"removing {idle} changes no case")
    require(len(parts) == 20, f"the recall set has {len(parts)} parts")
    cases.append({"name": "L9", "input": {"set": "recall"}, "expect": {"parts": parts}})
    codes = set()
    for name, edit, problems in RECALL_REFUSALS:
        b = l10_changed(edit)
        try:
            decide.recall_facts(b)
        except decide.BuildError as err:
            require(err.problems == problems, f"{name}: refused with {err.problems}")
            refused_ = err.json()
        else:
            raise Failed(f"{name}: not refused")
        require(name not in names, f"{name}: named twice")
        names.add(name)
        codes.update(code for code, _ in problems)
        cases.append({"name": name, "input": {"batch": b}, "expect": {"refused": refused_}})
    require(codes == set(RECALL_ERRORS), f"the recall refusals give {sorted(codes)}")
    facts = next(out["facts"] for name, _, _, out in built if name == "L8-all-five")
    hashes = {}
    for name, order in ABSTAIN_ORDERS:
        again = reason.compile_set(with_abstain_order(rs, order))
        r = reason.run(again, facts)
        abstain, reasons = decide.abstain_of(r)
        require((abstain, reasons) == (order[0], order), f"{name}: abstains {abstain}, {reasons}")
        hashes[name] = again.hash
        cases.append({"name": name, "input": {"set": "recall", "order": order, "case": "L8-all-five"},
                      "expect": {"hash": again.hash, "abstain": abstain, "reasons": reasons}})
    require(hashes["L11-shipped"] == cs.hash, "the shipped order gives the set's hash")
    others = [h for n, h in hashes.items() if n != "L11-shipped"]
    require(len(set(others)) == len(others) and cs.hash not in others, "another order changes the hash")
    return envelope("section 6", cases)


# ---------------------------------------------------------------------------
# The links set's cases (section 7)

LINKS_SET = decide.load("links")
# Records of one idle-pass batch, a before b before c before d before e by
# the bytes of their ids, as the fixture F1.5 wrote had them, each a turn of
# its own session at its own seq unless a case says otherwise; and f, which
# no batch holds.
LA, LB, LC, LD, LE, LF = (rid(b) for b in ("3a", "3b", "3c", "3d", "3e", "3f"))
LINK_SESSIONS = {LA: S1, LB: S2, LC: S3, LD: S4, LE: S1}
LINK_SEQS = {LA: 10, LB: 11, LC: 12, LD: 13, LE: 14}
# Places: Text, a mode, and synthetic kind paths, which no first-slice
# record has (design 7). KP1, KP2 and KP3 lie in block 12, KP1 and KP2
# sharing the kind b12-s3 and KP3 another; KP4 and KP5 share the kind
# b14-s2.
TEXT_PLACE = "b1"
KP1, KP2, KP3, KP4, KP5 = "b12-s3", "b12-s3-s5", "b12-s4", "b14-s2", "b14-s2-s1"


def nr(r, where=TEXT_PLACE, kind="turn", seq=None):
    """A record of the batch: a turn of its own session, or a record a model
    writes, of no session, at its place in force."""
    out = {"id": r, "seq": str(LINK_SEQS[r] if seq is None else seq), "kind": kind, "place": where}
    if kind == "turn":
        out["session"] = LINK_SESSIONS[r]
    return out


def n_note(r, where=TEXT_PLACE):
    return nr(r, where, kind="note")


def link_event(pair, seq, state="confirmed"):
    """The log's latest link event of a pair."""
    return {"records": list(pair), "seq": str(seq), "state": state}


def move(r, seq):
    return {"record": r, "seq": str(seq)}


def cites(x, y):
    """A verified use: x quotes or cites y by id, and y verifies."""
    return {"reply": x, "record": y}


def attach(seq, *rs):
    """The person's act that attaches every one of the records to one
    prompt."""
    return {"seq": str(seq), "records": list(rs)}


def ln_batch(records, proposed=(), links=(), moves=(), uses=(), joint_uses=(), taints=(), read_seq=None):
    """A batch of its own copies of the records and entries given."""
    seqs = [int(x["seq"]) for x in list(records) + list(links) + list(moves) + list(joint_uses) + list(taints)]
    return copy.deepcopy({"read_seq": str(read_seq if read_seq is not None else max(seqs, default=0) + 1),
                          "records": list(records), "links": list(links), "moves": list(moves),
                          "proposed": [list(p) for p in proposed], "uses": list(uses),
                          "joint_uses": list(joint_uses), "taints": list(taints)})


AB = (LA, LB)
IN_FORCE = link_event(AB, 20)


def by_rules(*rules):
    return ("confirmed", list(rules))


QUOTE, JOINT, KIND = (by_rules(f"confirm-by-{x}") for x in ("quote", "joint-use", "shared-kind"))
RETIRED = ("retired", ["retire-after-move"])
STAYS_PROPOSED = ("proposed", [])


def link_refused(*by):
    return ("refused", list(by))


def confirmed_head(pair):
    return ["confirmed", *pair]


def retired_head(pair):
    return ["retired", *pair]


# Each case: name, what it shows, its batch, its why-not queries with their
# answers, and each pair the run decides with its state and the ids that
# decided it. Ids: a to e records of the batch, a before b before c before
# d before e; every place Text unless a row names a kind path.
LINKS_CASES = [
    ("N1", "confirmed by a verified quote between the pair",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LA, LB)]), [], {AB: QUOTE}),
    ("N1-second", "the higher id quotes the lower: the pair is still written lower id first, and confirmed",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LB, LA)]), [], {AB: QUOTE}),
    ("N2", "confirmed by the person's joint use",
     ln_batch([nr(LA), nr(LB)], [AB], joint_uses=[attach(40, LA, LB)]), [], {AB: JOINT}),
    ("N2-beside-note", "the person's joint use confirms a pair in a batch that also holds a model-written note: "
     "the note refuses nothing of it",
     ln_batch([nr(LA), nr(LB), n_note(LC)], [AB], joint_uses=[attach(40, LA, LB)]), [], {AB: JOINT}),
    ("N2-three", "the person attaches three records to one prompt: a joint use of each pair, and only the "
     "proposed pair is confirmed",
     ln_batch([nr(LA), nr(LB), nr(LC)], [AB], joint_uses=[attach(40, LC, LA, LB)]), [], {AB: JOINT}),
    ("N3-first", "the first record is tainted: not confirmed",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LA, LB)], taints=[taint(S1, 5)]),
     [("confirm-by-quote", confirmed_head(AB), "refused", [("overturned", ["first-tainted"])])],
     {AB: link_refused("first-tainted")}),
    ("N3-second", "the second record is tainted: not confirmed",
     ln_batch([nr(LA), nr(LB)], [AB], joint_uses=[attach(40, LA, LB)], taints=[taint(S2, 5)]),
     [("confirm-by-joint-use", confirmed_head(AB), "refused", [("overturned", ["second-tainted"])])],
     {AB: link_refused("second-tainted")}),
    ("N3-first-joint", "the first record is tainted: the person's joint use confirms nothing either",
     ln_batch([nr(LA), nr(LB)], [AB], joint_uses=[attach(40, LA, LB)], taints=[taint(S1, 5)]),
     [("confirm-by-joint-use", confirmed_head(AB), "refused", [("overturned", ["first-tainted"])])],
     {AB: link_refused("first-tainted")}),
    ("N3-second-quote", "the second record is tainted: a verified quote confirms nothing either",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LA, LB)], taints=[taint(S2, 5)]),
     [("confirm-by-quote", confirmed_head(AB), "refused", [("overturned", ["second-tainted"])])],
     {AB: link_refused("second-tainted")}),
    ("N3-kind-first", "the first record is tainted: a shared kind confirms nothing either",
     ln_batch([nr(LA, KP1), nr(LB, KP2)], [AB], taints=[taint(S1, 5)]),
     [("confirm-by-shared-kind", confirmed_head(AB), "refused", [("overturned", ["first-tainted"])])],
     {AB: link_refused("first-tainted")}),
    ("N3-kind-second", "the second record is tainted: a shared kind confirms nothing either",
     ln_batch([nr(LA, KP1), nr(LB, KP2)], [AB], taints=[taint(S2, 5)]),
     [("confirm-by-shared-kind", confirmed_head(AB), "refused", [("overturned", ["second-tainted"])])],
     {AB: link_refused("second-tainted")}),
    ("N3-both", "both records are tainted, and the person's joint use and a quote between them: every candidate "
     "refused by both",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LA, LB)], joint_uses=[attach(40, LA, LB)],
              taints=[taint(S1, 5), taint(S2, 6)]),
     [("confirm-by-joint-use", confirmed_head(AB), "refused",
       [("overturned", ["first-tainted", "second-tainted"])])],
     {AB: link_refused("first-tainted", "second-tainted")}),
    ("N3-after", "the first record's session fetches a web page after it: not tainted, and confirmed",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LA, LB)], taints=[taint(S1, 15)]), [], {AB: QUOTE}),
    ("N3-other-session", "another session fetches a web page: neither record tainted, and confirmed",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LA, LB)], taints=[taint(S3, 5)]), [], {AB: QUOTE}),
    ("N3-received", "the first record's session received a tainted record: not confirmed",
     ln_batch([nr(LA), nr(LB)], [AB], uses=[cites(LA, LB)], taints=[taint(S1, 5, "received")]),
     [("confirm-by-quote", confirmed_head(AB), "refused", [("overturned", ["first-tainted"])])],
     {AB: link_refused("first-tainted")}),
    ("N3-model-written", "a model-written note cites the other record of a proposed pair: not confirmed, and the "
     "cited record gains nothing",
     ln_batch([n_note(LA), nr(LB)], [AB], uses=[cites(LA, LB)]),
     [("confirm-by-quote", confirmed_head(AB), "refused", [("overturned", ["model-written-citation"])])],
     {AB: link_refused("model-written-citation")}),
    ("N3-model-written-cited", "the same pair, and a captured reply quotes the note: that quote confirms the link",
     ln_batch([n_note(LA), nr(LB)], [AB], uses=[cites(LA, LB), cites(LB, LA)]), [], {AB: QUOTE}),
    ("N3-model-written-beside-joint-use", "a model-written note cites the other record of a proposed pair, and the "
     "person attaches both to one prompt: the joint use confirms the link, and the decision names only the rule "
     "that held, not the citation refused beside it",
     ln_batch([n_note(LA), nr(LB)], [AB], uses=[cites(LA, LB)], joint_uses=[attach(40, LA, LB)]),
     [("confirm-by-quote", confirmed_head(AB), "refused", [("overturned", ["model-written-citation"])])],
     {AB: JOINT}),
    ("N3-model-written-kinds", "a model-written decision and a model-written supersession each cite the other "
     "record of a proposed pair: neither confirms, as a note's citation does not",
     ln_batch([nr(LA, kind="decision"), nr(LB), nr(LC, kind="supersession"), nr(LD)], [AB, (LC, LD)],
              uses=[cites(LA, LB), cites(LC, LD)]),
     [("confirm-by-quote", confirmed_head(AB), "refused", [("overturned", ["model-written-citation"])]),
      ("confirm-by-quote", confirmed_head((LC, LD)), "refused", [("overturned", ["model-written-citation"])])],
     {AB: link_refused("model-written-citation"), (LC, LD): link_refused("model-written-citation")}),
    ("N4", "a proposal with no confirming fact stays proposed, and why not names the missing fact",
     ln_batch([nr(LA), nr(LB)], [AB]),
     [("confirm-by-quote", confirmed_head(AB), "missing", [["verified_between", LA, LB, "?c"]]),
      ("confirm-by-joint-use", confirmed_head(AB), "missing", [["joint_use", LA, LB]]),
      ("confirm-by-shared-kind", confirmed_head(AB), "missing", [["shared_kind", LA, LB]])],
     {AB: STAYS_PROPOSED}),
    ("N4-unproposed", "a quote, a joint use and a shared kind of a pair nobody proposed: no link, and the "
     "builder writes the quote alone, since it writes joint uses and shared kinds for proposed pairs only",
     ln_batch([nr(LA, KP1), nr(LB, KP2)], uses=[cites(LA, LB)], joint_uses=[attach(40, LA, LB)]),
     [("confirm-by-quote", confirmed_head(AB), "missing", [["proposed", LA, LB]])], {}),
    ("N4-other-proposed", "every confirming fact for a pair nobody proposed, beside a proposed pair that shares its "
     "second record and one that shares its first: no link, and why not names the pair's joint use and shared "
     "kind missing beside its proposal, since the builder writes those for proposed pairs only",
     ln_batch([nr(LA), nr(LB, KP1), nr(LC, KP2), nr(LD)], [(LA, LC), (LB, LD)], uses=[cites(LB, LC)],
              joint_uses=[attach(40, LB, LC)]),
     [("confirm-by-joint-use", confirmed_head((LB, LC)), "missing", [["joint_use", LB, LC], ["proposed", LB, LC]]),
      ("confirm-by-shared-kind", confirmed_head((LB, LC)), "missing",
       [["proposed", LB, LC], ["shared_kind", LB, LC]])],
     {(LA, LC): STAYS_PROPOSED, (LB, LD): STAYS_PROPOSED}),
    ("N4-proposed-before", "the log proposed the pair before, a record moved since, and plain code proposes it "
     "again: no link was in force, so nothing retires, and it stays proposed",
     ln_batch([nr(LA), nr(LB)], [AB], links=[link_event(AB, 20, "proposed")], moves=[move(LA, 30)]),
     [("retire-after-move", retired_head(AB), "missing", [["in_force", LA, LB]])], {AB: STAYS_PROPOSED}),
    ("N5", "a link in force is retired after one of its records moves: a moved from the kind it shared with b",
     ln_batch([nr(LA), nr(LB, KP2)], links=[IN_FORCE], moves=[move(LA, 30)]),
     [("confirm-by-shared-kind", confirmed_head(AB), "missing", [["shared_kind", LA, LB]])], {AB: RETIRED}),
    ("N5-second", "the other record moves: retired too",
     ln_batch([nr(LA, KP1), nr(LB)], links=[IN_FORCE], moves=[move(LB, 30)]), [], {AB: RETIRED}),
    ("N5-one-of-two", "a record moves between the confirmations of its two links: only the earlier link moved "
     "since, and only it retires",
     ln_batch([nr(LA), nr(LB), nr(LC)], links=[link_event((LA, LC), 20), link_event(AB, 25)], moves=[move(LA, 22)]),
     [("retire-after-move", retired_head(AB), "missing", [["moved", LA, LB]])], {(LA, LC): RETIRED}),
    ("N5-unmoved", "a link in force whose records did not move is not retired",
     ln_batch([nr(LA), nr(LB)], links=[IN_FORCE]),
     [("retire-after-move", retired_head(AB), "missing", [["moved", LA, LB]])], {}),
    ("N5-moved-before", "a record moved before the link was confirmed: not moved since, so not retired",
     ln_batch([nr(LA), nr(LB)], links=[IN_FORCE], moves=[move(LA, 15)]),
     [("retire-after-move", retired_head(AB), "missing", [["moved", LA, LB]])], {}),
    ("N5-retired", "a pair that moves again after its link was retired: nothing left to retire",
     ln_batch([nr(LA), nr(LB)], links=[link_event(AB, 20, "retired")], moves=[move(LA, 30)]),
     [("retire-after-move", retired_head(AB), "missing", [["in_force", LA, LB]])], {}),
    ("N5-quote", "a moved pair a verified quote still confirms stays",
     ln_batch([nr(LA), nr(LB)], links=[IN_FORCE], moves=[move(LA, 30)], uses=[cites(LA, LB)]),
     [("retire-after-move", retired_head(AB), "refused", [("outranked", ["confirm-by-quote"])])], {AB: QUOTE}),
    ("N5-joint-use", "a moved pair the person's joint use still confirms stays",
     ln_batch([nr(LA), nr(LB)], links=[IN_FORCE], moves=[move(LA, 30)], joint_uses=[attach(40, LA, LB)]),
     [("retire-after-move", retired_head(AB), "refused", [("outranked", ["confirm-by-joint-use"])])],
     {AB: JOINT}),
    ("N5-kind", "a moved pair whose new places still share a kind stays",
     ln_batch([nr(LA, KP2), nr(LB, KP1)], links=[IN_FORCE], moves=[move(LA, 30)]),
     [("retire-after-move", retired_head(AB), "refused", [("outranked", ["confirm-by-shared-kind"])])],
     {AB: KIND}),
    ("N5-tainted", "a moved pair whose first record is tainted: its quote confirms nothing, and the link retires, "
     "since a taint refuses a confirmation and never a retirement",
     ln_batch([nr(LA), nr(LB)], links=[IN_FORCE], moves=[move(LA, 30)], uses=[cites(LA, LB)], taints=[taint(S1, 5)]),
     [("confirm-by-quote", confirmed_head(AB), "refused", [("overturned", ["first-tainted"])])], {AB: RETIRED}),
    ("N5-second-tainted", "a moved pair whose second record is tainted: its joint use confirms nothing, and the "
     "link retires",
     ln_batch([nr(LA), nr(LB)], links=[IN_FORCE], moves=[move(LA, 30)], joint_uses=[attach(40, LA, LB)],
              taints=[taint(S2, 5)]),
     [("confirm-by-joint-use", confirmed_head(AB), "refused", [("overturned", ["second-tainted"])])],
     {AB: RETIRED}),
    ("N6", "a place correction relinks: the old link retires and the new pair is confirmed",
     ln_batch([nr(LA), nr(LB), nr(LC)], [(LA, LC)], links=[IN_FORCE], moves=[move(LA, 30)],
              joint_uses=[attach(40, LA, LC)]),
     [], {AB: RETIRED, (LA, LC): JOINT}),
    ("N6-kind", "a place correction moves a from the kind b12-s3, which it shared with b, to b14-s2, which it "
     "shares with c: the old link retires and the new pair is confirmed by its kind",
     ln_batch([nr(LA, KP4), nr(LB, KP1), nr(LC, KP5)], [(LA, LC)], links=[IN_FORCE], moves=[move(LA, 30)]),
     [("confirm-by-shared-kind", confirmed_head(AB), "missing", [["shared_kind", LA, LB]])],
     {AB: RETIRED, (LA, LC): KIND}),
    ("N6-mixed", "one idle-pass batch: the person attaches model-written note a with b, a and d share a kind, and "
     "the link of c and d moved: both pairs confirmed and the moved link retired",
     ln_batch([n_note(LA, KP1), nr(LB), nr(LC), nr(LD, KP2)], [AB, (LA, LD)], links=[link_event((LC, LD), 20)],
              moves=[move(LC, 30)], joint_uses=[attach(40, LA, LB)]),
     [], {AB: JOINT, (LA, LD): KIND, (LC, LD): RETIRED}),
    ("N7-kind", "two records whose places share a kind on a synthetic kind path: confirmed",
     ln_batch([nr(LA, KP1), nr(LB, KP2)], [AB]), [], {AB: KIND}),
    ("N7-kind-beside-note", "a shared kind confirms a pair in a batch that also holds a model-written note: the "
     "note refuses nothing of it",
     ln_batch([nr(LA, KP1), nr(LB, KP2), n_note(LC)], [AB]), [], {AB: KIND}),
    ("N7-same-kind", "two records at one kind path share all its slots: confirmed",
     ln_batch([nr(LA, KP1), nr(LB, KP1)], [AB]), [], {AB: KIND}),
    ("N7-kind-apart", "two kinds of one block share a depth of 1 only: not confirmed",
     ln_batch([nr(LA, KP1), nr(LB, KP3)], [AB]),
     [("confirm-by-shared-kind", confirmed_head(AB), "missing", [["shared_kind", LA, LB]])],
     {AB: STAYS_PROPOSED}),
    ("N7-modes", "first-slice records share at most a mode, so the builder writes no shared kind: inert",
     ln_batch([nr(LA), nr(LB)], [AB]),
     [("confirm-by-shared-kind", confirmed_head(AB), "missing", [["shared_kind", LA, LB]])],
     {AB: STAYS_PROPOSED}),
]


# The links builder's refusals (N9): a batch with every list in use,
# changed, and every problem each change gives, in reading order.
def n9():
    return ln_batch([nr(LA), nr(LB, KP1), n_note(LC, KP2), nr(LD), nr(LE)], [(LA, LC)], links=[IN_FORCE],
                    moves=[move(LA, 30)], uses=[cites(LC, LA)], joint_uses=[attach(40, LA, LD)],
                    taints=[taint(S2, 5)])


def n9_changed(*edits):
    b = n9()
    for edit in edits:
        edit(b)
    return b


def n9_every(b):
    """Several problems in one batch, of every code."""
    b["note"] = "x"
    b["records"][4]["place"] = "b0"
    b["records"].append(nr(LA, seq=13))
    b["links"][0]["state"] = "kept"
    b["moves"][0]["record"] = LF
    b["proposed"].append([LC, LA])
    b["joint_uses"][0]["seq"] = "50"


LINKS_REFUSALS = [
    ("N9-bad-input-member", lambda b: b["records"][0].update(note="x"), [("bad-input", "/records/0/note")]),
    ("N9-bad-input-batch-member", lambda b: b.update(open=[]), [("bad-input", "/open")]),
    ("N9-bad-input-no-list", lambda b: b.pop("moves"), [("bad-input", "/moves")]),
    ("N9-bad-input-list", lambda b: b.update(links={}), [("bad-input", "/links")]),
    ("N9-bad-input-id", lambda b: b["records"][4].update(id="sha256:AB"), [("bad-input", "/records/4/id")]),
    ("N9-bad-input-seq", lambda b: b["records"][4].update(seq="014"), [("bad-input", "/records/4/seq")]),
    ("N9-bad-input-seq-out-of-range", out_of_range("records", 4, "seq"),
     [("bad-input", "/read_seq"), ("bad-input", "/records/4/seq")]),
    ("N9-bad-input-kind", lambda b: b["records"][4].update(kind="reply"), [("bad-input", "/records/4/kind")]),
    ("N9-bad-input-place-core", lambda b: b["records"][4].update(place="b0"), [("bad-input", "/records/4/place")]),
    ("N9-bad-input-place", lambda b: b["records"][4].update(place="b12-s27"),
     [("bad-input", "/records/4/place")]),
    ("N9-bad-input-turn-no-session", lambda b: b["records"][4].pop("session"),
     [("bad-input", "/records/4/session")]),
    ("N9-bad-input-session", lambda b: b["records"][4].update(session="5E" * 16),
     [("bad-input", "/records/4/session")]),
    ("N9-bad-input-link-member", lambda b: b["links"][0].update(because=["moved"]),
     [("bad-input", "/links/0/because")]),
    ("N9-bad-input-link-one", lambda b: b["links"][0].update(records=[LA]), [("bad-input", "/links/0/records")]),
    ("N9-bad-input-link-same", lambda b: b["links"][0].update(records=[LA, LA]),
     [("bad-input", "/links/0/records/1")]),
    ("N9-bad-input-link-state", lambda b: b["links"][0].update(state="kept"), [("bad-input", "/links/0/state")]),
    ("N9-bad-input-link-repeated", lambda b: b["links"].append(link_event((LB, LA), 21, "retired")),
     [("bad-input", "/links/1/records")]),
    ("N9-bad-input-move-member", lambda b: b["moves"][0].pop("seq"), [("bad-input", "/moves/0/seq")]),
    ("N9-bad-input-proposed", lambda b: b["proposed"][0].append(LD), [("bad-input", "/proposed/0")]),
    ("N9-bad-input-proposed-same", lambda b: b["proposed"][0].__setitem__(1, LA),
     [("bad-input", "/proposed/0/1")]),
    ("N9-bad-input-proposed-repeated", lambda b: b["proposed"].append([LC, LA]), [("bad-input", "/proposed/1")]),
    ("N9-bad-input-proposed-in-force", lambda b: b["proposed"].append([LB, LA]), [("bad-input", "/proposed/1")]),
    ("N9-bad-input-use-itself", lambda b: b["uses"][0].update(record=LC), [("bad-input", "/uses/0/record")]),
    ("N9-bad-input-use-repeated", lambda b: b["uses"].append(cites(LC, LA)), [("bad-input", "/uses/1")]),
    ("N9-bad-input-joint-one", lambda b: b["joint_uses"][0].update(records=[LA]),
     [("bad-input", "/joint_uses/0/records")]),
    ("N9-bad-input-joint-twice", lambda b: b["joint_uses"][0]["records"].append(LA),
     [("bad-input", "/joint_uses/0/records/2")]),
    ("N9-bad-input-taint-source", lambda b: b["taints"][0].update(source="browser"),
     [("bad-input", "/taints/0/source")]),
    ("N9-repeated-id", lambda b: b["records"][4].update(id=LA), [("repeated-id", "/records/4/id")]),
    ("N9-repeated-seq", lambda b: b["moves"][0].update(seq="20"), [("repeated-seq", "/moves/0/seq")]),
    ("N9-after-read", lambda b: b.update(read_seq="39"), [("after-read", "/joint_uses/0/seq")]),
    ("N9-unknown-record", lambda b: b["uses"][0].update(record=LF), [("unknown-record", "/uses/0/record")]),
    ("N9-unknown-record-link", lambda b: b["links"][0].update(records=[LF, LB]),
     [("unknown-record", "/links/0/records/0")]),
    ("N9-unknown-record-move", lambda b: b["moves"][0].update(record=LF), [("unknown-record", "/moves/0/record")]),
    ("N9-unknown-record-proposed", lambda b: b["proposed"][0].__setitem__(1, LF),
     [("unknown-record", "/proposed/0/1")]),
    ("N9-unknown-record-joint", lambda b: b["joint_uses"][0]["records"].append(LF),
     [("unknown-record", "/joint_uses/0/records/2")]),
    ("N9-every", n9_every, [
        ("bad-input", "/note"),
        ("bad-input", "/records/4/place"),
        ("repeated-id", "/records/5/id"),
        ("repeated-seq", "/records/5/seq"),
        ("bad-input", "/links/0/state"),
        ("unknown-record", "/moves/0/record"),
        ("bad-input", "/proposed/1"),
        ("after-read", "/joint_uses/0/seq"),
    ]),
]

# The codes the links builder gives (section 7.1), in ERRORS order.
LINKS_ERRORS = ("bad-input", "repeated-id", "repeated-seq", "after-read", "unknown-record")
# The links set's predicates that name a pair in their first two arguments,
# which the builder writes with the lower record id first (reason.md,
# reading 67).
PAIR_PREDICATES = sorted(p.name for p in LINKS_SET.predicates if len(p.args) >= 2)
# The first slice's places: the 26 blocks, the modes, pairs and trios, none
# with a kind (design 7).
FIRST_SLICE_PLACES = [f"b{n}" for n in range(1, 27)]


def check_links_case(name, out, why_not, states):
    """The contract's claims for one links case: each pair's state with the
    ids that decided it, the held atoms they give and nothing else, every
    pair written lower id first, and the why-not answers."""
    d = out["decision"]
    got = {tuple(x["pair"]): (x["state"], x["by"]) for x in d["links"]}
    require(got == {p: (s, list(by)) for p, (s, by) in states.items()}, f"{name}: links {got}")
    want_held = {(s,) + p for p, (s, _) in states.items() if s in ("confirmed", "retired")}
    got_held = {tuple(a) for a in out["run"]["held"]}
    require(got_held == want_held, f"{name}: held {sorted(got_held)}")
    require(out["run"]["undecided"] == [], f"{name}: undecided {out['run']['undecided']}")
    heads = [head for _, head, _, _ in why_not]
    for a in out["facts"] + out["run"]["held"] + heads:
        require(a[0] not in PAIR_PREDICATES or a[1] < a[2], f"{name}: {a} is not written lower id first")
    check_why_not(name, out, why_not)


def walks_path(category):
    """A place as the codes-and-walks spike writes its path: the block and
    two kind slots, 0 where absent."""
    return tuple(category) + (0,) * (3 - len(category))


def check_depths():
    """The builder's shared depth is the codes-and-walks spike's, the depth
    by leading slots, over every pair of a spread of places; and no two
    first-slice places share a kind."""
    paths = [(b,) for b in range(1, 27)] + [(b, s) for b in (1, 12, 26) for s in (1, 3, 26)] + \
        [(b, s, t) for b in (1, 12, 26) for s in (1, 3, 26) for t in (1, 5, 26)]
    for x in paths:
        for y in paths:
            got = decide.shared_depth(place_ref.address(x), place_ref.address(y))
            require(got == walks.shared_depth(walks_path(x), walks_path(y)), f"the depth of {x} and {y} is {got}")
    for a in FIRST_SLICE_PLACES:
        for b in FIRST_SLICE_PLACES:
            require(decide.shared_depth(a, b) < decide.KIND_DEPTH, f"{a} and {b} share a kind")


def at_blocks(b):
    """The batch with every record's place cut to its block: the first
    slice's places, which have no kind."""
    again = copy.deepcopy(b)
    for rec in again["records"]:
        rec["place"] = place_ref.address(place_ref.parse_place(rec["place"])[:1])
    return again


def links_lists_of(b):
    """Every list of a links batch whose order carries no meaning: each list
    of the batch, each proposed pair, each link's pair and each joint use's
    records."""
    out = [(k,) for k in decide.LINKS_BATCH[1:]]
    out += [("proposed", i) for i in range(len(b["proposed"]))]
    out += [("links", i, "records") for i in range(len(b["links"]))]
    return out + [("joint_uses", i, "records") for i in range(len(b["joint_uses"]))]


def build_links():
    rs = LINKS_SET
    cs = reason.compile_set(rs)
    require(rs.id == "pneuma-rules-links/0", f"the links set is {rs.id}")
    require(PAIR_PREDICATES == ["confirmed", "in_force", "joint_use", "moved", "proposed", "retired",
                                "shared_kind", "verified_between"], f"the set's pairs are {PAIR_PREDICATES}")
    require(sorted(decide.LINK_EVENTS) == schema_enum("link@1", "inline", "state"),
            "the link events' states are the profile's")
    check_depths()
    cases, built, names = [], [], set()
    for name, _, b, why_not, states in LINKS_CASES:
        require(name not in names, f"{name}: named twice")
        names.add(name)
        wn = [(rule, head) for rule, head, _, _ in why_not]
        out = decide.decide_links(b, cs, wn)
        check_links_case(name, out, why_not, states)
        dormant = decide.decide_links(at_blocks(b), cs)
        require(not any(a[0] == "shared_kind" for a in dormant["facts"]), f"{name}: a shared kind at the blocks")
        require(not any(c["rule"] == "confirm-by-shared-kind" for st in dormant["run"]["trace"]
                        for c in st["candidates"]), f"{name}: the shared-kind rule fires at the blocks")
        built.append((name, b, wn, out))
        case = {"name": name, "input": {"batch": b}}
        if why_not:
            case["input"]["why_not"] = queries(why_not)
        case["expect"] = out
        cases.append(case)
    decisions = [out["decision"] for *_, out in built]
    for state in decide.LINK_STATES:
        require(any(x["state"] == state for d in decisions for x in d["links"]), f"no case gives {state}")
    for rule in ("confirm-by-quote", "confirm-by-joint-use", "confirm-by-shared-kind"):
        require(any(x["by"] == [rule] for d in decisions for x in d["links"]), f"no case confirms by {rule} alone")
    for name, b, wn, out in built:
        batch_orders(name, b, cs, wn, out, decide.decide_links, links_lists_of)
    set_orders(rs, built, decide.decide_links, "links-set")
    parts = decide.removals(rs, [(name, out["facts"]) for name, _, _, out in built])
    idle = [p["part"] for p in parts if not p["changes"]]
    require(not idle, f"removing {idle} changes no case")
    require(len(parts) == 11, f"the links set has {len(parts)} parts")
    cases.append({"name": "N8", "input": {"set": "links"}, "expect": {"parts": parts}})
    codes = set()
    for name, edit, problems in LINKS_REFUSALS:
        b = n9_changed(edit)
        try:
            decide.links_facts(b)
        except decide.BuildError as err:
            require(err.problems == problems, f"{name}: refused with {err.problems}")
            refused_ = err.json()
        else:
            raise Failed(f"{name}: not refused")
        require(name not in names, f"{name}: named twice")
        names.add(name)
        codes.update(code for code, _ in problems)
        cases.append({"name": name, "input": {"batch": b}, "expect": {"refused": refused_}})
    require(codes == set(LINKS_ERRORS), f"the links refusals give {sorted(codes)}")
    return envelope("section 7", cases)


# ---------------------------------------------------------------------------
# The six sets together (section 8)

DECAY_SET = decide.load("decay")
# Each set with rules, the file of its cases and its removal case.
REMOVALS = {"place": ("place.json", "P10"), "evidence": ("evidence.json", "V10"),
            "standing": ("standing.json", "W9"), "recall": ("recall.json", "L9"), "links": ("links.json", "N8")}
# The decay set's parameters, as design 5 gives them.
DECAY_PARAMS = {"thin_rolloff": 1, "disputed_expiry": 2, "fade_every": 7, "fade_out": 3, "period_secs": 345_600}
# The windows the recall builder reads through the grades reference's recall
# state. A record's fade ticks come in its batch as counted, and its periods
# as numbers, so fade_every and period_secs reach no recall case.
RECALL_WINDOWS = ("thin_rolloff", "disputed_expiry", "fade_out")
# U2: each of those windows moved by one each way, with the edge case of
# section 6.2 the move must change.
DECAY_MOVES = [
    ("thin_rolloff", 2, "L2"),
    ("thin_rolloff", 0, "L2-age-0"),
    ("disputed_expiry", 3, "L3"),
    ("disputed_expiry", 1, "L3-age-1"),
    ("fade_out", 4, "L4"),
    ("fade_out", 2, "L4-two-ticks"),
]


def with_param(rs, name, value):
    """The set with an integer parameter set to another value."""
    require(any(n == name for n, _ in rs.params), f"{rs.id} has no parameter {name}")
    return replace(rs, params=tuple((n, ("integer", value) if n == name else v) for n, v in rs.params))


def decision_cases(envelope_):
    """The cases of a file whose batch gave facts: no removal, refusal, hash
    or order case."""
    return [c for c in envelope_["cases"] if "facts" in c.get("expect", {})]


def the_six_sets(files):
    """U1: each shipped set's id, hash, parts, stages, parameters and
    removal case, after checking that every part of every set changes some
    named case of its own file and that the decay set holds parameters
    only."""
    on_disk = sorted(p.name for p in (decide.ROOT / "rules").iterdir())
    require(on_disk == sorted(f"{name}.toml" for name in decide.SETS), f"rules/ holds {on_disk}")
    entries, total = [], 0
    for name in decide.SETS:
        rs = decide.load(name)
        cs = reason.compile_set(rs)
        require(rs.id == f"pneuma-rules-{name}/0", f"{name}: the id {rs.id}")
        require(reason.check(rs) == [], f"{name}: the checker refuses it")
        parts = reason.parts(rs)
        removal = REMOVALS.get(name)
        if removal is None:
            require(not parts and not rs.predicates and not rs.enums, f"{name}: holds more than parameters")
            require(dict((n, v) for n, (_, v) in rs.params) == DECAY_PARAMS, f"{name}: parameters {rs.params}")
            require(all(v == 0 for _, v in rs.limits), f"{name}: limits {rs.limits}")
        else:
            file, case = removal
            named = {c["name"] for c in decision_cases(files[file])}
            found = [c for c in files[file]["cases"] if c["name"] == case]
            require(len(found) == 1, f"{name}: no removal case {case}")
            listed = found[0]["expect"]["parts"]
            require([p["part"] for p in listed] == parts, f"{case} lists {[p['part'] for p in listed]}")
            for p in listed:
                require(p["changes"], f"{name}: removing {p['part']} changes no case")
                require(set(p["changes"]) <= named, f"{name}: {p['part']} changes {p['changes']}, not all named")
        total += len(parts)
        # The parts by id, not a count per kind: an object of kinds and
        # counts would pair words with small primes, which the scan's
        # word-to-prime check refuses (docs/contracts/scan.md, section 11).
        entries.append({"set": name, "id": rs.id, "hash": cs.hash, "parts": parts, "stages": str(cs.stages),
                        "params": sorted(n for n, _ in rs.params), "removal": removal[1] if removal else None})
    require(total == 74, f"the six sets have {total} parts")
    return {"name": "U1", "input": {"sets": list(decide.SETS)}, "expect": {"sets": entries, "parts": str(total)}}


def window_moves(files):
    """U2: each decay window the recall builder reads, moved by one each way:
    the decay set's hash, and each recall case whose facts change, with the
    state facts it loses and gains and a run that differs from its own.
    fade_every and period_secs, moved either way, change no recall case."""
    cs = reason.compile_set(RECALL_SET)
    shipped = reason.compile_set(DECAY_SET).hash
    recall = [(c["name"], c["input"]["batch"], c["expect"]) for c in decision_cases(files["recall.json"])]
    for name in DECAY_PARAMS:
        if name in RECALL_WINDOWS:
            continue
        for value in (DECAY_PARAMS[name] - 1, DECAY_PARAMS[name] + 1):
            moved = with_param(DECAY_SET, name, value)
            for case, b, expect in recall:
                require(decide.recall_facts(b, moved) == expect["facts"], f"{name} {value} changes {case}")
    cases, hashes = [], set()
    for name, value, edge in DECAY_MOVES:
        require(abs(value - DECAY_PARAMS[name]) == 1, f"{name} {value}: not a move by one")
        moved = with_param(DECAY_SET, name, value)
        require(reason.check(moved) == [], f"{name} {value}: the checker refuses it")
        h = reason.compile_set(moved).hash
        hashes.add(h)
        changes = []
        for case, b, expect in recall:
            facts = decide.recall_facts(b, moved)
            if facts == expect["facts"]:
                continue
            before, after = {tuple(a) for a in expect["facts"]}, {tuple(a) for a in facts}
            removed, added = sorted(before - after), sorted(after - before)
            require(all(a[0] == "state" for a in removed + added), f"{name} {value}: {case} changes more than states")
            require(reason.run(cs, facts).to_json() != expect["run"], f"{name} {value}: {case}'s run stays")
            changes.append({"case": case, "removed": [list(a) for a in removed], "added": [list(a) for a in added]})
        require(any(c["case"] == edge for c in changes), f"{name} {value}: {edge} stays")
        cases.append({"name": f"U2-{name.replace('_', '-')}-{value}", "input": {"set": "decay", "param": name, "value": str(value)},
                      "expect": {"hash": h, "changes": changes}})
    require(len(hashes) == len(DECAY_MOVES) and shipped not in hashes, "a moved window keeps a hash")
    return cases


def build_sets(files):
    return envelope("section 8", [the_six_sets(files)] + window_moves(files))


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
    place set with a case its removal changes; then those of sections 4 to
    8."""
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
    part_problems(out, markdown, "Part", cases.get("P10"), "place")
    evidence_problems(out, markdown, cases)
    standing_problems(out, markdown, cases)
    recall_problems(out, markdown, cases)
    links_problems(out, markdown, cases)
    sets_problems(out, markdown, cases)
    return out


def part_problems(out, markdown, header, removal, name):
    """A set's Ablation table against its removal case: every part, each
    with a case its removal changes."""
    rows = table_rows(markdown, header)
    parts = {p["part"]: p["changes"] for p in removal["expect"]["parts"]} if removal else {}
    if rows is None:
        out.append(f"no table headed {header}")
        return
    got = [code(r[0]) for r in rows]
    if got != sorted(parts):
        out.append(f"the {header} table lists {got}; the {name} set's parts are {sorted(parts)}")
    for r in rows:
        if len(r) < 2 or code(r[1]) not in parts.get(code(r[0]), []):
            out.append(f"the {header} table's {r[0]}: removing it does not change {r[1] if len(r) > 1 else '?'}")


def evidence_problems(out, markdown, cases):
    """Section 4's tables against the reference: the facts the evidence
    builder writes, the outcomes, the codes it refuses with, and each part
    of the evidence set with a case its removal changes."""
    rows = table_rows(markdown, "Evidence fact")
    given = sorted(p.name for p in EVIDENCE_SET.predicates if p.given)
    if rows is None:
        out.append("no table headed Evidence fact")
    elif sorted(code(r[0]) for r in rows) != given:
        out.append(f"the Evidence fact table lists {sorted(code(r[0]) for r in rows)}; the evidence set's facts are "
                   f"{given}")
    rows = table_rows(markdown, "Outcome")
    if rows is None:
        out.append("no table headed Outcome")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(decide.OUTCOMES):
            out.append(f"the Outcome table lists {got}; the reference's OUTCOMES is {list(decide.OUTCOMES)}")
        for r in rows:
            case = cases.get(code(r[2])) if len(r) > 2 else None
            d = case["expect"].get("decision", {}) if case and isinstance(case.get("expect"), dict) else {}
            states = [u[k]["state"] for u in d.get("uses", []) for k in ("citation", "later_citation", "quote_constraint")
                      if k in u] + [c["witness"]["state"] for c in d.get("copies", [])]
            if code(r[0]) not in states:
                out.append(f"the Outcome table's {r[0]}: case {r[2] if len(r) > 2 else '?'} does not give it")
    rows = table_rows(markdown, "Evidence code")
    if rows is None:
        out.append("no table headed Evidence code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(EVIDENCE_ERRORS):
            out.append(f"the Evidence code table lists {got}; the evidence builder gives {list(EVIDENCE_ERRORS)}")
        for r in rows:
            case = cases.get(code(r[-1]))
            refused_ = case["expect"].get("refused", []) if case and isinstance(case.get("expect"), dict) else []
            if code(r[0]) not in [x["code"] for x in refused_]:
                out.append(f"the Evidence code table's {r[0]}: case {r[-1]} does not give it")
    part_problems(out, markdown, "Evidence part", cases.get("V10"), "evidence")


def standing_problems(out, markdown, cases):
    """Section 5's tables against the reference: the facts the standing
    builder writes, the states, the codes it refuses with, the cases a
    stricter reading of question 5's sixth changes, and each part of the
    standing set with a case its removal changes."""
    rows = table_rows(markdown, "Standing fact")
    given = sorted(p.name for p in STANDING_SET.predicates if p.given)
    if rows is None:
        out.append("no table headed Standing fact")
    elif sorted(code(r[0]) for r in rows) != given:
        out.append(f"the Standing fact table lists {sorted(code(r[0]) for r in rows)}; the standing set's facts "
                   f"are {given}")
    rows = table_rows(markdown, "Standing state")
    if rows is None:
        out.append("no table headed Standing state")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(decide.STANDINGS):
            out.append(f"the Standing state table lists {got}; the reference's STANDINGS is "
                       f"{list(decide.STANDINGS)}")
        for r in rows:
            case = cases.get(code(r[-1]))
            d = case["expect"].get("decision", {}) if case and isinstance(case.get("expect"), dict) else {}
            states = [x["state"] for x in d.get("supersessions", []) + d.get("contradictions", [])]
            if code(r[0]) not in states:
                out.append(f"the Standing state table's {r[0]}: case {r[-1]} does not give it")
    rows = table_rows(markdown, "Standing code")
    if rows is None:
        out.append("no table headed Standing code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(STANDING_ERRORS):
            out.append(f"the Standing code table lists {got}; the standing builder gives {list(STANDING_ERRORS)}")
        for r in rows:
            case = cases.get(code(r[-1]))
            refused_ = case["expect"].get("refused", []) if case and isinstance(case.get("expect"), dict) else []
            if code(r[0]) not in [x["code"] for x in refused_]:
                out.append(f"the Standing code table's {r[0]}: case {r[-1]} does not give it")
    rows = table_rows(markdown, "Standing case")
    if rows is None:
        out.append("no table headed Standing case")
    else:
        cs = reason.compile_set(STANDING_SET)
        want = []
        for name, _, b, *_ in STANDING_CASES:
            changed = reading_grades(b, cs)
            if len(changed) > 1:
                out.append(f"{name}: a stricter reading changes {len(changed)} records")
            want += [[name] + row for row in changed.values()]
        listed = [[code(c) for c in r[:4]] for r in rows]
        if listed != want:
            out.append(f"the Standing case table lists {listed}; the readings change {want}")
    part_problems(out, markdown, "Standing part", cases.get("W9"), "standing")


def recall_problems(out, markdown, cases):
    """Section 6's tables against the reference: the facts the recall
    builder writes, the record results, the abstain reasons in the order the
    shipped set gives them, the codes it refuses with, and each part of the
    recall set with a case its removal changes."""
    rows = table_rows(markdown, "Recall fact")
    given = sorted(p.name for p in RECALL_SET.predicates if p.given)
    if rows is None:
        out.append("no table headed Recall fact")
    elif sorted(code(r[0]) for r in rows) != given:
        out.append(f"the Recall fact table lists {sorted(code(r[0]) for r in rows)}; the recall set's facts are "
                   f"{given}")

    def decision(cell):
        case = cases.get(code(cell))
        return case["expect"].get("decision", {}) if case and isinstance(case.get("expect"), dict) else {}

    rows = table_rows(markdown, "Recall result")
    if rows is None:
        out.append("no table headed Recall result")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(decide.RESULTS):
            out.append(f"the Recall result table lists {got}; the reference's RESULTS is {list(decide.RESULTS)}")
        for r in rows:
            if code(r[0]) not in [x["result"] for x in decision(r[-1]).get("records", [])]:
                out.append(f"the Recall result table's {r[0]}: case {r[-1]} does not give it")
    rows = table_rows(markdown, "Abstain reason")
    shipped = cases.get("L11-shipped")
    order = shipped["expect"]["reasons"] if shipped else []
    if rows is None:
        out.append("no table headed Abstain reason")
    else:
        got = [code(r[0]) for r in rows]
        if got != order:
            out.append(f"the Abstain reason table lists {got}; the shipped set's order is {order}")
        for r in rows:
            if decision(r[-1]).get("abstain") != code(r[0]):
                out.append(f"the Abstain reason table's {r[0]}: case {r[-1]} does not abstain so")
    rows = table_rows(markdown, "Recall code")
    if rows is None:
        out.append("no table headed Recall code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(RECALL_ERRORS):
            out.append(f"the Recall code table lists {got}; the recall builder gives {list(RECALL_ERRORS)}")
        for r in rows:
            case = cases.get(code(r[-1]))
            refused_ = case["expect"].get("refused", []) if case and isinstance(case.get("expect"), dict) else []
            if code(r[0]) not in [x["code"] for x in refused_]:
                out.append(f"the Recall code table's {r[0]}: case {r[-1]} does not give it")
    part_problems(out, markdown, "Recall part", cases.get("L9"), "recall")


def links_problems(out, markdown, cases):
    """Section 7's tables against the reference: the facts the links builder
    writes, the pairs' states, the codes it refuses with, and each part of
    the links set with a case its removal changes."""
    rows = table_rows(markdown, "Links fact")
    given = sorted(p.name for p in LINKS_SET.predicates if p.given)
    if rows is None:
        out.append("no table headed Links fact")
    elif sorted(code(r[0]) for r in rows) != given:
        out.append(f"the Links fact table lists {sorted(code(r[0]) for r in rows)}; the links set's facts are "
                   f"{given}")
    rows = table_rows(markdown, "Link state")
    if rows is None:
        out.append("no table headed Link state")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(decide.LINK_STATES):
            out.append(f"the Link state table lists {got}; the reference's LINK_STATES is {list(decide.LINK_STATES)}")
        for r in rows:
            case = cases.get(code(r[-1]))
            d = case["expect"].get("decision", {}) if case and isinstance(case.get("expect"), dict) else {}
            if code(r[0]) not in [x["state"] for x in d.get("links", [])]:
                out.append(f"the Link state table's {r[0]}: case {r[-1]} does not give it")
    rows = table_rows(markdown, "Links code")
    if rows is None:
        out.append("no table headed Links code")
    else:
        got = [code(r[0]) for r in rows]
        if got != list(LINKS_ERRORS):
            out.append(f"the Links code table lists {got}; the links builder gives {list(LINKS_ERRORS)}")
        for r in rows:
            case = cases.get(code(r[-1]))
            refused_ = case["expect"].get("refused", []) if case and isinstance(case.get("expect"), dict) else []
            if code(r[0]) not in [x["code"] for x in refused_]:
                out.append(f"the Links code table's {r[0]}: case {r[-1]} does not give it")
    part_problems(out, markdown, "Links part", cases.get("N8"), "links")


def sets_problems(out, markdown, cases):
    """Section 8's tables against the reference: each shipped set's id,
    parts of each kind, stages, parameters and removal case, as U1 gives them,
    and each decay window moved by one, its shipped value and a case the
    move changes, as U2 gives them."""
    rows = table_rows(markdown, "Set")
    c1 = cases.get("U1")
    entries = c1["expect"]["sets"] if c1 else []

    def kind(e, prefix):
        return str(sum(p.startswith(prefix) for p in e["parts"]))

    want = [[e["set"], f"`{e['id']}`", kind(e, "rule:"), kind(e, "overturn:"), kind(e, "conflict:"),
             kind(e, "outranks:"), e["stages"], ", ".join(f"`{p}`" for p in e["params"]) or "none",
             e["removal"] or "none"] for e in entries]
    if rows is None:
        out.append("no table headed Set")
    elif rows != want:
        out.append(f"the Set table gives {rows}; U1 gives {want}")
    rows = table_rows(markdown, "Decay window")
    moves = {(c["input"]["param"], c["input"]["value"]): [x["case"] for x in c["expect"]["changes"]]
             for name, c in cases.items() if name.startswith("U2-")}
    if rows is None:
        out.append("no table headed Decay window")
        return
    got = [(code(r[0]), r[2] if len(r) > 2 else "?") for r in rows]
    if sorted(got) != sorted(moves):
        out.append(f"the Decay window table moves {got}; U2 moves {sorted(moves)}")
    for r in rows:
        if len(r) < 4:
            out.append(f"the Decay window table's {r[0]}: a row of {len(r)} cells")
            continue
        name, value = code(r[0]), r[2]
        if r[1] != str(DECAY_PARAMS.get(name)):
            out.append(f"the Decay window table's {name}: shipped as {r[1]}, the set's is {DECAY_PARAMS.get(name)}")
        if r[3] not in moves.get((name, value), []):
            out.append(f"the Decay window table's {name} at {value}: the move does not change {r[3]}")


def build():
    try:
        files = {"place.json": build_place(), "evidence.json": build_evidence(), "standing.json": build_standing(),
                 "recall.json": build_recall(), "links.json": build_links()}
        files["sets.json"] = build_sets(files)
        return files
    except Failed as err:
        raise SystemExit(f"decide: {err}") from None


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "decide", build, contract_checks=contract_problems))
