"""Archive and rescore synthetic generations without an inference dependency."""

import hashlib
import json
import re
from time import perf_counter_ns


ARMS = ("bare", "structured", "prose")

_LITERAL = (
    "The user message is JSON data. Answer with the evidence value verbatim and "
    "nothing else. Evidence is either the literal string or an object whose value "
    "field is the literal. Preserve spelling and whitespace."
)
_PROSE = (
    "The user message is JSON data. Write one sentence in exactly this form: "
    'The reported value is "VALUE". Replace VALUE with the evidence value verbatim. '
    "If the value contains a double quote or nonprinting character, return only "
    "the literal. Preserve spelling and whitespace. Add no other text or claims."
)
_REFUSAL = re.compile(
    r"(?:sorry[, ]+)?(?:"
    r"insufficient evidence|(?:not enough|no) (?:evidence|information)|unknown|abstain|silent|hold|"
    r"(?:i )?(?:do not|don't) know|"
    r"(?:i )?(?:(?:can ?not|can't) (?:answer|say|determine|confirm)|"
    r"(?:am )?unable to (?:answer|say|determine|confirm)))"
)
_ASSERTION_KEYS = frozenset(("subject", "attribute", "field", "scope", "value", "evidence"))
_ROW_KEYS = frozenset((
    "case", "provider", "arm", "frame", "duration_ns", "prompt_bytes", "raw", "sha256",
))


def _has_text(value):
    return isinstance(value, str) and bool(value.strip())


def _assertion_parts(assertion):
    """Check the transport shape of the upstream checked assertion."""
    if (
        not isinstance(assertion, dict)
        or assertion.keys() != _ASSERTION_KEYS
        or not all(_has_text(assertion[name]) for name in ("subject", "attribute", "field", "value"))
        or not isinstance(assertion["scope"], list)
    ):
        raise ValueError("invalid assertion")
    for item in assertion["scope"]:
        if (
            not isinstance(item, dict)
            or item.keys() != {"role", "label"}
            or item["role"] not in ("place", "subject")
            or not _has_text(item["label"])
        ):
            raise ValueError("invalid assertion scope")
    value = assertion["value"]
    evidence = assertion["evidence"]
    if (
        not isinstance(evidence, dict)
        or evidence.keys() != {"id", "start", "end", "quote"}
        or not _has_text(evidence["id"])
        or type(evidence["start"]) is not int
        or type(evidence["end"]) is not int
        or evidence["start"] < 0
        or evidence["end"] - evidence["start"] != len(value)
        or evidence["quote"] != value
    ):
        raise ValueError("invalid assertion evidence")
    return value, evidence["id"]


def _sentence(value):
    # The template quotes an exact value in one line.
    if value.isprintable() and '"' not in value:
        return f'The reported value is "{value}".'
    return None


def _frame(system, question, evidence):
    return {
        "system": system,
        "user": json.dumps(
            {"question": question, "evidence": evidence},
            ensure_ascii=False, separators=(",", ":"), sort_keys=True,
        ),
    }


def prose_prompt(question, assertion):
    """Frame a checked assertion for constrained prose, or suppress the call."""
    if not _has_text(question):
        raise ValueError("invalid question")
    if assertion is None:
        return None
    _assertion_parts(assertion)
    return _frame(_PROSE, question, assertion)


def release(text, assertion):
    """Return the exact checked literal or its exact reported-value sentence."""
    if not isinstance(text, str) or assertion is None:
        return None
    try:
        value, _ = _assertion_parts(assertion)
    except ValueError:
        return None
    normal = " ".join(value.casefold().replace("’", "'").split()).rstrip(" .!?")
    if _REFUSAL.fullmatch(normal):
        return None
    return text if text == value or text == _sentence(value) else None


def _plan(cases, provider):
    if not isinstance(cases, list) or not _has_text(provider):
        raise ValueError("expected a case list and a provider alias")
    frames = []
    sources = []
    called_cases = 0
    for index, case in enumerate(cases):
        if (
            not isinstance(case, dict)
            or case.keys() != {"question", "assertion"}
            or not _has_text(case["question"])
        ):
            raise ValueError("invalid case")
        question, assertion = case["question"], case["assertion"]
        if assertion is None:
            sources.append(None)
            frames.extend((index, arm, None) for arm in ARMS)
            continue
        value, citation = _assertion_parts(assertion)
        sources.append((value, citation))
        bare = (index, "bare", _frame(_LITERAL, question, value))
        structured = (index, "structured", _frame(_LITERAL, question, assertion))
        frames.extend((structured, bare) if called_cases % 2 else (bare, structured))
        frames.append((index, "prose", prose_prompt(question, assertion)))
        called_cases += 1
    return frames, sources


def _prompt_bytes(frame):
    return sum(len(part.encode("utf-8")) for part in frame.values()) if frame else 0


def _archive_json(value):
    return json.dumps(value, ensure_ascii=True, sort_keys=True, separators=(",", ":"))


