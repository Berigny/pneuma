"""Measure scripted use on real local returns and replay with the reference fold."""
import argparse
from hashlib import sha256
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent
if __name__ == "__main__":
    sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1] / "tools"))
try:
    from ref import match, profile, similar, state
    from make_state_vectors import Log
finally:
    sys.path.pop(0)

import early_chat
import goal_scores
from provider_trial import load, save

FRAGMENTS = (
    "The amber outline remains clearly visible around the entire button whenever keyboard focus arrives",
    "Every disabled control keeps a continuous border that remains visible over pale backgrounds",
    "The selected row displays a square marker beside its label throughout the review session",
    "Each warning icon has a dark border around the entire shape in daytime themes",
)
SOURCE = "JuniperLedger. " + ". ".join(FRAGMENTS) + "."


def body_id(text):
    return "sha256:" + sha256(text.encode()).hexdigest()


def spans(text):
    # Use only ASCII synthetic passages. Preserve punctuation and spacing
    # under the reference compare normalisation and use its word boundaries.
    text = match.normalise(text)
    boundaries = similar.ascii_breaks(text)
    words = [(i, j) for i, j in zip(boundaries, boundaries[1:])
             if any(c.isalnum() for c in text[i:j])]
    return {text[words[i][0]:words[i+11][1]] for i in range(len(words)-11)}


def usage(source, returned, scope, reply):
    """Exact source ID and returned body, unique qualifying quote or exact URI."""
    if source not in returned or any(scope.get(i) != text for i, text in returned.items()):
        return None
    common = spans(scope[source]) & spans(reply)
    for phrase in common:
        if (sum(phrase in spans(t) for t in returned.values()) == 1 and
                sum(phrase in spans(t) for k, t in scope.items() if k != source) < 3):
            return "quote"
    if source in match.citations(reply):
        return "id"
    return None


def snapshots(post, n):
    rows = post("/recall", dict(query="", limit=2*n+1))["records"][::-1]
    if len(rows) != n * 2:
        raise ValueError("missing records")
    return rows


def collect(bridge):
    history = []
    with tempfile.TemporaryDirectory(prefix="synthetic-use-") as scratch:
        with early_chat.vault(bridge, scratch=scratch) as post:
            def capture(label, session, prompt, reply, returned=None):
                data = post("/record-turn", dict(session_id=session, turn_id=label,
                            model="trial", prompt=prompt, reply=reply))
                if data["written"] != "new":
                    raise ValueError("missing write")
                history.append(dict(label=label, session=session, prompt=prompt,
                                    reply=reply, receipt=data, returned=returned or []))
            capture("start", "home", "Begin.", "Ready.")
            capture("source", "home", "Show the component rules.", SOURCE)
            capture("next", "home", "Continue the project.", "Continuing.")
            rid = history[1]["receipt"]["reply_id"]
            for label, session, reply in [
                    ("unused", "aside", "I will review the file."),
                    ("short", "brief", "The amber outline remains clearly visible."),
                    ("first", "east", FRAGMENTS[0]),
                    ("repeat", "east", FRAGMENTS[1]),
                    ("second", "west", FRAGMENTS[2]),
                    ("third", "north", FRAGMENTS[3]),
                    ("by_id", "south", "See record://"+rid)]:
                returned = post("/recall", dict(query="JuniperLedger", limit=8))["records"]
                capture(label, session, "Report the saved rule.", reply, returned)
        with early_chat.vault(bridge, scratch=scratch) as post:
            cold = snapshots(post, len(history))
    return dict(history=history, cold=cold)


class BoundLog(Log):
    """Use content digests of the actual fixture bodies in the reference log."""
    def __init__(self, bodies):
        super().__init__("synthetic-verified-use")
        self.bodies = bodies

    def add(self, label, rec):
        if rec["kind"] in ("turn", "prompt"):
            rec = dict(rec, content={"hash": body_id(self.bodies[label])})
        return super().add(label, rec)


def replay(data):
    history, cold = data["history"], data["cold"]
    bodies, scope = {}, {}
    for i, row in enumerate(history):
        for offset, (suffix, field, kind) in enumerate((("p", "prompt", "prompt"), ("", "reply", "turn"))):
            item = cold[2*i+offset]
            rid = row["receipt"][field+"_id"]
            if (not rid or rid in scope or row["receipt"]["written"] != "new" or
                    (item["id"], item["kind"], item["text"]) != (rid, kind, row[field])):
                raise ValueError("unverified cold record")
            bodies[row["label"]+suffix] = row[field]
            scope[rid] = row[field]
    if len(scope) != len(cold) or len(bodies) != len(cold) or bodies["source"] != SOURCE:
        raise ValueError("bad capture cut")
    rid = history[1]["receipt"]["reply_id"]
    if history[1]["label"] != "source":
        raise ValueError("wrong source")
    log = BoundLog(bodies)
    log.setting()
    events, known, previous = [], {}, {}
    for i, row in enumerate(history):
        label, session = row["label"], row["session"]
        returned = {r["id"]: r["text"] for r in row["returned"]}
        if len(returned) != len(row["returned"]) or any(known.get(k) != v for k, v in returned.items()):
            raise ValueError("foreign, future or altered return")
        how = usage(rid, returned, known, row["reply"]) if returned else None
        if how:
            source = next(it for it in log.items if it["id"] == log.ids["source"])
            if (profile.seal(source["record"])[0] != source["id"] or
                    source["record"]["content"]["hash"] != body_id(known[rid])):
                raise ValueError("unverified reference source")
        prior = previous.get(session)
        # The independent scripted display and project setting are fixture
        # premises for the reference path only. Never credit the live vault.
        display = label == "source" and match.witness_equal(row["reply"], SOURCE)
        log.exchange(label, session, previous=prior, closes=prior, display=display,
                     uses=[("source", how, True)] if how else [])
        previous[session] = label
        for field in ("prompt", "reply"):
            known[row["receipt"][field+"_id"]] = row[field]
        if i:
            view = log.state.record(log.ids["source"])
            check = goal_scores.receipt(dict(view["counts"], score=view["score"],
                                             grade=view["grade"], state=view["state"]))
            events.append(dict(label=label, session=session, match=how,
                               head=log.state.head, grade=check, items=view["items"]))
    fresh = state.State(log.state.shipped)
    for item in log.items:
        if profile.seal(item["record"])[0] != item["id"]:
            raise ValueError("seal differs")
        fresh.apply(item)
    if fresh.record(log.ids["source"]) != log.state.record(log.ids["source"]):
        raise ValueError("fold differs")
    return dict(events=events, log=log.items, source=rid, reference_source=log.ids["source"],
                actual_write=history[1]["receipt"]["reply_grade"], actual_cold=cold[3]["score"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--bridge", type=Path)
    args = parser.parse_args()
    root = args.root.resolve()
    if root.is_relative_to(HERE.parents[1]):
        parser.error("use external archive")
    if args.bridge:
        data = collect(args.bridge.resolve())
        result = replay(data)
        save(root / "use.json", data)
        save(root / "maturation.json", result)
    else:
        result = replay(load(root / "use.json"))
        if result != load(root / "maturation.json"):
            raise ValueError("changed maturation replay")
    print([(r["label"], r["match"], r["grade"]["score"]) for r in result["events"]])
