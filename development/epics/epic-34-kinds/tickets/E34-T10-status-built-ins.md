# E34-T10 · Let a rule read a claim's status from an earlier stage

## Summary

**Role** engineer. **Target** built-ins that read a registered claim's status from a completed earlier stage, in the reference engine and `pneuma-rules`, under a new engine id. **Depends on** [E34-T08](E34-T08-subject-status-reference.md).

[Finding 03](../findings/03-ontology-integration.md), I06.

## Tasks

1. Ask the owner to confirm a new engine id, `pneuma-reason/1`, before any change. Shipped rule sets stay on `pneuma-reason/0`, with their hashes, and the engine runs each set under the id it names.
2. Add built-ins beside `undecided:<conflict id>` that read whether a registered claim was unknown or unresolved at a completed earlier stage. Keep the closed-world limit of [proposal §7](../../../../docs/proposed.md): such a read gives no support to the claim or its opposite.
3. Extend the checker: a status built-in may appear only in the body of a rule whose head is a request for a check, never in a rule concluding a world claim, an evidence item, a confirmed link, a hit, eligibility, a band or an opening. It reads only earlier stages, and an overturn condition may not read it.
4. Implement the same in `tools/ref/reason.py` and add conformance vectors to `spikes/vectors/reason/` for each built-in and each refusal.
5. Add each new checker refusal and each built-in's guard to `tools/hand_mutants.toml`, as a rule-text change requires.

## Acceptance criteria

- [ ] The owner's confirmation of the engine id is in the Result.
- [ ] A rule can request a check for an unknown or unresolved point, and the request adds no support to either side.
- [ ] The checker refuses each misuse in task 3 with its own code. Every shipped set's id and hash are unchanged.
- [ ] The Rust engine and the reference agree on every new conformance vector, and the new hand mutants are killed.

## Verification

Record the revision, the owner's confirmation and the check runs in the Result.

```sh
python3 tools/check_vectors.py
python3 -B tools/hand_mutants.py --check
cargo test -p pneuma-rules --release
cargo run -p pneuma-scan -- rules
HENCE_AGENT=engineer hence task complete status-built-ins development/epics/epic-34-kinds/epic-34-kinds.spl --agent engineer
```

## Notes

