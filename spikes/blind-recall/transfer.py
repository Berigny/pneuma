"""Second reader. Keep the first reader available for paired replay."""
from dataclasses import replace
import re

import claim_scope
import meaning
import phrasing
import speech


def _field(text):
    if text.startswith("next ") and phrasing._phrase(text[5:]):
        return text
    return speech._field(text)


# No free tail after the object. Objections and mixed acts remain blocking.
_HANDLING = re.compile(
    r"(?:Please |please )?(?:group|slide|wipe|include|clean|wash|file|hang|roll|"
    r"separate|align|gather|wrap|tie|tuck|pin|place|carry|move|use|sort|put) "
    r"(?:the|a|an) (?:[a-z]+ ){0,3}[a-z]+"
    r"(?: back| by [a-z]+|(?: back)? (?:into|in|with|on|beside|for) "
    r"(?:the|their own) [a-z]+(?: [a-z]+){0,4}| and put it back in the [a-z]+)?\.", re.I)
_PRESERVE = re.compile(
    r"\b(?:not|actually|wrong|instead|new|old|everything|previous|earlier|unless|"
    r"value|answer|correc\w*|claim|decision|fact|different|invalid\w*|false|"
    r"ignore|discard|abandon|strike|reverse|expired|it|that|this|those|but|except|"
    r"to|is|are|was|were|must|should|and)\b", re.I)


def read(rows):
    revised = []
    for act in speech.read(rows):
        if not act.claim:
            report = speech._report(act.source, act.text, _field)
            if report:
                act = report
            elif act.kind in ("unresolved", "instruction") and _HANDLING.fullmatch(act.text):
                body = re.sub(r" and put it back in the [a-z]+\.$", "", act.text)
                if not _PRESERVE.search(body):
                    act = replace(act, kind="handling")
            elif act.kind == "unresolved" and re.fullmatch(
                    r"Both [a-z]+ are clear enough to [a-z]+\.", act.text):
                act = replace(act, kind="narration")
        revised.append(act)
    return revised


def affects(act, key, known, values):
    tokens = set(speech.words(act.text))
    if not (key.name in tokens or claim_scope.family(key.field) & tokens or
            any(set(speech.words(value)) <= tokens for value in values)):
        if act.kind == "handling":
            return False
        if act.kind == "narration" and re.fullmatch(
                r"The [a-z]+(?: [a-z]+)? is clear of the [a-z]+ now\.", act.text):
            return False
        if act.kind == "uncertainty" and re.fullmatch(
                r"I haven't (?:chosen|picked) (?:a|an) [a-z]+ for the [a-z]+ [a-z]+\.", act.text):
            return False
    if act.kind == "handling":
        return True
    return claim_scope.affects(act, key, known, values)


def _asks(body, field):
    if meaning._field_request(body, field):
        return True
    # A fronted property needs the entire object. Do not match only the
    # head noun, skip an extra modifier or infer the missing owner.
    obj, _, prop = field.rpartition(" ")
    if not obj:
        return False
    if obj == "preferred":
        return bool(re.fullmatch(rf"(?:what|which) {prop} do i (?:like to use|favour|favor)", body))
    if obj == "next":
        return bool(re.fullmatch(rf"(?:what|which) {prop} (?:comes next|did i queue up)", body))
    if re.fullmatch(rf"(?:what|which) {prop} did i (?:record|log|note|assign|use|pick|choose)"
                    rf"(?: for| on| to)? (?:the |my )?{re.escape(obj)}", body):
        return True
    adjective = {"width": "wide", "height": "tall", "length": "long", "depth": "deep"}.get(prop)
    return bool(adjective and re.fullmatch(
        rf"how {adjective} did i (?:record|log|measure) (?:the |my )?{re.escape(obj)}", body))


def matches(question, key):
    if meaning.matches(question, key):
        return True
    text = question.strip().casefold().replace("’", "'")
    if not re.fullmatch(r"(?:[^\W_]|[ ',])+[?]", text):
        return False
    body = " ".join(text[:-1].split()).replace(" color ", " colour ").removesuffix(" now")
    # Place and subject are separate roles. Only strip a subject anchor in
    # one of the licensed positions, never a word appearing incidentally.
    for place in (key.place, "the " + key.place):
        if body.endswith(" in " + place):
            rest = body.removesuffix(" in " + place)
        elif body.startswith("in " + place + ", "):
            rest = body.removeprefix("in " + place + ", ")
        else:
            continue
        for ending in (" for " + key.name, " marked " + key.name):
            if rest.endswith(ending) and _asks(rest.removesuffix(ending), key.field):
                return True
        possessive = " " + key.name + "'s "
        if rest.count(possessive) == 1 and _asks(rest.replace(possessive, " my "), key.field):
            return True
    return False
