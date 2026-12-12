"""Synthetic Epic 40 shared-vocabulary spike.

This spike uses the reference rule engine (tools/ref/reason.py) and the rule
set in spikes/epic40-query.toml to trace the reporting requirement change
through the obligation, software and design-system kinds. It is entirely
synthetic: every identifier, revision, API release, pattern version and test is
invented for the fixture.

Test results enter as CI-captured test-run reports admitted under
docs/contracts/ontology.md section 4 (the decision of 2026-12-12: captured runs
only). A pasted report is refused and supports nothing. Each snapshot's inputs
are pinned by hash, so replay detects an altered input and reports an erased
report as unavailable (RULE-40-06).

Run with Python 3.11 or later:
    python3 -B tools/spike_epic40_query.py
"""

import copy
import json
from pathlib import Path

from ref import canon, ontology, reason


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
    """Build one synthetic snapshot: its inventory facts, and the test atoms
    its CI-captured test-run report states as passed."""
    tests = []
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
        tests.append(atom("test_draft_ok", api))

    if receipt is not None:
        tests.append(atom("test_submit_receipt", api, receipt))
        if receipt == RECEIPT:
            facts.append(atom("is_receipt", receipt))
        if wrong_entity:
            facts.append(atom("same_name_wrong_entity", receipt))

    if exception is not None:
        tests.append(atom("test_submit_exception", api, exception))
        if exception == APPROVED_REF:
            facts.append(atom("is_approved_reference", exception))

    if refused:
        tests.append(atom("test_submit_refused", api))

    if pattern_version is not None:
        facts.append(atom("snapshot_pattern", name, pattern_version))
        if pattern_guidance == "optional":
            facts.append(atom("pattern_guidance_optional", pattern_version))
        elif pattern_guidance == "required":
            facts.append(atom("pattern_guidance_required", pattern_version))

    return tuple(facts), tuple(tests)


def test_report(api, tests, path="ci-capture"):
    """The test-run report for an API release, captured from CI unless a
    path says otherwise. Its one input is the pinned release artifact."""
    output = {"passed": [list(t) for t in tests]}
    return {"tool": "example-test-runner", "tool_version": "1.0.0", "kind": "test-run", "path": path,
            "inputs": [artifact_hash(api)], "output_sha256": ontology.output_hash(output), "output": output}


def artifact_hash(api):
    return ontology.sha256(f"synthetic release artifact {api}\n")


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
    "pasted-tests": snapshot_facts(
        "pasted-tests",
        revision=REVISED_REV,
        api=API_REVISED,
        implements=REVISED_REV,
        draft_ok=True,
        receipt=RECEIPT,
        exception=APPROVED_REF,
        refused=True,
    ),
}

API = {
    "A": API_BASELINE,
    "B": API_REVISED,
    "C": API_REVISED,
    "D": API_REVISED,
    "wrong-version": API_BASELINE,
    "wrong-entity": API_REVISED,
    "missing-receipt": API_REVISED,
    "pasted-tests": API_REVISED,
}

# How each snapshot's test report reached the log.
PATHS = {name: "paste" if name == "pasted-tests" else "ci-capture" for name in SNAPSHOTS}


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
    "pasted-tests": {
        "obligation": None,
        "software": False,
        "design_system": None,
        "reason": "the test report was pasted, so it is inferred and supports nothing",
    },
}


def bundle(name):
    """A snapshot's pinned inputs: its inventory facts with their hash, and
    its test report."""
    inventory, tests = SNAPSHOTS[name]
    inv = sorted(list(f) for f in inventory)
    return {"snapshot": name, "inventory": inv, "inventory_sha256": canon.digest(inv),
            "pinned": [artifact_hash(API[name])], "report": test_report(API[name], tests, PATHS[name])}


def facts_of(saved):
    """The facts a saved bundle gives: its inventory and whatever its report
    admits. Returns (facts, admission), where admission is "admitted", a
    refusal code, "altered-input" or "unavailable"."""
    if canon.digest(saved["inventory"]) != saved["inventory_sha256"]:
        return None, "altered-input"
    rep = saved["report"]
    if rep.get("erased"):
        return None, "unavailable"
    if ontology.output_hash(rep["output"]) != rep["output_sha256"]:
        return None, "altered-input"
    inventory = tuple(tuple(f) for f in saved["inventory"])
    try:
        admitted = ontology.admit(rep, {"pinned": saved["pinned"]})
    except ontology.Refused as e:
        return inventory, e.code
    return inventory + tuple(tuple(f) for f in admitted["facts"]), "admitted"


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
    for name in SNAPSHOTS:
        saved = bundle(name)
        facts, admission = facts_of(saved)
        require(admission == ("inferred-path" if PATHS[name] == "paste" else "admitted"),
                f"{name}: test report {admission}")
        run = reason.run(compiled, facts)
        results[name] = {
            "bundle": saved,
            "admission": admission,
            "status": status(run, name, API[name]),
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

    # Replay check (E40-T06): a saved bundle, read back from JSON, gives the
    # same derivation.
    for name, saved in results.items():
        bundle_ = json.loads(json.dumps(saved["bundle"]))
        facts, _ = facts_of(bundle_)
        replayed = reason.run(compiled, facts)
        require(json.loads(json.dumps(replayed.to_json())) == json.loads(json.dumps(saved["derivation"])),
                f"{name}: replay changed the derivation")

    # Altered and erased inputs (RULE-40-06): each is detected before any run.
    altered = copy.deepcopy(results["B"]["bundle"])
    altered["inventory"][0][1] = "C"
    require(facts_of(altered) == (None, "altered-input"), "an altered inventory fact was not detected")
    forged = copy.deepcopy(results["B"]["bundle"])
    forged["report"]["output"]["passed"].append(["test_submit_refused", API_BASELINE])
    require(facts_of(forged) == (None, "altered-input"), "an altered test report was not detected")
    erased = copy.deepcopy(results["B"]["bundle"])
    erased["report"] = {"erased": True, "output_sha256": erased["report"]["output_sha256"]}
    require(facts_of(erased) == (None, "unavailable"), "an erased report was not reported unavailable")

    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
