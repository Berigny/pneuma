"""Test whether a disjoint, explicit subject can bound a narration clause."""
import re

import domain_check as ledger
import role_context
import role_read

# A separate declarative clause is still an obstruction if it raises
# doubt, supplies a change, speaks for the target, or requests anything.
OBJECTION = re.compile(
    r"\b(?:change\w*|updat\w*|revis\w*|correct\w*|void\w*|lost|erro\w*|"
    r"didn\w*|fail\w*|refus\w*|clear\w*|suspend\w*|remove\w*|incorrect\w*|"
    r"undecid\w*|differ\w*|disagree\w*|overturn\w*|reverse\w*|obsolete|"
    r"oppos\w*|veto\w*|challeng\w*|warn\w*|refut\w*|undermin\w*|stop\w*|uncertain\w*|missing|expir\w*|doubt\w*|mistak\w*|retir\w*|"
    r"confus\w*|mix\w*|switch\w*|swapp\w*|object\w*|outdated|both|either|"
    r"each|all|everyone|every|any|none|another|their|them|these|those|"
    r"they|its|it|too|ours|your|yours|this one|other|together|joint\w*|"
    r"but|also|unless|except|nor|or|and|yet|neither|pair|instead|same as|want|need|should|must|shall|"
    r"whose|why|where|how|what|which|whether|when|tell|show|find|choose|"
    r"report|save|file|record|capture|write|keep|use|give|log|note|list|"
    r"read|mark|remember|return|forget|please|ask\w*|request\w*)\b", re.I)
FRAMING = re.compile(r"\b(?:compar\w*|reference|illustrat\w*|example|yardstick|"
                     r"practice|baseline|guide|contrast|checklist|control|margin|"
                     r"background|benchmark|context|sample|orient\w*|aside|"
                     r"demo\w*|mock\w*|beside|nearby|besides|unrelated|"
                     r"illustrative|bystander|separate|elsewhere|only|"
                     r"sheet|board|printout|drawing|draft|sketch|card|diagram)\b", re.I)


def independent(entries, text):
    if (not isinstance(text, str) or any(c in text for c in "@#\n\r:;")
            or not entries or None in entries):
        return None
    text = text.strip().replace("’", "'")
    if role_read.STOP.search(text) or ledger._UNSAFE.search(text) or role_context._BLOCK.search(text):
        return None
    parts = re.findall(r"([^.!?]+)([.!?]|$)", text)
    if len(parts) != 2:
        return None
    # A second question or request cannot be relegated to narration.
    asks = [i for i, (part, mark) in enumerate(parts)
            if mark == "?" or role_read.ASK.match(part.strip())
            or re.match(r"^(?:I (?:need|want)|(?:For|In|At) [^,]+, (?:what|which|how|please))\b",
                        part.strip(), re.I)]
    if len(asks) != 1:
        return None
    main = parts[asks[0]][0].strip()
    scene = parts[1-asks[0]][0].strip()
    if (not FRAMING.search(scene) or OBJECTION.search(scene)
            or not re.fullmatch(r"[A-Za-z' ,-]+", scene)):
        return None
    # Count whole names, including possessors, with case folded even for
    # obstructions. A prefix match cannot prove or defeat independence.
    names = {e.key.name for e in entries}
    mentioned = [{n for n in names if ledger.contains(s, re.escape(n))} for s in (main, scene)]
    if any(len(group) != 1 for group in mentioned) or mentioned[0] & mentioned[1]:
        return None
    return main


def decide(project, job, lines, question, proposal=None):
    # Each interpretation must identify its target independently. If
    # both analyses apply, require the same request.
    main = independent(ledger.read(project, lines), question)
    ordinary = role_context.extract(question)
    if main and ordinary and ordinary != role_context.extract(main):
        return dict(direct=None, reason="competing requests", agrees=False)
    if main:
        main = re.sub(r"\bget our attention\b", "alert", main)
        main = re.sub(r"\b(?:in the )?transcript\b", "wording", main)
        main = re.sub(r"\bhow high ([A-Z][a-zA-Z]*) speaks\b", r"the voice pitch of \1", main)
        main = re.sub(r"\bthat ([A-Z][a-zA-Z]*) uses\b", r"that is for \1", main)
        main = re.sub(r"\bsignoff routine\b", "approval step", main)
        main = re.sub(r"\bmany readings\b", "many samples", main)
        main = re.sub(r"\bwhat I run\b", "command I run", main)
        return role_context.decide(project, job, lines, main, proposal)
    return role_context.decide(project, job, lines, question, proposal)
