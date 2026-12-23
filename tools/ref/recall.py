"""The thin recall of pneuma-recall, in Python (docs/contracts/recall.md).

Standard library only. This is the first implementation of term
normaliser v1, term ids, the exact index and its bytes, the refusals, the
filters, the order, the answer read from the recall set and the use fact;
the crate pneuma-recall is the second, and where the two disagree the
contract decides. Section numbers below are the contract's.

    terms(text)                       term normaliser v1 (1.1)
    record_terms(parts)               the same over a record's text view (1.2)
    term_id(key, term)                a term's id, as 32 hex digits (1.3)
    index_bytes(key, items)           the exact index of log items (2)
    refusals(query)                   the refusals checked first (3.2)
    known_mode(address)               a known place or includes (3.3)
    filter_matches(query, c)          whether a record passes the filters (3.3)
    answer(search, cands, fails)      the hits, abstain and why_not (4, 5)
    recall_terms(index, scope, text)  the lookup of a query's terms (6)
    use_record(caller, now, hits)     the use fact a call writes (7)

Python's Unicode tables are another version than the crate's 17.0.0, so
this reference splits words only in ASCII text (tools/ref/similar.py) and
lowercases only ASCII; the crate's tests check other text by hand. Every
check is explicit, never `assert`, so `python3 -O` keeps them.
"""

import hashlib
import hmac
import tomllib

from . import ROOT, decide, grades, match, place, profile, similar

NORMALISER = "pneuma-terms/1"
TERM_LABEL = b"pneuma-term/1"
TERM_ID_LEN = 16
INDEX_FORMAT = "pneuma-exact-index/0"
SAVED_FORMAT = "pneuma-exact-index/1"
# The Unicode version of std's lowercasing, recorded beside the pinned
# toolchain (rust-toolchain.toml): part of the index's identity.
LOWERCASE = tomllib.loads((ROOT / "rust-toolchain.toml").read_text(encoding="utf-8"))["recorded"][
    "char-unicode-version"]
INDEXED = ("turn", "note", "decision", "supersession")
LIMIT = 20
CITES = 16
# The refusals, in the order a query's members are checked (section 3.2).
REFUSALS = ("limit-zero", "limit-above-20", "bad-cites", "cites-above-16")
# The skip reasons, in the order of the recall set's enum `state`.
SKIPS = ("collapsed", "rolled-off", "expired", "faded", "unmatched-paste", "erased", "withdrawn")
CLIENTS = ("claude-code", "codex-cli", "cursor", "desktop", "other")
# RecallError's codes, in the order of its variants (section 8).
ERRORS = ("seq-order", "not-in-step", "bad-caller", "batch", "decide", "vault", "texts")


class RecallFailure(ValueError):
    """A call that gives no answer: `code` is one of ERRORS."""

    def __init__(self, code):
        super().__init__(code)
        self.code = code


# ---------------------------------------------------------------------------
# Section 1: terms and term ids


def terms(text):
    """The words of an ASCII text by UAX #29, each lowercased, in order and
    with repeats."""
    return [w.lower() for w in similar.ascii_words(text)]


def record_terms(parts):
    """The terms of [(form, text)]: term normaliser v1 over the text view."""
    return terms(match.text_view(parts))


def term_id(key, term):
    """The first 16 bytes of HMAC-SHA256 under `key` of the label, a zero
    byte and the term's UTF-8 bytes, as 32 lowercase hex digits."""
    mac = hmac.new(key, TERM_LABEL + b"\x00" + term.encode("utf-8"), hashlib.sha256)
    return mac.digest()[:TERM_ID_LEN].hex()


# ---------------------------------------------------------------------------
# Section 2: the exact index


