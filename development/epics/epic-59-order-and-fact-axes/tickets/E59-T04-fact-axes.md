# E59-T04 · Index derived facts on four axes

## Record

```record
trace = "ticket-walk/0"
subject = "task:fact-axes"
context = "epic-59"
goal = "Fourth audit's proposal, E52-T02's derived facts and E55-T01's path numbers. Give each derived fact a position on four axes and answer ranges over them."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-04"
says = "In the lasting-facts spike each accepted derived fact gets a position on four axes: the place in force of the records it rests on, numbered as E55-T01 numbers a path; its subject, in a keyspace of its own; its predicate and revision from the closed list; and the day it holds from. Each axis is one sorted list of whole numbers and a range on it is two searches. A question over any of the axes returns exactly the facts a plain filter over all the facts returns, on every vector and on the eval's facts."
artifacts = [
  { path = "spikes/lasting-facts/src/regions.rs", sha256 = "e1538a12d38975208a0ffe150294915a9d19ceba94c88fee397483e3b8705861" },
  { path = "spikes/lasting-facts/tests/regions.rs", sha256 = "5bb0e20232235b8d46c411c9e2bc25d820e5a90ed21c31aaf270b9b75c9e2ecc" },
  { path = "spikes/lasting-facts/src/axes.rs", sha256 = "b9736c84496267d1b3943824dce3523fedcd990e3a606f761acecb1450b59bdb" },
  { path = "spikes/lasting-facts/src/lib.rs", sha256 = "2033eb1529b1860dc9e2e1e5f63032b86dae2c781ac8736dcce42d6f4c1ec2fd" },
  { path = "spikes/lasting-facts/Cargo.toml", sha256 = "655ee2ef230feed355c8f4c56b072bb3fbdf09855460c46a1a43751297cd0b5c" },
  { path = "spikes/lasting-facts/Cargo.lock", sha256 = "0e3dcd60e9b7144b3b1237f030a6ef7a02bde64a5741f18b746955e3224b7ab7" },
  { path = "spikes/assistant-eval/Cargo.lock", sha256 = "6b4b49dfa593e97077a5c8caee9eb32f8876969c4a2a71f8a9661fdb7a648d05" },
  { path = "spikes/term-fingerprint/Cargo.lock", sha256 = "3db5407aef61631a6102a6d20ccedaf53e76fac66b1f08cf226e66d081feea57" },
  { path = "spikes/assistant-eval/tests/fact_axes.rs", sha256 = "4806f73a3f56c717a34f0ea8cb636c80f974e861156af416b081250a34454e82" },
  { path = "spikes/lasting-facts/tests/axes.rs", sha256 = "8a0936bdc0b5584d568fbbf152bab802d638975118e424bc50fded0a382cbc35" },
  { path = "spikes/lasting-facts/README.md", sha256 = "2d8eb5b07dbfeb2f25cb907d51736ec37de1b99a01cb255cd124bed29c49f506" },
  { path = ".github/workflows/ci.yml", sha256 = "56943f746ef75da68bbb14b44f3cbc7ec6eb03f82532956e87b5a4cb524ccf25" }
]
captured = [
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::axes::under_and_exact_match_the_slot_filter_for_all_18278_paths", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::axes::generated_facts_and_all_axis_subsets_agree_with_a_plain_scan", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::axes::a_day_of_zero_is_distinct_from_undated_and_conflict_gives_no_posting", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::axes::subject_spelling_and_keys_are_exact_and_the_predicate_is_closed", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-assistant-eval::fact_axes::each_dated_eval_fact_matches_the_scan_in_all_three_layouts", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::regions::the_union_of_two_conjunctions_cannot_invent_a_cross_pair", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::regions::multiple_subjects_keep_their_own_start_dates_and_cannot_restore_a_closed_value", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
checks = [
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test regions", by = "local" },
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test axes", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test fact_axes", by = "local" }
]

[[claim]]
id = "rule-59-04-derived"
says = "The index is derived and stores nothing in the vault: built from the log it has the same bytes whatever order the facts arrive in, and a fact leaves it when a record it rests on is tainted, withdrawn or erased. No word, subject or predicate is given a prime or a lattice place, no number stands for a set of facts, and no position is added to or subtracted from another."
artifacts = [
  { path = "spikes/lasting-facts/src/axes.rs", sha256 = "b9736c84496267d1b3943824dce3523fedcd990e3a606f761acecb1450b59bdb" },
  { path = "spikes/lasting-facts/tests/axes.rs", sha256 = "8a0936bdc0b5584d568fbbf152bab802d638975118e424bc50fded0a382cbc35" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/04-fact-axes.md", sha256 = "e68205a8007a3c278f5034b6b4ca5e5e496486db9759a9a6e656300b9341d78d" },
  { path = "spikes/lasting-facts/src/valid_time.rs", sha256 = "24a7684a2c01ab3c0066e459e2c8c1f318af2487ac95811ef3aca298a3904bb0" },
  { path = "spikes/lasting-facts/src/derived.rs", sha256 = "8195fe8e1f56c6c17c46ae3dcb66a4797c5dfbadd6a3649ddb55899cca6520c3" },
  { path = ".github/workflows/ci.yml", sha256 = "56943f746ef75da68bbb14b44f3cbc7ec6eb03f82532956e87b5a4cb524ccf25" }
]
captured = [
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::axes::proposal_order_and_log_replay_leave_identical_bytes_and_every_citation_is_checked", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::axes::a_taint_withdrawal_or_erasure_removes_the_fact_on_rebuild_even_for_an_earlier_day", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "pneuma-lasting-facts::axes::a_matching_paste_prompt_or_failed_vault_check_cannot_admit_a_fact", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
checks = [
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test axes", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T01](E59-T01-axes-decision.md).

**Origin** Fourth audit's proposal, E52-T02's derived facts and E55-T01's path numbers. **Feeds** E59-T05 and E59-T06 read it, and E59-T07 measures it. It closes no earlier ticket. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. State how each axis is numbered before writing it. The place uses E55-T01's number. A subject's position comes from a keyed id in its own keyspace, as a term id does; say what, if anything, makes one subject lie under another. A predicate's is its position in `lasting-facts-predicates/0` with its revision. The day is a whole number.
2. Build each axis as a sorted list with the facts' ids beside it. Answer 'under X' and 'exactly at X' on one axis, and several axes together, in whole numbers.
3. Test against a plain filter over every fact: every vector, every fact of the eval's seeds, and a property test over generated facts.
4. Take a fact's standing from E52-T02's check and E52-T03's resolution, never from its position. Test a tainted, a withdrawn and an erased record.
5. Write the same facts as plain sorted columns and as one tree keyed by the four positions in turn. E59-T07 compares the three.
6. Add the tests to CI's `vectors` job beside the spike's others.

## Acceptance criteria

- [x] RULE-59-04. In the lasting-facts spike each accepted derived fact gets a position on four axes: the place in force of the records it rests on, numbered as E55-T01 numbers a path; its subject, in a keyspace of its own; its predicate and revision from the closed list; and the day it holds from. Each axis is one sorted list of whole numbers and a range on it is two searches. A question over any of the axes returns exactly the facts a plain filter over all the facts returns, on every vector and on the eval's facts.
- [x] RULE-59-04-DERIVED. The index is derived and stores nothing in the vault: built from the log it has the same bytes whatever order the facts arrive in, and a fact leaves it when a record it rests on is tainted, withdrawn or erased. No word, subject or predicate is given a prime or a lattice place, no number stands for a set of facts, and no position is added to or subtracted from another.

## Verification

```sh
hence query explain ready-fact-axes development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test axes
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test fact_axes
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

At `540a312` Hence concluded `ready-fact-axes` from the completed decision and the owner's approval. The [comparison](../findings/04-fact-axes.md) describes the four positions, the independent scan, the three layouts and the limits of the seed check. Local checks covered exact and descendant queries at all 18,278 paths, generated sources, all 16 subsets of axes, replay, source exclusion and the 102 dated statements added to the four synthetic scripts. The original 4,416 turns supplied no eligible fact. A different id set, a changed replay byte or any inadmissible source reopens this finding. No speed, retention or answer-quality improvement follows from these checks. E59-T07 measures the alternatives.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The vectors report confirmed the path and seed comparisons, source and replay cases, and both multi-range tests. The controls compare answers on an already checked table. End-to-end retrieval gains remain unmeasured.
