"""Resolve one target role in a synthetic request before consulting a proposed source."""
import re

import domain_check as ledger
from property_read import ASPECTS

# Every discarded clause must be accounted for. In particular, do not
# select the sentence with the best evidence and discard its neighbours.
ASK = re.compile(r"^(?:please\s+)?(?:what|which|where|how|can|could|show|give|tell|find|record|"
                 r"write|file|keep|save|note|log|add|put|capture|remind|identify|enter|store|"
                 r"retrieve|read|recall|repeat|report|mark|list|update|remember|use)\b", re.I)
STOP = re.compile(r"\b(?:either|neither|withdraw\w*|took back|taking back|cancel\w*|conflict\w*|"
                  r"not|never|denied|propos\w*|tentative|might|maybe|intended|planning|"
                  r"would|perhaps|old|previous|former|formerly|originally|earlier|forget|"
                  r"wrong|disput\w*|no|incorrect|in doubt|doubt\w*|is actually|mistak\w*|invalid|retract\w*|no longer|rather than|instead of|except|"
                  r"didn't|don't|hasn't|isn't|wasn't|ignore|unsure|possibly|suggest\w*)\b", re.I)
RELATION = re.compile(r"\b(?:adjacent|between|beside|near\w*|alongside|opposite|across|beyond|"
                      r"behind|next to|belonging to|holder|owner|owned by|unlike|versus|vs|"
                      r"compared|reference|comparison|another|other|whose|same as|both|"
                      r"they|them|their|hers|his|which one)\b", re.I)
# Only these complete statements can be set aside. A reference word
# somewhere in a statement is insufficient to discard the rest of it.
_PERSON = r"[A-Z][A-Za-z]*"
_CARD = rf"{_PERSON}(?:'s (?:card|outline|label|sheet|setup|sign|console|sound|page))?"
_SIDE = (rf"(?:{_CARD} (?:is (?:just )?(?:my |the |a )?(?:reference|comparison)(?: case| for this search)?"
         rf"|(?:has|is) (?:a |the )?separate (?:card|sheet|entry))"
         rf"|{_PERSON} (?:is holding the \w+|(?:passed|handed) me the \w+|was helping me fill in the sheet)"
         rf"|[Tt]he {_PERSON} (?:sheet|card) is beside me"
         rf"|I (?:have|used|checked|opened) {_CARD} (?:as a comparison|for reference|first|"
         rf"to cross-check|in view(?: too)?)|I am copying the card)")
REFERENCE = re.compile(rf"{_SIDE}(?:,? and {_SIDE})?")
PREFIX = re.compile(
    r"^(?:(?:with |using |use )?\w+(?:'s (?:sheet|card|setup))? as (?:a |the |my )?"
    r"(?:\w+ )?(?:reference|comparison|example|guide)|(?:unlike|compared (?:with|to)) \w+|"
    r"before I give \w+ the clipboard|compare the setups if it helps|"
    r"I(?:'m| am) using (?:the )?\w+ (?:sheet|card) to find my place)(?:, (?:but )?| and )", re.I)
SUFFIX = re.compile(r",? (?:unlike|compared (?:with|to)|using) [A-Z][a-z]+"
                    r"(?: as (?:a |the )?(?:comparison|reference))?$")

# The synonyms here identify an aspect of the named object. Source lines
# still have to declare the exact property, place and current literal.
EXTRA = {
    "outline colour": (r"line around|perimeter|outer line|contour|outside stroke", r"colour|color|hue|tint|shade"),
    "border shape": (r"margin|frame|perimeter", r"shape|form|geometry|outline"),
    "entry motion": (r"comes? in|comes? into view|appears?|entry|arrives?", r"how|way|movement|motion|transition"),
    "slide direction": (r"slide|slide[s]?|sliding", r"travels?|heading|which side"),
    "approval step": (r"approv\w*|sign(?:ing|s)?[ -]off", r"step|check|process|action|procedure"),
    "export command": (r"send\w* .{0,35}out|export\w*", r"way|command|instruction|run"),
    "latency limit": (r"wait\w*|delay|take to (?:answer|respond)|response", r"upper bound|maximum|longest|how long|allowed"),
    "sample count": (r"samples?|sampling", r"size|many|number|quantity|amount"),
    "voice pitch": (r"voice|spoken", r"high or low|pitch|register"),
}