class Index:
    """The exact index: docs by id, and postings by (client, scope) then
    term id, each a set of record ids."""

    def __init__(self, key):
        self.key = key
        self.seq = 0
        self.docs = {}
        self.postings = {}

    def apply(self, item):
        """Apply one log item, given as {seq, id, kind, data, blob, parts,
        erases}: a record of an indexed kind with a blob and a text client
        and scope is held with its distinct terms; an erasure drops the
        record its subject names. RecallFailure("seq-order") for an item at
        or before the last one applied."""
        seq = int(item["seq"])
        if seq <= self.seq:
            raise RecallFailure("seq-order")
        data = item.get("data", {})
        client, scope = data.get("client"), data.get("scope")
        if item["kind"] == "erasure":
            self._drop(item.get("erases"))
        elif (item["kind"] in INDEXED and item.get("blob") and isinstance(client, str)
              and isinstance(scope, str)):
            key = (client, scope)
            parts = [tuple(p) for p in item.get("parts") or []]
            found = set(record_terms(parts))
            if found:
                rows = self.postings.setdefault(key, {})
                for t in found:
                    rows.setdefault(term_id(self.key, t), set()).add(item["id"])
            path = data.get("path")
            self.docs[item["id"]] = {"seq": seq, "kind": item["kind"],
                                     "path": path if isinstance(path, str) else None, "scope": key}
        self.seq = seq

    def _drop(self, rid):
        doc = self.docs.pop(rid, None)
        if doc is None:
            return
        rows = self.postings.get(doc["scope"], {})
        for t in list(rows):
            rows[t].discard(rid)
            if not rows[t]:
                del rows[t]
        if not rows:
            self.postings.pop(doc["scope"], None)

    def lookup(self, scope, term):
        """The records of the scope holding the term, or None."""
        return self.postings.get(scope, {}).get(term_id(self.key, term))

    def bytes(self):
        """The index's bytes (section 2.3), as ASCII text."""
        out = [INDEX_FORMAT, f"normaliser {NORMALISER}", f"text-view {match.TEXT_VIEW_VERSION}",
               f"lowercase {LOWERCASE}", f"seq {self.seq}"]
        for rid in sorted(self.docs):
            d = self.docs[rid]
            out.append(f"doc {rid} {d['seq']} {d['kind']} {d['path'] or '-'} {d['scope'][0]} {d['scope'][1]}")
        for scope in sorted(self.postings):
            for t in sorted(self.postings[scope]):
                out.append(" ".join(["term", scope[0], scope[1], t] + sorted(self.postings[scope][t])))
        return "".join(line + "\n" for line in out)


    def saved(self):
        """The index as it is saved (section 2.3a), as ASCII text: the
        identity lines under the saved form's id, each record once, by id,
        then each scope holding rows and its rows. A row names its records
        by their place among the record lines, counted from 0: the first
        one's place, then each later place less the one before it."""
        out = [SAVED_FORMAT, f"normaliser {NORMALISER}", f"text-view {match.TEXT_VIEW_VERSION}",
               f"lowercase {LOWERCASE}", f"seq {self.seq}"]
        place = {}
        for rid in sorted(self.docs):
            d = self.docs[rid]
            place[rid] = len(place)
            out.append(f"doc {rid} {d['seq']} {d['kind']} {d['path'] or '-'} {d['scope'][0]} {d['scope'][1]}")
        for scope in sorted(self.postings):
            out.append(f"scope {scope[0]} {scope[1]}")
            for t in sorted(self.postings[scope]):
                places = sorted(place[rid] for rid in self.postings[scope][t])
                gaps = [places[0]] + [b - a for a, b in zip(places, places[1:])]
                out.append(" ".join(["term", t] + [str(g) for g in gaps]))
        return "".join(line + "\n" for line in out)


def index_bytes(key, items):
    """The bytes of the index of these items, applied in order."""
    ix = Index(key)
    for item in items:
        ix.apply(item)
    return ix.bytes()


# ---------------------------------------------------------------------------
# Section 3: the query


def _cites(text):
    """k, or the refusal of a `cites` that is not a canonical decimal or is
    above 16."""
    if not (isinstance(text, str) and text and text.isascii() and text.isdigit()) or (
            len(text) > 1 and text[0] == "0"):
        return "bad-cites"
    return int(text) if int(text) <= CITES else "cites-above-16"


def refusals(query):
    """Every refusal of {limit, cites?}, in REFUSALS order."""
    out = []
    limit = int(query.get("limit", str(LIMIT)))
    if limit == 0:
        out.append("limit-zero")
    if limit > LIMIT:
        out.append("limit-above-20")
    if query.get("cites") is not None:
        k = _cites(query["cites"])
        if isinstance(k, str):
            out.append(k)
    return out


def known_mode(address):
    """The category an address names when it is a known place for a query:
    a mode, since every call passes no open pair, trio or kind, and the core
    is never a place. None otherwise."""
    c = place.parse_category(address)
    if c is None or len(c) != 1 or not 1 <= c[0] <= 6:
        return None
    return c


def _lineage(c):
    return [c[:n] for n in range(1, len(c) + 1)]


def filter_matches(query, c):
    """Whether a candidate passes the query's place, includes and cites
    filters (section 3.3); none when either filter is unknown."""
    at = place.parse_category(c["place"]) if c.get("place") is not None else None
    if query.get("place") is not None:
        x = known_mode(query["place"])
        if x is None or at is None or x not in _lineage(at):
            return False
    if query.get("includes") is not None:
        m = known_mode(query["includes"])
        if m is None or at is None:
            return False
        blocks = [at] + [place.parse_category(a) for a in c.get("also", [])]
        mode = place.MODES[m[0] - 1]
        if not any(b is not None and mode in place.modes_of(b) for b in blocks):
            return False
    k = _cites(query["cites"]) if query.get("cites") is not None else 0
    k = k if isinstance(k, int) else 0
    return int(c.get("citations", "0")) >= k


