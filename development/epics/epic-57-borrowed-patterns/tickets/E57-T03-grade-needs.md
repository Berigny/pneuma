# E57-T03 · Say what a record still needs for its next grade

## Record

```record
trace = "ticket-walk/0"
subject = "task:grade-needs"
context = "epic-57"
goal = "Third audit section 2.3, design section 5 and E52-T08. Explain what a record's counts lack for a named grade."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-57-03"
says = "From a record's counts and the level bands, plain code gives the fewest more items each factor needs for a named grade, in whole numbers, the same in the Python reference and in Rust, with vectors that include a prompt with no transcript copy. It explains and changes no grade, and no tool result or screen carries it until the owner's decision says so."
artifacts = [
  { path = "crates/pneuma-grade/src/needs.rs" },
  { path = "crates/pneuma-grade/src/level.rs" },
  { path = "crates/pneuma-grade/tests/needs.rs" },
  { path = "tools/ref/grades.py" },
  { path = "tools/make_grades_vectors.py" },
  { path = "tools/ref/tests/test_grades.py" },
  { path = "spikes/vectors/grades/needs.json" },
  { path = "docs/contracts/grades.md", section = "11. What a record still needs (a candidate)" }
]
checks = [
  { command = "python3 tools/make_grades_vectors.py --check", by = "local" },
  { command = "python3 tools/check_vectors.py", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" },
  { command = "cargo test --locked -p pneuma-grade", by = "local" },
  { command = "cargo mutants --in-place -p pneuma-grade --re 'needs\\.rs|Level::floor|Item::persons_act'", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E57-T01](E57-T01-patterns-decision.md).

**Origin** Third audit section 2.3, design section 5 and E52-T08. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Work from the grades contract, not the audit: the bands of items for each level, the lowest level setting the grade, and constraint-and-adaptation at 0 while either half is empty.
2. Add the audit's two cases as vectors once checked against the contract: a prompt with no constraint item needs one, its transcript copy, to leave Collapsed; a reply with 3 linked items, 1 constraint item and 2 adaptation items needs 3 more linked items, and 3 more of constraint or adaptation, to be Durable.
3. Where an item can come only from the person's later acts, say so. The explanation never asks a model to supply evidence.
4. `why` gives what holds and what would overturn it. Keep this beside it as a candidate, outside every tool result.

## Acceptance criteria

- [ ] RULE-57-03. From a record's counts and the level bands, plain code gives the fewest more items each factor needs for a named grade, in whole numbers, the same in the Python reference and in Rust, with vectors that include a prompt with no transcript copy. It explains and changes no grade, and no tool result or screen carries it until the owner's decision says so.

## Verification

```sh
hence query explain ready-grade-needs development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
cargo test --locked -p pneuma-grade
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

**Built, not closed (2026-12-23).** It waits for a CI run that passed; no box is ticked and the record is not pinned.

Built: section 11 of the [grades contract](../../../../docs/contracts/grades.md), written first; `needs` and its helpers in `tools/ref/grades.py`; `pneuma_grade::needs`, with `Need` and `Needs`, in `crates/pneuma-grade/src/needs.rs`, and `Level::floor` and `Item::persons_act` in `level.rs`; and a seventh vector file, `spikes/vectors/grades/needs.json`, of 158 cases (N1 to N8) that the generator writes and both implementations give. From four counts and a counted target grade it gives five whole numbers: more intact items, more linked items, one constraint item if that half is empty, one adaptation item if that half is empty, and more items of either half. A target of Disputed is refused as `not-counted`, since no count makes a record disputed. Section 11.2 lists, for each need, the kinds of item that fill it and which of them only the person's later acts give (the next prompt, a copy, a reuse): a label, never a request. Nothing reads it: no tool result, MCP response, viewer or `why` output carries it, and `no_other_rust_file_reads_what_a_record_needs` fails if a Rust file under `crates/` or `spikes/` starts to.

The ticket's two cases, checked against the contract, both hold. A prompt with no transcript copy, at counts 6, 3, 0, 2 (intact, linked, constraint, adaptation), is Collapsed and needs one constraint item to leave it; with that item it is Established, since its two halves then count 3. A first prompt at 6, 2, 0, 1 needs the same one item and is then Thin. A reply at 6, 3, 1, 2 is Established and needs 3 more linked items and 3 more of either half to be Durable. The ticket gives the reply no intact count; 6 is assumed, and at 4 or 5 it would need 2 or 1 more intact items as well.

Run by hand on 2026-12-23 and 24, which supports nothing until CI passes: `python3 tools/make_grades_vectors.py --check` (7 vector files match a fresh run, and the six earlier files are unchanged byte for byte); `python3 tools/check_vectors.py` (16 generators pass `--check`); the reference's 616 tests; `cargo test --locked -p pneuma-grade` (10 tests in `tests/needs.rs`, with the crate's other 22); `cargo fmt`, `cargo clippy` over the workspace, the scans (`leak`, `purity`, `deps`, `primes`, `deletes`), `spl_lint.py` and `plan_walk.py --strict --offline --no-hence`; and cargo-mutants over the new code alone: 36 mutants, 33 caught, 3 unviable, none missed.

Differs from the ticket: the record's artifacts now list the files that were added. Nothing in the contract's sections 1 to 10 changed, and no grade, level or vector of the first six files moved.

Remains: a CI run on the pushed branch, then the pin and the captures; the hand list of `tools/hand_mutants.toml` has no entry for this, as the grade has no rule text of its own; and whether any tool result or screen may carry it is the owner's decision, not made here.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