def focus(question):
    if not isinstance(question, str) or not question or any(c in question for c in "@#\n"):
        return None
    text = question.replace("’", "'").strip()
    if ledger._UNSAFE.search(text) or STOP.search(text):
        return None
    requests = []
    repeat = None
    for sentence in re.split(r"[.?!;]+", text):
        sentence = sentence.strip()
        if not sentence:
            continue
        clause = SUFFIX.sub("", PREFIX.sub("", sentence))
        if ASK.match(clause) or re.match(r"^(?:In|At|For) [^,]+, (?:please )?\w+", clause):
            requests.append(clause)
        elif (echo := re.fullmatch(r"I only need ([A-Z][a-zA-Z]*)'s setting", clause)):
            if repeat or len(requests) != 1:
                return None
            repeat = echo[1]
        elif not REFERENCE.fullmatch(sentence):
            return None
    if repeat and not re.search(rf"\b{re.escape(repeat)}'s\b", requests[0]):
        return None
    return requests[0] if len(requests) == 1 else None


def bind(entries, question):
    clause = focus(question)
    if not clause or RELATION.search(clause):
        return None, "unresolved roles"
    # A choice of values is different from naming the dimension of a voice.
    clause = re.sub(r"\bhow high or low\b", "what pitch", clause, flags=re.I)
    if ledger.contains(clause, r"or|and|if|before|only|without"):
        return None, "competing request"
    keys = {entry.key for entry in entries}
    places = sorted({k.place for k in keys}, key=len, reverse=True)
    names = {k.name for k in keys}
    # Consume the longest whole place once. A name embedded inside a
    # location cannot become the subject merely because a source exists.
    place_pattern = re.compile(r"\b(?:" + "|".join(map(re.escape, places)) + r")\b")
    found = place_pattern.findall(clause)
    if len(found) != 1:
        return None, "place"
    place = found[0]
    masked = place_pattern.sub("@", clause)
    named = [word for word in re.findall(r"\b[A-Za-z]+\b", masked)
             if word in names]
    if len(named) != 1:
        return None, "subject"
    name = named[0]
    masked = re.sub(rf"\b{re.escape(name)}\b", "#", masked)
    # Distinguish an explicit possessor, argument or named actor from an
    # incidental mention. Neither an unrecognised name nor a second role
    # can be resolved by selecting the closest source.
    if not re.search(r"#'s\b|\b(?:for|of|on|to|about|around|approve|give|does|has|did|is|can|how|with)\s+#"
                     r"|#\s+(?:in|at|from|can|should|comes|slides|appears|first|set|symbol|is set to)\b", masked, re.I):
        return None, "subject role"
    remainder = ASK.sub("", masked)
    remainder = re.sub(r"^(?:In|At|For)\b", "", remainder)
    remainder = re.sub(r"\bmargin's (?=form\b)", "margin ", remainder)
    if re.search(r"\b(?!I\b)[A-Z][a-zA-Z]*\b|\b[a-z]+['’]s\b", remainder):
        return None, "additional participant"
    # Do not let a known project name mask a different requested place.
    remainder = re.sub(r"\breply from #", "reply", masked)
    if re.search(r"\b(?:in|at|within|from)\s+(?!(?:the )?@|which\b|(?:the |our )?(?:inventory|notes|log)\b|at\b)",
                 remainder, re.I):
        return None, "additional place"
    if re.search(r"\b(?:for|about)\s+(?!#|@|signing off on #|the\b|my\b|this\b|its\b)[a-z]+", masked, re.I):
        return None, "additional subject"
    props = {field for hints in (ASPECTS, EXTRA) for field, pair in hints.items()
             if all(ledger.contains(masked, pattern) for pattern in pair)}
    if len(props) != 1:
        return None, "property"
    return (name, place, props.pop()), None


def decide(project, job, lines, question, proposal=None):
    entries = ledger.read(project, lines)
    if not entries or None in entries:
        return dict(direct=None, reason="unparsed record", agrees=False)
    scope, reason = bind(entries, question)
    answer = None
    if scope:
        name, place, field = scope
        answer, reason = ledger.check(entries, job, f"{field} for {name} in {place}")
        if answer and (answer["subject"], answer["place"], answer["field"]) != scope:
            answer, reason = None, "scope mismatch"
    if answer:
        answer = dict(answer, citation=dict(project=project, source=answer["source"],
                                           start=answer["start"], end=answer["end"]))
    agrees = bool(answer and type(proposal) is str and proposal.strip() == str(answer["source"]))
    return dict(direct=answer, reason=reason, agrees=agrees)
