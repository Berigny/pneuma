# E52-T03 · Resolve facts by valid time and record time

## Record

```record
trace = "ticket-walk/0"
subject = "task:valid-time"
context = "epic-52"
goal = "Second audit section 4.2. Resolve facts by valid time and record time."
commit = "812f98fdf2f49dde94ab5fd581f2e72828a435eb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-03"
says = "A candidate rule set, outside the shipped engine versions, answers what held on a given day as known at a given log position, keeps the older value for the past when a fact changes, removes a retracted value from every later answer, reports two equal values as undecided, and gives the same answer under every order of the same events."
artifacts = [
  { path = "spikes/lasting-facts/README.md", section = "What held on a day", sha256 = "79362789d0526760c69895fd79a86a7a710c58befacb01fa49c7cc9872a84fa5" },
  { path = "spikes/lasting-facts/rules/valid-time.toml", sha256 = "6b47a0f1fc1b2a9f594c061ad7dee9d8c84484bae80cd1fc126febec9bd628bb" },
  { path = "spikes/lasting-facts/src/valid_time.rs", sha256 = "24a7684a2c01ab3c0066e459e2c8c1f318af2487ac95811ef3aca298a3904bb0" },
  { path = "spikes/lasting-facts/tests/valid_time.rs", sha256 = "65f0cfceb1c4b6d4535d92fe31e2fa8b5a5af929fd5cc5a447cc5327343cc338" },
  { path = ".github/workflows/ci.yml", sha256 = "caf6fe52e4ccf9c46c081b1437a82b4d0004c1810a2733baba4f5e569e215f8b" }
]
checks = [
  { command = "hence query explain ready-valid-time development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl", by = "local" },
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked", by = "local" },
  { command = "cargo fmt --manifest-path spikes/lasting-facts/Cargo.toml -- --check", by = "local" },
  { command = "cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- leak", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- primes", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- deletes", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- rules", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/epic-52-lasting-facts/*.spl", by = "local" }
]
captured = [
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::a_log_position_says_what_was_known_and_never_picks_the_value", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::a_move_keeps_the_older_value_for_the_past", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::a_stated_retraction_is_read_before_and_after_it", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::two_values_from_the_same_day_are_undecided", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::every_order_of_the_same_events_gives_the_same_answer", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::the_candidate_rule_set_is_outside_the_shipped_ones", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::a_tainted_claim_supports_nothing", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::a_withdrawn_or_erased_source_is_gone_from_every_answer_at_every_position", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::each_change_to_the_rule_text_changes_some_answer", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::the_same_log_gives_the_same_bytes", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::valid_time::reading_and_resolving_change_no_stored_byte", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 4.2. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the candidate rules with default rules, overturn conditions and outranks only.
2. Test a move, a retraction read before and after it, two equal claims and a tainted claim.
3. Replay all orders of each case and compare.

## Acceptance criteria

- [x] RULE-52-03. A candidate rule set, outside the shipped engine versions, answers what held on a given day as known at a given log position, keeps the older value for the past when a fact changes, removes a retracted value from every later answer, reports two equal values as undecided, and gives the same answer under every order of the same events.

## Verification

```sh
hence query explain ready-valid-time development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test valid_time
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `812f98f`**, the head of the branch that combined the four prototypes, which main took unchanged by merge commit `51740d2` in pull request 82. CI run [51570126279](https://github.com/Berigny/pneuma/actions/runs/51570126279), pull request 82's run at `812f98f`, passed in every job that ran: on its first attempt every job passed but the macOS one, which was cancelled before any step for want of a runner, and its second attempt reran that job alone and it passed. The nightly timings job was skipped. The record cites eleven of the `vectors` job's 29 valid-time tests from its test report, each with result `ok`: what was known at a log position, the older value kept for the past, a retraction read before and after it, two values of one day left undecided, every order of the same events, the rule set outside the shipped ones, a tainted claim, a withdrawn or erased source, each change to the rule text, the same bytes from the same log, and no stored byte changed.

Not verified. The cited run is the pull request's: main's own run at `51740d2` passed every job but the macOS one, which was cancelled again with no steps, so it is not cited. The effect on the Epic 47 measures is [E52-T07](E52-T07-prototype-rerun.md)'s. Every reading below still needs the owner's eye, and what was run by hand, below, supports nothing. The hand list still has no entry for the candidate rule set.

**Built (2026-12-24), not yet closed.** The candidate rule set is `spikes/lasting-facts/rules/valid-time.toml`, and the plain code around it is `spikes/lasting-facts/src/valid_time.rs`. The [README](../../../../spikes/lasting-facts/README.md#what-held-on-a-day) gives the behaviour, each part of the set, the readings taken and what the product would need. Nothing under `crates/`, `docs/` or `tools/` changed, no record format changed, and `derived.rs` is as E52-T02 left it. No CI run has checked this work, and no CI step runs `--test valid_time` yet, so the record is unpinned and the criterion is not ticked.

**What was built.** `pneuma-rules-valid-time-candidate/0` runs on `pneuma-reason/0` as shipped. It has three default rules, three overturn conditions, one conflict and one outranking pair, and no fixed rule. It is not under the repository's `rules/`, `pneuma-decide` does not compile it in, and only the spike loads it. A statement gets its day from a lead in its own words under `lasting-facts-dated/0`, a list of this module's own over E52-T02's predicates: "From day N, " names a day and "Retracted: " takes a statement back. E52-T02's `derive` reads the rest of the statement unchanged, over the same bytes with the lead's bytes as spaces. `Known::read` reads records into claims against the log as it stands. `resolve` gives the set the claims known at the position asked, runs it once and reads back, for each subject and predicate, the value held, the values left undecided or nothing, and for each claim its fate and the ids that decided it. For the other prototypes an answer has `current`, `is_current`, `superseded`, `taken_back` and `open_conflicts`.

**What was run, on the owner's Mac, by an agent.** Hence 0.7.0 concludes `ready-valid-time`. `cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked` passed 87 tests: the 29 of `tests/valid_time.rs`, the 20 of `tests/derived.rs` and the 38 of `tests/prompt_pairs.rs`. Format, clippy on all targets with warnings denied, the leak, primes, deletes and rules scans, and `plan_walk.py --strict --offline --no-hence` reported no problem. These are local checks and support nothing.

By hand, each behaviour of `valid_time.rs` was broken in turn and the 29 tests run. Of the first 89 changes, 13 failed no test. One of the 13 was a check that other code already made, and it was removed. Eleven were given tests, and one remains: the refusal of a run that gives one subject and predicate both a held value and an undecided conflict. No rule set tried makes the engine do that, so no test reaches it. A second round of 32 ran the changes that had failed no test, the changes to how a lead is read, and four new ones: each failed a test but that one. In all 91 changes were tried and 90 failed a test; 59 of them were run only in the first round, before the module's last edits.

**What the tests show.**

- *A move.* After "From day 2, Robin visits Élan." and "From day 7, Robin visits Cove.", days 2 to 6 give Élan and day 7 on gives Cove, whichever was captured first. The older claim is superseded from day 7 and not before.
- *A log position.* An answer as of a position counts only the claims whose records have a seq no higher. The position never picks between two values.
- *A retraction.* Read as of a position before it, the value holds. From its position on the value is gone from every day, and the answer names the retraction. It takes back only the claims that say the same subject, predicate, value and day. A retraction captured before its claim still takes it back, and withdrawing the retraction's record brings the value back.
- *Withdrawal and erasure.* After the person withdraws or erases a record, no answer holds its value, at the newest position or as of any earlier one, and the same after the fold is rebuilt from the log. The answer lists the record as left out with its reason and none of its words, and the record's stored text is not read.
- *Two equal claims.* Two values from the same day are undecided, and so are two values with no day, whichever was captured first. The same value from two records is one value.
- *A tainted claim.* A flagged reply gives no value, replaces none, opens no conflict and takes nothing back.
- *Every order.* Nine cases, each played in every order of its events, 122 logs in all, give the same answers for nine days. In each, the order the records are read in and the order the claims are held in change no byte.
- *The same bytes.* The same chats in a second vault give the same answer text, and so does the fold rebuilt from the log.
- *The rule set.* Removing any part changes an answer or is refused by the checker, and each of 12 changes to the rule text changes an answer: a default rule made fixed, the pair reversed, the conflict's key widened, each target of `not-yet` and of `taken-back` dropped, and four rules or conditions made to read another claim.
- *No stored byte.* Every file of the vault's folder and every item of the log is the same before and after reading and resolving.

**Readings that need the owner's eye.** The README numbers eleven. The four that decide most:

- **What is removed now is removed from the past too.** Standing is read from the newest fold, so an answer as of an earlier position holds nothing of a record withdrawn, erased or tainted since. This is the reading [Epic 58's finding 03](../../epic-58-memory-checks/findings/03-facts.md) expects. It means an answer as of a position is not always what the app would have said then. A caller that gives a fold stopped at the earlier position gets the withdrawn value back; `standing_is_read_from_the_fold_given_so_it_must_be_the_newest` shows it.
- **The order of capture never picks a value.** Two statements with no day and different values are undecided, even when one came long after the other. The owner may prefer that the later one wins. That would make the answer depend on the order of capture, which the claim's last clause rules out for the same events.
- **Grade and age play no part.** A Collapsed record's claim can replace a value or take one back. Each claim carries its grade.
- **The cost is not linear.** The engine compares no two values, so plain code writes one fact for each two dated claims of one subject and predicate that start on different days: 28 for eight claims. The audit's section 4.2 expected a linear cost.

**Left to other tickets.** [E52-T07](E52-T07-prototype-rerun.md) measures the effect on the Epic 47 measures; nothing was measured here. It also wires `superseded` to [E52-T04](E52-T04-lasting-class.md), `open_conflicts` to [E52-T05](E52-T05-working-set.md) and `current` to [E52-T06](E52-T06-paraphrase-bridge.md), which were built beside this ticket and do not call it. A model's dated proposal, a prompt as a source, real dates and a record for each claim are the product's.

**Not run.** No CI run, so no capture. The whole workspace's tests, the release tests, cargo-mutants, and the Linux, Windows and no-network jobs were not run. `tools/hand_mutants.py` was not run and has no entry for the candidate set: its runner selects a test by a workspace package, and the spike is outside the workspace. `hence task complete` was not run.

**What changed beside the ticket's files.** Nothing. Three things are left for whoever merges this: a CI step for `--test valid_time`, the README's file table, and the hand list. [E52-T08](E52-T08-prompt-pairs.md)'s closed record pins the whole README, so its status now reads as changed until it is pinned again.

**What would overturn this.** A value held from a record that is erased, withdrawn or tainted; a different answer for the same events in another order; a value picked between two equal claims; a retracted value in an answer at or after the retraction's position; the newer value given for a day before it starts; a stored byte changed by reading or resolving; a float in the module; or the candidate set loaded by a shipped decision.
