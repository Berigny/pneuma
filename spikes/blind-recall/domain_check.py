"""Independent synthetic subject ledger. No answer keys, output scores or model authority."""
from dataclasses import dataclass
import re

from domain_generation import DOMAINS, JOBS

# Declared disjoint properties in one test catalogue. These labels are
# independent of file format, capture mode and the record-placement walk.
PROPERTIES = {
    "visual": ("outline colour", "border shape", "icon fill", "label colour"),
    "wording": ("label text", "warning phrase"),
    "sound": ("alert tone", "voice pitch"),
    "motion": ("slide direction", "entry motion"),
    "measurement": ("latency limit", "sample count"),
    "action": ("export command", "approval step"),
}
DOMAIN = {field: d for d, fields in PROPERTIES.items() for field in fields}
_FIELDS = "|".join(map(re.escape, DOMAIN))
_HEAD = (rf"(?P<field>{_FIELDS}) for (?P<name>[A-Z][a-zA-Z]*) in "
         r"(?P<place>[A-Z][a-zA-Z]*(?: [A-Z][a-zA-Z]*)?)")
_VALUE = r"(?:[A-Z][a-zA-Z]*(?: [A-Z][a-zA-Z]*)?|[0-9]+(?: [a-z]+)?)"
_REPORT = re.compile(rf"My {_HEAD} (?:is |changed from (?P<old>{_VALUE}) to )(?P<value>{_VALUE})\.")
_STOP = re.compile(rf"I withdraw my {_HEAD}\.")
_UNSAFE = re.compile(r"\b(?:unknown|withdrawn|uncertain|unconfirmed|cancelled|pending|"
                     r"tentative|unverified|wrong|unset|maybe|neither|invalid)\b", re.I)

# Request vocabulary can only narrow candidates. The field on a checked
# record determines the domain. A single word cannot establish a source.
_HINTS = {
    "outline colour": (r"outline|focus ring", r"colou?r|hue|shade"),
    "border shape": (r"border|edge", r"shape|geometry|form"),
    "icon fill": (r"icon|glyph", r"fill|interior"),
    "label colour": (r"label|caption", r"colou?r|hue|shade"),
    "label text": (r"label|caption", r"text|read|reads|wording|say|says|words"),
    "warning phrase": (r"warning|caution", r"phrase|text|read|wording|say|words"),
    "alert tone": (r"alert|notification", r"tone|chime|sound"),
    "voice pitch": (r"voice|speech|spoken", r"pitch|register"),
    "slide direction": (r"slide|slides|sliding", r"direction|way|toward|towards"),
    "entry motion": (r"entry|entrance|enter|enters", r"motion|move|animation|transition"),
    "latency limit": (r"latency|delay", r"limit|ceiling|maximum|cap|budget"),
    "sample count": (r"samples?|sampling", r"count|number|many|total"),
    "export command": (r"export|exporting", r"command|operation|run|invoke"),
    "approval step": (r"approval|approving", r"step|operation|action|procedure"),
}


@dataclass(frozen=True, order=True)
class Key:
    project: str
    name: str
    place: str
    field: str

    @property
    def domain(self):
        return DOMAIN[self.field]


@dataclass(frozen=True)
class Entry:
    key: Key
    source: int
    body: str
    value: str | None
    prior: str | None
    span: tuple | None


def read(project, lines):
    if not project:
        raise ValueError("missing project")
    entries = []
    for i, text in enumerate(lines, 1):
        report = _REPORT.fullmatch(text)
        m = report or _STOP.fullmatch(text)
        if not m or _UNSAFE.search(text):
            entries.append(None)
            continue
        key = Key(project, m["name"], m["place"], m["field"])
        entries.append(Entry(key, i, text, report["value"] if report else None,
                             report["old"] if report else None, report.span("value") if report else None))
    return entries


def contains(text, choices):
    return bool(re.search(rf"\b(?:{choices})\b", text, re.I))


def resolve(entries, job, question):
    if job not in JOBS or not entries or None in entries:
        return [], "unknown input"
    if _UNSAFE.search(question) or contains(question, r"or|either|withdraw|forget|ignore|maybe|"
            r"might|if|proposed|perhaps|not|never|retract|except|originally|before|earlier"):
        return [], "unresolved request"
    keys = {entry.key for entry in entries}
    if len({k.project for k in keys}) != 1:
        return [], "mixed project"
    names = {k.name for k in keys if contains(question, re.escape(k.name))}
    fields = {f for f, patterns in _HINTS.items() if all(contains(question, p) for p in patterns)}
    if len(names) != 1 or len(fields) != 1:
        return [], "unresolved subject or property"
    places = {k.place for k in keys if contains(question, re.escape(k.place))}
    # Keep a full place distinct from its shorter prefix.
    places = {p for p in places if not any(p != q and p in q.split() for q in places)}
    if not places and re.search(r"\b(?:in|at|within)\s+(?:the )?[A-Z]", question):
        return [], "unknown place"
    if len(places) > 1:
        return [], "ambiguous place"
    candidates = {k for k in keys if k.name in names and k.field in fields
                  and (not places or k.place in places)}
    if len(candidates) != 1:
        return [], "missing or competing scope"
    key, = candidates
    return [e for e in entries if e.key == key], None


def check(entries, job, question):
    group, reason = resolve(entries, job, question)
    if reason:
        return None, reason
    live, retired = None, set()
    for entry in group:
        if entry.value is None:
            return None, "withdrawal"
        if entry.prior:
            if not live or entry.prior != live.value or entry.value == entry.prior:
                return None, "unverified correction"
            retired.add(entry.prior)
        elif live and live.value != entry.value:
            return None, "conflict"
        if entry.value in retired:
            return None, "retired value"
        live = entry
    if job == "correction" and not live.prior:
        return None, "missing transition"
    start, end = live.span
    if live.body[start:end] != live.value:
        raise ValueError("quote mismatch")
    return dict(subject=live.key.name, place=live.key.place, project=live.key.project,
                field=live.key.field, domain=live.key.domain, value=live.value, previous=live.prior,
                source=live.source, start=start, end=end), "verified"


def parse(raw, count):
    if not isinstance(raw, str):
        return None
    text = raw.strip()
    if text == "0":
        return (0, None)
    m = re.fullmatch(r"([1-9])([A-Z])", text)
    if not m or int(m[1]) > count or m[2] not in DOMAINS:
        return None
    return int(m[1]), DOMAINS[m[2]]


def decide(project, job, lines, question, raw):
    entries = read(project, lines)
    answer, why = check(entries, job, question)
    proposal = parse(raw, len(entries))
    agrees = bool(answer and proposal == (answer["source"], answer["domain"]))
    return dict(direct=answer, reason=why, agreed=agrees, proposal=proposal)
