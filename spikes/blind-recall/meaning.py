"""Value-free model nominations with an independent question and evidence check."""
from dataclasses import asdict
import re

import claim_scope
import interpret
import speech


def choices(acts):
    # Stable opaque ordinals for this cut only. Never expose values or grades.
    return sorted({a.claim for a in acts if a.claim and a.kind in claim_scope.POSITIVE})


def frame(question, keys):
    labels = "\n".join(f"{i}. {k.name} / {k.field} / {k.place}" for i, k in enumerate(keys, 1))
    return dict(system="Choose the subject / attribute / place matching the question. "
                "Output only its number. For unclear or missing information output 0.",
                user=f"Question: {question}\nChoices:\n{labels}\nNumber:")


def nominate(raw, keys):
    if not isinstance(raw, str) or not re.fullmatch(r"[1-9][0-9]{0,4}", raw.strip()):
        return None
    number = int(raw)
    return keys[number-1] if number <= len(keys) else None


def _field_request(body, field):
    # The variable part must match a complete, grounded field. No arbitrary
    # missing nouns, extra conditions or model-generated paraphrases.
    f = re.escape(field)
    patterns = [
        rf"(?:what(?: is|'s)|what was|remind me of|can you recall|can you tell me|tell me) (?:my |the )?{f}(?: now)?",
        rf"(?:can you |could you )?remind me what (?:my |the ){f} is",
        rf"(?:what|which) {f} did (?:i|we) (?:put down|record|note|log|choose|pick|use|settle on)",
        rf"what did (?:i|we) (?:put down|record|note|log|choose|pick|put in|use) (?:as|for) (?:my |the )?{f}",
        rf"what did i say (?:my |the ){f} was",
        rf"what do you have (?:down )?for (?:my |the )?{f}",
    ]
    if any(re.fullmatch(pattern, body) for pattern in patterns):
        return True
    obj, _, prop = field.rpartition(" ")
    if obj and prop in {"colour", "number", "code", "length", "capacity", "material",
                        "height", "width", "shape", "size", "label", "weight", "finish"}:
        if body in (f"what {prop} is my {obj}", f"which {prop} is my {obj}",
                    f"what is the {prop} of my {obj}", f"what is the {prop} of the {obj}",
                    f"what {prop} is the {obj}", f"what {prop} did i give the {obj}"):
            return True
        if prop == "material" and body == f"what is my {obj} made of":
            return True
        if prop == "finish" and body == f"how did i finish the {obj}":
            return True
    if field.startswith("preferred "):
        item = field.removeprefix("preferred ")
        return body in (f"which {item} do i prefer", f"what {item} do i prefer",
                        f"what is my preference for {item}", f"which {item} did i prefer")
    if prop == "choice":
        return body in (f"which {obj} did we settle on", f"what {obj} did we choose")
    if field in {"next step", "next task", "task step", "work step", "next action"}:
        return body in ("what comes next", "what should i do next", "where did i leave off",
                        "where did we leave off", "what task had i queued", "what step are we on")
    return False


def matches(question, key):
    text = question.strip().casefold().replace("’", "'")
    if not text.endswith("?") or not re.fullmatch(r"(?:[^\W_]|[ ',])+[?]", text):
        return False
    body = " ".join(text[:-1].split()).replace(" color ", " colour ")
    # The name and location must both have their specified roles.
    for place in (key.place, "the " + key.place):
        scope = f"for {key.name} in {place}"
        if body.endswith(" " + scope + " is"):
            if re.fullmatch(r"(?:can you |could you )?remind me what my " + re.escape(key.field),
                            body.removesuffix(" " + scope + " is")):
                return True
        for ending in ("", " now"):
            if body.endswith(" " + scope + ending):
                rest = body.removesuffix(" " + scope + ending)
                if _field_request(rest, key.field):
                    return True
        if body.startswith(scope + ", ") and _field_request(body[len(scope)+2:], key.field):
            return True
        if body.startswith(f"in {place}, ") and body.endswith(f" for {key.name}"):
            rest = body[len(place)+5:].removesuffix(f" for {key.name}")
            if _field_request(rest, key.field):
                return True
    return False


def evaluate(question, rows, raw, *, rules=None):
    acts = (rules or speech).read(rows)
    match = rules.matches if rules else matches
    keys = choices(acts)
    request = speech.classify(dict(id="question", text=question))
    allowed = [k for k in keys if request.kind == "request" and match(question, k)]
    proposal = nominate(raw, keys)
    checked = allowed[0] if len(allowed) == 1 else None
    agrees = proposal is not None and proposal == checked
    # The nominated key must independently be the sole reading. Direct
    # delivery can also proceed when the provider misses a clear reading.
    selected = proposal if agrees else checked
    assertion, blockers = None, []
    if selected:
        historical = bool(re.search(r"\b(?:was|were|did|had)\b", question, re.I)
                          and "leave off" not in question.lower())
        assertion, blockers = claim_scope.check(acts, selected, historical=historical,
                                                 impact=rules.affects if rules else claim_scope.affects)
    # Keep the E76 checked route for earlier supported shapes, including
    # unnamed facts and explicit attribute bindings. Never restore a value
    # when the selected named claim failed a scope or evidence check.
    baseline = interpret.evaluate(question, rows)["assertion"]
    if not allowed and request.kind == "request" and baseline and not any(
            a.kind in ("withdrawal", "uncertainty", "denial") or
            (a.kind == "correction" and not a.claim) for a in acts):
        assertion = baseline
    status = ("no nomination" if proposal is None else "rejected" if not agrees else
              "verified" if assertion else "reading only")
    return dict(choices=[asdict(k) for k in keys], acts=[a.kind for a in acts],
                match=[asdict(k) for k in allowed], status=status, blockers=blockers,
                assertion=assertion, baseline=baseline)
