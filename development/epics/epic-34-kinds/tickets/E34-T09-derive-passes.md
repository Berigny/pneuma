# E34-T09 · Derive the O and X passes from the rule run

## Summary

**Role** engineer. **Target** a pass map for the subject rule set, a derivation of each O and X record from the run, and a check that a rule consumes only what it declares. **Depends on** [E34-T08](E34-T08-subject-status-reference.md).

[Finding 03](../findings/03-ontology-integration.md), I05.

## Tasks

1. Add a pass map beside the subject rule set: for each pass (`0→1`, `2→3`, `4→5`, `6→7`), the rules and overturn conditions that serve it and the predicates it may consume from earlier passes. Keep the map app-owned data outside the engine's rule syntax, so the engine and the shipped sets keep their ids and hashes.
2. Derive each pass in the reference:
   - **O (constraint)**: the checked premises present, the fixed-rule conclusions held, and the gaps, each named from "why not" as the missing body atom.
   - **X (adaptation)**: each default rule of the pass with its fate, the overturn condition or outranking rule involved, and the resulting status. With no default or exception in the pass, record `no-applicable-adaptation`.
3. Check the map in plain code: a rule may read only checked facts, its own pass's conclusions and the predicates its pass declares from earlier passes. A missing premise leaves the claim open and the next pass still runs.
4. Replace the spike's hand-written passes with derived ones and add the passes to the subject vectors.
5. Record how the pass names relate to the meaning E34-T07 settles. If E34-T07 has not closed, derive the passes as above and note that O and X are named for the walk's centre positions only.
6. Leave room in the O record for admitted outside tools' reports, which [Epic 41](../../epic-41-external-ontologies/README.md) adds as checked premises.

## Acceptance criteria

- [ ] RULE-34-07. No O or X record in the spike or the vectors is written by hand. Each is reproduced from the run, the pass map and the facts at its sequence.
- [ ] A rule that reads an undeclared predicate from an earlier pass, or any predicate from a later pass, is refused by the check with its id.
- [ ] A pass with a missing premise records the gap and the walk continues to the next question.

## Verification

Record the revision, the pass map and the check runs in the Result.

