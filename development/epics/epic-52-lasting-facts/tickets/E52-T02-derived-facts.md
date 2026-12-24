# E52-T02 · Derive facts that cite exact spans

## Record

```record
trace = "ticket-walk/0"
subject = "task:derived-facts"
context = "epic-52"
goal = "Second audit section 4.1 and E14-T05. Derive facts that cite exact spans."
commit = "bb696340c083e584be404fb64c95e9b83fe2350b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-02"
says = "A derived fact names its subject, a predicate from a closed versioned list, a value and the exact byte spans and hashes of the records it rests on, is held as ordinary evidence, starts at most Thin when a model proposes it, and is refused when any span is erased, withdrawn, tainted or does not match."
artifacts = [
  { path = "spikes/lasting-facts/README.md", section = "Derived facts", sha256 = "32a46ff390acd81086dc4a594a22aed29c4749f8d817250d21bafab9ac8e1be4" },
  { path = "spikes/lasting-facts/src/derived.rs", sha256 = "8195fe8e1f56c6c17c46ae3dcb66a4797c5dfbadd6a3649ddb55899cca6520c3" },
  { path = "spikes/lasting-facts/tests/derived.rs", sha256 = "074f88384d563b0e531d9ec39b92fc914cc84c21181652b8efbc5a1f9729df12" },
  { path = "spikes/lasting-facts/tests/harness/mod.rs", sha256 = "6f8aa13263b583283b879c6f6e292cd2a23eb279ff196f189e67ede83ee6809b" },
  { path = ".github/workflows/ci.yml", sha256 = "1339f77f58ce38aa63339d8f9910c34bb8295709f9ba78aeb8d1b047924c0479" }
]
checks = [
  { command = "hence query explain ready-derived-facts development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl", by = "local" },
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked", by = "local" },
  { command = "cargo fmt --manifest-path spikes/lasting-facts/Cargo.toml -- --check", by = "local" },
  { command = "cargo clippy --manifest-path spikes/lasting-facts/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- leak", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- primes", by = "local" },
  { command = "cargo run -q --locked -p pneuma-scan -- deletes", by = "local" },
  { command = "cargo test --locked -p pneuma-scan --test workflows", by = "local" },
  { command = "cargo test --locked -p pneuma-synth --test generated --test timing", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_toolchain.py", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_test_report.py", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_spike_epic40_query.py", by = "local" },
  { command = "python3 -I development/tools/spl_lint.py --root . development/epics/*/*.spl", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/epic-52-lasting-facts/*.spl", by = "local" }
]
captured = [
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_fact_names_its_subject_predicate_value_and_the_exact_bytes_it_rests_on", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_list_is_closed_and_a_predicate_may_have_several_wordings", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_fact_has_one_text_and_fits_an_ordinary_note", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_model_proposal_is_at_most_thin_and_no_fact_stands_above_its_source", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::an_erased_source_supports_nothing_and_stays_so_on_replay", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_withdrawn_source_supports_nothing_until_it_is_restored", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_tainted_source_supports_nothing", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_changed_byte_in_the_proposal_is_refused", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_changed_byte_in_the_stored_record_is_refused", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::a_span_must_lie_on_character_boundaries_and_inside_the_text", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" },
  { run = "51550018060", job = "vectors", test = "pneuma-lasting-facts::derived::deriving_and_checking_change_no_stored_byte", report = "aa33340f7fc4eaee6250771ec62b0b737b7a45046942f11ab8a86b6f0c19ec5e" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T01](E52-T01-facts-proposal.md).

**Origin** Second audit section 4.1 and E14-T05. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the fact shape and its checks under `spikes/lasting-facts/`.
2. Test spans on character boundaries, a changed byte, an erased source and a tainted source.
3. Show that no stored byte changes.

## Acceptance criteria

- [x] RULE-52-02. A derived fact names its subject, a predicate from a closed versioned list, a value and the exact byte spans and hashes of the records it rests on, is held as ordinary evidence, starts at most Thin when a model proposes it, and is refused when any span is erased, withdrawn, tainted or does not match.

## Verification

```sh
hence query explain ready-derived-facts development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test derived
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `bb69634`**, the head of this ticket's branch, which main took unchanged by merge commit `b63314d` in pull request 80. CI run [51550018060](https://github.com/Berigny/pneuma/actions/runs/51550018060), the pull request's run at `bb69634`, passed in every job that ran, the macOS job among them; the nightly timings job was skipped. The record cites eleven of the `vectors` job's 20 derived-fact tests from its test report, each with result `ok`: the fact's shape and its exact bytes, the closed list, the text that fits an ordinary note, a model's proposal at most Thin, an erased, a withdrawn and a tainted source, a changed byte in the proposal and in the stored record, spans on character boundaries, and no stored byte changed.

Not verified. The cited run is the pull request's: no run of main's own is cited. The effect on the Epic 47 measures is [E52-T07](E52-T07-prototype-rerun.md)'s. The readings below still need the owner's eye, and everything listed below as left to E52-T03 to E52-T06 is still left to them.

