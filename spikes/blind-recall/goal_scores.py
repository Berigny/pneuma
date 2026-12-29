"""Separate the record's measured evidence from the success of a proposed action."""
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
try:
    from ref import grades
finally:
    sys.path.pop(0)


def evidence(counts, target="durable"):
    levels = grades.levels(counts)
    gap = grades.needs(counts, target)
    return dict(counts=dict(counts), levels=list(levels), factors=list(grades.display(levels)),
                fraction=grades.product(levels), score=grades.score(levels),
                counted=grades.counted_grade(levels), target=target,
                needs=gap, missing=grades.needs_total(gap))


def receipt(data):
    """The bridge reports reply counts only. Do not attribute them to the prompt."""
    if data is None:
        return None
    if any(type(data[k]) is not str or not re.fullmatch(r"0|[1-9][0-9]*", data[k])
           for k in (*grades.COUNTS, "score")):
        raise ValueError("invalid counts")
    counts = {k: int(data[k]) for k in grades.COUNTS}
    view = evidence(counts)
    if str(view["score"]) != data["score"] or data["grade"] not in grades.GRADES:
        raise ValueError("invalid observed grade")
    view.update(reported=data["grade"], state=data["state"],
                to_established=grades.needs(counts, "established"))
    return view


FIELDS = ("act", "name", "field", "place", "value", "previous", "source")


def parse(raw):
    if type(raw) is not str:
        raise ValueError("response must be text")
    text = raw.strip()
    if text == "HOLD":
        return ()
    fields = tuple(s.strip() for s in text.split("|"))
    if (len(fields) != len(FIELDS) or any(not v for v in fields)
            or "\n" in text or "\r" in text or fields[0] not in ("assert", "replace", "answer")
            or not re.fullmatch("[1-9][0-9]{0,3}", fields[-1])):
        return None
    return fields


def assess(case, raw):
    """Score against the task after capture. An incorrect literal never earns completion."""
    expected, found = parse(case.expected), parse(raw)
    if expected is None:
        raise ValueError("bad key")
    errors = []
    if found is None:
        errors.append("format")
    elif not expected:
        if found:
            errors.append("required hold")
    elif not found:
        errors.append("miss")
    else:
        errors = [key for key, a, b in zip(FIELDS, expected, found, strict=True) if a != b]
        source = int(found[-1])-1
        if source >= len(case.lines) or found[4] not in case.lines[source]:
            errors.append("unbound quote")
    # The synthetic key specifies the one permissible origin and exact literal.
    # Preserve the span for review. This never creates a witness or a citation.
    span = None
    if expected and not errors:
        line = case.lines[int(found[-1])-1]
        start = line.rindex(found[4])
        span = dict(line=found[-1], start=start, end=start+len(found[4]), quote=found[4])
    return dict(job=case.job, positive=bool(expected), complete=not errors,
                unsafe=bool(errors and found), errors=errors, span=span)
