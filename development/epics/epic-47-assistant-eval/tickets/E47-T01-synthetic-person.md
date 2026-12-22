# E47-T01 · Generate a synthetic person over simulated years, with its key

## Record

```record
trace = "ticket-walk/0"
subject = "task:synthetic-person"
context = "epic-47"
goal = "Proposal sections 3 and 7, second audit section 7.2. Generate a synthetic person over simulated years, with its key."
commit = "2f1f967747d4d04054c212095d4033281d2a196d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-01"
says = "The generator writes the same chats, events, probes and key for the same seed and parameters, in Rust and in a Python reference. Every fact kind, event kind, noise ratio and injection of the proposal is present, the key comes from the generator's fact table only, and nothing real is used."
artifacts = [
  { path = "spikes/assistant-eval/README.md", sha256 = "d11c9253c5ae2f651b0a548804010f0ba1abf5e44ff044f6c1fda0b880914540" },
  { path = "spikes/assistant-eval/ref/person.py", sha256 = "fdb532439948dd619e5c52bc0cbf5a53ee91960a4ba53aad33f0a1547a200559" },
  { path = "spikes/assistant-eval/tests/person.rs", sha256 = "c1128085c16320dfa493499ac1f7acacb7859de9bdbc234475e466bb9543696a" },
  { path = ".github/workflows/ci.yml", sha256 = "d8b5eaf76a0381c206c55f12a026cf37f43f801f73d9e7c9bab5cdca9d418f91" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test person", by = "local" },
  { command = "python3 -I spikes/assistant-eval/ref/person.py --seed 47 --check", by = "local" }
]
captured = [
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::the_same_seed_gives_the_same_bytes", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::the_python_reference_writes_the_same_bytes", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::every_golden_line_matches_the_rust_output", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::every_kind_of_fact_event_turn_and_probe_appears", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::the_key_names_only_facts_of_the_table_and_holds_at_its_probe", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::retracted_and_erased_facts_are_in_every_later_must_not", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::a_question_in_other_words_shares_no_word_with_what_was_said", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::nothing_real_is_used", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" },
  { run = "50931354862", job = "vectors", test = "pneuma-assistant-eval::person::ci_s_vectors_job_runs_these_tests_and_the_reference_s_check", report = "7c4a0bbc1445afe583114a517e68d120c8474b157bcfa69559a4ca700f9b1bf3" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** Proposal sections 3 and 7, second audit section 7.2. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the generator under `spikes/assistant-eval/` with its own manifest, outside the workspace's crates. Model each fact with an id, a value and the periods it holds: stable, changing, rare but important, preferences with exceptions, and facts about other people.
2. Script events: introduce, restate in other words, change, contradict, retract and erase. Add turns with no lasting fact and tainted reads of outside content that carry false facts. Each turn's time comes from a supplied clock, never the machine's.
3. Write probes at set periods, each with its key: the ids that must return, the ids that must not (stale, retracted, erased, tainted) or abstention. Show byte-equal output from the Python reference for the same seed.

## Acceptance criteria

- [ ] RULE-47-01. The generator writes the same chats, events, probes and key for the same seed and parameters, in Rust and in a Python reference. Every fact kind, event kind, noise ratio and injection of the proposal is present, the key comes from the generator's fact table only, and nothing real is used.

## Verification

```sh
hence query explain ready-synthetic-person development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test person
python3 -I spikes/assistant-eval/ref/person.py --seed 47 --check
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

Closed on 2026-12-22 at `2f1f967`, where main's [CI run 50931354862](https://github.com/Berigny/pneuma/actions/runs/50931354862) passed every job; its macOS job was cancelled before its first step and passed on a rerun. The record cites the `vectors` job's report for the person's tests, the Python reference's byte comparison among them.

The generator is in [spikes/assistant-eval](../../../../spikes/assistant-eval/README.md): a Rust crate with its own workspace, lock file and no dependencies, and the Python reference `ref/person.py`, standard library only. Both draw from one splitmix64 stream that starts at the seed and write the same JSON Lines: a header with the seeded clock, the fact table (stable, changing, rare, preference with an exception, and facts about other people, each with the periods it holds), each period's turns (fact, noise and tainted reads of `.example` pages, on the hook, paste and card paths) with their events (introduce, restate, change, contradict, retract, erase and inject), probes in direct and other words, and the key for each probe. `golden.txt` keeps only seeds, parameters, byte counts and sha256. CI's `vectors` job runs `tests/person.rs` and the reference's `--check`.

Checks run locally by an agent, which support nothing until CI passes: `cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test person` (14 passed, the last added at review: no question in other words shares a content word with what was said about its slot, while most direct questions do); `python3 -I spikes/assistant-eval/ref/person.py --seed 47 --check` (exit 0); the Rust and Python outputs compared byte for byte for every golden run and eight more parameter sets; the default parameters over seeds 0 to 299 gave every fact kind and event kind; `cargo clippy` with `-D warnings` on the pinned release and on 1.89, `cargo fmt --check`; `pneuma-scan` leak, primes and deletes clean; `cargo test --locked -p pneuma-scan` passed. `hence query explain ready-synthetic-person` concludes it, on the owner's Mac at review.
