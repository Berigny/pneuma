"""Trial of affected properties. A display score never enters this module."""
from dataclasses import replace
import re

import claim_scope
import speech
import transfer


# Physical placement can change a location. It cannot itself change the
# observed colour or dimensions of a different item. Preserve unspecified
# properties and any mention of the target name, value or property.
_STABLE = {"colour", "color", "symbol", "code", "emblem", "pattern", "ink", "finish",
           "material", "width", "depth", "height", "length", "size", "shape", "fabric"}
_NP = r"(?:the |a |an |its |their own )(?:[a-z]+ ){0,3}[a-z]+"
_MOTION = re.compile(
    rf"(?:(?:group|put|hang|slide|stack|sort|carry|move|place|file|lay|return) "
    rf"(?P<object>{_NP})(?: back)? (?:on|in|under|into|by|beside|onto) (?:{_NP}|[a-z]+)"
    rf"|sweep (?P<surface>{_NP}) before closing {_NP}"
    rf"|(?P<scene>{_NP}) (?:is|are) (?:back )?(?:by|beside|on|in) {_NP}"
    rf"|(?P<clear>{_NP}) (?:is|are) clear enough to take {_NP})\.", re.I)
_DANGER = re.compile(
    r"\b(?:all|every|each|other|same|not|but|and|or|instead|it|they|this|that|those|them|"
    r"from|value|chosen|forgot|wrong|earlier|new|answer|statement|claim|decision|"
    r"retracted|ignore|false|prior|last|previous|change|correct|obsolete|withdrawn|"
    r"revision|replacement|discard|reject|error|correction|different|as|except|unless)\b", re.I)


def _follow(act):
    # Reuse the checked name, place and literal reader. Preserve the actual
    # field and the offsets into the *original* source.
    if act.kind != "unresolved" or not act.text.startswith("My follow-on "):
        return act
    normalized = act.text.replace("My follow-on ", "My next ", 1)
    report = speech._report(act.source, normalized, transfer._field)
    if not report or report.kind != "assertion" or not report.claim.field.startswith("next "):
        return act
    claim = replace(report.claim, field="follow-on " + report.claim.field[5:])
    span = tuple(i+len(act.text)-len(normalized) for i in report.span)
    if act.text[slice(*span)] != report.value:
        raise ValueError("missing original quote")
    return replace(report, text=act.text, claim=claim, span=span)


def read(rows):
    return [_follow(a) for a in transfer.read(rows)]


def matches(question, key):
    if transfer.matches(question, key):
        return True
    # Check two roles in the same order, even for questions beginning with
    # a location. Preserve every attribute word, especially before a change.
    text = question.lower().replace("’", "'")
    name, place = re.escape(key.name), re.escape(key.place)
    field = re.escape(key.field)
    if key.field.startswith("preferred "):
        obj = re.escape(key.field[10:])
        ask = rf"(?:which|what) {obj} do i (?:like using|prefer)"
        return bool(re.fullmatch(
            rf"(?:{ask} for {name} in {place}|for {name} in {place}, {ask})(?: now)?\?", text))
    if key.field.startswith("next "):
        obj = re.escape(key.field[5:])
        return bool(re.fullmatch(
            rf"(?:which|what) {obj} did i (?:queue|set up next) for {name} in {place}\?", text))
    return bool(re.fullmatch(rf"what is my {field} for {name} in {place} right now\?", text))


def _bound_doubt(text, other):
    # The concern and the following question must both point to the same
    # independently known subject. Never strip just the question prefix.
    name, field, place = map(re.escape, (other.name, other.field, other.place))
    head = re.escape(other.field.split()[-1])
    return bool(re.fullmatch(
        rf"i (?:may|might) have (?:(?:copied|used) the spare [a-z]+ for {name}"
        rf"|copied {name}'s {head} from the wrong [a-z]+)"
        rf"(?:, so |\. )what(?:'s| is) (?:my|its) {field}(?: for {name})? in {place}\?",
        text.lower().replace("’", "'")))


def reason(act, key, known, values):
    if act.claim:
        other = act.claim
        left, right = key.field.split(), other.field.split()
        if (act.kind in claim_scope.POSITIVE and len(left) >= 3 and len(right) >= 3
                and other.name == key.name and other.place == key.place
                and left[:-2] == right[:-2] and left[-2] != right[-2]
                and {left[-1], right[-1]} <= _STABLE
                and not claim_scope.family(left[-1]) & claim_scope.family(right[-1])):
            return "distinct component and property"
        return None
    text = act.text
    tokens = set(speech.words(text))
    if key.name in tokens or any(set(speech.words(v)) <= tokens for v in values):
        return None
    if act.kind == "uncertainty":
        candidates = {k for k in known if k.name in tokens and _bound_doubt(text, k)}
        if len(candidates) == 1 and next(iter(candidates)).name != key.name:
            return "objection names another known subject"
        if (re.fullmatch(r"I haven't chosen which [A-Z][a-z]+ [a-z]+ to [a-z]+ first\.", text)
                and not claim_scope.family(key.field) & tokens and key.field.split()[-1] in _STABLE):
            return "unrelated order undecided"
        return None
    if (act.kind not in ("handling", "narration", "instruction", "unresolved")
            or _DANGER.search(text) or speech._STOP.search(text)
            or speech._DOUBT.search(text) or speech._CHANGE.search(text)):
        return None
    prop = key.field.split()[-1]
    if key.field.startswith("preferred ") and _MOTION.fullmatch(text):
        # Moving a plural collection by itself does not express a preference.
        # Keep changes involving a named target, literal value or explicit choice.
        if not re.search(r"\b(?:prefer\w*|choice|select\w*|favo[u]?rite|pick\w*|chos\w*)\b", text, re.I):
            return "physical placement without preference"
    if prop in _STABLE and not claim_scope.family(prop) & tokens:
        motion = _MOTION.fullmatch(text)
        if motion:
            direct = next(group for group in motion.groups() if group)
            if not (set(speech.words(direct)) & claim_scope.family(key.field)) or (
                    motion["scene"] or motion["clear"]):
                return "physical action outside property"
    if not (claim_scope.family(key.field) & tokens) and not key.field.startswith(("next ", "follow-on ")):
        if re.fullmatch(r"I can start with the [a-z]+ now\.|Both [a-z]+ are on the schedule\.", text):
            return "activity without revision"
    return None


def affects(act, key, known, values):
    return (transfer.affects(act, key, known, values)
            and reason(act, key, known, values) is None)