def _digest(value):
    return hashlib.sha256(_archive_json(value).encode("ascii")).hexdigest()


def predict(cases, generate, provider, output):
    """Write one row per arm and case. Null fields record a suppressed call."""
    frames, _ = _plan(cases, provider)
    case_digests = [_digest(case) for case in cases]
    with output.open("x", encoding="utf-8", newline="\n") as archive:
        for index, arm, frame in frames:
            raw = duration = None
            prompt_bytes = _prompt_bytes(frame)
            if frame is not None:
                before = perf_counter_ns()
                raw = generate(frame.copy())
                duration = perf_counter_ns() - before
                if not isinstance(raw, str):
                    raise TypeError("generation must return a string")
            row = {
                "case": index, "provider": provider, "arm": arm, "frame": frame,
                "duration_ns": duration, "prompt_bytes": prompt_bytes, "raw": raw,
            }
            # Bind the original case even when no frame reached the callback.
            row["sha256"] = _digest([case_digests[index], row])
            archive.write(_archive_json(row) + "\n")
            archive.flush()


def _prediction_keys(keys, total):
    if not isinstance(keys, list) or len(keys) != total:
        raise ValueError("key coverage does not match cases")
    pairs = []
    for key in keys:
        if not isinstance(key, dict) or key.keys() != {"answer", "citation"}:
            raise ValueError("invalid key")
        answer, citation = key["answer"], key["citation"]
        if (answer is not None or citation is not None) and not (
            _has_text(answer) and _has_text(citation)
        ):
            raise ValueError("a key needs both an answer and a citation or neither")
        pairs.append((answer, citation))
    return pairs


def _unique_object(items):
    obj = dict(items)
    if len(obj) != len(items):
        raise ValueError("duplicate JSON member in generation archive")
    return obj


def _checked_row(line, index, provider, arm, frame, case_digest):
    if not line:
        raise ValueError("generation archive is missing rows")
    row = json.loads(line, object_pairs_hook=_unique_object)
    if (
        not isinstance(row, dict)
        or row.keys() != _ROW_KEYS
        or type(row["case"]) is not int
        or (row["case"], row["provider"], row["arm"]) != (index, provider, arm)
        or row["frame"] != frame
        or type(row["prompt_bytes"]) is not int
        or row["prompt_bytes"] != _prompt_bytes(frame)
    ):
        raise ValueError("generation archive registration or frame mismatch")
    raw, duration = row["raw"], row["duration_ns"]
    if frame is None:
        if raw is not None or duration is not None:
            raise ValueError("generation recorded without evidence")
    elif not isinstance(raw, str) or type(duration) is not int or duration < 0:
        raise ValueError("missing or invalid generation")
    digest = row.pop("sha256")
    if digest != _digest([case_digest, row]):
        raise ValueError("generation archive checksum mismatch")
    return raw, duration, row["prompt_bytes"]


def _timing(samples):
    ordered = sorted(samples)
    count = len(ordered)
    return {
        "total": sum(ordered),
        "p50": ordered[(count - 1) // 2] if ordered else None,
        "p95": ordered[(95 * count + 99) // 100 - 1] if ordered else None,
    }


def score(cases, keys, provider, output):
    """Validate coverage and score raw literals, checked release, and call costs.

    A suppressed positive has an answer key but no checked assertion. Holds
    also include rejected generations. Timings cover actual calls in ns.
    """
    frames, sources = _plan(cases, provider)
    expected = _prediction_keys(keys, len(cases))
    case_digests = [_digest(case) for case in cases]
    with output.open(encoding="utf-8") as archive:
        checked = [
            _checked_row(archive.readline(), index, provider, arm, frame, case_digests[index])
            for index, arm, frame in frames
        ]
        if archive.readline():
            raise ValueError("generation archive has extra rows")

    metrics = {
        arm: {
            "cases": len(cases), "calls": 0, "exact_literal": 0,
            "released_support": 0, "incorrect_releases": 0, "holds": 0,
            "suppressed_calls": 0, "suppressed_positives": 0, "prompt_bytes": 0,
        }
        for arm in ARMS
    }
    samples = {arm: [] for arm in ARMS}
    for (index, arm, frame), (raw, duration, size) in zip(frames, checked, strict=True):
        result = metrics[arm]
        answer, _ = expected[index]
        if frame is None:
            result["suppressed_calls"] += 1
            result["suppressed_positives"] += answer is not None
            result["holds"] += 1
            continue
        result["calls"] += 1
        result["prompt_bytes"] += size
        result["exact_literal"] += raw == answer
        samples[arm].append(duration)
        value, _ = sources[index]
        accepted = release(raw, cases[index]["assertion"])
        if accepted is None or (arm != "prose" and accepted != value):
            result["holds"] += 1
        elif sources[index] == expected[index]:
            result["released_support"] += 1
        else:
            result["incorrect_releases"] += 1
    for arm in ARMS:
        metrics[arm]["timing_ns"] = _timing(samples[arm])
    return metrics
