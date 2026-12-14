# E07-T06 · F4.5 pneuma-recall thin: text view, exact index, filters, order, abstain, hit verification and use facts

## Summary

**Role** engineer. **Target** `crates/pneuma-recall` (thin) and `tools/ref/recall.py`. **Depends on** [E07-T03](E07-T03-vault-reads.md), [E06-T99](../../epic-06-decide-and-state/tickets/E06-T99-finalise.md) and [E04-T99](../../epic-04-place-and-match/tickets/E04-T99-finalise.md).

## Tasks

1. Build `terms()`, normaliser v1 over the text view, and `TermId`.
2. Build `ExactIndex`, rebuilt from the log, with the place and includes filters and the tier order with an id tie-break.
3. Verify each hit through the vault, and abstain through `pneuma-decide`.
4. Write use facts with ids only.
5. Refuse `limit` above 20 and `cites` above 16, and add the `cites?` parameter. Settle a place at the core, the decide crate contract's open question (reading 42): F4.5's deliverables and foundation 5.10 list it among the refusals, while spine check 7 has it abstain `unknown-place`. Either way it returns no hit.
6. Write small recall vectors from `tools/ref/recall.py`. Record the defaults of questions 10 and 18.

## Acceptance criteria

- [x] RULE-07-07. Use facts never contain query words.
- [x] RULE-07-07. Unknown terms leave the index byte-identical.
- [x] RULE-07-06. The spine's recall checks (7-9) pass once F4.7 lands, each hit verified on read.
- [x] RULE-07-01. Zero unexplained mutants, CI is green, and the defaults of questions 10 and 18 are recorded in `docs/decisions.md`.
- [x] RULE-07-01. Reading 42 is settled: decide.md and the spine test record whether a place at the core is refused or abstains, and with which code, and the query returns no hit.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_recall_vectors.py --check
cargo test --locked -p pneuma-recall
cargo test --locked -p pneuma-synth --test spine
cargo mutants -p pneuma-recall
```

## Notes

Step F4.5 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-recall`](../../../../docs/foundation.md#pneuma-recall-f4-thin-f9), and "Recall" in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify).

F4.5 needs F4.2b, F3.6 ([E06-T04](../../epic-06-decide-and-state/tickets/E06-T04-state-replay.md)) and F3.2 ([E04-T03](../../epic-04-place-and-match/tickets/E04-T03-match-part-one.md)). Handoffs are whole-epic, so the plan waits for E04-T99 and E06-T99.

Questions 10 and 18 are in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). The cap of 16 was decided on 2026-12-06 ([decisions](../../../../docs/decisions.md#2026-12-06)); question 18 adds the parameter that carries it.

The [decide crate contract](../../../../docs/contracts/decide.md#open-questions), "Open questions", leaves a place at the core to F4.5 (reading 42). The decide set abstains (L7-unknown-place-core), and [foundation 6.1](../../../../docs/foundation.md#61-the-spine-three-turns), check 7, expects that abstention. If F4.5 refuses the query first, spine check 7 changes with it, as a recorded scope change ([finding 02](../findings/02-open-questions.md)).

Gate C times recall first with this thin exact half ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)) and again in full at F9.1a ([E15-T01](../../epic-15-recall-in-full/tickets/E15-T01-exact-half.md)).

## Result

Done on 2026-12-14. Wrote `docs/contracts/recall.md`, its reference `tools/ref/recall.py`, the generator `tools/make_recall_vectors.py` and 56 vector cases in `spikes/vectors/recall/` (terms, index, refusals, queries, use facts), checked by the vectors job through `tools/vectors.toml`. Built `crates/pneuma-recall`, thin: `terms`, term normaliser v1 over the text view, and `TermId`, keyed by the vault's term key, which `Vault::term_key()` now lends out; `ExactIndex`, rebuilt from the log one item at a time under each record's client and scope, dropping an erased record's rows, with a canonical ASCII form whose header carries the normaliser, text-view and lowercasing versions; the refusals (`limit-zero`, `limit-above-20`, `bad-cites`, `cites-above-16`) and the `cites?` parameter; the place, includes and cites filters, checked against the codes' divisibility tests; the tier order with the record id last; each hit checked through the vault in order until the limit pass; abstention and skips through the recall set; `why` tokens with no query text; and a `use` record with ids only. Reading 42 is settled: a place at the core is not refused, it abstains `unknown-place` through the recall set with no hit and nothing checked, recorded in decide.md's "Open questions" and reading 42, the contract's reading 1, `docs/decisions.md` and a note in [E07-T08](E07-T08-three-turns-spine.md). Questions 10 and 18's defaults, and the contract's seventeen readings in brief, are in `docs/decisions.md`, 2026-12-14. `tests/spine.rs` asks checks 7 to 9 of the state contract's scripted spine log through `recall`, with a stub verifier; `tests/parts.rs` checks a real vault's `verify_hit` as the verifier and its blobs as the text source. A local `cargo mutants -p pneuma-recall` tested 142 mutants: 103 caught, 39 unviable, none missed and no timeouts, after a second run of the first run's five misses and three timeouts, explained in the contract's "cargo-mutants" section.

**Closed on 2026-12-14.** Merged in `94049c6` from [pull request #11](https://github.com/Berigny/pneuma/pull/11); CI run 49178351610 passed 10 of 10 jobs there. The record is pinned at that commit, and each claim cites the recall tests from the `rust` job's report and the reference's from the `vectors` job's, with each report's sha256 pinned; `plan_walk.py --strict` found each passed. The pull request's `mutants` workflow, run 49173828107 at `2adbf0f`, passed. At the merge, recall's reading 13 and its line in `docs/decisions.md` were corrected: capture does not implement the text source, since neither crate depends on the other; the implementation over capture's blob layout arrives with the spine. Criterion 3 stays open: `tests/spine.rs` passes checks 7 to 9 on the scripted spine log now, and its claim says only that, but the criterion asks for the spine test itself, `pneuma-synth --test spine`, which arrives with [E07-T08](E07-T08-three-turns-spine.md) and checks them again under its own RULE-07-08.

**Spine criterion met on 2026-12-14.** The spine test arrived with [E07-T08](E07-T08-three-turns-spine.md) and passes checks 7 to 9, each hit verified on read, on `MemLog` and `SqliteLog` (`pneuma-synth::spine::{mem,sqlite}::` `check_07` to `check_09`) in CI run 49217772565 at `fee28c3`, in the `rust` and `macos` jobs. Its evidence is E07-T08's record; this ticket's Result and record stand as written.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:thin-recall"
context = "epic-07"
goal = "Answer a query from an exact index of keyed term ids in the caller's scope, filtered, ordered and checked through the vault, abstaining through the recall set, refusing only the query's own numbers, and writing use facts that hold ids and never words."
commit = "94049c60e5f0516fcc2ea3c988d321bb08e8048f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-07-use-facts"
says = "Use facts never contain query words."
artifacts = [{ path = "docs/contracts/recall.md", section = "7. Use facts", sha256 = "47a09a868a97b44b639be932cea7ed20cfdc0d853cd6b08ad625e57f895d2cd0" }, { path = "crates/pneuma-recall/src/recall.rs", sha256 = "3990fa22fd9dca2b2f1f5c40faad9f4190b86912de18157a1924e757b2cd9eb7" }, { path = "tools/ref/recall.py", sha256 = "5128fe20ef348c6632d8ee65a9c3027e815a92aeee2469d3d36bee0ddc586636" }, { path = "spikes/vectors/recall/use.json", sha256 = "ddcb4777175ba1a3fe43694c1539098a8b676cc23647af04b1d96bc8ce2fbe09" }, { path = "crates/pneuma-recall/tests/props.rs", sha256 = "7350a9ec6c339c7c2d001b4d5b47769f9722dd10d98e504bca6c317a4f3406ab" }, { path = "crates/pneuma-recall/tests/spine.rs", sha256 = "6fc66d85f691ceeba891ac133f8a1c59d45e1388418c9de03838050af0f9b2de" }, { path = "crates/pneuma-recall/tests/vectors.rs", sha256 = "b10ed585ad900207996db460854523c4fd438ca0e861f46669fe23af1623bf14" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test props a_use_fact_holds_no_query_word", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test spine check_7_use_facts", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test vectors use_facts", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-recall::props::a_use_fact_holds_no_query_word", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-recall::spine::check_7_use_facts_name_ids_and_never_the_query_words", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-recall::vectors::use_facts", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "vectors", test = "ref.tests.test_recall.QueryTest.test_use_record_holds_no_words", report = "6751bebd7e502af6aee19df6e45f2012b78c6d93b2d186d47712afa98b1165e0" }]

[[claim]]
id = "rule-07-07-unknown-terms"
says = "Unknown terms leave the index byte-identical."
artifacts = [{ path = "docs/contracts/recall.md", section = "2.4 Lookup", sha256 = "a84941d30ac0174c8bd01932be310daad9ef10d6109b1fcbe083254183fa9a97" }, { path = "crates/pneuma-recall/src/index.rs", sha256 = "9fe4e1985eae33bf83eb21345da62346fa8d47b9e252ffde3737ef3b43ccca99" }, { path = "tools/ref/recall.py", sha256 = "5128fe20ef348c6632d8ee65a9c3027e815a92aeee2469d3d36bee0ddc586636" }, { path = "spikes/vectors/recall/index.json", sha256 = "1df406f8a7d312c4bd355c26b9b1e766c3bbd1e92ace0b091a0b593bfd4fed2c" }, { path = "crates/pneuma-recall/tests/props.rs", sha256 = "7350a9ec6c339c7c2d001b4d5b47769f9722dd10d98e504bca6c317a4f3406ab" }, { path = "crates/pneuma-recall/tests/spine.rs", sha256 = "6fc66d85f691ceeba891ac133f8a1c59d45e1388418c9de03838050af0f9b2de" }, { path = "crates/pneuma-recall/tests/vectors.rs", sha256 = "b10ed585ad900207996db460854523c4fd438ca0e861f46669fe23af1623bf14" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test props a_lookup_leaves_the_index_as_it_was", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test spine check_7_an_unknown_word", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test vectors index_bytes_and_lookups", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-recall::props::a_lookup_leaves_the_index_as_it_was", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-recall::spine::check_7_an_unknown_word_abstains_and_leaves_the_index_byte_identical", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-recall::vectors::index_bytes_and_lookups", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "vectors", test = "ref.tests.test_recall.IndexTest.test_a_lookup_creates_nothing", report = "6751bebd7e502af6aee19df6e45f2012b78c6d93b2d186d47712afa98b1165e0" }]

[[claim]]
id = "rule-07-06-spine-recall"
says = "The spine's recall checks (7-9) pass on the scripted spine log, each hit verified on read. E07-T08's spine test runs them again."
artifacts = [{ path = "docs/contracts/recall.md", section = "4. Order, checks and `why`", sha256 = "5c2c05f0c847fb566a6d18d6cb5fa83e1be3a74cc2084f2b19ea9412daec0312" }, { path = "crates/pneuma-recall/src/answer.rs", sha256 = "1e4e1e7dab66d4496bc390622ac4c3789b31eb7235d9435193c34696b1787eaa" }, { path = "crates/pneuma-recall/src/recall.rs", sha256 = "3990fa22fd9dca2b2f1f5c40faad9f4190b86912de18157a1924e757b2cd9eb7" }, { path = "crates/pneuma-recall/tests/spine.rs", sha256 = "6fc66d85f691ceeba891ac133f8a1c59d45e1388418c9de03838050af0f9b2de" }, { path = "crates/pneuma-recall/tests/parts.rs", sha256 = "da8c72b233e64d79e3efc8050c7fbc5027cec3d6d97a78dae41cf784ed9e9499" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test spine", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test parts the_vault_checks_each_hit", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-recall::spine::check_7_a_word_only_in_b_returns_b_with_its_place_and_grade", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-recall::spine::check_8_in_period_5199_a_and_c_roll_off_and_b_is_returned", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-recall::spine::check_9_b_failing_its_check_abstains_none_verified", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "rust", test = "pneuma-recall::parts::the_vault_checks_each_hit_and_gives_the_term_key_and_texts", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" }]

[[claim]]
id = "rule-07-01-mutants-and-defaults"
says = "Zero unexplained mutants, CI is green, and the defaults of questions 10 and 18 are recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/recall.md", section = "Mutants", sha256 = "28d5fda4bbe6ce70d82050ffa972f5c8ef15f5b0cb1b314b89aa56f2bfb1a391" }, { path = "docs/decisions.md", section = "2026-12-14", sha256 = "9a19f05897e9fd33d13001c37b20b40e6165489c84c5e55251d7d2fe7009c273" }, { path = "crates/pneuma-recall/src/lib.rs", sha256 = "2124332d97f4fb37565664a8b48c5dd1e7c58e0accff0834bdaf94ba6517d014" }, { path = "tools/make_recall_vectors.py", sha256 = "4e94f0c9c0ccf5b7f25bbe2182ef610ef239ef0ff256f4e86a4f45b1bda2051d" }, { path = "tools/ref/tests/test_recall.py", sha256 = "6cfeb8c4efb26814c38ce19d676f8c349d78a025754c1a8a502b5c450d0dc61a" }]
checks = [{ command = "cargo mutants -p pneuma-recall", by = "local" }, { command = "cargo test --locked -p pneuma-recall", by = "local" }, { command = "python3 -B tools/make_recall_vectors.py --check", by = "local" }]
captured = [{ run = "49178351610", job = "rust" },
            { run = "49178351610", job = "vectors" },
            { run = "49178351610", job = "macos" },
            { run = "49178351610", job = "no-network" },
            { run = "49178351610", job = "vectors", test = "ref.tests.test_recall.GeneratorTest.test_committed_files_match", report = "6751bebd7e502af6aee19df6e45f2012b78c6d93b2d186d47712afa98b1165e0" }]

