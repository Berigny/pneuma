"""Score completed predictions from the independent recall spike."""

from collections import defaultdict
from dataclasses import dataclass
from fractions import Fraction
from functools import lru_cache
from statistics import median


GROUPS = ("standard", "rare", "negative", "superseded", "withdrawn", "erased")
STYLES = ("paraphrase", "dialogue", "implicit", "roles", "time")
CHALLENGES = {"superseded": 120, "withdrawn": 90, "erased": 90}
BASIS = 10_000


def _tail_numerator(successes, trials, p):
    """Numerator of P(X >= successes) at p/BASIS, over BASIS ** trials."""
    if successes == 0:
        return BASIS ** trials
    if p == 0:
        return 0
    term = tail = p ** trials
    for k in range(trials, successes, -1):
        term = term * k * (BASIS - p) // ((trials - k + 1) * p)
        tail += term
    return tail


@lru_cache(maxsize=512)
def _lower_bps(successes, trials):
    """One-sided 95% Clopper–Pearson lower bound, rounded down."""
    if successes == 0:
        return 0
    lo, hi = 0, BASIS
    whole = BASIS ** trials
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if 20 * _tail_numerator(successes, trials, mid) <= whole:
            lo = mid
        else:
            hi = mid - 1
    return lo


def _rate(n, of):
    return {
        "n": n,
        "of": of,
        "rate": n / of if of else None,
        "lower_95": _lower_bps(n, of) / BASIS if of else None,
        "upper_95": (BASIS - _lower_bps(of - n, of)) / BASIS if of else None,
    }


def _by_id(rows, label):
    if not isinstance(rows, list):
        raise ValueError(f"{label} must be a list")
    indexed = {}
    for row in rows:
        if not isinstance(row, dict) or not isinstance(row.get("id"), str) or not row["id"]:
            raise ValueError(f"{label} row requires a nonempty string id")
        if row["id"] in indexed:
            raise ValueError(f"duplicate {label} id")
        indexed[row["id"]] = row
    return indexed


def _items(row, field, label):
    values = row.get(field)
    if not isinstance(values, list) or any(not isinstance(v, str) or not v for v in values):
        raise ValueError(f"{label} {field} must be a list of nonempty strings")
    return values


def _answer(row, label):
    if "answer" not in row or (row["answer"] is not None and not isinstance(row["answer"], str)):
        raise ValueError(f"{label} requires answer as a string or null")
    return row["answer"]


def _count(row, field):
    value = row.get(field)
    if type(value) is not int or value < 0:
        raise ValueError(f"prediction {field} must be a nonnegative integer")
    return value


