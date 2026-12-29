"""Decide scope on the original ordered acts. Models cannot remove objections."""
import re

import field_links
import lens_rules
import live_chain
import phrasing
import relevance
import speech

POSITIVE = {"assertion": "assert", "confirmation": "confirm", "correction": "correct"}
_GROUPS = ({"colour", "color", "shade", "tint", "hue"}, {"code", "number", "identifier"},
           {"next", "step", "task", "action", "stage", "progress"},
           {"stock", "paper"}, {"length", "width", "height", "size", "dimension"})
_GENERIC = {"the", "my", "a", "an", "next", "preferred", "for", "of", "in"}
_REFERENCE = re.compile(r"^(?:it(?:'s| is| was)|that(?:'s| is| was)|this is|they are|"
                        r"i meant|the (?:last|earlier|previous|old) (?:one|answer|value))\b", re.I)
_CHANGE = re.compile(r"\b(?:chose|chose[n]|choose|choosing|prefer|picked|settled on|decided|"
                     r"set to|painted|repainted|new value|renamed|now|should be|must be|"
                     r"turns out|use .+ for|go with|differs|corresponds to)\b", re.I)


def family(field):
    words = set(speech.words(field)) - _GENERIC
    return words.union(*(group for group in _GROUPS if words & group))


def _separate(a, b):
    if a.name == b.place or a.place == b.name:
        return False
    if a.name != b.name:
        return True
    if a.place != b.place:
        first, second = set(a.place.split()), set(b.place.split())
        return not (first <= second or second <= first)
    first, _, attr = a.field.rpartition(" ")
    other, _, prop = b.field.rpartition(" ")
    if (first and first == other and attr != prop and
            {attr, prop} <= {"colour", "material", "capacity", "width", "height", "shape"}):
        return True
    if a.field in field_links._FIELDS and b.field in field_links._FIELDS:
        return field_links.separate(a.field, b.field)
    return not family(a.field).intersection(family(b.field))


def _other_explicit(act, key, known):
    # An unresolved objection needs a positive alternative attachment. A
    # foreign name alone never clears a retraction or a mixed sentence.
    tokens = set(speech.words(act.text))
    if key.name in tokens or re.search(r"[.!?].+\S|[;:]|\b(?:and|but|except|both|every|everything|all|also)\b", act.text, re.I):
        return False
    attached = [k for k in known if k.name in tokens and
                set(k.place.split()) <= tokens and family(k.field) & tokens]
    return bool(attached and all(_separate(k, key) for k in attached)
                and not family(key.field) & tokens)


def affects(act, key, known, values):
    if act.claim:
        if act.claim == key:
            return act.kind not in POSITIVE
        # A nonliteral tail might itself change another claim.
        if act.kind == "unresolved" and (
                speech._STOP.search(act.text) or speech._CHANGE.search(act.text)
                or speech._DOUBT.search(act.text) or re.search(r"\b(?:and|but|except)\b", act.text, re.I)):
            return True
        return not _separate(act.claim, key)

    text = act.text
    tokens = set(speech.words(text))
    same_name = key.name in tokens
    shared = family(key.field) & tokens
    refers = any(set(speech.words(value)) <= tokens for value in values)
    if act.kind in ("withdrawal", "correction", "uncertainty"):
        # A reference can point back beyond the named subject in this turn.
        if re.search(r"\b(?:it|this|those|these|them|what I said|my last answer)\b|"
                     r"\bthat (?:all )?(?:back|up|backwards|backward|reversed)\b", text, re.I):
            return True
        if (act.kind == "uncertainty" and not (same_name or shared or refers)
                and re.fullmatch(r"I haven't picked (?:a|an) [a-z]+ for that [a-z]+\.", text)):
            return False
        return refers or not _other_explicit(act, key, known)
    if act.kind == "unresolved":
        report = phrasing.read(text)
        if report and report["kind"] == "assert" and not (same_name or refers):
            if not shared:
                return False
            # A free-standing component report requires its own distinct
            # object. Shared property words alone cannot identify the owner.
            other = report["field"]
            left, right = key.field.split(), other.split()
            types = relevance._PROPERTY_OBJECTS
            if (not report["path"] and len(right) > 1 and len(left) > 1
                    and types.get(left[0], left[0]) != types.get(right[0], right[0])
                    and not (set(left) <= set(right) or set(right) <= set(left))
                    and not family("next step").intersection(left+right)
                    and not relevance._has_caution(text)):
                return False
        return True
    if act.kind == "request":
        # Plain lookups supply no facts. Presupposed changes and mixed
        # questions must not disappear as requests.
        return bool(re.search(r"\b(?:if|whether|before|after|since|until|still|why|"
                              r"wasn't|didn't|other|new|previous|former)\b", text, re.I)
                    and (same_name or shared or refers))
    if act.kind == "instruction" and not (same_name or shared or refers):
        # Handling a physical object does not restate a claim. Retractions,
        # revisions, uncertainty and compound acts have already been retained.
        if not re.search(r"\b(?:it|that|this|one|use|value|answer|decision|instruction)\b", text, re.I):
            return False
    if _REFERENCE.search(text) or _CHANGE.search(text):
        if not (same_name or shared or refers) and re.match(
                r"^I can (?:take|bring|move|carry|put|fold|stack) the [a-z ]+ now\.$", text):
            return False
        return True
    if same_name or refers:
        return True
    if shared:
        # A matching field can be challenged without repeating its name.
        return bool(set(key.field.split()) - _GENERIC <= tokens
                    or re.search(r"\b(?:is|was|are|were|has|had|needs|uses|use|should)\b", text, re.I))
    return False


def check(acts, key, *, historical=False, impact=affects):
    """A single current value, its exact witness and a checked replacement chain."""
    known, values = set(), set()
    for act in acts:
        if act.claim == key:
            values.update(x for x in (act.value, act.old) if x)
    chain, blocked, earlier, retired = [], [], set(), set()
    changed = False
    for act in acts:
        if impact(act, key, known, values):
            blocked.append(act.source)
        if act.claim and act.kind in POSITIVE:
            known.add(act.claim)
        if act.claim != key or act.kind not in POSITIVE:
            continue
        if act.kind == "correction":
            changed = True
            if earlier - retired != {act.old} or act.value == act.old:
                blocked.append(act.source)
            retired.add(act.old)
        if act.value in retired:
            blocked.append(act.source)
        earlier.add(act.value)
        chain.append((act.source, POSITIVE[act.kind], act.value, act.old))
    order = [pid for kind in ("confirm", "assert", "correct") for pid, role, _, _ in chain if role == kind]
    source = live_chain.select(chain, order)
    witness = next((a for a in acts if a.source == source), None)
    exact = bool(witness and witness.claim == key and witness.span and
                 witness.text[slice(*witness.span)] == witness.value)
    levels = [
        dict(key="scope", source=bool(chain), identity=bool(key.name and key.place),
             relation=bool(key.field), doubt=False, replacement=False, observed=False),
        dict(key="literal", source=exact, identity=source in order, relation=exact,
             doubt=bool(blocked or (historical and changed)),
             replacement=changed and not blocked, observed=changed and exact),
    ]
    result = lens_rules.evaluate(levels, transition=changed)
    if not result["allowed"] or not exact or blocked or (historical and changed):
        return None, blocked
    start, end = witness.span
    return dict(field=key.field, subject=key.name, attribute=key.field,
                scope=[dict(role="place", label=key.place), dict(role="subject", label=key.name)],
                value=witness.value, evidence=dict(id=source, start=start, end=end,
                                                  quote=witness.text[start:end])), blocked