# ---------------------------------------------------------------------------
# Sections 4 and 5: order, verification and the answer


def _order(c):
    t = grades.tier(c["grade"])
    return (-(t if t is not None else -1), c["record"].encode("utf-8"))


def why(c, of):
    """A hit's why tokens, through the one template."""
    out = []
    if c.get("place") is not None:
        out.append(f"under {c['place']}")
    out += [f"terms {c['terms']} of {of}", f"grade {c['grade']}", f"score {c['score']}"]
    return out


def batch(search, cands, matches, verified):
    """The recall set's batch (decide contract, section 6.1)."""
    query = {"out_of_scope": False, "unknown_terms": int(search["unknown"]) > 0}
    for name in ("place", "includes"):
        if search.get(name) is not None:
            query[name] = search[name]
    records = []
    for c in cands:
        r = {"id": c["record"], "seq": c["seq"], "kind": c["kind"]}
        if c.get("path") is not None:
            r["path"] = c["path"]
        if c.get("matched") is not None:
            r["matched"] = c["matched"]
        r.update({"written": c["written"], "grade": c["grade"], "ticks": c["ticks"],
                  "erased": c["erased"], "withdrawn": c["withdrawn"], "in_scope": True, "matches": matches[c["record"]],
                  "verifies": verified.get(c["record"]) is True})
        records.append(r)
    return {"read_seq": search["read"], "now": search["now"], "open": [], "query": query,
            "records": records}


def answer(search, cands, fails=()):
    """The answer to a search (sections 4 and 5): {hits: [{record, why}],
    abstain, why_not, unknown, checked}. `fails` names the records whose
    check through the vault fails; every other record verifies."""
    w = decide.decay_windows()
    now = int(search["now"])
    limit = int(search["limit"])
    # A record written in a period after the caller's is skipped before
    # the batch: it is not checked, and is in no hit, why or why_not.
    cands = [c for c in cands if int(c["written"]) <= now]
    matches, eligible = {}, []
    for c in cands:
        states = decide.recall_states(c["grade"], now - int(c["written"]), int(c["ticks"]),
                                      c.get("matched"), c["erased"], c["withdrawn"], w)
        m = filter_matches(search, c)
        matches[c["record"]] = m
        if m and not states:
            eligible.append(c)
    eligible.sort(key=_order)
    checked, verified, passed = [], {}, 0
    for c in eligible:
        if passed == limit:
            break
        ok = c["record"] not in fails
        checked.append(c["record"])
        verified[c["record"]] = ok
        passed += ok
    out = decide.decide_recall(batch(search, cands, matches, verified))
    decision = out["decision"]
    result = {r["record"]: r for r in decision["records"]}
    hits = [{"record": c["record"], "why": why(c, search["of"])}
            for c in eligible if result[c["record"]]["result"] == "hit"]
    why_not = list(decision["reasons"])
    skipped = set()
    for c in cands:
        r = result[c["record"]]
        if matches[c["record"]] and r["result"] == "skipped":
            skipped.update(r["by"])
    why_not += [s for s in SKIPS if s in skipped]
    return {"hits": hits, "abstain": decision["abstain"], "why_not": why_not,
            "unknown": search["unknown"], "checked": checked}


# ---------------------------------------------------------------------------
# Section 6: the lookup


def recall_terms(ix, scope, text):
    """A query's distinct terms in first-occurrence order, each with the
    records of the scope holding it, or None when the scope does not know
    it."""
    seen = []
    for t in terms(text):
        if t not in seen:
            seen.append(t)
    return [(t, ix.lookup(scope, t)) for t in seen]


# ---------------------------------------------------------------------------
# Section 7: the use fact


def use_record(caller, now, hits):
    """The use record of a call answered at the caller's clock `now`: the
    session as subject, the service as actor, and inline the client, the
    call and the hits' ids. Never the query's words."""
    return {
        "kind": "use",
        "subject": {"type": "session", "key": caller["session"]},
        "actor": {"kind": "service", "id": profile.SERVICE},
        "at": profile.deterministic_at(profile.parse_at(now)),
        "prev": [],
        "content": {"inline": {"client": caller["client"], "call": "recall", "hits": sorted(set(hits)),
                               "inferred": []}},
        "data": {},
    }


def use_fact(caller, now, hits):
    """(id, canonical text) of the use record, sealed and checked."""
    record = use_record(caller, now, hits)
    rid, text = profile.seal(record)
    found = profile.problems(profile.to_object(record))
    if found:
        raise RecallFailure("bad-caller")
    return rid, text
