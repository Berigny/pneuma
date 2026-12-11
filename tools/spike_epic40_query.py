"""Synthetic Epic 40 shared-vocabulary spike.

This spike uses the reference rule engine (tools/ref/reason.py) and the rule
set in spikes/epic40-query.toml to trace the reporting requirement change
through the obligation, software and design-system kinds. It is entirely
synthetic: every identifier, revision, API release, pattern version and test is
invented for the fixture.

Run with Python 3.11 or later:
    python3 -B tools/spike_epic40_query.py
"""

import json
from pathlib import Path

from ref import reason


ROOT = Path(__file__).resolve().parents[1]
RULE_SET_PATH = ROOT / "spikes" / "epic40-query.toml"

REQUIREMENT = "req:REOR-EVIDENCE-001"
BASELINE_REV = "rev:REOR-EVIDENCE-001/1.0"
REVISED_REV = "rev:REOR-EVIDENCE-001/2.0"
API_BASELINE = "api:reor-api/1.2.0"
API_REVISED = "api:reor-api/1.3.0"
RECEIPT = "entity:RECEIPT-2026-Q1"
APPROVED_REF = "entity:APPROVED-REF-42"
WRONG_ENTITY = "entity:UNRELATED-RECEIPT"
PATTERN_BASELINE = "ui:upload-field/4.1.0"
PATTERN_CORRECTED = "ui:upload-field/4.2.0"


def atom(pred, *args):
    return (pred, *args)


def snapshot_facts(name, *, revision, api, implements, draft_ok,
                   receipt=None, exception=None, refused=False,
                   wrong_entity=False, pattern_version=None,
                   pattern_guidance=None):
    """Build the checked facts for one synthetic snapshot."""
    facts = [
        atom("snapshot_requirement", name, revision),
        atom("snapshot_api", name, api),
        atom("api_implements", api, implements),
    ]
    if revision == BASELINE_REV:
        facts.append(atom("revision_baseline", revision))
    else:
        facts.append(atom("revision_revised", revision))

    if draft_ok:
        facts.append(atom("test_draft_ok", api))

    if receipt is not None:
        facts.append(atom("test_submit_receipt", api, receipt))
        if receipt == RECEIPT:
            facts.append(atom("is_receipt", receipt))
        if wrong_entity:
            facts.append(atom("same_name_wrong_entity", receipt))

    if exception is not None:
        facts.append(atom("test_submit_exception", api, exception))
        if exception == APPROVED_REF:
            facts.append(atom("is_approved_reference", exception))

    if refused:
        facts.append(atom("test_submit_refused", api))

    if pattern_version is not None:
        facts.append(atom("snapshot_pattern", name, pattern_version))
        if pattern_guidance == "optional":
            facts.append(atom("pattern_guidance_optional", pattern_version))
        elif pattern_guidance == "required":
            facts.append(atom("pattern_guidance_required", pattern_version))

    return tuple(facts)


SNAPSHOTS = {
    "A": snapshot_facts(
        "A",
        revision=BASELINE_REV,
        api=API_BASELINE,
        implements=BASELINE_REV,
        draft_ok=True,
        pattern_version=PATTERN_BASELINE,
        pattern_guidance="optional",
    ),
    "B": snapshot_facts(
        "B",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
        pattern_version=PATTERN_BASELINE,
        pattern_guidance="optional",
    ),
    "C": snapshot_facts(
        "C",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
        pattern_version=PATTERN_CORRECTED,
        pattern_guidance="required",
    ),
    "D": snapshot_facts(
        "D",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
        # pattern evidence omitted
    ),
    "wrong-version": snapshot_facts(
        "wrong-version",
        revision=REVISED_REV,
        api=API_BASELINE,
        implements=BASELINE_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
    ),
    "wrong-entity": snapshot_facts(
        "wrong-entity",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=WRONG_ENTITY,
        exception=APPROVED_REF,
        refused=True,
        wrong_entity=True,
    ),
    "missing-receipt": snapshot_facts(
        "missing-receipt",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=None,
        exception=APPROVED_REF,
        refused=True,
    ),
}


EXPECTED = {
    "A": {
        "obligation": "satisfied",
        "software": False,
        "design_system": None,
        "reason": "baseline revision permits submission without evidence",
    },
    "B": {
        "obligation": "satisfied",
        "software": True,
        "design_system": "review-needed",
        "reason": "revised API passes all cases, but the old pattern guidance is stale",
    },
    "C": {
        "obligation": "satisfied",
        "software": True,
        "design_system": "satisfied",
        "reason": "revised API passes all cases and the corrected pattern guidance matches",
    },
    "D": {
        "obligation": "satisfied",
        "software": True,
        "design_system": None,
        "reason": "revised API passes all cases; pattern evidence omitted so design-system status is unknown",
    },
    "wrong-version": {
        "obligation": None,
        "software": False,
        "design_system": None,
        "reason": "baseline API release is not linked to the revised requirement revision",
    },
    "wrong-entity": {
        "obligation": None,
        "software": False,
        "design_system": None,
        "reason": "the receipt test names an entity that is not a verified receipt",
    },
    "missing-receipt": {
        "obligation": None,
        "software": False,
        "design_system": None,
        "reason": "the default receipt submission case has no checked evidence",
    },
}


def status(run, snapshot, api):
    sw = ("software_satisfies", snapshot, api)
    obl = ("obligation_satisfied", snapshot)
    ds_sat = ("design_system_satisfied", snapshot)
    ds_rev = ("design_system_review_needed", snapshot)
    ds_unk = ("design_system_unknown", snapshot)

    design_system = None
    if reason.why(run, ds_sat):
        design_system = "satisfied"
    elif reason.why(run, ds_rev):
        design_system = "review-needed"
    elif reason.why(run, ds_unk):
        design_system = "unknown"

    return {
        "software_satisfies": bool(reason.why(run, sw)),
        "obligation_satisfied": bool(reason.why(run, obl)),
        "design_system": design_system,
        "software_why_not": reason.why_not(run, "software-satisfies", sw)
            if not reason.why(run, sw) else None,
        "obligation_why_not": reason.why_not(run, "revised-obligation", obl)
            if not reason.why(run, obl) else None,
    }


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def main():
    rule_set = RULE_SET_PATH.read_text(encoding="utf-8")
    compiled = reason.compile_set(reason.parse_toml(rule_set))

    results = {}
    for name, facts in SNAPSHOTS.items():
        run = reason.run(compiled, facts)
        api = {
            "A": API_BASELINE,
            "B": API_REVISED,
            "C": API_REVISED,
            "D": API_REVISED,
            "wrong-version": API_BASELINE,
            "wrong-entity": API_REVISED,
            "missing-receipt": API_REVISED,
        }[name]
        results[name] = {
            "facts": facts,
            "status": status(run, name, api),
            "derivation": run.to_json(),
        }

    # Conformance checks
    for name, expected in EXPECTED.items():
        actual = results[name]["status"]
        if expected["obligation"] == "satisfied":
            require(actual["obligation_satisfied"], f"{name}: obligation should be satisfied")
        else:
            require(not actual["obligation_satisfied"], f"{name}: obligation should not be satisfied")
        require(actual["software_satisfies"] == expected["software"], f"{name}: software status mismatch")
        require(actual["design_system"] == expected["design_system"], f"{name}: design-system status mismatch")

    # Replay check (E40-T06): a saved result round-trips through JSON.
    for name, saved in results.items():
        replayed = reason.run(compiled, saved["facts"])
        require(json.loads(json.dumps(replayed.to_json())) == json.loads(json.dumps(saved["derivation"])),
                f"{name}: replay changed the derivation")

    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
