# E63-T02 · Measure survival of independently supported rare facts

## Record

```record
trace = "ticket-walk/0"
subject = "task:rare-sources"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Measure survival of independently supported rare facts."
commit = "ee518f72dc918c475fc725963bf388a679682ee0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-02"
says = "Compare rare single mentions with and without independent support at 23, 92 and 456 periods. Count distinct facts and repeated questions separately. Measure gains, losses and withheld answers. Neither half of a withdrawn or erased pair can support a fact."
artifacts = [
  { path = "spikes/assistant-eval/tests/rare_sources.rs", sha256 = "f219471c091c3d6817abb8afc4b80b938cc76ffa056149ab63e8808dac9ff585" },
  { path = ".github/workflows/ci.yml", sha256 = "0357888cde1456ca3f9aa678d2789fdd3939f43ef709f6d02df6fe653cf0bf20" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/02-rare-sources.md", sha256 = "380f161553823dd96c34a1b59fd5b4c7f4380203c6786e5b2125879875b38f42" }
]
captured = [
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::rare_sources::distinct_rare_facts_and_repeated_questions_at_three_ages", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::rare_sources::a_copy_recaptured_with_observer_wording_keeps_its_primary_origin", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::rare_sources::corrections_and_late_imports_do_not_resolve_an_independent_disagreement", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::rare_sources::withdrawal_and_erasure_of_each_side_block_the_four_citation_answer_after_replay", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_sources", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-63.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Preserve source grades. Include Thin and Established controls, corrections, later imports and disagreement. Repetition, similarity and a second copy of one claim are insufficient as independent confirmation.

## Acceptance criteria

- [x] RULE-63-02. Compare rare single mentions with and without independent support at 23, 92 and 456 periods. Count distinct facts and repeated questions separately. Measure gains, losses and withheld answers. Neither half of a withdrawn or erased pair can support a fact.

## Verification

```sh
hence query explain ready-rare-sources development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_sources
```

## Result

The [independent reader](../findings/02-rare-sources.md) recovered 4, 5 and 6 of 12 distinct facts across the three ages. The retained-pair reader recovered 11. Availability of scripted observations bounds this comparison.

[CI run 51921272287](https://github.com/Berigny/pneuma/actions/runs/51921272287) passed on main at ee518f7. The named tests include an observer-path copy, disagreements and the removal of each of four citations. Review led to a separate synthetic origin binding. It cannot authenticate real sources.
