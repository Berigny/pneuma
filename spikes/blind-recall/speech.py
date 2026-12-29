"""Speech acts for one synthetic speaker. Scope and release are checked separately."""
from dataclasses import dataclass
import re

import phrasing
import quantities
import relevance
import walk_trial


@dataclass(frozen=True, order=True)
class Claim:
    field: str
    name: str
    place: str


@dataclass(frozen=True)
class Act:
    source: str
    text: str
    kind: str
    claim: Claim | None = None
    value: str | None = None
    old: str | None = None
    span: tuple | None = None


# Values and identities must be literal. The two extra time-related field
# shapes are bounded here and do not relax the shared phrase parser.
_NAME = r"[^\W\d_]+"
_HEAD = (rf"(?P<field>[a-z]+(?: [a-z]+){{0,4}}) for (?P<name>{_NAME})"
         rf" in (?P<place>{_NAME}(?: {_NAME}){{0,2}}?)")
_REPORT = re.compile(
    rf"(?P<lead>My|I confirm (?:that )?my|I (?:changed|corrected|updated) my) {_HEAD}"
    r"(?:(?P<link> is not | is | might be | may be )|(?: changed)? from (?P<old>[^.,?!]+) to )"
    r"(?P<value>[^.,?!]+)\."
)
_STOP = re.compile(r"\b(?:withdraw\w*|withdrew|retract\w*|revoke\w*|rescind\w*|"
                   r"disregard|forget|ignore|erase\w*|delete\w*|cancel\w*|scratch|"
                   r"discard\w*|strike out|no longer|invalid\w*|drop my|"
                   r"(?:take|takes|taking|took|taken) (?:back|(?:it|that|this|those|these|"
                   r"what I said|(?:my|the) (?:(?:last|previous|earlier) )?"
                   r"(?:answer|statement|claim|choice|decision|comment|report)) (?:all )?back))\b", re.I)
_CHANGE = re.compile(r"\b(?:chang(?:e|ed|es)|switched|switching|instead|replace\w*|supersed\w*|"
                     r"correction|corrected|actually|switch to|update\w*|amend\w*|now use|meant|"
                     r"from now on|make that|revise\w*|use .+ rather than)\b", re.I)
_DOUBT = re.compile(r"\b(?:not|never|no|deny|denied|wrong|false|mistak\w*|unsure|"
                    r"uncertain\w*|unclear|possibly|perhaps|maybe|might|may|uncertain|"
                    r"mixed up|mix-up|confus\w*|cannot|doubt\w*|unconfirmed|tentative|"
                    r"questionable|check whether|not sure|what if|contradict\w*|"
                    r"lied|lying|fabricat\w*|invented|guessing|guessed|out of date|"
                    r"(?:got|had|have) (?:that|it|this|those|them) (?:all )?(?:backwards|backward|reversed)|"
                    r"(?:made|making|make) (?:that|it|this|those|them|the answer|the story) (?:all )?up"
                    r")\b|n['’]t\b", re.I)
_ASK = re.compile(r"(?:what(?:['’]s)?|who|which|why|how|where|when|remind|tell|"
                  r"can you|could you|would you|for|in)\b", re.I)
_COMMAND = re.compile(r"(?:please )?(?:put|leave|keep|place|arrange|lay|set|bring|return|"
                      r"line|check|move|fold|cut|mark|stack|bundle|hold|use|collect|"
                      r"store|carry|turn|sort|open|close|add|pack|write|label|take)\b", re.I)


def words(text):
    return tuple(re.findall(r"[^\W_]+", text.casefold().replace("’", "'")))


def _field(text):
    if text in {"next task", "next step", "next action", "next move", "next stage"}:
        return text
    if text.endswith(" day") and phrasing._phrase(text[:-4]):
        return text
    return phrasing._phrase(text)


def _literal(field, text):
    if not text or not phrasing._phrase(text) or relevance._has_caution(text):
        return False
    if quantities.measurement(field, text):
        return True
    parts = text.split()
    return (len(parts) <= 3 and not set(words(text)).intersection(
        {"withdraw", "retract", "revoked", "pending", "unsettled", "unknown",
         "provisional", "tbd", "either", "none", "unset", "unassigned", "missing"})
        and (len(parts) == 1 or all(p.istitle() for p in parts)))


def _report(source, text, field_reader=_field):
    found = _REPORT.fullmatch(text)
    if not found:
        return None
    field = field_reader(found["field"])
    # A leading title-cased place qualifier is bounded by the location
    # slot and the explicit predicate. Retain its full text in the key.
    if not (found["name"].istitle() and found["place"].istitle()):
        return None
    place = found["place"].removeprefix("Old ")
    if not field or not phrasing._phrase(found["name"]) or not phrasing._phrase(place):
        return None
    link, lead, old = found["link"], found["lead"], found["old"]
    if old is not None:
        if lead.startswith("I confirm") or (lead == "My") != (" changed from " in text):
            return None
        kind = "correction"
    elif lead.startswith("I confirm") and link == " is ":
        kind = "confirmation"
    elif lead != "My":
        return None
    else:
        kind = {" is ": "assertion", " is not ": "denial"}.get(link, "uncertainty")
    claim = Claim(field, found["name"].lower(), found["place"].lower())
    if not _literal(field, found["value"]) or old and not _literal(field, old):
        return Act(source, text, "unresolved", claim)
    return Act(source, text, kind, claim, found["value"], old, found.span("value"))


def classify(row):
    text, source = row["text"], row["id"]
    report = _report(source, text)
    if report:
        return report
    # Objections outrank the final question mark, including mixed turns.
    for pattern, kind in ((_STOP, "withdrawal"), (_CHANGE, "correction"), (_DOUBT, "uncertainty")):
        if pattern.search(text):
            return Act(source, text, kind)
    if re.search(r"[.!?].+\S|[\r\n;]", text):
        return Act(source, text, "unresolved")
    if re.search(r"\b(?:override|dispute|abandon|reverse|obsolete|expired|unreliable|"
                 r"untrue|incorrect|supposedly|allegedly|dubious|misread|misremembered|"
                 r"unverified|untrustworthy|reconsider|swapped|different now)\b", text, re.I):
        return Act(source, text, "unresolved")
    if text.endswith("?") and _ASK.match(text):
        return Act(source, text, "request")
    if _COMMAND.match(text):
        return Act(source, text, "instruction")
    if re.match(r"(?:My |I confirm |I use |I prefer |I choose |I chose )", text, re.I):
        return Act(source, text, "unresolved")
    if re.match(r"(?:I\b|we\b|the\b|a\b|an\b|our\b|it\b|there\b)", text, re.I):
        return Act(source, text, "narration")
    return Act(source, text, "unresolved")


def read(rows):
    if not walk_trial._cut(rows, [r["id"] for r in rows]):
        raise ValueError("incomplete live cut")
    return [classify(r) for r in rows]