[Subject walk contract §3](../../../../docs/contracts/subject-walk.md) asks for this read. [Design §9](../../../../docs/design.md#9-how-decisions-are-made-the-rule-engine) makes a new engine or rule version its own event.

## Result

In progress, on 2026-12-14.

The owner confirmed the engine id `pneuma-reason/1` on 2026-12-14.

- **Engines.** A set runs under the engine it names. `pneuma-reason/1` is `pneuma-reason/0` with a fourth origin, `request`, for a request for a check, and two status built-ins, `["unknown:<predicate>", arg...]` and `["unresolved:<predicate>", arg...]`, in bodies only. Under `pneuma-reason/0` a request is still `bad-value` and a status built-in `bad-atom`, so the six sets under `rules/` load, check, hash and run as before: `shipped.rs`'s `each_shipped_set_keeps_its_engine_id_and_hash` and the reference's `test_each_shipped_set_keeps_its_engine_id_and_hash` pin each id and hash. `pneuma-rules` gains `Engine`, `Status`, `Origin::Request`, `RuleSet::engine_kind` and `Atom::status`, `claim` and `is_test`; the hash takes the engine from the set.
- **The read.** A status built-in reads a registered claim, an atom of a derived predicate that some rule concludes and some conflict names, from its completed earlier stage, in the subject walk's first-matching order: unresolved when it is not held, has no held opposite and its key is undecided; unknown when it has no candidate, no held opposite and no undecided key. It is a test, like a comparison: it binds nothing, is tested once its variables are bound, never rests on checked facts, has no why, and is listed by why not as missing when it fails. Both engines implement it (`tools/ref/reason.py` `Seen` and `status_holds`; `crates/pneuma-rules/src/run.rs` the same).
- **No support.** Three new lints, in `Lint::ALL` after `unranked-conflict`: `status-outside-request` (a rule whose head is not a request reading a status, directly, through a request or through the undecided key of a conflict over requests; a conflict joining a request to a predicate that is not one), `status-not-earlier` (a status built-in whose claim shares its rule's class or is reached from it, status edges included) and `overturn-reads-status`. `loop` and `conflict-across-stages` now leave status edges out, so each cycle gets one code.
- **Vectors.** `conformance.json` adds X30 (unknown, with the held, held-opposite and overturned cases refused), X30-undecided, X31 (unresolved, with a held claim, held opposites, a claim with nothing either way, and a status built-in that two atoms bind) and X32 (one text under both engines: one run, two hashes). `lints.json` adds L1-status, L1-status-given and L1-status-unconcluded; L15 to L17 with their variants, numbered past L13 and L14; and the load cases P9-request, P9-request-counted, P11-status, P11-status-head, P11-status-arity, P12-status and P13-status. P6 and P16 now name `pneuma-reason/2` as the wrong engine. `random.json` and `hash.json` are unchanged. The crate passes every case.
- **Mutants.** Seventeen hand mutants in `tools/hand_mutants.toml`, one for each new refusal of the checker and the loader and each condition of the two built-ins, are all killed (`python3 -B tools/hand_mutants.py`, by name). `cargo mutants -p pneuma-rules --in-diff` against `main` tested 126 mutants: 107 caught, 18 unviable, 1 missed, none timed out. A first miss, the join testing a status built-in before all its variables were bound, is now killed by X31's `rv`, whose two atoms bind its variables one at a time. The remaining miss, why not reading the rule's own stage for its status built-ins, was equivalent; `why_not` now reads one list of earlier stages for its atoms and its status built-ins, and its six mutants then gave 5 caught and 1 unviable. The first run stopped at 91 mutants when the disk filled, and the rest, with the three whose logs showed it, were run again in place (rules contract, "cargo-mutants").

Readings, where the sources are silent, are in the rules contract as readings 68 to 72 and in [docs/decisions.md](../../../../docs/decisions.md), 2026-12-14, "Readings of the status built-ins": requests as a fourth origin, registration through a conflict, the status order and the undecided case, the status built-in as a test, the status edges and the three lints, and the lint fixtures' numbers.

Local checks run on this branch are listed in the record below under `checks`. They support nothing until CI captures them.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:status-built-ins"
context = "epic-34"
goal = "Let a rule under pneuma-reason/1 request a check for a registered claim that a completed earlier stage left unknown or unresolved, with no support to either side, and refuse every other use of that status."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "owner-confirmed-engine"
says = "The owner confirmed the engine id pneuma-reason/1 on 2026-12-14 before any change, and a set runs under the engine it names."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the status built-ins" }, { path = "crates/pneuma-rules/src/set.rs" }, { path = "crates/pneuma-rules/src/load.rs" }, { path = "tools/ref/reason.py" }, { path = "docs/contracts/reason.md", section = "1.1 The document" }]
checks = [{ command = "cargo test --workspace --locked", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }]
captured = []

[[claim]]
id = "status-request-no-support"
says = "A rule can request a check for an unknown or unresolved claim from a completed earlier stage, and the request gives no support to the claim or its opposite."
artifacts = [{ path = "tools/ref/reason.py" }, { path = "crates/pneuma-rules/src/run.rs" }, { path = "crates/pneuma-rules/src/why.rs" }, { path = "spikes/vectors/reason/conformance.json" }, { path = "tools/ref/tests/test_reason.py" }, { path = "crates/pneuma-rules/tests/runs.rs" }, { path = "docs/contracts/reason.md", section = "4.4 Undecided" }]
checks = [{ command = "cargo test -p pneuma-rules --locked --test runs", by = "local" }, { command = "cargo test -p pneuma-rules --locked --test vectors", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k StatusBuiltIns", by = "local" }]
captured = []

[[claim]]
id = "status-misuse-refused"
says = "The checker refuses a status read outside a request, a status read of a stage not earlier and an overturn condition reading a status, each with its own code, and every shipped set keeps its engine, id and hash."
artifacts = [{ path = "crates/pneuma-rules/src/check.rs" }, { path = "tools/ref/reason.py" }, { path = "spikes/vectors/reason/lints.json" }, { path = "crates/pneuma-rules/tests/shipped.rs" }, { path = "tools/ref/tests/test_reason.py" }, { path = "docs/contracts/reason.md", section = "2.2 The lints" }]
checks = [{ command = "cargo test -p pneuma-rules --locked --test vectors --test shipped", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k StatusBuiltIns", by = "local" }, { command = "cargo run -q -p pneuma-scan -- rules", by = "local" }]
captured = []

[[claim]]
id = "status-vectors-agree"
says = "The Rust engine and the reference give every new conformance, lint and load vector the same result, and each new hand mutant is killed."
artifacts = [{ path = "tools/make_reason_vectors.py" }, { path = "spikes/vectors/reason/conformance.json" }, { path = "spikes/vectors/reason/lints.json" }, { path = "crates/pneuma-rules/tests/vectors.rs" }, { path = "crates/pneuma-rules/tests/runs.rs" }, { path = "tools/hand_mutants.toml" }, { path = "docs/contracts/reason.md", section = "Hand list" }]
checks = [{ command = "python3 -B tools/check_vectors.py", by = "local" }, { command = "cargo test -p pneuma-rules --release --locked", by = "local" }, { command = "python3 -B tools/hand_mutants.py --check", by = "local" }, { command = "python3 -B tools/hand_mutants.py status", by = "local" }]
captured = []
```
