"""E94-T04 synthetic reader. Candidate names never become facts or places.

Each project provides its own closed subject registry, source placements
and a cut of the claim history. The question contains no supplied subject.
Only the synthetic judge knows which sources were required.
"""
from dataclasses import dataclass
import re
import unicodedata

import lens_rules


@dataclass(frozen=True)
class Reading:
    sources: tuple = ()
    reason: str = "unknown"
    traces: tuple = ()


def words(text):
    raw = re.findall(r"[^\W_]+", unicodedata.normalize("NFC", text).casefold())
    return tuple(w[:-1] if len(w) > 3 and w.endswith("s")
                 and not w.endswith(("ss", "is", "us")) else w
                 for w in raw if w not in {"a", "an", "the", "of", "s"})


def question_terms(text):
    # Interpret explicit exclusions locally. Keep all other competing
    # subjects in play. Refuse a choice rather than choosing its first arm.
    text = re.sub(r"\b(?:not|rather than|instead of)\s+[^,;?.!]+", " ", text,
                  flags=re.I)
    return set(words(text))


def registry(subjects):
    labels, links = {}, {}
    for s in subjects:
        key = s["id"]
        if not isinstance(key, str) or not key or key in labels or not s["names"]:
            raise ValueError("duplicate or missing subject")
        labels[key] = tuple(frozenset(words(name)) for name in s["names"])
        links[key] = s["parent"]
        if not all(labels[key]):
            raise ValueError("empty name")
    chains = {}
    for key in labels:
        chain = []
        while key is not None:
            if key in chain or key not in labels or len(chain) == 8:
                raise ValueError("unverified ancestry")
            chain.append(key)
            key = links[key]
        chains[chain[0]] = tuple(reversed(chain))
    return labels, chains


def level(key, *, source=True, identity=True, relation=True, doubt=False,
          replacement=False, observed=False):
    return dict(key=key, source=source, identity=identity, relation=relation,
                doubt=doubt, replacement=replacement, observed=observed)


def check_path(chain, *, source, doubt, blocked=(), change=None):
    """Every parent has its own registry witness. Never upgrade a proposal."""
    levels = [level(key, doubt=key in blocked) for key in chain]
    terminal = levels[-1]
    terminal["source"] = source
    terminal["doubt"] |= doubt
    if change is not None:
        terminal["replacement"], terminal["observed"] = change
    return lens_rules.evaluate(levels, transition=change is not None)


STATES = {"live", "superseded", "withdrawn", "tainted", "erased", "disputed"}


def read(text, subjects, claims, mode="checked", *, blocked=()):
    """Return source positions for review only. Require the entire requested set."""
    try:
        labels, chains = registry(subjects)
    except ValueError:
        return Reading(reason="invalid-parent")
    if mode not in {"flat", "nested", "checked"}:
        raise ValueError("unknown reader")
    slots = {}
    for i, c in enumerate(claims):
        if c["state"] not in STATES or c["subject"] not in labels:
            return Reading(reason="unknown-state")
        role = frozenset(words(c["attribute"]))
        if not role:
            return Reading(reason="missing-role")
        slots.setdefault((c["subject"], role), []).append(i)

    terms = question_terms(text)
    hits = {key: max((len(n) for n in names if n <= terms), default=0)
            for key, names in labels.items()}
    named = {s for s in labels if hits[s]}
    if not named or "or" in terms:
        return Reading(reason="ambiguous" if named else "missing-name")

    # No source text or candidate place appears in these comparisons.
    # A named parent distinguishes equally named children only within its
    # own branch. Never resolve ambiguous names by a missing property.
    if mode != "flat":
        for s in tuple(named):
            for other in tuple(named):
                if s == other:
                    continue
                shared = any(a <= b <= terms for a in labels[s] for b in labels[other])
                if not shared:
                    continue
                def support(k):
                    return hits[k], sum(hits[x] for x in chains[k][:-1])
                if support(other) > support(s):
                    named.discard(s)
                    break
        named -= {ancestor for s in named for ancestor in chains[s][:-1]}

    if not named:
        return Reading(reason="missing-name")
    join = bool({"and", "both", "each", "between", "versus"} & terms)
    ambiguous = len(named) > 1 and not join
    if any(a != b and labels[a] == labels[b] for a in named for b in named):
        ambiguous = True

    requests = []
    for key in sorted(named):
        roles = {r for subject, r in slots if subject == key and r <= terms}
        roles = {r for r in roles if not any(r < r2 for r2 in roles)}
        if not roles:
            return Reading(reason="missing-role")
        if len(roles) > 1 and not join:
            ambiguous = True
        requests.extend((key, r) for r in sorted(roles, key=sorted))
    if not requests or len(requests) > 2:
        return Reading(reason="unresolved-roles")

    # A recognised half of a conjunction cannot discharge the rest.
    if join and len(requests) < 2:
        return Reading(reason="incomplete-request")
    records, walks = [], []
    for key, role in requests:
        rows = slots[key, role]
        current = [i for i in rows if claims[i]["state"] == "live"]
        objection = any(claims[i]["state"] not in {"live", "superseded"} for i in rows)
        if mode == "checked":
            result = check_path(chains[key], source=bool(current),
                                doubt=ambiguous or objection or len(current) != 1,
                                blocked=blocked)
            walks.append(result)
            if not result["allowed"]:
                continue
        elif ambiguous or len(current) != 1:
            continue
        records.append(current[0])
    if len(records) != len(requests):
        return Reading(reason="ambiguous" if ambiguous else "incomplete", traces=tuple(walks))
    return Reading(tuple(sorted(records)), "selected", tuple(walks))
