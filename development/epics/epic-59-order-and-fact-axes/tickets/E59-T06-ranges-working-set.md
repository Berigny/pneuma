# E59-T06 · Assemble the working set from a union of ranges

## Record

```record
trace = "ticket-walk/0"
subject = "task:ranges-working-set"
context = "epic-59"
goal = "Fourth audit's proposal and E52-T05's working set. Read the working set's facts from ranges instead of a list."
commit = "ee518f72dc918c475fc725963bf388a679682ee0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-06"
says = "The working set of E52-T05 is assembled from a union of ranges: the person's own current facts under each top-level block, and the ranges of the question when it has any, within the same budget and shares and with every fact re-checked as E52-T05 checks it. On every vector it holds the same facts as E52-T05's assembly from a plain list, and the ticket reports what each costs to assemble."
artifacts = [
  { path = "spikes/assistant-eval/tests/brief_ranges_measure.rs", sha256 = "335555270483a5fd58546a5457ffe19b5fef914d8d204c74fd65910403b5ecb4" },
  { path = "spikes/lasting-facts/src/brief.rs", sha256 = "4c939e72e0aa98af9761d2724b133bba5d8555769dd04cf0f05517a36c289d4f" },
  { path = "spikes/lasting-facts/tests/brief_ranges.rs", sha256 = "b138a58cc398ffd5e3369cb1515484324ba05a3ea02ddd5ff823ef05e9168aef" },
  { path = "spikes/lasting-facts/README.md", sha256 = "ca5721a18ecb7de945bb39de24b3f2c8dc840d7add652ce816ff1115d628879d" },
  { path = ".github/workflows/ci.yml", sha256 = "0357888cde1456ca3f9aa678d2789fdd3939f43ef709f6d02df6fe653cf0bf20" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/06-ranges-working-set.md", sha256 = "35efd8124471b47f55670d625ec7cc3c8c64e16f07fc085e1e8cee4e82147b14" }
]
captured = [
  { run = "51921272287", job = "vectors", test = "pneuma-lasting-facts::brief_ranges::ranges_keep_the_list_output_across_budgets_shares_and_age", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-lasting-facts::brief_ranges::overlaps_union_the_whole_regions_and_keep_ordinary_facts", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-lasting-facts::brief_ranges::an_open_conflict_survives_a_range_that_names_only_one_side", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-lasting-facts::brief_ranges::list_vectors::a_tainted_record_is_left_out_of_every_class_and_named", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-lasting-facts::brief_ranges::a_revised_closed_question_uses_only_its_exact_predicate", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" }
]
checks = [
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test brief --test brief_ranges", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test brief_ranges_measure -- --ignored --nocapture", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T04](E59-T04-fact-axes.md), [E59-T05](E59-T05-question-to-place.md).

**Origin** Fourth audit's proposal and E52-T05's working set. **Feeds** E59-T07 measures it beside E52-T05's assembly. It closes no earlier ticket. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Keep `working-set/0` and its shares as they are. Change where the facts are read from, not what is put in.
2. Read the person's own current facts under each top-level block as one range each, then the question's ranges.
3. Test that the two assemblies are equal on E52-T05's vectors, and that a tainted record's fact is left out of both.
4. Report the reads and the time of each assembly at the eval's sizes, measured.

## Notes

Under `lasting-facts-predicates/0` the eval's scripts give 22 facts, none from a witnessed turn, so an assembly read from ranges has almost nothing to read. [E59-T09](../findings/09-stated-facts.md) adds `lasting-facts-predicates/1`, under which 843 witnessed turns give a fact. Report task 4's reads and times over that revision as well. Tasks and criteria are unchanged.

## Acceptance criteria

- [x] RULE-59-06. The working set of E52-T05 is assembled from a union of ranges: the person's own current facts under each top-level block, and the ranges of the question when it has any, within the same budget and shares and with every fact re-checked as E52-T05 checks it. On every vector it holds the same facts as E52-T05's assembly from a plain list, and the ticket reports what each costs to assemble.

## Verification

```sh
hence query explain ready-ranges-working-set development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test brief_ranges
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

The [local comparison](../findings/06-ranges-working-set.md) found identical results with additional posting reads. Timings cover checked hook inputs in four histories. Reconsider parity on any different answer, refusal reason or budget. The three-layout comparison belongs to E59-T07.

[CI run 51921272287](https://github.com/Berigny/pneuma/actions/runs/51921272287) passed on main at ee518f7. The named vectors compare the bytes and diagnostics of both readers, with overlap, unsupported sources and open conflicts. Local timings include a separate experiment where the question added two facts at each cut.