**Built (2026-12-24), not yet closed.** The fact's shape and its checks are `spikes/lasting-facts/src/derived.rs`, and the [README](../../../../spikes/lasting-facts/README.md#derived-facts) gives the behaviour, every refusal code, the readings taken and what the product would need. Nothing under `crates/` changed, and no record format changed. CI's `vectors` job has a new step that runs `--test derived`; no CI run has checked this work yet, so the record is unpinned and the criterion is not ticked.

**What was built.** A `Fact` names the version of its predicate list, a predicate of that list, a subject and a value, and one citation for each record it rests on: the record's id, a part of its stored text, and three byte spans with their SHA-256, for the whole statement, the subject and the value. `PREDICATES` is `lasting-facts-predicates/0`, six predicates, each with the wordings that state it. `check` reads the fold, the vault's check of the record and the stored text, and returns the fact accepted or every refusal, each naming its citation and span. `derive` is plain code's own reading of one record by the list's wordings. A fact takes the lowest grade among its sources, and at most Thin when a model proposed it. `Fact::text` is a fixed text form that fits the body of a model's note, the ordinary record the fold already caps at Thin.

**What was run, on the owner's Mac, by an agent.** Hence 0.7.0 concludes `ready-derived-facts`. `cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked` passed 58 tests: 20 in `tests/derived.rs` and the 38 of `tests/prompt_pairs.rs`, which now takes its harness from `tests/harness/mod.rs`. Format, clippy with warnings denied, and the leak, primes and deletes scans passed. So did the tests that read `ci.yml`: `pneuma-scan`'s `workflows` (2), `pneuma-synth`'s `generated` (26) and `timing` (24), and `test_toolchain.py` (26), `test_test_report.py` (11) and `test_spike_epic40_query.py` (15). `spl_lint.py` and `plan_walk.py --strict --offline --no-hence` reported no problem. By hand, each of 28 behaviours of `derived.rs` was broken in turn, and a test in `tests/derived.rs` failed for each. These are local checks and support nothing.

**What the tests show.** Spans on and off a character boundary, a changed byte in the proposal and in the stored blob, and an erased, a withdrawn and a tainted source, each refused with its code, and the same after the fold is rebuilt from the log. One clean source does not make up for another. A model's fact on an Established source is Thin, and no fact stands above its source; one on a Collapsed reply or an unmatched paste is Collapsed. The cases of [Epic 58's finding 03](../../epic-58-memory-checks/findings/03-facts.md) hold against the fact's own shape, with no grammar in the test: a denial, a quotation, a doubt, a question, a conditional and a correction are not read as the fact; a wrong subject, predicate or value over matching bytes is refused; and the value must be whole and in its own place. Every file of the vault's folder and every item of the log is the same before and after deriving and checking.

**Readings that need the owner's eye.**

- Plain code confirms the reading, so a sentence with no wording in the list supports no fact, even from a model and even at Thin. This is the strict reading of design section 9. It leaves out most free text, which [E52-T07](E52-T07-prototype-rerun.md) will measure. Admitting a model's own reading as inferred and labelled is a decision, not a fix.
- "Held as ordinary evidence" is read two ways, both kept: the fact has no grade scale of its own and stands as its sources do, and its text fits an existing record kind with no format change.
- A fact cannot rest on the person's prompt through the fold, which grades none. `check` takes standing through a trait so a view that covers prompts can be given later. Most facts a person states are in prompts, so E52-T07 needs that view, and it waits on the same product needs as prompt pairs.

**Left to later tickets.** [E52-T03](E52-T03-valid-time.md): a day stated in the sentence, a later record that corrects an earlier one, two values for one subject and predicate, and what was known at a log position; `check` already answers at whichever position the fold it is given has reached. [E52-T04](E52-T04-lasting-class.md): whether a fact fades; age refuses nothing here. [E52-T05](E52-T05-working-set.md): choosing among accepted facts. [E52-T06](E52-T06-paraphrase-bridge.md): similarity proposing facts; it should pass its proposals as a model's.

**Not run.** No CI run, so no capture. The whole workspace's tests, the release tests, cargo-mutants and the Linux, Windows and no-network jobs were not run. `test_no_network.py` was run and one of its 31 tests fails on this Mac with and without this change, since the Mac has neither `unshare` nor `nsenter`. `hence task complete` was not run.

**What changed beside the ticket's files.** `tests/prompt_pairs.rs` lost its harness to `tests/harness/mod.rs`, and `ci.yml` gained a step. Both files are pinned by closed records of Epic 58, whose status as of their commits is kept and whose status now reads as changed until they are pinned again.

**What would overturn this.** A fact accepted over a record that is erased, withdrawn or tainted, or over bytes that differ from its spans; a stored byte changed by deriving or checking; a different answer for the same log, text and list; or a float in the module.