[[claim]]
id = "rule-07-01-reading-42"
says = "Reading 42 is settled: decide.md and the spine test record whether a place at the core is refused or abstains, and with which code, and the query returns no hit."
artifacts = [{ path = "docs/contracts/decide.md", section = "Open questions", sha256 = "b1a38e3354af85eb64dbb25ce1ebd1173f26384198522fe03608af5bb993ad80" }, { path = "docs/contracts/recall.md", section = "Readings", sha256 = "723224bae0de8d8bfafef3c673f06d364e38a9f66ad039eb1e755badbdd36e8b" }, { path = "spikes/vectors/recall/queries.json", sha256 = "4894640098cc26def34ac1ab71a2d3799e45f17bacf3cf7b0e3b4acbfc7a3e03" }, { path = "crates/pneuma-recall/tests/spine.rs", sha256 = "6fc66d85f691ceeba891ac133f8a1c59d45e1388418c9de03838050af0f9b2de" }, { path = "development/epics/epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md", sha256 = "6e81873458960bb9a3a142314a192acc542c9beffc0a2c807f307f9d15316bf8" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test spine check_7_a_place_at_the_core", by = "local" }, { command = "python3 -B tools/make_recall_vectors.py --check", by = "local" }]
captured = [{ run = "49178351610", job = "rust", test = "pneuma-recall::spine::check_7_a_place_at_the_core_abstains_unknown_place_with_no_hit", report = "bf39e3b52faa59f9ea55fe0896e128d2f500b8cf8ccfaa97e4eeecee73bf7b81" },
            { run = "49178351610", job = "vectors", test = "ref.tests.test_recall.QueryTest.test_the_core_abstains_and_agrees_with_the_set", report = "6751bebd7e502af6aee19df6e45f2012b78c6d93b2d186d47712afa98b1165e0" }]
```
