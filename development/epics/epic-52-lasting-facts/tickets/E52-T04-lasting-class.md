# E52-T04 · Keep lasting facts from fading

## Record

```record
trace = "ticket-walk/0"
subject = "task:lasting-class"
context = "epic-52"
goal = "Second audit section 5.1 and design section 5. Keep lasting facts from fading."
commit = "812f98fdf2f49dde94ab5fd581f2e72828a435eb"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-04"
says = "A candidate policy marks facts as lasting by a closed list of predicates or by the person's act. A lasting fact at Established or above takes no fade ticks until it is superseded, withdrawn or erased, and the policy uses integers only."
artifacts = [
  { path = "spikes/lasting-facts/README.md", section = "Facts that last", sha256 = "0f8dcc486dc616730bdfb1c8e0dc7a05fce3b5c7e207aedf7163987f30433591" },
  { path = "spikes/lasting-facts/src/lasting.rs", sha256 = "0dbd35dc75c1b1b64f8b5cdefb67e82110aec3fb64e30e0611b869f5748d5bc4" },
  { path = "spikes/lasting-facts/tests/lasting.rs", sha256 = "093dd60eb9ad855d5e3f9f5101353321aaef50e4a765d020264973ba349c2cfe" },
  { path = ".github/workflows/ci.yml", sha256 = "caf6fe52e4ccf9c46c081b1437a82b4d0004c1810a2733baba4f5e569e215f8b" }
]
checks = [
  { command = "hence query explain ready-lasting-class development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl", by = "local" },
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test lasting", by = "local" },
  { command = "cargo fmt --manifest-path spikes/lasting-facts/Cargo.toml -- --check", by = "local" },
  { command = "cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- leak", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- primes", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- deletes", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/epic-52-lasting-facts/*.spl", by = "local" }
]
captured = [
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::the_list_is_closed_and_versioned", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::the_persons_copy_or_attach_marks_a_fact_as_lasting", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::a_lasting_fact_stated_once_takes_no_fade_tick_at_3_12_and_60_months", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::a_fact_below_established_ages_as_the_shipped_decay_ages_it", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::only_a_marked_fact_is_spared", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::a_superseded_lasting_fact_takes_fade_ticks_from_then_on", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::a_withdrawn_erased_or_tainted_lasting_fact_is_out", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::the_policy_counts_whole_numbers_only", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::the_same_log_gives_the_same_bytes", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" },
  { run = "51570126279", job = "vectors", test = "pneuma-lasting-facts::lasting::ageing_a_fact_changes_no_stored_byte", report = "69768f94ee7ac2ffa550a225365faa61f64101e532f962f7495f79b8f7174b13" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T02](E52-T02-derived-facts.md).

**Origin** Second audit section 5.1 and design section 5. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the policy beside the current decay as a candidate.
2. Test a fact stated once and probed at 3, 12 and 60 months, and a superseded lasting fact.

## Acceptance criteria

- [x] RULE-52-04. A candidate policy marks facts as lasting by a closed list of predicates or by the person's act. A lasting fact at Established or above takes no fade ticks until it is superseded, withdrawn or erased, and the policy uses integers only.

## Verification

```sh
hence query explain ready-lasting-class development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test lasting
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `812f98f`**, the head of the branch that combined the four prototypes, which main took unchanged by merge commit `51740d2` in pull request 82. CI run [51570126279](https://github.com/Berigny/pneuma/actions/runs/51570126279), pull request 82's run at `812f98f`, passed in every job that ran: on its first attempt every job passed but the macOS one, which was cancelled before any step for want of a runner, and its second attempt reran that job alone and it passed. The nightly timings job was skipped. The record cites ten of the `vectors` job's 15 lasting-fact tests from its test report, each with result `ok`: the closed, versioned list, the person's copy or attach as a mark, a fact stated once at 3, 12 and 60 months, a fact below Established, an unmarked fact, a superseded fact, a withdrawn, erased or tainted fact, whole numbers only, the same bytes from the same log, and no stored byte changed.

Not verified. The cited run is the pull request's: main's own run at `51740d2` passed every job but the macOS one, which was cancelled again with no steps, so it is not cited. The effect on the Epic 47 measures is [E52-T07](E52-T07-prototype-rerun.md)'s. Every reading below still needs the owner's eye, and what was run by hand, below, supports nothing.

**Built (2026-12-24), not yet closed.** The policy is `spikes/lasting-facts/src/lasting.rs`, its tests are `spikes/lasting-facts/tests/lasting.rs`, and the [README](../../../../spikes/lasting-facts/README.md#facts-that-last) gives the behaviour, every refusal code, the readings taken and what the product would need. Nothing under `crates/` changed, no record format changed, and no file outside this ticket's three and the ticket itself. No CI run has checked this work, and no CI step runs `--test lasting` yet, so the record is unpinned and the criterion is not ticked.

**What was built.** `fade` takes a fact that passed E52-T02's `check`, a period, and the fold at one log position. For each record the fact rests on it reads the fold's own grade history, counts fade ticks with `pneuma-grade`'s `ticks` under the windows it is given, and asks `pneuma-decide`'s `skip_states` twice: with the shipped ticks, and with the policy's. The policy differs in one place. A fact marked as lasting, standing at Established or above, with nothing ending it, takes no tick. A fact is marked by `LASTING`, a closed list `lasting-facts-lasting/0` written against `lasting-facts-predicates/0` (`allergic-to`, `born-in`, `lives-in`, `works-at`), or by the person's copy or attach of a record it rests on, which the log already holds and the fold already counts. No new event is stored. Whether a fact is superseded comes through the `Superseding` trait, for [E52-T03](E52-T03-valid-time.md)'s answer; a superseded fact keeps the ticks it was spared and takes each that falls in a later period. A withdrawn, erased or tainted record is read from the fold again at the position asked and puts the fact out at once. Every count is a whole number of periods or ticks, and `Fade::text` gives one text for one result.

**What was run, on the owner's Mac, by an agent.** Hence 0.7.0 concludes `ready-lasting-class`. `cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked` passed 73 tests: 15 in `tests/lasting.rs`, the 20 of `tests/derived.rs` and the 38 of `tests/prompt_pairs.rs`. Format, clippy with warnings denied, and the leak, primes and deletes scans passed. `plan_walk.py --strict --offline --no-hence` reported no problem for Epic 52's plan. By hand, 78 changes were made to `lasting.rs` one at a time, each breaking one behaviour. On the first pass five went unseen. Two were on a check of the age that the shipped tick count already makes, and that check was removed. Three showed a gap: a fact with one record in and one out, and windows other than the shipped ones in two places. Tests were added, and a test in `tests/lasting.rs` now fails for each of the 78. These are local checks and support nothing.

**What the tests show.** A fact stated once in a chat's middle turn, read by plain code and marked, is Established: at 23, 92 and 456 periods (three, twelve and sixty months, the eval's own probe ages) the shipped decay has it faded with 3, 13 and 65 ticks, and the policy has it in with none. The fold's own view of the record, with the log itself moved to each probe, gives the same shipped ticks. The same fact with no mark fades under both. Proposed by a model it is Thin; said in a session's first or last turn it is Thin; never displayed, or pasted and unmatched, it is Collapsed: each stands under the policy exactly as under the shipped decay, rolled off from one period old or never in. The person's copy or attach marks a fact whose predicate is not in the list, opening a record does not, and the mark names the logged act's seq. A lasting fact superseded at 30 periods old is in until its third later tick, at 49, and the value that took its place lasts in its turn. A withdrawn, an erased and a tainted record each put the fact out, a restore puts it back, and an erasure holds when the fold is rebuilt from the log. A list with no version, another version, a repeated name or an unknown name is refused, as are a fact made under another list and a predicate the list does not hold. The same log gives the same bytes again, from a fold rebuilt from the log, and from one folded straight from it. Every file of the vault's folder and every item of the log is the same before and after.

**The claim's floor.** The claim spares a lasting fact "at Established or above". E52-T02 caps a model's fact at Thin, and a fact said once in a first or last turn rests on a Thin record. The policy does what the claim says: it lifts no grade, and a roll-off is not a fade tick, so such a fact is gone a period after its write under both. What the policy keeps is what plain code reads in an Established record. Its target in the first run is the 141 misses on faded records. It does nothing for the 52 on rolled-off records, which the [proposal](../findings/01-proposal.md) also sent to this ticket, or for a fact held only in a prompt or a paste. Sparing a lasting Thin fact from the roll-off, letting the person's act lift a model's fact, or counting a first turn's links otherwise would reach them. Each is a decision for the owner, and none is made here.

**Readings that need the owner's eye.**

- Which predicates last: four of the six, leaving out `leaves` and `visits`. The list is the owner's to set.
- The person's act names a record, not a fact, since nothing in the log names a fact. A copy or attach of one record marks every fact that rests on it.
- A fact lasting at the position read has no fade tick, whenever its mark came, so the person's act on a faded record brings its facts back.
- A superseded fact fades from then on, over 15 to 21 periods. The other reading counts every shipped tick at once, so an old value leaves the moment it is superseded.
- A restore puts a fact back as if it had never been withdrawn, since the fold keeps only the withdrawal in force.
- Taint ends a lasting fact too. The claim names three ends, and the epic's limit adds this one.
- The policy ages a fact, not a record. The record still fades from recall as shipped, so a lasting fact reaches the person only where facts are served.

**Left to other tickets.** [E52-T03](E52-T03-valid-time.md) decides whether a fact is superseded; the tests state it with a stand-in, and [E52-T07](E52-T07-prototype-rerun.md) wires the real answer into `Superseding`. [E52-T05](E52-T05-working-set.md) and [E52-T06](E52-T06-paraphrase-bridge.md) serve facts. E52-T07 measures the effect on the Epic 47 measures; nothing here does.

**Not run.** No CI run, so no capture. `ci.yml` is unchanged: the step that runs `--test lasting` in a named job, and the README's table row and command for it, are added when the four prototypes of this batch are combined. The whole workspace's tests, the release tests, cargo-mutants and the Linux, Windows and no-network jobs were not run. The Epic 47 eval was not run. A record demoted by a standing supersession, a Durable record and a Disputed one are tested with a grade history stated by hand, not through the capturer. `hence task complete` was not run.

**What would overturn this.** A marked fact at Established or above that takes a fade tick before anything ends it; a fact below Established, or one with no mark, that the policy keeps longer than the shipped decay does; a fact on a withdrawn, erased or tainted record reported as in; a stored byte changed by the policy; a different answer for the same log, lists, windows and period; or a float in the module.
