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

- [ ] RULE-07-07. Use facts never contain query words.
- [ ] RULE-07-07. Unknown terms leave the index byte-identical.
- [ ] RULE-07-06. The spine's recall checks (7-9) pass once F4.7 lands, each hit verified on read.
- [ ] RULE-07-01. Zero unexplained mutants, CI is green, and the defaults of questions 10 and 18 are recorded in `docs/decisions.md`.
- [ ] RULE-07-01. Reading 42 is settled: decide.md and the spine test record whether a place at the core is refused or abstains, and with which code, and the query returns no hit.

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

In progress, on 2026-12-14. Wrote `docs/contracts/recall.md`, its reference `tools/ref/recall.py`, the generator `tools/make_recall_vectors.py` and 56 vector cases in `spikes/vectors/recall/` (terms, index, refusals, queries, use facts), checked by the vectors job through `tools/vectors.toml`. Built `crates/pneuma-recall`, thin: `terms`, term normaliser v1 over the text view, and `TermId`, keyed by the vault's term key, which `Vault::term_key()` now lends out; `ExactIndex`, rebuilt from the log one item at a time under each record's client and scope, dropping an erased record's rows, with a canonical ASCII form whose header carries the normaliser, text-view and lowercasing versions; the refusals (`limit-zero`, `limit-above-20`, `bad-cites`, `cites-above-16`) and the `cites?` parameter; the place, includes and cites filters, checked against the codes' divisibility tests; the tier order with the record id last; each hit checked through the vault in order until the limit pass; abstention and skips through the recall set; `why` tokens with no query text; and a `use` record with ids only. Reading 42 is settled: a place at the core is not refused, it abstains `unknown-place` through the recall set with no hit and nothing checked, recorded in decide.md's "Open questions" and reading 42, the contract's reading 1, `docs/decisions.md` and a note in [E07-T08](E07-T08-three-turns-spine.md). Questions 10 and 18's defaults, and the contract's seventeen readings in brief, are in `docs/decisions.md`, 2026-12-14. `tests/spine.rs` asks checks 7 to 9 of the state contract's scripted spine log through `recall`, with a stub verifier; `tests/parts.rs` checks a real vault's `verify_hit` as the verifier and its blobs as the text source. A local `cargo mutants -p pneuma-recall` tested 142 mutants: 103 caught, 39 unviable, none missed and no timeouts, after a second run of the first run's five misses and three timeouts, explained in the contract's "cargo-mutants" section. Not yet closed: criterion 3 waits for the spine test, `cargo test -p pneuma-synth --test spine`, which arrives with E07-T08 (F4.7), and no CI run has passed on it.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:thin-recall"
context = "epic-07"
goal = "Answer a query from an exact index of keyed term ids in the caller's scope, filtered, ordered and checked through the vault, abstaining through the recall set, refusing only the query's own numbers, and writing use facts that hold ids and never words."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-07-use-facts"
says = "Use facts never contain query words."
artifacts = [{ path = "docs/contracts/recall.md", section = "7. Use facts" }, { path = "crates/pneuma-recall/src/recall.rs" }, { path = "tools/ref/recall.py" }, { path = "spikes/vectors/recall/use.json" }, { path = "crates/pneuma-recall/tests/props.rs" }, { path = "crates/pneuma-recall/tests/spine.rs" }, { path = "crates/pneuma-recall/tests/vectors.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test props a_use_fact_holds_no_query_word", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test spine check_7_use_facts", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test vectors use_facts", by = "local" }]
captured = []

[[claim]]
id = "rule-07-07-unknown-terms"
says = "Unknown terms leave the index byte-identical."
artifacts = [{ path = "docs/contracts/recall.md", section = "2.4 Lookup" }, { path = "crates/pneuma-recall/src/index.rs" }, { path = "tools/ref/recall.py" }, { path = "spikes/vectors/recall/index.json" }, { path = "crates/pneuma-recall/tests/props.rs" }, { path = "crates/pneuma-recall/tests/spine.rs" }, { path = "crates/pneuma-recall/tests/vectors.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test props a_lookup_leaves_the_index_as_it_was", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test spine check_7_an_unknown_word", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test vectors index_bytes_and_lookups", by = "local" }]
captured = []

[[claim]]
id = "rule-07-06-spine-recall"
says = "The spine's recall checks (7-9) pass once F4.7 lands, each hit verified on read."
artifacts = [{ path = "docs/contracts/recall.md", section = "4. Order, checks and `why`" }, { path = "crates/pneuma-recall/src/answer.rs" }, { path = "crates/pneuma-recall/src/recall.rs" }, { path = "crates/pneuma-recall/tests/spine.rs" }, { path = "crates/pneuma-recall/tests/parts.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test spine", by = "local" }, { command = "cargo test --locked -p pneuma-recall --test parts the_vault_checks_each_hit", by = "local" }]
captured = []

[[claim]]
id = "rule-07-01-mutants-and-defaults"
says = "Zero unexplained mutants, CI is green, and the defaults of questions 10 and 18 are recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/recall.md", section = "Mutants" }, { path = "docs/decisions.md", section = "2026-12-14" }, { path = "crates/pneuma-recall/src/lib.rs" }, { path = "tools/make_recall_vectors.py" }, { path = "tools/ref/tests/test_recall.py" }]
checks = [{ command = "cargo mutants -p pneuma-recall", by = "local" }, { command = "cargo test --locked -p pneuma-recall", by = "local" }, { command = "python3 -B tools/make_recall_vectors.py --check", by = "local" }]
captured = []

[[claim]]
id = "rule-07-01-reading-42"
says = "Reading 42 is settled: decide.md and the spine test record whether a place at the core is refused or abstains, and with which code, and the query returns no hit."
artifacts = [{ path = "docs/contracts/decide.md", section = "Open questions" }, { path = "docs/contracts/recall.md", section = "Readings" }, { path = "spikes/vectors/recall/queries.json" }, { path = "crates/pneuma-recall/tests/spine.rs" }, { path = "development/epics/epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md" }]
checks = [{ command = "cargo test --locked -p pneuma-recall --test spine check_7_a_place_at_the_core", by = "local" }, { command = "python3 -B tools/make_recall_vectors.py --check", by = "local" }]
captured = []
```
