"""Experimental property proposals over a checked project catalogue.

The vocabulary is a retrieval aid developed with the first history panel.
It never sets a place, supplies a missing witness or resolves a conflict.
"""
from collections import defaultdict
import re
from recursive_reader import Reading, STATES, check_path, question_terms, registry, words


# Ordinary query alternatives. Keep differences such as shell/handle and
# closing/opening in the field, even where a shared noun suggests both.
GROUPS = (
    "colour color hue shade", "weight heavy mass", "height high tall",
    "length long", "width wide", "depth deep", "diameter thickness thick",
    "direction way", "duration interval long", "capacity volume hold many much",
    "lining lined", "closure fasten close", "entrance enter entry",
    "opening open", "closing close", "closed shut", "coating coat",
    "start begin beginning", "end finish", "late delayed", "cooling cool",
    "sound chime noise", "number count many", "time day when",
    "location where place point", "made material", "shape shaped",
    "price cost", "spacing apart distance", "name called", "speed fast",
)
CUES = defaultdict(set)
for group in GROUPS:
    for token in group.split():
        CUES[token].update(group.split())


def strength(terms, field):
    return sum(3 if word in terms else int(bool(CUES.get(word, set()) & terms))
               for word in field)


def identify(terms, labels, chains):
    """Propose names, using the parent as a qualifier for shared children."""
    hits = {key: max((len(label) for label in names if label <= terms), default=0)
            for key, names in labels.items()}
    full = {k for k in hits if hits[k]}
    for key, names in labels.items():
        # A single name fragment can propose an omitted qualifier only
        # in a named branch. Keep rivals until context distinguishes them.
        if hits[key] or not any(hits[k] for k in chains[key][:-1]):
            continue
        inherited = set().union(*(label for k in chains[key][:-1] for label in labels[k]))
        occupied = set().union(*(label for k in full if chains[k][:-1] == chains[key][:-1]
                                 for label in labels[k] if label <= terms))
        if any((label - inherited - occupied) & terms for label in names):
            hits[key] = 1

    def support(key):
        return hits[key], sum(hits[k] for k in chains[key][:-1])

    named = {key for key in labels if hits[key]}
    return {key for key in named if not any(
        other != key and support(other) > support(key)
        and any(a <= b for a in labels[key] for b in labels[other])
        and key not in chains[other] for other in named)}


def propose(text, labels, chains, slots):
    terms = question_terms(text)
    named = identify(terms, labels, chains)
    join = bool(terms & {"and", "both", "each", "between", "versus", "respectively"})
    # Shared noun with an explicit plural request, or contrasting
    # qualifiers when the property supplies the shared noun.
    if join and not named:
        # An omitted name needs two distinct qualifiers in a shared
        # family. Competing parent/child pairs remain unresolved.
        families = defaultdict(set)
        for k, names in labels.items():
            if any(label & terms for label in names):
                families[chains[k][:-1]].add(k)
        pairs = [keys for keys in families.values() if len(keys) >= 2]
        if len(pairs) == 1:
            named = pairs[0]
    elif terms & {"both", "each"}:
        siblings = {(chains[k][:-1], token) for k in named
                    for label in labels[k] for token in label & terms}
        named |= {k for k in labels for label in labels[k] for token in label & terms
                  if (chains[k][:-1], token) in siblings}
    if not named or "or" in terms:
        return (), "ambiguous" if named else "missing-name"

    ancestors = {a for k in named for a in chains[k][:-1]}
    leaves = named - ancestors
    if len(leaves) > (2 if join else 1):
        return (), "ambiguous"
    qualifiers = {k: set().union(*labels[k]) for k in labels}
    if len(leaves) == 2:
        a, b = leaves
        if any((qualifiers[key] - qualifiers[other]).isdisjoint(terms)
               for key, other in ((a, b), (b, a))) and not (
                   qualifiers[a] != qualifiers[b] and terms & {"both", "each"}):
            return (), "ambiguous"
    # A parent is a possible second request. It cannot silently stand in
    # for the property of a named child.
    subjects = named if join and len(leaves) == 1 else leaves
    # Bind explicit sides before comparing properties. If the request
    # names only one object after a pair of properties, keep both there.
    clauses = [question_terms(c) for c in re.split(r"\band\b", text, flags=re.I)]
    local = {}
    if join and len(leaves) == 1 and len(clauses) == 2:
        leaf = next(iter(leaves))
        inherited = set().union(*(qualifiers[k] for k in chains[leaf][:-1]))
        markers = qualifiers[leaf] - inherited
        binds = [bool(terms_here & markers) for terms_here in clauses]
        if sum(binds) == 1:
            child = binds.index(True)
            other = clauses[1-child]
            if not other & (inherited | {"itself"}):
                subjects = leaves
            elif "respectively" not in terms and all(
                    any(strength(side, field - qualifiers[k]) for k, field in slots if k in subjects)
                    for side in clauses):
                local[leaf] = clauses[child]
                local.update((k, other) for k in subjects - leaves)

    options = []
    for key, field in slots:
        if key not in subjects:
            continue
        # "Badge" in "badge colour" alone cannot support the field.
        residual = field - qualifiers[key]
        score = strength(local.get(key, terms), residual)
        if score:
            options.append((key, field, score))
    take = 2 if join and len({k for k, _, _ in options}) == 1 else 1
    chosen = []
    for key in sorted(subjects):
        ranked = sorted(((score, field) for k, field, score in options if k == key),
                        key=lambda item: (-item[0], sorted(item[1])))
        if not ranked:
            if key in leaves:
                return (), "missing-role"
            continue
        if len(ranked) > take and ranked[take][0] == ranked[take-1][0]:
            return (), "ambiguous-role"
        chosen.extend((key, field) for _, field in ranked[:take])
    if len(chosen) != (2 if join else 1):
        return (), "incomplete-request"
    return chosen, "proposed"


def read(text, subjects, claims, mode="walk", *, blocked=()):
    if mode not in {"role", "walk"}:
        raise ValueError("unknown reader")
    try:
        labels, chains = registry(subjects)
    except ValueError:
        return Reading(reason="invalid-parent")
    slots = defaultdict(list)
    for i, row in enumerate(claims):
        field = frozenset(words(row["attribute"]))
        if not field or row["subject"] not in labels or row["state"] not in STATES:
            return Reading(reason="unknown-state")
        slots[row["subject"], field].append(i)
    requested, reason = propose(text, labels, chains, slots)
    if not requested:
        return Reading(reason=reason)

    records, walks = [], []
    for key, field in requested:
        rows = slots[key, field]
        live = [i for i in rows if claims[i]["state"] == "live"]
        doubt = any(claims[i]["state"] not in {"live", "superseded"} for i in rows)
        if mode == "walk":
            result = check_path(chains[key], source=bool(live),
                                doubt=doubt or len(live) > 1, blocked=blocked)
            walks.append(result)
            if not result["allowed"]:
                continue
        if len(live) == 1:
            records.append(live[0])
    if len(records) != len(requested):
        return Reading(reason="incomplete", traces=tuple(walks))
    return Reading(tuple(sorted(records)), "selected", tuple(walks))
