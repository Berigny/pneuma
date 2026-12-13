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

- [x] RULE-34-07. No O or X record in the spike or the vectors is written by hand. Each is reproduced from the run, the pass map and the facts at its sequence.
- [x] A rule that reads an undeclared predicate from an earlier pass, or any predicate from a later pass, is refused by the check with its id.
- [x] A pass with a missing premise records the gap and the walk continues to the next question.

## Verification

Record the revision, the pass map and the check runs in the Result.

```sh
python3 -B tools/spike_subject_walk.py > /dev/null
python3 tools/check_vectors.py
HENCE_AGENT=engineer hence task complete derive-passes development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Result

Done on 2026-12-13.

- **Pass map.** [`spikes/subject-walk.passes.toml`](../../../../spikes/subject-walk.passes.toml) names the spike's set and, for each pass, its rules, overturn conditions and declared reads: 0 to 1 `record-timeout`; 2 to 3 `record-checked-rerun`; 4 to 5 `allow-scoped-override` with `checked-stall`, reading `change_proposed` and `rerun_completed`; 6 to 7 `observe-adoption` and `report-result`, reading `recommend_override`. It is TOML the rule engine never reads, so no shipped set's id or hash changes, and `pneuma-scan rules` reports nothing.
- **Derivation and check.** [`tools/ref/passes.py`](../../../../tools/ref/passes.py) loads the map, checks it in plain code (`check`: ten finding codes, each naming the pass, the rule or overturn condition's id and the predicate), and derives each pass from the run (`derive`, `walk`). O holds the checked premises present, the fixed-rule conclusions held, the gaps from "why not" and an empty `reports` list for Epic 41. X holds each default rule's candidate with its fate, the overturn condition or outranking rule and the status from the reference classifier, or `no-applicable-adaptation`. `walk` refuses a map the check refuses, and a gap never stops it.
- **Spike.** [`tools/spike_subject_walk.py`](../../../../tools/spike_subject_walk.py) writes no pass: its traces take `steps` and `passes` from `passes.walk`, and record the rule set's id and hash and the map's SHA-256. Two fixed rules were added to [`spikes/subject-walk.toml`](../../../../spikes/subject-walk.toml) so that the passes the spike wrote by hand can be derived: `record-timeout` (the 30-second limit, replacing the literal `current_timeout_seconds`) and `observe-adoption` (replacing the literal "missing" text at node 7, which is now the gap "why not" names). Claim 7 is classified like the others.
- **Vectors.** `spikes/vectors/subject-walk/passes.json` holds 17 cases: five walks over the spike's rules, map and snapshots (T4 to T8, two of them with gaps that the walk passes), three walks over the outranked, undecided and blocked sets (W1 to W3), and nine map checks (P1 to P9). `revisions.json` changes only in the spike's rule lines. The Rust test `crates/pneuma-rules/tests/subject.rs` now compares the runs of `passes.json` too, and runs every timeout case from `spikes/subject-walk.toml` itself.
- **Tests.** [`tools/ref/tests/test_passes.py`](../../../../tools/ref/tests/test_passes.py) re-derives the spike's passes and every vector's passes and findings from their inputs, shows that moving a rule in the map changes the spike's passes, and covers the check, the gaps and the room for reports.
- **Mutants.** Two hand mutants of the new rule text, in `tools/hand_mutants.toml`, are killed by `the_spike_rule_file_decides_the_timeout_vectors`.
- **E34-T07** had closed with the owner's choice A when this ticket started, so O and X keep the meaning it settled. O is constraint: checked premises, fixed-rule conclusions and gaps. X is adaptation: default rules, their overturn conditions and outranking. An overturn condition's checked premise is listed at O and its effect at X, and `report-result`, a fixed rule over a default premise, is held at O while its claim stays defeasibly warranted.

Readings, where the sources are silent, are listed in [docs/decisions.md](../../../../docs/decisions.md), 2026-12-13, "Readings of the derived passes": the map's file and form; that a pass must declare an inferred fact as well as an earlier pass's conclusion, and that a later pass's conclusion is refused even when declared; that each rule, overturn condition and concluded predicate belongs to one pass; that a mapped rule's head takes the subject as its first argument and no other variable; what O lists, including an overturn condition's checked premise; that "no default or exception in the pass" means none with a candidate in the run; and the spike's two new rules, with the set's id kept at `/0`.

Local checks run on this branch are listed in the record below under `checks`. They support nothing until CI captures them.

**Closed on 2026-12-13.** Merged in `d096395` from [pull request #7](https://github.com/Berigny/pneuma/pull/7), together with E40-T07's; CI run 49117895640 passed 10 of 10 jobs there. The record is pinned at that commit, and each claim cites tests from the `vectors` job's report of the reference's tests, and for the vectors also `pneuma-rules`' subject test from the `rust` job's report, with each report's sha256 pinned; `plan_walk.py --strict` found each passed. The pull request's `mutants` workflow, run 49113737890 at `570a4bd`, passed every shard and all hand mutants, the two of the new rule text among them; the checker admits only `ci.yml` jobs until [E42-T13](../../epic-42-plan-with-own-logic/tickets/E42-T13-mutants-capture.md), so it is named here.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:derive-passes"
context = "epic-34"
goal = "Derive every O and X pass of the subject walk from the rule run, a pass map and the facts, and refuse a rule that reads what its pass does not declare."
commit = "d096395afeeaead53d3ed5e15dd8ec19de972e80"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-34-07"
says = "No O or X record in the spike or the vectors is written by hand; each is reproduced from the run, the pass map and the facts at its sequence."
artifacts = [{ path = "tools/ref/passes.py", sha256 = "e358e110f00cf976d3e8b9fdcd925bef657bda3d1ccad37c2d71f94228477f7e" }, { path = "tools/spike_subject_walk.py", sha256 = "809ccd4500cc3cbd1d63343514acdb79cfc5bbd24ae72e00a47a4f269ee887f1" }, { path = "spikes/subject-walk.toml", sha256 = "a74bcb18736be81dbaab567ae09e58bddb3d0a78a5225323cbc1e2deb06c58bd" }, { path = "spikes/subject-walk.passes.toml", sha256 = "d000b478c96ba285640e79cc01191dae7bdea8c2e4ad22660f80c7cb4b1dbc1d" }, { path = "tools/make_subject_vectors.py", sha256 = "04256a7bf0ed719cafb51fb3a3447120f3fbc27ea78c0ac3c9772df515f0d8a7" }, { path = "spikes/vectors/subject-walk/passes.json", sha256 = "50e47cddcedd94e903777a41584b1e2b8d91ca102f08e0a31da3becda5b1331e" }, { path = "tools/ref/tests/test_passes.py", sha256 = "e0a955aae6ea11c587c3367b60f51e4d7b0ec8cdb697264cf3ff73432f170131" }, { path = "crates/pneuma-rules/tests/subject.rs", sha256 = "125a40fdc9c90ed751431fad7fb31a0b4baeb5c720b1e174ff7bec73eebc4bff" }, { path = "tools/hand_mutants.toml", sha256 = "1f805c70d60ae1ea76bc63835cd41855f8f21ec8a2d6f7d192bbd08a6edd52e1" }, { path = "docs/contracts/subject-walk.md", section = "2. Transitions and passes", sha256 = "d00b37ea0ee135700d9ac59c5759198fae032e8e2a773a9a6ce034017d3ecbaf" }]
checks = [{ command = "python3 -B tools/spike_subject_walk.py > /dev/null", by = "local" }, { command = "python3 -B tools/make_subject_vectors.py --check", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }, { command = "cargo test --workspace --locked", by = "local" }, { command = "python3 -B tools/hand_mutants.py 'subject spike:'", by = "local" }]
captured = [{ run = "49117895640", job = "vectors", test = "ref.tests.test_passes.NoHandWrittenPasses.test_the_spike_passes_are_the_derived_ones", report = "f435de5d6420fabc4ec3e28105f63a5027150a8924afbbbd125a98abe371dc25" },
            { run = "49117895640", job = "vectors", test = "ref.tests.test_passes.NoHandWrittenPasses.test_every_vector_pass_is_reproduced", report = "f435de5d6420fabc4ec3e28105f63a5027150a8924afbbbd125a98abe371dc25" },
            { run = "49117895640", job = "rust", test = "pneuma-rules::subject::every_subject_vector_run_matches_the_reference", report = "08654cc9a2c459428b98ccfbf725e3949eb7050a7a8b952233c2fb9492fbecf8" },
            { run = "49117895640", job = "vectors" }]

[[claim]]
id = "undeclared-read-refused"
says = "A rule that reads an undeclared predicate from an earlier pass, or any predicate from a later pass, is refused by the check with its id."
artifacts = [{ path = "tools/ref/passes.py", sha256 = "e358e110f00cf976d3e8b9fdcd925bef657bda3d1ccad37c2d71f94228477f7e" }, { path = "tools/ref/tests/test_passes.py", sha256 = "e0a955aae6ea11c587c3367b60f51e4d7b0ec8cdb697264cf3ff73432f170131" }, { path = "spikes/vectors/subject-walk/passes.json", sha256 = "50e47cddcedd94e903777a41584b1e2b8d91ca102f08e0a31da3becda5b1331e" }, { path = "docs/contracts/subject-walk.md", section = "2. Transitions and passes", sha256 = "d00b37ea0ee135700d9ac59c5759198fae032e8e2a773a9a6ce034017d3ecbaf" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k passes", by = "local" }, { command = "python3 -B tools/make_subject_vectors.py --check", by = "local" }]
captured = [{ run = "49117895640", job = "vectors", test = "ref.tests.test_passes.Check.test_an_undeclared_earlier_conclusion_is_refused_with_the_rule_id", report = "f435de5d6420fabc4ec3e28105f63a5027150a8924afbbbd125a98abe371dc25" },
            { run = "49117895640", job = "vectors", test = "ref.tests.test_passes.Check.test_a_later_conclusion_is_refused_even_when_declared", report = "f435de5d6420fabc4ec3e28105f63a5027150a8924afbbbd125a98abe371dc25" },
            { run = "49117895640", job = "vectors", test = "ref.tests.test_passes.Check.test_an_undeclared_inferred_fact_is_refused", report = "f435de5d6420fabc4ec3e28105f63a5027150a8924afbbbd125a98abe371dc25" }]

[[claim]]
id = "gap-recorded-walk-continues"
says = "A pass with a missing premise records the gap and the walk continues to the next question."
artifacts = [{ path = "tools/ref/passes.py", sha256 = "e358e110f00cf976d3e8b9fdcd925bef657bda3d1ccad37c2d71f94228477f7e" }, { path = "tools/ref/tests/test_passes.py", sha256 = "e0a955aae6ea11c587c3367b60f51e4d7b0ec8cdb697264cf3ff73432f170131" }, { path = "spikes/vectors/subject-walk/passes.json", sha256 = "50e47cddcedd94e903777a41584b1e2b8d91ca102f08e0a31da3becda5b1331e" }, { path = "tools/spike_subject_walk.py", sha256 = "809ccd4500cc3cbd1d63343514acdb79cfc5bbd24ae72e00a47a4f269ee887f1" }, { path = "docs/contracts/subject-walk.md", section = "2. Transitions and passes", sha256 = "d00b37ea0ee135700d9ac59c5759198fae032e8e2a773a9a6ce034017d3ecbaf" }]
checks = [{ command = "python3 -B tools/spike_subject_walk.py > /dev/null", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k passes", by = "local" }]
captured = [{ run = "49117895640", job = "vectors", test = "ref.tests.test_passes.Derive.test_a_missing_premise_is_a_gap_and_the_walk_goes_on", report = "f435de5d6420fabc4ec3e28105f63a5027150a8924afbbbd125a98abe371dc25" }]
```
