"""E94 synthetic part and property proposals. Never reads claim states."""
import re
from property_requests import heads, named
from recursive_reader import words
from role_reader import strength
from request_units import compatible, DIMENSIONS, families


# Alternatives propose field labels only. They never identify a record.
CUES = (
    (r"\bper (?:second|minute|hour)\b", "rate"),
    (r"\bweigh(?:ed|s)?\b|\bhow heavy\b", "mass weight"),
    (r"\bhow (?:is|was|are|were)\b.*\battached\b", "attachment fastening"),
    (r"\barranged\b", "arrangement"),
    (r"\b(?:caption|wording|legend)\b", "caption wording legend"),
    (r"\bletters?\b", "lettering letter"),
    (r"\b(?:made|constructed) (?:of|from)\b|\bused to bind\b", "material"),
    (r"\bwhen\b", "time date day"),
    (r"\bhow (?:is|was)\b.*\bdrawn\b", "style pattern"),
    (r"\bhow (?:far|wide) apart\b", "spacing separation distance"),
    (r"\bhow (?:much|many)\b.*\bhold\b", "capacity volume"),
    (r"\bhow (?:much|many)\b.*\bweigh", "mass weight"),
    (r"\bhow (?:hot|cold)\b", "temperature"),
    (r"\bhow (?:steep|steeply)\b", "slope angle"),
    (r"\bhow (?:fast|quickly)\b", "speed rate"),
    (r"\bhow (?:tall|high)\b", "height elevation"),
)
NEGATIVE = r"\b(?:except|excluding|not|apart from|other than|rather than|instead of|without)\b"
EXCLUDE = NEGATIVE + r"|\bor\b"


def intent(text):
    terms = set(words(text))
    if "rated" in terms or "rating" in terms:
        # A rating request is distinct from a measured mass.
        return {"rating"}
    if "axle" in terms and "apart" in terms:
        return {"wheelbase", "spacing"}
    for pattern, names in CUES:
        if re.search(pattern, text, re.I):
            return set(names.split())
    explicit = terms & DIMENSIONS
    if explicit:
        return explicit
    return heads(text)


def names_for(text, labels, paths):
    direct = named(text, labels, paths)
    # Relative positions can complete a registered name. Keep the two
    # meanings separate when the registry actually contains both.
    expanded = re.sub(r"\blowest\b", "bottom", text, flags=re.I)
    expanded = re.sub(r"\blittle\b", "small", expanded, flags=re.I)
    expanded = re.sub(r"\bhighest\b", "top", expanded, flags=re.I)
    expanded = re.sub(r"\b(bottom|top) step\b", r"\1 tread", expanded, flags=re.I)
    matches = named(expanded, labels, paths) if expanded != text else set()
    combined = direct | matches
    return combined - {k for child in combined for k in paths[child][:-1]}


def identify(part, labels, paths, prior):
    found = names_for(part, labels, paths)
    terms = set(words(part))
    if len(found) == 1:
        return found
    if not found:
        # Allow a shortened root only when no sibling or descendant
        # shares the named noun. An activity word removed earlier cannot
        # provide the remaining noun.
        anchors = {k for k in labels for label in labels[k] if (label & terms)}
        if len(anchors) == 1 and len(paths[next(iter(anchors))]) == 1:
            return anchors
    if prior is None:
        return found
    if not found and "that" in terms and any(name & terms for name in labels[prior]):
        return {prior}
    if found and terms & {"it", "its", "that", "this"}:
        return {k for k in found if prior in paths[k][:-1]}
    if not found and terms & {"it", "its", "that", "this"}:
        # Follow a named child, without using a property to pick between
        # siblings. An unqualified "it" may refer to the same object.
        inherited = set().union(*labels[prior])
        children = {k for k in labels if paths[k][:-1] == paths[prior]
                    and any((name - inherited) & terms for name in labels[k])}
        if children:
            return children
        if "it" in terms:
            return {prior}
    return found


def resolve_part(text, labels, paths, prior):
    """Follow a named relation in the current clause or its antecedent."""
    found = names_for(text, labels, paths)
    if prior is None or len(found) == 1:
        return identify(text, labels, paths, prior)
    terms = set(words(text))
    if found:
        descendants = {k for k in found if prior in paths[k][:-1]}
        if len(descendants) == 1 and terms & {"that", "this", "it", "its", "itself"}:
            return descendants
        return found
    if terms & {"it", "its", "itself", "that", "this"}:
        # Identify the part or its parent by the referenced noun.
        related = {k for k in paths[prior] if any(terms & name for name in labels[k])}
        if len(related) == 1 and "its" not in terms:
            return related
        if len(related) > 1:
            return set()
        inherited = set().union(*labels[prior])
        children = {k for k in labels if paths[k][:-1] == paths[prior]
                    and any((name - inherited) & terms for name in labels[k])}
        if children:
            return children
        if terms & {"it", "its", "itself"}:
            return {prior}
    return identify(text, labels, paths, prior)