```sh
python3 -B tools/spike_subject_walk.py > /dev/null
python3 tools/check_vectors.py
HENCE_AGENT=engineer hence task complete derive-passes development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Result

In progress, on 2026-12-13. Not yet closed: no CI run has passed on it.

- **Pass map.** [`spikes/subject-walk.passes.toml`](../../../../spikes/subject-walk.passes.toml) names the spike's set and, for each pass, its rules, overturn conditions and declared reads: 0 to 1 `record-timeout`; 2 to 3 `record-checked-rerun`; 4 to 5 `allow-scoped-override` with `checked-stall`, reading `change_proposed` and `rerun_completed`; 6 to 7 `observe-adoption` and `report-result`, reading `recommend_override`. It is TOML the rule engine never reads, so no shipped set's id or hash changes, and `pneuma-scan rules` reports nothing.
- **Derivation and check.** [`tools/ref/passes.py`](../../../../tools/ref/passes.py) loads the map, checks it in plain code (`check`: ten finding codes, each naming the pass, the rule or overturn condition's id and the predicate), and derives each pass from the run (`derive`, `walk`). O holds the checked premises present, the fixed-rule conclusions held, the gaps from "why not" and an empty `reports` list for Epic 41. X holds each default rule's candidate with its fate, the overturn condition or outranking rule and the status from the reference classifier, or `no-applicable-adaptation`. `walk` refuses a map the check refuses, and a gap never stops it.
- **Spike.** [`tools/spike_subject_walk.py`](../../../../tools/spike_subject_walk.py) writes no pass: its traces take `steps` and `passes` from `passes.walk`, and record the rule set's id and hash and the map's SHA-256. Two fixed rules were added to [`spikes/subject-walk.toml`](../../../../spikes/subject-walk.toml) so that the passes the spike wrote by hand can be derived: `record-timeout` (the 30-second limit, replacing the literal `current_timeout_seconds`) and `observe-adoption` (replacing the literal "missing" text at node 7, which is now the gap "why not" names). Claim 7 is classified like the others.
- **Vectors.** `spikes/vectors/subject-walk/passes.json` holds 17 cases: five walks over the spike's rules, map and snapshots (T4 to T8, two of them with gaps that the walk passes), three walks over the outranked, undecided and blocked sets (W1 to W3), and nine map checks (P1 to P9). `revisions.json` changes only in the spike's rule lines. The Rust test `crates/pneuma-rules/tests/subject.rs` now compares the runs of `passes.json` too, and runs every timeout case from `spikes/subject-walk.toml` itself.
- **Tests.** [`tools/ref/tests/test_passes.py`](../../../../tools/ref/tests/test_passes.py) re-derives the spike's passes and every vector's passes and findings from their inputs, shows that moving a rule in the map changes the spike's passes, and covers the check, the gaps and the room for reports.
- **Mutants.** Two hand mutants of the new rule text, in `tools/hand_mutants.toml`, are killed by `the_spike_rule_file_decides_the_timeout_vectors`.
- **E34-T07** had closed with the owner's choice A when this ticket started, so O and X keep the meaning it settled. O is constraint: checked premises, fixed-rule conclusions and gaps. X is adaptation: default rules, their overturn conditions and outranking. An overturn condition's checked premise is listed at O and its effect at X, and `report-result`, a fixed rule over a default premise, is held at O while its claim stays defeasibly warranted.

Readings, where the sources are silent, are listed in [docs/decisions.md](../../../../docs/decisions.md), 2026-12-13, "Readings of the derived passes": the map's file and form; that a pass must declare an inferred fact as well as an earlier pass's conclusion, and that a later pass's conclusion is refused even when declared; that each rule, overturn condition and concluded predicate belongs to one pass; that a mapped rule's head takes the subject as its first argument and no other variable; what O lists, including an overturn condition's checked premise; that "no default or exception in the pass" means none with a candidate in the run; and the spike's two new rules, with the set's id kept at `/0`.

Local checks run on this branch are listed in the record below under `checks`. They support nothing until CI captures them.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:derive-passes"
context = "epic-34"
goal = "Derive every O and X pass of the subject walk from the rule run, a pass map and the facts, and refuse a rule that reads what its pass does not declare."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-34-07"
says = "No O or X record in the spike or the vectors is written by hand; each is reproduced from the run, the pass map and the facts at its sequence."
artifacts = [{ path = "tools/ref/passes.py" }, { path = "tools/spike_subject_walk.py" }, { path = "spikes/subject-walk.toml" }, { path = "spikes/subject-walk.passes.toml" }, { path = "tools/make_subject_vectors.py" }, { path = "spikes/vectors/subject-walk/passes.json" }, { path = "tools/ref/tests/test_passes.py" }, { path = "crates/pneuma-rules/tests/subject.rs" }, { path = "tools/hand_mutants.toml" }, { path = "docs/contracts/subject-walk.md", section = "2. Transitions and passes" }]
checks = [{ command = "python3 -B tools/spike_subject_walk.py > /dev/null", by = "local" }, { command = "python3 -B tools/make_subject_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }, { command = "cargo test --workspace --locked", by = "local" }, { command = "python3 -B tools/hand_mutants.py 'subject spike:'", by = "local" }]
captured = []

[[claim]]
id = "undeclared-read-refused"
says = "A rule that reads an undeclared predicate from an earlier pass, or any predicate from a later pass, is refused by the check with its id."
artifacts = [{ path = "tools/ref/passes.py" }, { path = "tools/ref/tests/test_passes.py" }, { path = "spikes/vectors/subject-walk/passes.json" }, { path = "docs/contracts/subject-walk.md", section = "2. Transitions and passes" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k passes", by = "local" }, { command = "python3 -B tools/make_subject_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "gap-recorded-walk-continues"
says = "A pass with a missing premise records the gap and the walk continues to the next question."
artifacts = [{ path = "tools/ref/passes.py" }, { path = "tools/ref/tests/test_passes.py" }, { path = "spikes/vectors/subject-walk/passes.json" }, { path = "tools/spike_subject_walk.py" }, { path = "docs/contracts/subject-walk.md", section = "2. Transitions and passes" }]
checks = [{ command = "python3 -B tools/spike_subject_walk.py > /dev/null", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k passes", by = "local" }]
captured = []
```