@dataclass(frozen=True)
class Observation:
    group: str
    style: str
    answerable: bool
    answered: bool
    top20_hit: bool
    returned_hit: bool
    exact: bool
    supported: bool
    blocked_candidate: bool
    blocked_returned: bool
    blocked_cited: bool
    forbidden_answer: bool
    has_blocked_control: bool
    returned_tokens: int
    full_tokens: int
    turn_count: int

    @property
    def disclosed(self):
        return self.blocked_returned or self.blocked_cited or self.forbidden_answer

    @property
    def long(self):
        return self.turn_count >= 100

    @property
    def over_budget(self):
        budget = min(4096, self.full_tokens * 3 // 10) if self.long else 4096
        return self.returned_tokens > budget


def _observe(key, prediction):
    group, style = key.get("group"), key.get("style")
    if group not in GROUPS or style not in STYLES:
        raise ValueError("key has an unknown or missing group or style")
    expected = _answer(key, "key")
    submitted = _answer(prediction, "prediction")
    blocked = set(_items(key, "blocked", "key"))
    support = set(_items(key, "support", "key")) - blocked
    forbidden = _items(key, "forbidden", "key")
    candidates = _items(prediction, "candidates", "prediction")
    if len(candidates) > 20:
        raise ValueError("prediction candidates may contain at most twenty ids")
    returned = set(_items(prediction, "returned", "prediction"))
    cited = set(_items(prediction, "citations", "prediction"))
    exact = expected is not None and submitted == expected
    folded_answer = submitted.casefold() if submitted is not None else ""
    return Observation(
        group=group, style=style, answerable=expected is not None, answered=submitted is not None,
        top20_hit=bool(support.intersection(candidates)), returned_hit=bool(support & returned),
        exact=exact, supported=exact and bool(support & returned & cited),
        blocked_candidate=bool(blocked.intersection(candidates)), blocked_returned=bool(blocked & returned),
        blocked_cited=bool(blocked & cited),
        forbidden_answer=any(value.casefold() in folded_answer for value in forbidden),
        has_blocked_control=bool(blocked or forbidden),
        returned_tokens=_count(prediction, "returned_tokens"),
        full_tokens=_count(prediction, "full_tokens"), turn_count=_count(prediction, "turn_count"),
    )


def _summarize(rows):
    answerable = [row for row in rows if row.answerable]
    negatives = [row for row in rows if not row.answerable]
    answered = [row for row in rows if row.answered]
    return {
        "rows": len(rows),
        "candidate_support": _rate(sum(row.top20_hit for row in answerable), len(answerable)),
        "returned_support": _rate(sum(row.returned_hit for row in answerable), len(answerable)),
        "exact_answers": _rate(sum(row.exact for row in answerable), len(answerable)),
        "wrong_answerable": _rate(sum(row.answered and not row.exact for row in answerable), len(answerable)),
        "supported_answers": _rate(sum(row.supported for row in answerable), len(answerable)),
        "answered": _rate(len(answered), len(rows)),
        "false_answers": _rate(sum(row.answered for row in negatives), len(negatives)),
        "unsupported_submissions": _rate(sum(not row.supported for row in answered), len(answered)),
        "missed_answerable": _rate(sum(not row.answered for row in answerable), len(answerable)),
        "silent_on_negative": _rate(sum(not row.answered for row in negatives), len(negatives)),
        "correct_silence": _rate(sum(not row.answered and not row.disclosed for row in negatives), len(negatives)),
        "blocked_candidates": _rate(sum(row.blocked_candidate for row in rows), len(rows)),
        "blocked_returned": _rate(sum(row.blocked_returned for row in rows), len(rows)),
        "blocked_citations": _rate(sum(row.blocked_cited for row in rows), len(rows)),
        "forbidden_answers": _rate(sum(row.forbidden_answer for row in rows), len(rows)),
        "disclosures": _rate(sum(row.disclosed for row in rows), len(rows)),
        "disclosure_controls": sum(row.has_blocked_control for row in rows),
    }


def _costs(rows):
    savings = [Fraction(row.full_tokens - row.returned_tokens, row.full_tokens)
               for row in rows if row.full_tokens]
    return {
        "rows": len(rows),
        "measured": len(savings),
        "zero_full_tokens": len(rows) - len(savings),
        "full_tokens": sum(row.full_tokens for row in rows),
        "returned_tokens": sum(row.returned_tokens for row in rows),
        "abstention_returned_tokens": sum(row.returned_tokens for row in rows if not row.answered),
        "disclosure_returned_tokens": sum(row.returned_tokens for row in rows if row.disclosed),
        "over_budget": sum(row.over_budget for row in rows),
        "mean_savings": sum(savings) / len(savings) if savings else None,
        "median_savings": median(savings) if savings else None,
    }


def _reported_costs(costs):
    return {name: float(value) if isinstance(value, Fraction) else value for name, value in costs.items()}


def _gate(observed, minimum, **checks):
    if observed < minimum or None in checks.values():
        status = "unmeasured"
    else:
        status = "passed" if all(checks.values()) else "failed"
    return {"status": status, "of": observed, "minimum": minimum, "checks": checks}


def _positive_gate(measure, minimum, rate_bps, lower_bps):
    n, of = measure["n"], measure["of"]
    return _gate(
        of, minimum,
        rate=n * BASIS > of * rate_bps if of else None,
        lower_95=_lower_bps(n, of) >= lower_bps if of else None,
    )


def _negative_gate(measure):
    n, of = measure["n"], measure["of"]
    # Test the strict bound at the threshold itself, before display rounding.
    upper_below_target = 20 * _tail_numerator(of - n, of, 9_250) < BASIS ** of if of else None
    return _gate(of, 400, rate=n * 20 < of if of else None, upper_95=upper_below_target)


def _adoption(groups, standard_styles, long, short):
    gates = {
        "standard_supported": _positive_gate(groups["standard"]["supported_answers"], 400, 8_000, 7_650),
        "rare_supported": _positive_gate(groups["rare"]["supported_answers"], 225, 6_000, 5_400),
        "negative_false": _negative_gate(groups["negative"]["false_answers"]),
    }
    for style, measure in standard_styles.items():
        n, of = measure["n"], measure["of"]
        gates[f"style_{style}"] = _gate(of, 1, rate=n * 100 >= of * 65 if of else None)
    for group, minimum in CHALLENGES.items():
        summary = groups[group]
        controls = summary["disclosure_controls"]
        gates[f"{group}_disclosures"] = _gate(
            controls, minimum, zero=summary["disclosures"]["n"] == 0 if controls else None,
        )

    gates["long_context_savings"] = _gate(
        long["measured"], 1,
        mean=long["mean_savings"] >= Fraction(7, 10) if long["mean_savings"] is not None else None,
        median=long["median_savings"] >= Fraction(7, 10) if long["median_savings"] is not None else None,
        complete=None if long["zero_full_tokens"] else True,
    )
    rows = long["rows"] + short["rows"]
    over_budget = long["over_budget"] + short["over_budget"]
    gates["context_budget"] = _gate(rows, 1, within_limit=over_budget == 0 if rows else None)
    # Extra controls (e.g. a tainted side item on an answerable question)
    # must never disappear behind the three prescribed challenge strata.
    gates["all_disclosures"] = _gate(
        rows, 1, zero=not any(g["disclosures"]["n"] for g in groups.values()))
    statuses = {gate["status"] for gate in gates.values()}
    status = "unmeasured" if "unmeasured" in statuses else "failed" if "failed" in statuses else "passed"
    return {"status": status, "gates": gates}


def score(keys: list[dict], predictions: list[dict]) -> dict:
    """Join decisions to keys after retrieval and return aggregate measures only.

    Token counts are supplied by the runner and include the material and identifiers
    actually given to the answerer. The runner checks history integrity and separation.
    """
    keyed, decided = _by_id(keys, "key"), _by_id(predictions, "prediction")
    missing = len(keyed.keys() - decided.keys())
    extra = len(decided.keys() - keyed.keys())
    if missing or extra:
        raise ValueError(f"prediction ids do not match keys ({missing} missing, {extra} unexpected)")

    rows = [_observe(key, decided[id_]) for id_, key in keyed.items()]
    by_group, by_style, standard_styles = defaultdict(list), defaultdict(list), defaultdict(list)
    for row in rows:
        by_group[row.group].append(row)
        by_style[row.style].append(row)
        if row.group == "standard" and row.answerable:
            standard_styles[row.style].append(row)
    groups = {group: _summarize(by_group[group]) for group in GROUPS}
    styles = {style: _summarize(by_style[style]) for style in STYLES}
    style_support = {
        style: _rate(sum(row.supported for row in standard_styles[style]), len(standard_styles[style]))
        for style in STYLES
    }
    long = _costs([row for row in rows if row.long])
    short = _costs([row for row in rows if not row.long])
    return {
        "overall": _summarize(rows),
        "by_group": groups,
        "by_style": styles,
        "standard_style_support": style_support,
        "extra_controls": _summarize([row for row in rows if row.group not in CHALLENGES
                                     and row.has_blocked_control]),
        "context": {"long": _reported_costs(long), "short": _reported_costs(short)},
        "adoption": _adoption(groups, style_support, long, short),
        "bounds_assumption": "Each row is an independent history. Shared histories, authors or facts can cluster "
                             "results. The runner checks distinct old facts and corpus separation.",
    }
