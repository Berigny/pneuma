"""Run the synthetic subject walk against the reference classifier.

Every O and X record is derived from the rule run, the pass map beside the
rule set (spikes/subject-walk.passes.toml) and the facts at the snapshot's
sequence (tools/ref/passes.py). None is written here.
"""

import json
from pathlib import Path

from ref import passes, reason, subject


ROOT = Path(__file__).resolve().parents[1]
TURN = "sha256:" + "1" * 64
CONTEXT = "subject-spike"
DESCRIBE = {"goal": "describe", "prompt": "What happened when the integration test timed out?"}
CHANGE = {"goal": "transition", "prompt": "Should the job's limit go from 30 to 60 seconds?"}
TIMEOUT = ("timed_out_at_limit", TURN, "30")
RERUN = ("rerun_progresses_and_completes", TURN)
POLICY = ("override_allowed", TURN)
STALL = ("stall_observed", TURN)
PROPOSED = ("change_proposed", TURN)
SNAPSHOTS = {"10": (TIMEOUT, RERUN, POLICY), "11": (TIMEOUT, RERUN, POLICY, STALL)}


def facts(proposal, seq):
    """The facts at a snapshot's sequence, with the proposal's inferred fact
    for a transition goal."""
    inferred = (PROPOSED,) if proposal["goal"] == "transition" else ()
    return (*SNAPSHOTS[seq], *inferred)


def load():
    """The spike's rule set, compiled, and its pass map."""
    text = (ROOT / "spikes" / "subject-walk.toml").read_text(encoding="utf-8")
    compiled = reason.compile_set(reason.parse_toml(text))
    pass_map = passes.load_text((ROOT / "spikes" / "subject-walk.passes.toml").read_text(encoding="utf-8"))
    return compiled, pass_map


def assertion(predicate, provenance="checked", evidence=(), conflict=None):
    return subject.Assertion(
        subject=TURN,
        predicate=predicate,
        args=(TURN,),
        context=CONTEXT,
        conflict=conflict,
        evidence=evidence,
        provenance=provenance,
    )


def evaluate(rule_set, pass_map, proposal, seq):
    transition = proposal["goal"] == "transition"
    run_ = subject.run(rule_set, facts(proposal, seq))
    walked = passes.walk(run_, pass_map, TURN, CONTEXT, proposal["goal"])

    def claim(predicate, rule_id, provenance="checked", evidence=(), conflict=None):
        assertion_ = assertion(predicate, provenance, evidence, conflict)
        status = subject.classify(run_, assertion_, rule_id=rule_id)
        support = reason.why(run_, assertion_.atom())
        if support is not None:
            return {"status": status, "why": support}
        refusal = reason.why_not(run_, rule_id, assertion_.atom())
        return {"status": status, "why_not": refusal}

    claims = {"3": claim("rerun_completed", "record-checked-rerun", evidence=(RERUN,))}
    if transition:
        claims.update({
            "5": claim("recommend_override", "allow-scoped-override", evidence=(RERUN, POLICY)),
            "6": claim("report_recommendation", "report-result", evidence=(RERUN, POLICY)),
            "7": claim("override_actualised", "observe-adoption"),
        })
    return {
        "read_seq": seq,
        "kind_address": "b6-s1",
        "proposal": proposal,
        "rule_set": {"id": rule_set.id, "hash": rule_set.hash},
        "pass_map": {"set": pass_map.set, "sha256": pass_map.sha256},
        "steps": walked["steps"],
        "passes": walked["passes"],
        "claims": claims,
        "derivation": run_.to_json(),
    }


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def main():
    compiled, pass_map = load()
    require(passes.check(compiled, pass_map) == [], "The pass map must pass its check")
    description = evaluate(compiled, pass_map, DESCRIBE, "10")
    before = evaluate(compiled, pass_map, CHANGE, "10")
    after = evaluate(compiled, pass_map, CHANGE, "11")
    require(description["steps"][-1] == "3", "The descriptive walk must close at node 3")
    require(len(description["passes"]) == 2, "The descriptive walk has two passes")
    require(description["claims"]["3"]["status"] == "strictly-established", "The checked rerun must hold")
    require(description["passes"][0]["O"]["checked"] == [list(TIMEOUT)], "Origin's pass must read the timeout")
    require(description["passes"][1]["O"]["held"] == [{"rule": "record-checked-rerun", "head": ["rerun_completed", TURN]}],
            "The rerun is a fixed-rule conclusion at O")
    require(all(p["X"] == {"outcome": passes.NO_ADAPTATION} for p in description["passes"]),
            "A pass of fixed rules only has no applicable adaptation")
    require(before["steps"][-1] == "7", "The transition walk must reach node 7")
    require(before["claims"]["5"]["status"] == "defeasibly-warranted", "The checked rerun must support the override")
    require(before["claims"]["6"]["status"] == "defeasibly-warranted", "A fixed rule must preserve the earlier default")
    require(before["claims"]["7"]["status"] == "unknown", "A recommendation does not establish adoption")
    adoption = before["passes"][3]["O"]["gaps"]
    require([g["missing"] for g in adoption if g["rule"] == "observe-adoption"] == [[["override_adoption_observed", TURN]]],
            "The actualisation pass must name observed adoption as its gap")
    require(before["passes"][2]["X"]["defaults"][0]["status"] == "defeasibly-warranted",
            "The adaptation pass must report the warranted override")
    require(after["claims"]["5"]["status"] == "defeated", "The later stall must defeat the override")
    require(after["claims"]["6"]["status"] == "unknown", "The downstream claim must lose its premise")
    require(after["claims"]["3"] == before["claims"]["3"], "The later stall must preserve the earlier observation")
    blocked = after["claims"]["5"]["why_not"]["candidates"]
    require(blocked[0]["overturned_by"] == ["checked-stall"], "The trace must name the checked condition")
    override = after["passes"][2]["X"]["defaults"][0]
    require(override["status"] == "defeated", "The adaptation pass must report defeat")
    require(override["overturned_by"] == ["checked-stall"], "The adaptation pass must name the overturn condition")
    require(list(STALL) in after["passes"][2]["O"]["checked"], "The stall is a checked premise at O")
    require(after["steps"][-1] == "7" and len(after["passes"]) == 4, "A defeated pass must not stop the walk")
    for trace in (description, before, after):
        saved = json.loads(json.dumps(trace))
        replayed = evaluate(compiled, pass_map, saved["proposal"], saved["read_seq"])
        require(json.loads(json.dumps(replayed)) == saved, "Replay changed a saved trace")
    print(json.dumps({"description": description, "before": before, "after": after}, indent=2))


if __name__ == "__main__":
    main()
