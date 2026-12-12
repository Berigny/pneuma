"""Run the synthetic subject walk against the reference classifier."""

import json
from pathlib import Path

from ref import reason, subject


ROOT = Path(__file__).resolve().parents[1]
S1 = ("0", "O", "X", "1", "2", "O", "X", "3")
S2 = ("4", "O", "X", "5", "6", "O", "X", "7")
TURN = "sha256:" + "1" * 64
DESCRIBE = {"goal": "describe", "prompt": "What happened when the integration test timed out?"}
CHANGE = {"goal": "transition", "prompt": "Should the job's limit go from 30 to 60 seconds?"}
RERUN = ("rerun_progresses_and_completes", TURN)
POLICY = ("override_allowed", TURN)
STALL = ("stall_observed", TURN)
SNAPSHOTS = {"10": (RERUN, POLICY), "11": (RERUN, POLICY, STALL)}


def assertion(predicate, provenance="checked", evidence=(), conflict=None):
    return subject.Assertion(
        subject=TURN,
        predicate=predicate,
        args=(TURN,),
        context="subject-spike",
        conflict=conflict,
        evidence=evidence,
        provenance=provenance,
    )


def evaluate(rule_set, proposal, seq):
    checked = SNAPSHOTS[seq]
    transition = proposal["goal"] == "transition"
    inferred = (("change_proposed", TURN),) if transition else ()
    run_ = subject.run(rule_set, (*checked, *inferred))

    def claim(predicate, rule_id, provenance="checked", evidence=(), conflict=None):
        assertion_ = assertion(predicate, provenance, evidence, conflict)
        status = subject.classify(run_, assertion_, rule_id=rule_id)
        support = reason.why(run_, assertion_.atom())
        if support is not None:
            return {"status": status, "why": support}
        refusal = reason.why_not(run_, rule_id, assertion_.atom())
        return {"status": status, "why_not": refusal}

    claims = {"3": claim("rerun_completed", "record-checked-rerun", evidence=(RERUN,))}
    passes = [
        {"from": "0", "to": "1", "O": {"current_timeout_seconds": "30"},
         "X": {"outcome": "no-applicable-adaptation"}},
        {"from": "2", "to": "3", "O": {"checked": [RERUN]},
         "X": {"claim_at": "3", "outcome": "no-applicable-adaptation"}},
    ]
    if transition:
        claims.update({
            "5": claim("recommend_override", "allow-scoped-override", evidence=(RERUN, POLICY)),
            "6": claim("report_recommendation", "report-result", evidence=(RERUN, POLICY)),
            "7": {"status": "unknown", "missing": "observed adoption and normal operation"},
        })
        passes.extend([
            {"from": "4", "to": "5", "O": {"checked": [fact for fact in checked if fact != RERUN]},
             "X": {"claim_at": "5", "outcome": claims["5"]["status"]}},
            {"from": "6", "to": "7", "O": {"requires": "observed adoption and normal operation"},
             "X": {"claim_at": "7", "outcome": "no-applicable-adaptation"}},
        ])
    return {
        "read_seq": seq,
        "kind_address": "b6-s1",
        "proposal": proposal,
        "steps": S1 + S2 if transition else S1,
        "passes": passes,
        "claims": claims,
        "derivation": run_.to_json(),
    }


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def main():
    text = (ROOT / "spikes" / "subject-walk.toml").read_text(encoding="utf-8")
    compiled = reason.compile_set(reason.parse_toml(text))
    description = evaluate(compiled, DESCRIBE, "10")
    before = evaluate(compiled, CHANGE, "10")
    after = evaluate(compiled, CHANGE, "11")
    require(description["steps"][-1] == "3", "The descriptive walk must close at node 3")
    require(description["claims"]["3"]["status"] == "strictly-established", "The checked rerun must hold")
    require(before["steps"][-1] == "7", "The transition walk must reach node 7")
    require(before["claims"]["5"]["status"] == "defeasibly-warranted", "The checked rerun must support the override")
    require(before["claims"]["6"]["status"] == "defeasibly-warranted", "A fixed rule must preserve the earlier default")
    require(before["claims"]["7"]["status"] == "unknown", "A recommendation does not establish adoption")
    require(after["claims"]["5"]["status"] == "defeated", "The later stall must defeat the override")
    require(after["claims"]["6"]["status"] == "unknown", "The downstream claim must lose its premise")
    require(after["claims"]["3"] == before["claims"]["3"], "The later stall must preserve the earlier observation")
    blocked = after["claims"]["5"]["why_not"]["candidates"]
    require(blocked[0]["overturned_by"] == ["checked-stall"], "The trace must name the checked condition")
    require(after["passes"][2]["X"]["outcome"] == "defeated", "The adaptation pass must report defeat")
    for trace in (description, before, after):
        saved = json.loads(json.dumps(trace))
        replayed = evaluate(compiled, saved["proposal"], saved["read_seq"])
        require(json.loads(json.dumps(replayed)) == saved, "Replay changed a saved trace")
    print(json.dumps({"description": description, "before": before, "after": after}, indent=2))


if __name__ == "__main__":
    main()