def property_head(part, terms):
    if re.search(r"\b(?:front to (?:the )?back|how far (?:back|down|in))\b", part, re.I):
        return {"depth"}
    if re.search(r"\bhow many\b.*\b(?:fit|sit|take|carry|hold|accommodate)\b", part, re.I):
        return {"capacity"}
    if re.search(r"\b(?:move|slide|pull|travel|stroke)\b", part, re.I) and (
            "far" in terms or "travel" in terms or "linear" in families(part)):
        return {"travel", "stroke"}
    if "gap" in terms:
        return {"gap", "clearance", "spacing"}
    if "pitch" in terms:
        return {"pitch"}
    if re.search(r"\bhow wide\b", part, re.I) and "angle" not in terms:
        return {"width", "opening"}
    return intent(part)


def choose(part, key, labels, fields, strict, separate):
    terms = set(words(part))
    names = set().union(*labels[key])
    request = property_head(part, terms - names) if separate else intent(part)
    cues = terms - names if separate else terms
    options = []
    for subject, field in fields:
        if key != subject or request and not request & field:
            continue
        score = strength(cues, field - names)
        if score or request:
            options.append((score, field))
    best = max((score for score, _ in options), default=0)
    candidates = [field for score, field in options if score == best]
    if len(candidates) != 1:
        return None
    field = candidates[0]
    if strict:
        # Check actual nouns against the chosen field, clause by clause.
        required = (terms - names) & DIMENSIONS
        if "rating" in field and "load" in field and terms & {"rated", "rating"}:
            required.discard("weight")
        if not required <= field or not compatible(part, field, motion=separate):
            return None
    return key, field


def parallel_children(parts, candidates, labels, paths):
    """Resolve a plural component under two named sibling containers.

    The child relationship must exist in the registry on both sides.
    Never substitute the container's own property for a missing child.
    """
    if len(parts) != 2 or any(len(group) != 1 for group in candidates):
        return None
    if re.search(r"\b(?:what|which|how|when|itself|its|whose)\b", parts[1], re.I):
        return None
    left, right = (next(iter(group)) for group in candidates)
    if len(paths[left]) < 2 or paths[left][:-2] != paths[right][:-1]:
        return None
    first = paths[left][-2]
    if right == first:
        return None
    plural = {w[:-1] for w in re.findall(r"\b[a-z]{3,}s\b", parts[0].lower())}
    named_part = set().union(*labels[left]) - set().union(*labels[first])
    common = named_part & plural
    if not common:
        return None
    def children(parent):
        return {k for k in paths if paths[k][:-1] == paths[parent]
                and any(name & common for name in labels[k])}
    if children(first) != {left}:
        return set()
    return children(right)


def bind(body, labels, paths, fields, *, strict, separate=False, paired=False):
    if re.search(EXCLUDE, body, re.I):
        return (), "unresolved-choice"
    sentences = re.split(r"[.!?;]", body.rstrip(" ?!"))
    request = sentences[-1].strip()
    if not request:
        return (), "missing-request"
    parts = re.split(r"\b(?:and|followed by|as well as)\b", request, flags=re.I)
    if len(parts) > 2:
        return (), "many-parts"
    prior = names_for(" ".join(sentences[:-1]), labels, paths)
    prior = next(iter(prior)) if len(prior) == 1 else None
    resolve = resolve_part if separate else identify
    candidates = [resolve(parts[0], labels, paths, prior)]
    if len(parts) == 2:
        left = next(iter(candidates[0])) if len(candidates[0]) == 1 else None
        candidates.append(resolve(parts[1], labels, paths, left))
        # One object may carry two independently requested fields.
        for i in range(2):
            if (not candidates[i] and len(candidates[1-i]) == 1 and intent(parts[i])
                    and not re.search(r"\b(?:other|another|second)\b", parts[i], re.I)):
                candidates[i] = candidates[1-i]
    parallel = parallel_children(parts, candidates, labels, paths) if paired else None
    if parallel is not None:
        candidates[1] = parallel
    if any(len(group) != 1 for group in candidates):
        return (), "unresolved-object"
    chosen = []
    for i, group in enumerate(candidates):
        key = next(iter(group))
        prop = choose(parts[i], key, labels, fields, strict, separate)
        if paired and prop:
            # A named instrument can contain a dimension noun. It cannot
            # answer an unrelated question simply by repeating that noun.
            tokens = words(parts[i])
            properties = prop[1] & DIMENSIONS
            name = set().union(*labels[key])
            if (properties and properties <= name
                    and not any(tokens.count(w) > 1 for w in properties)
                    and not heads(parts[i]) & properties):
                return (), "property-in-name"
        if not prop and len(parts) == 2 and group != candidates[1-i]:
            # Shared property on two named objects. An explicit second
            # question or unit must never borrow the first answer.
            if (not intent(parts[i]) and (not families(parts[i]) or (separate and len(families(parts[i])) == 1))
                    and not re.search(r"\b(?:how|what|which|when|where)\b", parts[i], re.I)):
                prop = choose(parts[1-i], key, labels, fields, strict, separate)
        if separate and prop and not compatible(parts[i], prop[1], motion=True):
            return (), "incompatible-unit"
        if not prop or prop in chosen:
            return (), "unresolved-property"
        chosen.append(prop)
    if parallel is not None and chosen[0][1] != chosen[1][1]:
        return (), "unresolved-comparison"
    return chosen, "proposed"
