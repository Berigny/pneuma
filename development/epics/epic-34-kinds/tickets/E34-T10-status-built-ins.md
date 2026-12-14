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

- [x] The owner's confirmation of the engine id is in the Result.
- [x] A rule can request a check for an unknown or unresolved point, and the request adds no support to either side.
- [x] The checker refuses each misuse in task 3 with its own code. Every shipped set's id and hash are unchanged.
- [x] The Rust engine and the reference agree on every new conformance vector, and the new hand mutants are killed.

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

Done on 2026-12-14.

The owner confirmed the engine id `pneuma-reason/1` on 2026-12-14.

- **Engines.** A set runs under the engine it names. `pneuma-reason/1` is `pneuma-reason/0` with a fourth origin, `request`, for a request for a check, and two status built-ins, `["unknown:<predicate>", arg...]` and `["unresolved:<predicate>", arg...]`, in bodies only. Under `pneuma-reason/0` a request is still `bad-value` and a status built-in `bad-atom`, so the six sets under `rules/` load, check, hash and run as before: `shipped.rs`'s `each_shipped_set_keeps_its_engine_id_and_hash` and the reference's `test_each_shipped_set_keeps_its_engine_id_and_hash` pin each id and hash. `pneuma-rules` gains `Engine`, `Status`, `Origin::Request`, `RuleSet::engine_kind` and `Atom::status`, `claim` and `is_test`; the hash takes the engine from the set.
- **The read.** A status built-in reads a registered claim, an atom of a derived predicate that some rule concludes and some conflict names, from its completed earlier stage, in the subject walk's first-matching order: unresolved when it is not held, has no held opposite and its key is undecided; unknown when it has no candidate, no held opposite and no undecided key. It is a test, like a comparison: it binds nothing, is tested once its variables are bound, never rests on checked facts, has no why, and is listed by why not as missing when it fails. Both engines implement it (`tools/ref/reason.py` `Seen` and `status_holds`; `crates/pneuma-rules/src/run.rs` the same).
- **No support.** Three new lints, in `Lint::ALL` after `unranked-conflict`: `status-outside-request` (a rule whose head is not a request reading a status, directly, through a request or through the undecided key of a conflict over requests; a conflict joining a request to a predicate that is not one), `status-not-earlier` (a status built-in whose claim shares its rule's class or is reached from it, status edges included) and `overturn-reads-status`. `loop` and `conflict-across-stages` now leave status edges out, so each cycle gets one code.
- **Vectors.** `conformance.json` adds X30 (unknown, with the held, held-opposite and overturned cases refused), X30-undecided, X31 (unresolved, with a held claim, held opposites, a claim with nothing either way, and a status built-in that two atoms bind) and X32 (one text under both engines: one run, two hashes). `lints.json` adds L1-status, L1-status-given and L1-status-unconcluded; L15 to L17 with their variants, numbered past L13 and L14; and the load cases P9-request, P9-request-counted, P11-status, P11-status-head, P11-status-arity, P12-status and P13-status. P6 and P16 now name `pneuma-reason/2` as the wrong engine. `random.json` and `hash.json` are unchanged. The crate passes every case.
- **Mutants.** Seventeen hand mutants in `tools/hand_mutants.toml`, one for each new refusal of the checker and the loader and each condition of the two built-ins, are all killed (`python3 -B tools/hand_mutants.py`, by name). `cargo mutants -p pneuma-rules --in-diff` against `main` tested 126 mutants: 107 caught, 18 unviable, 1 missed, none timed out. A first miss, the join testing a status built-in before all its variables were bound, is now killed by X31's `rv`, whose two atoms bind its variables one at a time. The remaining miss, why not reading the rule's own stage for its status built-ins, was equivalent; `why_not` now reads one list of earlier stages for its atoms and its status built-ins, and its six mutants then gave 5 caught and 1 unviable. The first run stopped at 91 mutants when the disk filled, and the rest, with the three whose logs showed it, were run again in place (rules contract, "cargo-mutants").

Readings, where the sources are silent, are in the rules contract as readings 68 to 72 and in [docs/decisions.md](../../../../docs/decisions.md), 2026-12-14, "Readings of the status built-ins": requests as a fourth origin, registration through a conflict, the status order and the undecided case, the status built-in as a test, the status edges and the three lints, and the lint fixtures' numbers.

**Closed on 2026-12-14.** Merged in `5bb76d4` from [pull request #12](https://github.com/Berigny/pneuma/pull/12); CI run 49187578098 passed 10 of 10 jobs there. The record is pinned at that commit, and each claim cites the rules crate's tests from the `rust` job's report and the reference's `StatusBuiltIns` tests from the `vectors` job's, with each report's sha256 pinned; `plan_walk.py --strict` found each passed. The pull request's `mutants` workflow, run 49176432880 at `efcf96b`, passed, and its hand list holds the seventeen new hand mutants.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:status-built-ins"
context = "epic-34"
goal = "Let a rule under pneuma-reason/1 request a check for a registered claim that a completed earlier stage left unknown or unresolved, with no support to either side, and refuse every other use of that status."
commit = "5bb76d447187f36bfdf1f37b938f521f097850a6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "owner-confirmed-engine"
says = "The owner confirmed the engine id pneuma-reason/1 on 2026-12-14 before any change, and a set runs under the engine it names."
artifacts = [{ path = "docs/decisions.md", section = "Readings of the status built-ins", sha256 = "8eb8f3c28d14a8746a7ea2da739bfd083cc407e5cfb332931c2e4a53694ac69c" }, { path = "crates/pneuma-rules/src/set.rs", sha256 = "91bbb519062681f83dc77fd66bbe06c2fc0db7ac03ade6334dcf039fabb827b1" }, { path = "crates/pneuma-rules/src/load.rs", sha256 = "c06adc74258d6faf3a8ebffcc346d8389bd22835e2ecebfa79a1d150f02cfca9" }, { path = "tools/ref/reason.py", sha256 = "45549dd5577d98b2ebf39ddfb38126049978f6c182c71098ecaedfb5531403a9" }, { path = "docs/contracts/reason.md", section = "1.1 The document", sha256 = "c0dfe5e3326a540dd0e6a8181ce7351b9e815e20d94e7d7dd17c113bcfd39c33" }]
checks = [{ command = "cargo test --workspace --locked", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }]
captured = [{ run = "49187578098", job = "rust", test = "pneuma-rules::api::a_set_names_the_engine_it_runs_under", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "vectors", test = "ref.tests.test_reason.StatusBuiltIns.test_each_engine_runs_the_set_that_names_it", report = "86f72a23f35192765e98bce0acbea79bf236cf066b85c1ee5f713709a22ac59d" }]

[[claim]]
id = "status-request-no-support"
says = "A rule can request a check for an unknown or unresolved claim from a completed earlier stage, and the request gives no support to the claim or its opposite."
artifacts = [{ path = "tools/ref/reason.py", sha256 = "45549dd5577d98b2ebf39ddfb38126049978f6c182c71098ecaedfb5531403a9" }, { path = "crates/pneuma-rules/src/run.rs", sha256 = "5bdec7e9eb86e544b8df23f951131e291a4bcdbfea0c8a90fc010b8083826be0" }, { path = "crates/pneuma-rules/src/why.rs", sha256 = "217d942b11f354b4a6699f7cbdf2136795e36b29e9b50c81a321ab5cc1a95857" }, { path = "spikes/vectors/reason/conformance.json", sha256 = "6179d812c1a2f59f5e7e9fc9313caf5da5276a933bf0542d7c4e686a95925f6b" }, { path = "tools/ref/tests/test_reason.py", sha256 = "199fd07b0e30338399ece209d851b6609601da79d5e70b38594cdfff3798024b" }, { path = "crates/pneuma-rules/tests/runs.rs", sha256 = "f1a023c4d80d7ae1a1aa88f4b2830d41cfa11c1811f2ebe5e19acbb9eb275b5f" }, { path = "docs/contracts/reason.md", section = "4.4 Undecided", sha256 = "989f31bb6c93c91c59a04d34b84d0e1e39a39f810c53ec1c4dee3e1449e9f665" }]
checks = [{ command = "cargo test -p pneuma-rules --locked --test runs", by = "local" }, { command = "cargo test -p pneuma-rules --locked --test vectors", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k StatusBuiltIns", by = "local" }]
captured = [{ run = "49187578098", job = "rust", test = "pneuma-rules::runs::status_built_ins_decide_as_written", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "vectors", test = "ref.tests.test_reason.StatusBuiltIns.test_a_request_supports_neither_the_claim_nor_its_opposite", report = "86f72a23f35192765e98bce0acbea79bf236cf066b85c1ee5f713709a22ac59d" },
            { run = "49187578098", job = "vectors", test = "ref.tests.test_reason.StatusBuiltIns.test_a_status_is_read_in_first_matching_order", report = "86f72a23f35192765e98bce0acbea79bf236cf066b85c1ee5f713709a22ac59d" },
            { run = "49187578098", job = "vectors", test = "ref.tests.test_reason.StatusBuiltIns.test_a_status_built_in_is_tested_once_its_variables_are_bound", report = "86f72a23f35192765e98bce0acbea79bf236cf066b85c1ee5f713709a22ac59d" }]

[[claim]]
id = "status-misuse-refused"
says = "The checker refuses a status read outside a request, a status read of a stage not earlier and an overturn condition reading a status, each with its own code, and every shipped set keeps its engine, id and hash."
artifacts = [{ path = "crates/pneuma-rules/src/check.rs", sha256 = "5d1b9dd35233b044f275f6891ffed4381cf1f8a6e26dbf3775264fcdfcc06f59" }, { path = "tools/ref/reason.py", sha256 = "45549dd5577d98b2ebf39ddfb38126049978f6c182c71098ecaedfb5531403a9" }, { path = "spikes/vectors/reason/lints.json", sha256 = "f6206034b468574b70be7e0ce35e6050ecf355780c613d7b4778590275fe4d96" }, { path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "a2f76f639e609edfecf8af5b425e01c242196bd156f4880a1834df8f4c0e265e" }, { path = "tools/ref/tests/test_reason.py", sha256 = "199fd07b0e30338399ece209d851b6609601da79d5e70b38594cdfff3798024b" }, { path = "docs/contracts/reason.md", section = "2.2 The lints", sha256 = "dd0dd20f9ea66f9374a16c11e9ba9b7de6421872ca49538118fc2b436b75c23f" }]
checks = [{ command = "cargo test -p pneuma-rules --locked --test vectors --test shipped", by = "local" }, { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -k StatusBuiltIns", by = "local" }, { command = "cargo run -q -p pneuma-scan -- rules", by = "local" }]
captured = [{ run = "49187578098", job = "rust", test = "pneuma-rules::vectors::every_lint_fixture_gives_its_lints_and_passes_without_them", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-rules::shipped::each_shipped_set_keeps_its_engine_id_and_hash", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "vectors", test = "ref.tests.test_reason.StatusBuiltIns.test_each_shipped_set_keeps_its_engine_id_and_hash", report = "86f72a23f35192765e98bce0acbea79bf236cf066b85c1ee5f713709a22ac59d" },
            { run = "49187578098", job = "vectors", test = "ref.tests.test_reason.StatusBuiltIns.test_only_the_second_engine_reads_a_status_or_a_request", report = "86f72a23f35192765e98bce0acbea79bf236cf066b85c1ee5f713709a22ac59d" }]

[[claim]]
id = "status-vectors-agree"
says = "The Rust engine and the reference give every new conformance, lint and load vector the same result, and each new hand mutant is killed."
artifacts = [{ path = "tools/make_reason_vectors.py", sha256 = "4541917e6f329a4d7902e7f9c5c18edeff440b3c6b9da3a8b8dda35d70e5bbb9" }, { path = "spikes/vectors/reason/conformance.json", sha256 = "6179d812c1a2f59f5e7e9fc9313caf5da5276a933bf0542d7c4e686a95925f6b" }, { path = "spikes/vectors/reason/lints.json", sha256 = "f6206034b468574b70be7e0ce35e6050ecf355780c613d7b4778590275fe4d96" }, { path = "crates/pneuma-rules/tests/vectors.rs", sha256 = "550a35e3455e377a16c9be568318bb795df6589ad15a963f5ccb289aaf652927" }, { path = "crates/pneuma-rules/tests/runs.rs", sha256 = "f1a023c4d80d7ae1a1aa88f4b2830d41cfa11c1811f2ebe5e19acbb9eb275b5f" }, { path = "tools/hand_mutants.toml", sha256 = "344a5c39ec4dfdfe408e6ecf9ea4d7534ba836afa46c256200b257df2e780f79" }, { path = "docs/contracts/reason.md", section = "Hand list", sha256 = "7abff2ff1d8cb99566fcf8452d78ffb67f3654a35afcc516b9184c10db112b4a" }]
checks = [{ command = "python3 -B tools/check_vectors.py", by = "local" }, { command = "cargo test -p pneuma-rules --release --locked", by = "local" }, { command = "python3 -B tools/hand_mutants.py --check", by = "local" }, { command = "python3 -B tools/hand_mutants.py status", by = "local" }]
captured = [{ run = "49187578098", job = "rust", test = "pneuma-rules::vectors::every_conformance_set_gives_its_id_hash_and_lints", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-rules::vectors::every_lint_fixture_gives_its_lints_and_passes_without_them", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-rules::vectors::every_load_case_gives_its_codes", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "vectors" }]
```
