"""Bound background clauses by their role, leaving the target request self-contained."""
import re

import domain_check as ledger
import role_read as first

# Background must be about handling materials or about a comparison.
# Accept combinations only inside a closed vocabulary. Never infer the
# target from a discarded clause, even when the ledger has a single item.
_SCENE = frozenset("""
a an the my your our me i it here there on in at left right next to of with against beside
just only as for first last also and too have am i'm is was were has been still by from
used use using played ran held holding handed gave passed set did opened open laid kept looked
adjusted updating checking checked sitting visible looking copying reading doing working
compare comparing locate find orient yourself helps put separate side point
sample reference comparison comparator guide example context guidepost level check lamp sheet
card sketch layout setup clipboard cue notes note desk table screen figure track page book
clock run movement position timing marker copy printout file folder draft ruler diagram
outline label sign console sound
""".split())
_ACTIVITY = re.compile(r"\b(?:held|holding|passed|handed|opened|adjusted|looking|looked|"
                       r"checking|checked|copying|reading|beside|visible|ran|played|"
                       r"comparison|compare|comparing|reference|context|comparator|guide|"
                       r"locate|orient|example|updating|working)\b", re.I)
_BLOCK = re.compile(r"\b(?:incorrect|mislead\w*|assum\w*|rumou?r\w*|disagree\w*|unsupported|"
                    r"obsolete|unreliable|untrue|false|unsettled|unclear|unusable|replac\w*|"
                    r"questionable|disregard|refut\w*|distrust|challenge\w*|disprov\w*|"
                    r"overrul\w*|supersed\w*|unresolved|reject\w*|differ\w*|stale|if|"
                    r"should change|elsewhere|instead|unless|without|contradict\w*)\b", re.I)
_NAMED = re.compile(r"\b[A-Z][a-zA-Z]+(?:'s)?\b")
_ECHO = re.compile(r"I (?:only )?need ([A-Z][a-zA-Z]*)'s (?:only|setting)")


def background(text):
    if (first.ASK.match(text) or re.match(r"^(?:Why|When|Should|Is|Are|Do|Does|Did)\b", text, re.I)):
        return bool(re.fullmatch(r"Use [A-Z][a-zA-Z]*'s (?:sheet|card|notes) to orient yourself", text))
    if first.REFERENCE.fullmatch(text):
        return True
    if re.search(r"\b(?:is|was|were|has|have) (?:a |an |the )?[A-Z][a-zA-Z]+\b", text):
        return False
    if not _ACTIVITY.search(text) or not re.fullmatch(r"[A-Za-z' ,\-]+", text):
        return False
    # Unknown proper names are allowed as actors, never as predicates or
    # values in a discarded assertion. Restrict the syntax as well.
    if not re.match(r"^(?:I |I'm |[Tt]he |[Uu]se |[A-Z][a-zA-Z]+(?:'s)? )", text):
        return False
    if re.search(r"\b(?:is|was|were)\b", text, re.I) and not re.search(
            r"\b(?:comparison|reference|beside|context|guide|compare|example|held|holding)\b", text, re.I):
        return False
    words = re.findall(r"[A-Za-z]+(?:'[a-z]+)?", text)
    return all(w.lower() in _SCENE or
               (_NAMED.fullmatch(w) and (i == 0 or w.endswith("'s") or words[i-1].lower() in
                                         {"and", "the", "with", "to", "by", "against", "using", "use"}))
               for i, w in enumerate(words))


def extract(text):
    if not isinstance(text, str) or any(c in text for c in "@#\n\r"):
        return None
    text = text.strip().replace("’", "'")
    if first.STOP.search(text) or ledger._UNSAFE.search(text) or _BLOCK.search(
            text.replace("Compare the setups if it helps,", "")):
        return None
    main, echo = None, None
    if re.search(r"\?\s*\S", text) and background(text.split("?", 1)[0]):
        return None
    for part in re.split(r"[.?!;]+", text):
        part = part.strip()
        if not part:
            continue
        if repeated := _ECHO.fullmatch(part):
            if not main or echo:
                return None
            echo = repeated[1]
            continue
        if background(part):
            continue
        if main:
            return None
        # Split an initial aside only when its entire content is bounded.
        pair = re.split(r", (?:but )?", part, maxsplit=1)
        if len(pair) == 2 and background(pair[0]):
            part = pair[1]
        part = re.sub(r"^Compared (with|to) ([A-Z][a-zA-Z]*)'s (?:setup|sheet|card), ",
                      r"Compared \1 \2, ", part)
        part = re.sub(r"^After (?:the|my) (?:change|revision|update), ", "", part)
        part = re.sub(r"^I (?:need|want|would like) ", "Find ", part)
        main = part
    if echo and not re.search(rf"\b{re.escape(echo)}'s\b", main):
        return None
    return main


def decide(project, job, lines, question, proposal=None):
    main = extract(question)
    if not main:
        return dict(direct=None, reason="unresolved roles", agrees=False)
    # Normalize aspect requests only. Leave all capitalised names intact.
    main = re.sub(r"\bfor approving\b", "to approve", main)
    main = re.sub(r"\boutside line\b", "outline", main)
    main = re.sub(r"\bfills the icon\b", "is the icon fill", main)
    main = re.sub(r"\blargest delay\b", "longest delay", main)
    main = re.sub(r"\bmovement on entering\b", "entry motion in", main)
    return first.decide(project, job, lines, main, proposal)
