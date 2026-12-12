"""Subject walk classifier (docs/contracts/subject-walk.md).

An assertion is the unit a subject walk classifies. It carries a subject key,
a predicate and its arguments, a context, an optional coordinate, an optional
declared conflict key, evidence references, and a provenance of checked or
inferred.

    classify(run, assertion, applicable=True, rule_id=None)

returns one of the seven statuses in first-matching order:

    strictly-established, defeasibly-warranted, refuted, unresolved,
    defeated, unknown, not-applicable

A fixed-conflict run error is raised as WalkError and gives no status.
"""

from dataclasses import dataclass
from typing import Optional

from . import reason


STATUSES = (
    "strictly-established",
    "defeasibly-warranted",
    "refuted",
    "unresolved",
    "defeated",
    "unknown",
    "not-applicable",
)


@dataclass(frozen=True)
class Assertion:
    """The shape of one subject assertion (contract section 1)."""

    subject: str
    predicate: str
    args: tuple
    context: str
    coordinate: Optional[str] = None
    conflict: Optional[str] = None
    evidence: tuple = ()
    provenance: str = "checked"

    def __post_init__(self):
        if self.provenance not in ("checked", "inferred"):
            raise ValueError(f"provenance must be checked or inferred, got {self.provenance!r}")

    def atom(self):
        return (self.predicate,) + self.args


class WalkError(Exception):
    """A fixed-conflict run error: the walk fails with no status."""

    def __init__(self, detail):
        self.detail = detail
        super().__init__(detail.get("code", "walk-error"))


def run(compiled, facts):
    """Run a compiled set, turning a fixed-conflict error into WalkError."""
    try:
        return reason.run(compiled, facts)
    except reason.RunError as err:
        if err.detail.get("code") == "fixed-conflict":
            raise WalkError(err.detail) from err
        raise


def _checked_facts(run_):
    """The subset of given facts whose predicate origin is checked."""
    preds = run_.compiled.preds
    return {a for a in run_.facts if preds[a[0]].origin == "checked"}


def _strictly_established(run_, atom, checked, seen=None):
    """Whether atom is held by fixed rules over checked facts only."""
    if seen is None:
        seen = set()
    if atom in seen:
        return False
    seen.add(atom)
    if atom in checked:
        return True
    support = reason.why(run_, atom)
    if support is None or "by" not in support:
        return False
    for candidate in support["by"]:
        if candidate["kind"] != "fixed":
            continue
        body = [tuple(body_atom) for body_atom in candidate["body"] if body_atom[0] not in reason.COMPARISONS]
        if all(_strictly_established(run_, body_atom, checked, seen) for body_atom in body):
            return True
    return False


def _has_checked_support(run_, atom, checked, seen=None):
    """Whether some held derivation of atom has at least one checked leaf."""
    if seen is None:
        seen = set()
    if atom in seen:
        return False
    seen.add(atom)
    if atom in checked:
        return True
    support = reason.why(run_, atom)
    if support is None or "given" in support or "by" not in support:
        return False
    for candidate in support["by"]:
        body = [tuple(body_atom) for body_atom in candidate["body"] if body_atom[0] not in reason.COMPARISONS]
        if any(_has_checked_support(run_, body_atom, checked, seen) for body_atom in body):
            return True
    return False


def _candidates(run_, rule_id, atom):
    """Trace candidates for one rule concluding one ground head."""
    cs = run_.compiled
    rule = cs.rules.get(rule_id)
    if rule is None:
        return []
    stage = cs.stage[rule.head[0]]
    return [
        c
        for c in run_.trace[stage - 1]["candidates"]
        if c["rule"] == rule_id and tuple(c["head"]) == atom
    ]


def _held_opposite(run_, assertion):
    """A held atom that conflicts with assertion under its declared conflict."""
    if assertion.conflict is None:
        return None
    cs = run_.compiled
    conflict = next((c for c in cs.conflicts if c.id == assertion.conflict), None)
    if conflict is None:
        return None
    atom = assertion.atom()
    for held in run_.held():
        if conflict.joins(atom, held):
            return held
    return None


def classify(run_, assertion, applicable=True, rule_id=None):
    """Classify one assertion by the contract's first-matching order.

    applicable: False forces not-applicable (scope/schema check only).
    rule_id: the rule the assertion asks about; needed to report blocked,
        outranked, undecided or overturned candidates.
    """
    if not applicable:
        return "not-applicable"

    atom = assertion.atom()

    # 1. Held: strictly established if derivable from checked facts by fixed
    # rules only; defeasibly warranted if held with checked support; otherwise
    # a held inference without checked support establishes nothing.
    if atom in run_.held():
        checked = _checked_facts(run_)
        if _strictly_established(run_, atom, checked):
            return "strictly-established"
        if _has_checked_support(run_, atom, checked):
            return "defeasibly-warranted"
        return "unknown"

    # 2. Held opposite under a declared conflict.
    if _held_opposite(run_, assertion) is not None:
        return "refuted"

    # 3-5. Examine this assertion's own candidates if a rule was supplied.
    if rule_id is not None:
        cands = _candidates(run_, rule_id, atom)
        if any(c["fate"] in ("blocked", "outranked") for c in cands):
            return "refuted"
        if any(c["fate"] == "undecided" for c in cands):
            return "unresolved"
        if any(c["fate"] == "overturned" for c in cands):
            return "defeated"

    # 6. No applicable support on either side.
    return "unknown"
