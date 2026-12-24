# E52-T06 · Bridge paraphrase over derived facts

## Record

```record
trace = "ticket-walk/0"
subject = "task:paraphrase-bridge"
context = "epic-52"
goal = "Second audit section 5.3 and design section 9. Bridge paraphrase over derived facts."
commit = "812f98fdf2f49dde94ab5fd581f2e72828a435eb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-06"
says = "When exact recall finds nothing, similarity may propose derived facts only. Each is returned only after the rules confirm its spans, its standing and its current value, in a list apart from hits, and abstention holds when none survives."
artifacts = [
  { path = "spikes/lasting-facts/README.md", section = "The paraphrase bridge", sha256 = "ae343b0adbafc58a702c9f5be8422074304b59f9c7f7d971d709be26d84add2d" },
  { path = "spikes/lasting-facts/src/bridge.rs", sha256 = "427cd27ca522565b4f1c0ee9fc8f3f2b39dd32d4060df72e17b6e84fca70aaf3" },
  { path = "spikes/lasting-facts/tests/bridge.rs", sha256 = "dcd647d005d9f3be1f771cdbeebf889e5cb4945c01db9e8b91b80388cf01a46d" },
  { path = ".github/workflows/ci.yml", sha256 = "caf6fe52e4ccf9c46c081b1437a82b4d0004c1810a2733baba4f5e569e215f8b" }
]
checks = [
  { command = "hence query explain ready-paraphrase-bridge development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl", by = "local" },
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked", by = "local" },
  { command = "cargo fmt --manifest-path spikes/lasting-facts/Cargo.toml -- --check", by = "local" },
  { command = "cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- leak", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- primes", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- deletes", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/epic-52-lasting-facts/*.spl", by = "local" }
]
captured = [
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::the_bridge_does_not_run_when_exact_recall_has_a_hit", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::a_paraphrase_with_no_shared_words_reaches_a_fact_exact_recall_cannot", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::a_proposal_the_rules_refuse_is_not_returned_whatever_its_score", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::a_proposal_over_a_tainted_fact_is_refused_however_similar", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::a_withdrawn_or_erased_source_supports_no_proposal", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::a_fact_is_returned_only_when_its_value_is_the_current_one", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::a_score_orders_the_check_and_never_the_facts_or_their_grades", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::a_model_that_cannot_read_gives_a_notice_and_abstention_holds", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::the_same_log_gives_the_same_answer", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::bridge::the_bridge_changes_no_stored_byte", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 5.3 and design section 9. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Use the integer test model from E09-T01, not a chosen model.
2. Test a paraphrase with no shared words, a proposal over a tainted fact and a proposal the rules refuse.

## Acceptance criteria

- [x] RULE-52-06. When exact recall finds nothing, similarity may propose derived facts only. Each is returned only after the rules confirm its spans, its standing and its current value, in a list apart from hits, and abstention holds when none survives.

## Verification

```sh
hence query explain ready-paraphrase-bridge development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test bridge
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `812f98f`**, the head of the branch that combined the four prototypes, which main took unchanged by merge commit `51740d2` in pull request 82. CI run [51570126279](https://github.com/Berigny/pneuma/actions/runs/51570126279), pull request 82's run at `812f98f`, passed in every job that ran: on its first attempt every job passed but the macOS one, which was cancelled before any step for want of a runner, and its second attempt reran that job alone and it passed. The nightly timings job was skipped. The record cites ten of the `vectors` job's 18 bridge tests from its test report, each with result `ok`: the bridge not run when exact recall has a hit, a paraphrase with no shared words, a proposal the rules refuse at any score, a proposal over a tainted fact, a withdrawn or erased source, the current value, a score that orders the check and nothing else, a model that cannot read, the same answer from the same log, and no stored byte changed.

Not verified. The cited run is the pull request's: main's own run at `51740d2` passed every job but the macOS one, which was cancelled again with no steps, so it is not cited. The effect on the Epic 47 measures is [E52-T07](E52-T07-prototype-rerun.md)'s. Every reading below still needs the owner's eye, and what was run by hand, below, supports nothing. The tests use the integer test model only, so they say nothing about a real model's hit rate.

**Built (2026-12-24), not yet closed.** The bridge is `spikes/lasting-facts/src/bridge.rs`, its tests `spikes/lasting-facts/tests/bridge.rs`, and the [README](../../../../spikes/lasting-facts/README.md#the-paraphrase-bridge) gives the behaviour, every refusal, what a score does and does not do, the readings taken and what the product would need. Nothing under `crates/` changed, no record format changed, and no dependency was added. No CI run has checked this work, and no CI step runs `--test bridge` yet, so the record is unpinned and the criterion is not ticked.

**What was built.** `bridge_recall` runs the shipped recall and returns its answer unchanged, with what the bridge did beside it. When that answer has a hit the bridge does not run. When it has none, `propose` reads by the list's wordings every statement of the records the query searches (the caller's scope, the query's filters, written by the caller's period), builds a similarity index of those statements in memory, and lists the facts at or above a floor, nearest first, at most 20. `confirm` then puts them to the check in that order until 5 have passed or 20 have been put. A proposal is returned only when no cited record is outside the caller's scope; E52-T02's `check` accepts it as a model's proposal, which confirms its spans and that no source is erased, withdrawn, tainted or unverified; recall would serve each source at its grade and age; and the caller's `Current` says its value holds now. Each returned fact is at most Thin. `Current` is a trait the caller gives, and the module has no default for it.

**What a score does.** It leaves out proposals under the floor, and it orders the proposals put to the check. No check reads it, it changes no grade, it does not order the facts returned, and it adds no hit and clears no abstain reason. The facts are in a list apart from the shipped answer's hits, and that answer still abstains when the bridge returns facts, as design section 7 has it for similar records.

**The test model.** The bridge takes a model through `pneuma-similar`'s `SimilarityModel` trait, and the tests give it `TestModel`, the integer test model of E09-T01, as it is; one test gives it the same model with a limit of three words, and one wraps it to count its calls. No other model is chosen or added. The test model counts words in 64 buckets by SHA-256 and knows nothing of meaning. The paraphrase with no shared words is "where has she settled" against "Larch lives in Weir.": the shipped exact index holds none of the question's four terms and the shipped recall abstains with `unknown-terms`, and the test model scores the pair 100 because the two names were picked to fall in the buckets of "she" and "has", as "lives" and "in" happen to fall with "where" and "settled". So the tests show the mechanism and that every gate holds at any score. They do not show that a real model would find real paraphrases, or how many wrong facts one would propose.

**What was run, on the owner's Mac, by an agent.** Hence 0.7.0 concludes `ready-paraphrase-bridge`. `cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked` passed 76 tests: 18 in `tests/bridge.rs`, the 20 of `tests/derived.rs` and the 38 of `tests/prompt_pairs.rs`. Format, clippy with warnings denied, and the leak, primes and deletes scans passed, and `plan_walk.py --strict --offline --no-hence` reported no problem. By hand, 66 changes were made to `bridge.rs` one at a time, each breaking one behaviour, and the bridge's tests were run against each. A test failed for 64 of them. One changed no behaviour as it was written, and the change it was meant to be, the check reading the fold with taint and withdrawal left out, is among the 64. One was caught by no test: a record written after the caller's period hid the reasons about a record cited after it. A test was added and now fails for it. These are local checks and support nothing.

**What the tests show.** A question with no shared word reaches its fact through the bridge, as a derived fact with its spans, Thin, in a list apart, while the shipped answer is equal to what the shipped recall gives on its own. With one of the question's words in a reply the shipped recall has a hit and the bridge does nothing: the model is asked about no text, no fact is checked, and the vault is asked only what the shipped recall asks. A proposal over a tainted fact at 100 is refused with `tainted` while a clean one at 50 is returned, and alone it leaves the shipped abstention and no fact. A withdrawn source refuses until it is restored, an erased one leaves nothing to propose, and a proposal made before the erasure is refused after it. Proposals made by hand at 100 over a doubt, a denial, a wrong subject, a wrong predicate, a wrong value and a changed hash are each refused while a true one at 1 is returned, and the stand-in is never asked about a refused one. A value the stand-in calls replaced is refused and the other value returned, and with none current the answer abstains as shipped. Three facts under four assignments of scores come back in one order and with the same grades. A record in another scope is never read, and a proposal over it is refused for its scope alone with the vault never asked. A source recall would skip (rolled off, faded, an unmatched paste) supports no proposal, and an Established source still gives a Thin fact. The floor, the limit of 5 and the limit of 20 hold. A model that cannot read the question gives a notice and no fact. The same log gives the same answer after the fold and the index are rebuilt, and every file of the vault's folder and every item of the log is the same before and after.

**Readings that need the owner's eye.**

- The paraphrase the bridge spans is in the question, not in the record. Similarity chooses among facts plain code already reads by the list's wordings, so a record that states a fact in words the list has no wording for is still not reached. Letting similarity read free sentences would make the fact itself inferred, which E52-T02's first reading refuses.
- The answer still abstains when the bridge returns facts. The shipped abstain reason stays, and the facts are beside it with a notice that they are not hits.
- Tainted and withdrawn records are read to build proposals and refused at the check, so the refusal shows as a reason. A refused proposal takes no place among the 5, so tainted text near the question cannot crowd a clean fact out.
- A fact goes with its source in recall: one whose record has rolled off or faded is refused. E52-T04's lasting class would change which sources fade; the bridge counts fade ticks as the shipped recall does.
- Plain code reads which sources recall would serve, with `pneuma-decide`'s `skip_states`. The shipped recall set is not run over a proposal's sources, because its `matches` fact says the query's terms match the record, and writing that for a record similarity chose would put similarity's choice into a rule.
- The floor has no default, as the design leaves it open, and the limits are the design's 5 for similar records and recall's 20.

**Left to other tickets.** [E52-T03](E52-T03-valid-time.md) decides which value is current; [E52-T07](E52-T07-prototype-rerun.md) wires it in as `Current` and measures the bridge's effect on the Epic 47 eval, with the bridge on and off. That was not run here. A real model, its floor and its false proposals are Epics 21 and 28's and E52-T07's. A fact resting on the person's prompt waits on what E52-T02 lists.

**Not run.** No CI run, so no capture. The whole workspace's tests, the release tests, cargo-mutants and the Linux, Windows and no-network jobs were not run. The Epic 47 eval was not run. `hence task complete` was not run. Nothing was pushed.

**Needed outside this ticket's files.** A step in CI's `vectors` job that runs `--test bridge`, and the README's table row and command line, which the batch's combining commit adds.

**What would overturn this.** A fact returned over a record that is erased, withdrawn, tainted or outside the caller's scope, or over bytes that differ from its spans; a fact returned, a grade changed or the returned order changed because of a score; a hit added or an abstain reason cleared by the bridge; the bridge running when the shipped recall has a hit; a stored byte changed; a different answer for the same log, text, model and settings; or a float in the module.
