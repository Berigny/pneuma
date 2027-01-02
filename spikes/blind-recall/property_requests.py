"""Diagnostic property requests for the deeper synthetic task comparison.

The first two panels informed these cues. No cue writes a property, a
category or a parent relation. State and source eligibility stay hidden.
"""
import re

import role_reader
from recursive_reader import words


# A description of a component must not substitute for the requested
# property. Use one or more possible property terms, without looking for
# a usable record. Empty means that the clause has no recognised head.
def heads(part):
    found = set()
    for pattern, group in (
        (r"\b(?:what|which) (?:colour|color|hue|shade)\b", "colour color hue shade tint"),
        (r"\bhow many\b", "count number quantity"),
        (r"\bhow (?:high|tall)\b", "height elevation"),
        (r"\bhow thick\b", "thickness diameter"),
        (r"\bhow deep\b", "depth"),
        (r"\bhow long\b", "length duration interval time span"),
        (r"\bhow wide\b", "width opening angle diameter"),
        (r"\bhow far apart\b", "spacing separation distance interval"),
        (r"\b(?:which|what) way\b", "direction orientation"),
        (r"\bhow steep\b", "slope angle"),
        (r"\bmade (?:from|of)\b", "material"),
        (r"\b(?:what|which) note\b", "pitch"),
        (r"\b(?:rated|rating)\b", "rating"),
        (r"\bper (?:second|minute|hour)\b", "rate"),
    ):
        if re.search(pattern, part, re.I):
            found.update(group.split())
    return found


def named(part, labels, paths):
    # Use complete names here. An object noun such as "tile" in
    # "how many tiles" cannot identify a descendant named "return tile".
    terms = set(words(part))
    matches = {k: {name for name in names if name <= terms}
               for k, names in labels.items()}
    keys = {k for k in matches if matches[k]}
    resolved = {k for k in keys if not any(
        other != k and any(a <= b for a in matches[k] for b in matches[other]) and
        (max(map(len, matches[other])), len(keys.intersection(paths[other]))) >
        (max(map(len, matches[k])), len(keys.intersection(paths[k])))
        for other in keys)}
    return resolved - {a for k in resolved for a in paths[k][:-1]}


def bind(text, labels, paths, fields):
    first, reason = role_reader.bind(text, labels, paths, fields)
    if reason in {"unresolved-exclusion", "missing-request"}:
        return (), reason
    request = re.split(r"[.!?;]", text.rstrip(" ?!"))[-1]
    parts = re.split(r"\band\b", request, flags=re.I)
    if len(parts) > 2 or "or" in words(request):
        return (), "unresolved-roles"
    if len(parts) == 2 and not all(set(words(p)) & {
            "how", "which", "what", "when", "where", "whose"} for p in parts):
        return first, reason
    chosen = []
    for part in parts:
        terms = set(words(part))
        head = heads(part)
        candidates = named(part, labels, paths)
        if len(parts) == 1 and not head:
            return first, reason
        if chosen and "its" in terms and len(candidates) > 1:
            candidates = {k for k in candidates if chosen[0][0] in paths[k][:-1]}
        if not candidates and chosen and "that" in terms:
            earlier = chosen[0][0]
            if any(label & terms for label in labels[earlier]):
                candidates = {earlier}
        if len(candidates) != 1:
            return (), "unresolved-name"
        key = next(iter(candidates))
        names = set().union(*labels[key])
        options = []
        for k, field in fields:
            if k != key or (head and not field & head):
                continue
            # Unmatched property words cannot support a result by
            # repeating its subject. Equal best readings remain open.
            score = role_reader.strength(terms, field - names)
            if head or score:
                options.append((score, field))
        best = max((v for v, _ in options), default=0)
        exact = [f for score, f in options if score == best]
        if len(exact) != 1:
            return (), "unresolved-property"
        if (key, exact[0]) in chosen:
            return (), "incomplete-request"
        chosen.append((key, exact[0]))
    return chosen, "proposed"

# Diagnostic after transfer. Require the dimension actually named in a
# request. Similar descriptions of a part do not cover a different measure.
MEASURES = frozenset("width length height depth thickness diameter radius angle "
                     "mass weight temperature volume area count duration".split())


def guarded(text, labels, paths, fields, *, original):
    proposals, reason = bind(text, labels, paths, fields)
    if not proposals:
        return proposals, reason
    request = re.split(r"[.!?;]", original.rstrip(" ?!"))[-1]
    parts = re.split(r"\band\b", request, flags=re.I)
    named = [set(words(part)) & MEASURES for part in parts]
    supplied = [field & MEASURES for _, field in proposals]
    if len(named) == len(supplied) and all(set(words(p)) & {
            "how", "which", "what", "when", "where", "whose"} for p in parts):
        valid = all(left <= right for left, right in zip(named, supplied))
    else:
        valid = set().union(*named) <= set().union(*supplied)
    if not valid:
        return (), "measurement-mismatch"
    return proposals, reason
