# E14-T06 · Session lineage and reported facts

## Summary

**Role** engineer. **Target** a session's reported parent, counting per session family, and the `reported` label in `pneuma-capture` and the rule checker. **Depends on** [E14-T01](E14-T01-turn-close.md). [E14-T04](E14-T04-verified-use.md) depends on it.

## Tasks

1. Read an optional parent session from a client's hook input, with how it was made (forked, resumed or continued) as the client reports it, and write it with the session's first captured turn. With none, write `parent: not-given`.
2. Key the once-per-citing-session counts by family: the oldest known ancestor of a session's reported parents. A parent id never captured, or a chain that loops, is treated as not given, with a reason.
3. Label hook-input facts (session, turn and prompt ids, the parent and the model's name) with the source `reported`. `lineage`, `session://` and exports show the model's name as reported by the client.
4. Extend the rule checker's lint on rules whose facts are all inferred so that a reported fact counts as inferred for that lint: no rule may conclude an evidence item from reported facts alone. Add a lint fixture and a test case.
5. Write the lineage vectors: a use counted in a parent and again in its fork counts once; a fork with no parent given counts twice and says so; a resume counts with its parent; an unknown or looping parent is not given.

## Acceptance criteria

- [ ] RULE-14-07. The lineage vectors pass, and a fork's copied history cannot count a use twice when the parent is given.
- [ ] RULE-14-07. A session with no parent given counts alone and its record says the parent was not given.
- [ ] RULE-14-07. A rule whose facts are all reported is rejected by the checker, with its lint fixture.
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, the capture generator's `--check` passes, and which clients give a parent is recorded in `docs/decisions.md` from [E19-T01](../../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md).

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
python3 -B tools/make_reason_vectors.py --check
cargo test --locked -p pneuma-capture -p pneuma-rules
cargo mutants -p pneuma-capture
```

Record the revision and the CI run in the Result, then `HENCE_AGENT=engineer hence task complete session-lineage development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Design 5 (once per citing session), design 6, "Session lineage", and design 9, "Reported facts"; [decisions](../../../../docs/decisions.md), 2026-12-12. Not a foundation step: it comes from the review of the BCP-2026 draft (sections 2.3 and 5.4, a fork is a new identity with parent lineage; section 1.2, source classes).

The foundation tests this with synthetic hook events. Whether each real client names a parent is [E19-T01](../../epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md)'s finding; a client that names none keeps the old count, which the record states. The lint change is a new version of the rule checker's lints ([reason contract](../../../../docs/contracts/reason.md)), whose vectors move with it.

## Result

Done on 2026-12-16. A session's parent is read from a new hook event, `HookEvent::SessionStarted`, which carries the parent session a client's hook input names and how the session was made from it (`continued`, `forked` or `resumed`); the first start of a session holds, and it writes nothing on its own. The session's first hook capture writes the session's record last in its batch: a new 23rd profile kind, `session`, its inline `{client, how, parent, why-not}`, `how` `not-given` when no parent was named (`schemas/pneuma/session@1.json`; `docs/contracts/profile.md`, reading 37). The parent's key is written only when the capturer wrote that session's record before; a parent never captured is `never-captured` and a chain of starts that comes back to a session it passed is `loop`, each with no parent key (`docs/contracts/capture.md`, section 10, readings 48 to 50). `CaptureRule::ALL` adds `parent`, whose removal changes W36. The state fold reads each session's family, the oldest session its chain of `session` records reaches, as of each evidence batch, walking the chain again so a log with an unknown parent or a loop counts each session alone; the evidence batch gives a record's `family` beside its `session`, and the decide builder keys `already_counted` by it, while taint stays per session (`docs/contracts/state.md`, reading 57; `docs/contracts/decide.md`, reading 90). The rule engine has a fifth origin, `reported`, under `pneuma-reason/1` only: a given fact that never rests on checked facts, so `inferred-only-counted` refuses a counted rule on reported facts alone; under `pneuma-reason/0` it is `bad-value`, and the six shipped sets keep their engine and hashes (`docs/contracts/reason.md`, reading 73). No shipped predicate is reported, and no view shows lineage yet: `lineage` and `session://` are E15-T04's and E24-T02's, and the model's name is captured only as a label. `docs/decisions.md` records the readings and which clients give a parent ("Readings of session lineage", 2026-12-16): E19-T01 has not run, and Claude Code's hooks reference names no parent session id, so every session's record says `not-given` until a client gives one. The tests by criterion: the lineage vectors, state H56 (a fork with its parent given counts once), H58 (a resume, and a continuation of it, count with the parent), H59 and H60 (an unknown and a looping parent count alone), decide V6-family, V6-family-same-batch and V6-family-other, and capture W36, W37, T16 and T17 through `pneuma-state`'s, `pneuma-decide`'s and `pneuma-capture`'s vector tests; no parent given, H57 (counts twice) and W36-a-fork's and W36-a-resume's `not-given` records, `capture::a_session_s_first_capture_writes_its_parent` and `capture::without_the_parent_rule_no_parent_is_given`; reported facts, lint fixtures L9-reported, L9-reported-and-inferred and L9-reported-derived, L14-reported-rests and load cases P9-reported and P9-reported-counted through `vectors::every_lint_fixture_gives_its_lints_and_passes_without_them` and `vectors::every_load_case_gives_its_codes`, and `api::a_reported_fact_is_given_under_the_second_engine_alone`, with two hand mutants in `tools/hand_mutants.toml`, both killed. `cargo mutants --in-diff` over the change to the crates' sources tested 100 mutants: 64 caught, 35 unviable and 1 missed, a test gap in `Capturer::hooked`, closed by `capture::a_capture_mode_s_new_session_id_gets_its_own_record`; a second run over `hooked` and the reported fact's load guard tested 19, 17 caught and 2 unviable, none missed (`docs/contracts/capture.md`, Mutants). No CI run has passed yet.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:session-lineage"
context = "epic-14"
goal = "A session family counts a use once, a missing parent is said, and reported facts never admit evidence alone."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-14-07-family"
says = "A use counted in a parent and again in its fork counts once."
artifacts = [{ path = "docs/design.md", section = "Writing" }]
checks = []
captured = []

[[claim]]
id = "rule-14-07-not-given"
says = "A session with no parent given counts alone and says so."
artifacts = [{ path = "docs/design.md", section = "Writing" }]
checks = []
captured = []

[[claim]]
id = "rule-14-07-reported"
says = "A rule on reported facts alone is rejected."
artifacts = [{ path = "docs/design.md", section = "Inference proposes, determinism confirms" }]
checks = []
captured = []
```
