# E52-T05 · Assemble brief within a token budget

## Record

```record
trace = "ticket-walk/0"
subject = "task:working-set"
context = "epic-52"
goal = "Second audit section 5.2 and design section 7. Assemble brief within a token budget."
commit = "812f98fdf2f49dde94ab5fd581f2e72828a435eb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-05"
says = "Given a budget, a candidate assembler fills open conflicts, lasting facts, current project facts and query hits in a fixed order with integer shares, never exceeds the budget, leaves out tainted records and gives the same bytes for the same inputs."
artifacts = [
  { path = "spikes/lasting-facts/README.md", section = "A working set", sha256 = "25aa00315ab5e75edb9508245d5c1349bee740f8c8b5c4b94efb608b60c1ee4a" },
  { path = "spikes/lasting-facts/src/brief.rs", sha256 = "edc98c3620c76792bf07f0f368973f940bb8b4533830c4dbaf128cd4455ecd82" },
  { path = "spikes/lasting-facts/tests/brief.rs", sha256 = "750f15f4763525b5d4583931ad09bc476824a780f9eaabbe6f7eaba5bb6bb0fb" },
  { path = ".github/workflows/ci.yml", sha256 = "caf6fe52e4ccf9c46c081b1437a82b4d0004c1810a2733baba4f5e569e215f8b" }
]
checks = [
  { command = "hence query explain ready-working-set development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl", by = "local" },
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked", by = "local" },
  { command = "cargo fmt --manifest-path spikes/lasting-facts/Cargo.toml -- --check", by = "local" },
  { command = "cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- leak", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- primes", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- deletes", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/epic-52-lasting-facts/*.spl", by = "local" }
]
captured = [
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::the_classes_fill_in_a_fixed_order_and_every_item_names_what_it_rests_on", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::each_class_has_a_whole_share_and_the_shares_never_sum_above_the_budget", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::the_set_never_exceeds_the_budget_and_cuts_no_item", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::a_conflict_is_shown_whole_by_its_own_class_alone", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::a_tainted_record_is_left_out_of_every_class_and_named", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::a_withdrawn_or_erased_record_supports_nothing", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::the_estimate_is_fixed_and_whole", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::the_same_inputs_give_the_same_bytes", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::brief::assembling_changes_no_stored_byte", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 5.2 and design section 7. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the assembler with a fixed integer token estimate.
2. Test an empty vault, a budget smaller than one item and a tainted record.

## Acceptance criteria

- [x] RULE-52-05. Given a budget, a candidate assembler fills open conflicts, lasting facts, current project facts and query hits in a fixed order with integer shares, never exceeds the budget, leaves out tainted records and gives the same bytes for the same inputs.

## Verification

```sh
hence query explain ready-working-set development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test brief
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `812f98f`**, the head of the branch that combined the four prototypes, which main took unchanged by merge commit `51740d2` in pull request 82. CI run [51570126279](https://github.com/Berigny/pneuma/actions/runs/51570126279), pull request 82's run at `812f98f`, passed in every job that ran: on its first attempt every job passed but the macOS one, which was cancelled before any step for want of a runner, and its second attempt reran that job alone and it passed. The nightly timings job was skipped. The record cites nine of the `vectors` job's 23 working-set tests from its test report, each with result `ok`: the fixed order of the classes, whole shares that never sum above the budget, a set never over its budget with no item cut, a conflict shown whole, a tainted record left out of every class, a withdrawn or erased record, the fixed whole-number estimate, the same bytes from the same inputs, and no stored byte changed.

Not verified. The cited run is the pull request's: main's own run at `51740d2` passed every job but the macOS one, which was cancelled again with no steps, so it is not cited. The effect on the Epic 47 measures is [E52-T07](E52-T07-prototype-rerun.md)'s. Every reading below still needs the owner's eye, and what was run by hand, below, supports nothing.

**Built (2026-12-24), not yet closed.** The assembler is `spikes/lasting-facts/src/brief.rs`, and the [README](../../../../spikes/lasting-facts/README.md#a-working-set) gives its rules, every reason an item is left out, the text form, the readings taken and what the product would need. Nothing under `crates/` changed, no record format changed, and the spike writes no record. No CI run has checked this work, so the record is unpinned and the criterion is not ticked. No CI step runs `--test brief` yet: that step and the README's table row are added when the four prototypes of this batch are combined.

**What was built.** `assemble` takes a budget, the caller's read scope and period, and four lists: open conflicts, lasting facts, the project's facts and the shipped recall's hits. It fills them in that order. An item costs its entry's bytes over four, rounded up (`bytes-over-four/0`), which is an estimate and no tokenizer's count. `working-set-shares/0` gives the classes 2, 3, 2 and 3 tenths of the budget, each rounded down. Each class fills its own share first, and what is unspent goes round the classes again in the same order. An item is placed whole or left out and named with its reason and, where room is the reason, its cost. Every fact is checked again by E52-T02's `check` at the position read, and every hit against the fold and the vault's own check. `WorkingSet::text` is the set as text under `working-set/0`. `project_facts` is plain code's reading of every record the index holds under a read scope. The shipped crates have no brief yet, so the candidate stands beside none.

**What was run, on the owner's Mac, by an agent.** Hence 0.7.0 concludes `ready-working-set`. `cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked` passed 81 tests: 23 in `tests/brief.rs`, the 20 of `tests/derived.rs` and the 38 of `tests/prompt_pairs.rs`. Format, clippy with warnings denied, and the leak, primes and deletes scans passed. `plan_walk.py --strict --offline --no-hence` over Epic 52 reported no problem. By hand, each of 67 behaviours of `brief.rs` was broken in turn. A test failed at once for 62. Four were caught by no test: an item that costs its class's share exactly, conflicts ordered by subject and predicate where their ids happened to agree, and a reason given once when two records give it, from the check and from age. A test was added for each and now fails for it. One change did not compile as written; rewritten, a test fails for it. These are local checks and support nothing.

**What the tests show.** An empty vault gives an empty set with the same text twice. A budget smaller than one item gives an empty set that names the item, `over-budget` and its cost, and at the item's cost exactly it is placed whole. A tainted record is left out as a lasting fact, a project fact, a side of a conflict and a hit, each named `tainted`, and none of its words are in the text; the shipped recall still returns it as a hit. A withdrawn record supports nothing until it is restored, an erased one never again, and one the vault's check fails supports nothing. The classes come in the fixed order with each entry byte for byte as the test writes it. For every budget from 0 to the full cost, counted by the test's own arithmetic, the items and the text shown are within the budget, every placed entry is whole, and every item not placed is named with its cost and could not have fitted. Two runs, lists in another order, and the fold rebuilt from the log give the same bytes. Every file of the vault's folder and every item of the log is the same before and after assembling.

**Readings that need the owner's eye.** The README lists eleven. Four change what the working set does:

- What a fact rests on counts against the budget, and that is more than four fifths of a fact's cost. Showing the model the fact with its record ids, and keeping the spans beside the set, would fit several times as many facts. It changes what the budget covers, so it is a decision.
- Every class is held to the caller's read scope, lasting facts too. A lasting fact about the person said in one project is not shown in another.
- "Current project facts" is read as facts on records recall would still serve in the period asked, so a project fact on a Thin record goes after one period. Lasting facts and open conflicts are not aged here.
- A fact about a subject and predicate that a listed open conflict names is shown only as the conflict, even when the conflict does not fit or a side no longer stands. The assembler does not conclude that the other side holds.

The shares of 2, 3, 2 and 3 tenths are a first guess that nothing measured chose.

**Left to other tickets.** [E52-T03](E52-T03-valid-time.md) and [E52-T04](E52-T04-lasting-class.md) give the open conflicts and the lasting facts; here the tests make both lists from E52-T02's facts. [E52-T07](E52-T07-prototype-rerun.md) wires them in, sets the budget and measures the effect on the Epic 47 measures, with other shares if it wants them. The product's needs are in the README: a count that fits the model, a rule on whether being shown is a use, the two given lists as events in the log, and the notice on quoted text.

**Not run.** No CI run, so no capture. The whole workspace's tests, the release tests, cargo-mutants, and the Linux, Windows and no-network jobs were not run. The Epic 47 eval was not run. `hence task complete` was not run.

**What would overturn this.** A set whose placed items cost more than its budget, or an item cut; an item resting on a record that is tainted, withdrawn, erased or outside the read scope; a different text for the same log, lists, shares, scope, period and budget; a stored byte changed by assembling; or a float in the module.
