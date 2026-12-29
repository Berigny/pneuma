"""Closed synthetic catalogue. Interpret a question independently of the proposal."""
import re

import domain_check as ledger

# Pair the item being described with the requested aspect. A shared term
# such as label or border alone cannot decide between its properties.
ASPECTS = {
    "outline colour": (r"outlines?|contour|focus ring|outside|outer edge|rim|border|stroke", r"colou?r|hue|shade|tint|ink"),
    "border shape": (r"border|edge|frame|framing|outline|rim", r"shape|geometry|form|profile|silhouette"),
    "icon fill": (r"icon|glyph|symbol|pictogram", r"fill|filled|inside|interior|pattern|texture"),
    "label colour": (r"label|caption|tag", r"(?:re)?colou?r(?:ed|ing)?|hue|shade|tint|ink"),
    "label text": (r"label|caption|tag", r"text|reads?|wording|says?|words|lettering|printed|inscription"),
    "warning phrase": (r"warning|caution", r"phrase|text|reads?|wording|says?|words|message|sentence"),
    "alert tone": (r"alert|notification|alarm", r"tone|chime|sound|noise|ring|plays?"),
    "voice pitch": (r"voice|speech|spoken|speaking", r"pitch|register|high|low|height"),
    "slide direction": (r"slides?|sliding|slid", r"direction|way|towards?|where|which side"),
    "entry motion": (r"entry|entrance|enters?|first appears?|comes? into view|arrival|appears?",
                     r"motion|moves?|animation|transition|way|how|effect"),
    "latency limit": (r"latency|delay|wait|lag|response time",
                      r"limit|ceiling|maximum|cap|budget|longest|allowed|permitted|how long|upper bound"),
    "sample count": (r"samples?|sampling", r"count|number|many|total|quantity|size"),
    "export command": (r"export|exporting", r"command|operation|run|invoke|instruction|execute|shortcut"),
    "approval step": (r"approval|approving|sign[ -]off", r"step|operation|action|procedure|stage|process|task"),
}
BLOCK = (r"or|either|withdraw\w*|forget|ignore|maybe|might|if|propos\w*|perhaps|not|never|"
         r"retract\w*|except|originally|before|earlier|suggest\w*|planning|plan to|would|"
         r"consider\w*|intend\w*|should change|instead of|rather than|previous|former|old|"
         r"compar\w*|versus|unlike|contrast\w*|instead|relative to|future|wanted|don.t|hasn.t|didn.t|"
         r"isn.t|wasn.t|no longer|without|beside|near\w*|next to|adjacent|across|alongside|between|"
         r"beyond|opposite|elsewhere|except|another|other|neighbor\w*|neighbour\w*")
LOCATION = re.compile(r"\b(?:in|at|within|from)\s+(?:the\s+)?([A-Z][a-zA-Z]*(?: [A-Z][a-zA-Z]*)*)\b")


def interpret(entries, question):
    if not entries or None in entries or not isinstance(question, str):
        return None, "unreadable history"
    if "@" in question or "#" in question or ledger._UNSAFE.search(question) or ledger.contains(question, BLOCK):
        return None, "unresolved request"
    keys = {e.key for e in entries}
    names = {k.name for k in keys if ledger.contains(question, re.escape(k.name))}
    if len(names) != 1:
        return None, "ambiguous subject"
    name, = names
    # Discard only shorter place matches embedded in a longer match at
    # the same position. Two distinct mentions remain ambiguous.
    mentioned = [(m.start(), m.end(), place) for place in {k.place for k in keys}
                 for m in re.finditer(rf"\b{re.escape(place)}\b", question, re.I)]
    places = {place for i, j, place in mentioned
              if not any(a <= i and j <= b and b-a > j-i for a, b, _ in mentioned)}
    if len(places) != 1:
        return None, "missing or ambiguous place"
    place, = places
    if any(p != place for p in LOCATION.findall(question)):
        return None, "unknown place"
    # Names can also be property words. Do not use them as aspect cues.
    text = re.sub(rf"\b(?:{re.escape(place)}|{re.escape(name)})\b", " ", question, flags=re.I)
    # An unmatched named participant can be the actual target even when
    # the only known subject is mentioned. Reject unknown location phrases
    # in lower case too. Do not use the shortlist as a closed world.
    masked = re.sub(rf"\b{re.escape(place)}\b", "@", question, flags=re.I)
    masked = re.sub(rf"\b{re.escape(name)}\b", "#", masked, flags=re.I)
    if re.search(r"\b(?:in|at|within|from)\s+(?!(?:@|(?:the |our |my )?(?:log|inventory|notes)\b))",
                 masked, re.I):
        return None, "unresolved location"
    if re.search(r"\b(?:for|does|about)\s+(?!#|@|the\b|my\b|its\b|this\b)[a-z]+\b",
                 masked, re.I):
        return None, "unresolved participant"
    if masked.count("#") != 1 or masked.count("@") != 1:
        return None, "unbound scope"
    # Ignore only an explicit request opener, never an arbitrary first
    # token. An unknown possessive may itself name the requested subject.
    remainder = re.sub(r"^(?:What|Which|When|Where|How|Why|For|In|At|From|The|Is|Does|Can|Could|"
                       r"Please|Write|File|Show|Record|Note|Save|Add|Log|Put|Set|Identify|Tell|"
                       r"Remind|Use|Choose|Give|Keep|Enter|Store|My|On)\b", "", masked.strip())
    if re.search(r"\b(?!I\b)[A-Z][a-zA-Z]*\b|\b(?!it\b|what\b|that\b)[a-z]+['’]s\b", remainder):
        return None, "unresolved name"
    fields = {field for field, parts in ASPECTS.items()
              if all(ledger.contains(text, part) for part in parts)}
    if len(fields) != 1:
        return None, "missing or ambiguous property"
    field, = fields
    return (name, place, field), None


def resolve(project, job, lines, question):
    entries = ledger.read(project, lines)
    scope, reason = interpret(entries, question)
    if not scope:
        return None, reason
    name, place, field = scope
    # Reuse the original conflict, transition, retirement and literal checks.
    answer, reason = ledger.check(entries, job, f"{field} for {name} in {place}")
    if answer and (answer["subject"], answer["place"], answer["field"]) != scope:
        return None, "scope mismatch"
    return answer, reason
