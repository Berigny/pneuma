# E58-T03 · Check what a cited fact says and when it applies

## Record

```record
trace = "ticket-walk/0"
subject = "task:fact-support"
context = "epic-58"
goal = "E52-T02, E52-T03, E52-T07 and E52-T08. Check what a cited fact says and when it applies."
commit = "1261cacb0d354d25944f57916d1583dabcbf5326"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-03"
says = "Synthetic cases distinguish matching bytes from support for the subject, predicate and value, protect present erasure in historical queries, and distinguish replay of a fixed log from changing when information arrived."
artifacts = [
  { path = "spikes/lasting-facts/tests/prompt_pairs.rs", sha256 = "cd16a353d6ffb51efe833569c06973873cb4e658b9d1ac64af9f982ab7021b87" },
  { path = "spikes/lasting-facts/tests/prompt_pairs/fact_support.rs", sha256 = "51e4e29de2530998666b5bdb58b00167a14f2f01505fe73c923cf76d27be8531" },
  { path = "development/epics/epic-58-memory-checks/findings/03-facts.md", sha256 = "1f6167476d4c722f90633eee7ae851e7a25364f3dc1e7787991075fea3010661" }
]
captured = [
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::a_graded_prompt_needs_its_transcript_copy_again_after_replay", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::a_labelled_quote_can_be_read_but_cannot_support_a_claim", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::a_negation_quotation_or_correction_cannot_be_cropped_to_a_fact", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::an_earlier_knowledge_cut_respects_current_withdrawal_and_erasure", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::another_subject_or_predicate_cannot_resolve_a_tie", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::matching_bytes_do_not_establish_a_different_claim", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::replay_keeps_sequence_numbers_while_a_different_history_changes_earlier_answers", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" },
  { run = "51511999141", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::fact_support::the_exact_span_must_be_a_whole_value_in_its_own_slot", report = "179f6ee331b67b79bdbd761174599756993af6ad82cfc4ce4908c1d654c22947" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs fact_support", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs", by = "local" },
  { command = "rustfmt --edition 2021 --check spikes/lasting-facts/tests/prompt_pairs.rs", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** no other ticket. **Origin** The audit review of 2026-12-24, E52-T02, E52-T03, E52-T07 and E52-T08. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Use real capture and erasure where the spike supports them. Include negation, an attributed quotation, a correction and a different subject. Compare a known answer with an unsupported one.
2. Identify each test-only expectation. Give E52-T07 a held-out comparison for ranking, retention and paraphrase, and account for prompt withdrawal and witness replay.

## Acceptance criteria

- [x] RULE-58-03. Synthetic cases distinguish matching bytes from support for the subject, predicate and value, protect present erasure in historical queries, and distinguish replay of a fixed log from changing when information arrived.

## Verification

```sh
hence query explain ready-fact-support development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs fact_support
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from vectors.

## Result

On 2026-12-24, on the working tree from `8d2e896` with Windows and Rust 1.100.1, all eight `fact_support` tests passed, all 38 tests in `prompt_pairs` passed together and formatting passed. The integration lead checked readiness with Hence 0.7.0. The existing `vectors` job runs this test target. The record awaits a confirmed report at the implementation revision.

The [cases and comparison plan](../findings/03-facts.md) use a test grammar and a dated answer key over captured replies. The same verified span appeared in a denial, an attributed quote and a correction. None supported the proposed visit. A historical query lost access to its sole source after withdrawal and after erasure, including after replay. Two capture orders produced different answers before both updates were known. Replaying either log preserved its own answers.

The spike still needs the transcript copy again after rebuilding a graded prompt. The existing prompt withdrawal case still finds a refusal at capture and in the fold. E52-T07 owns the unrun held-out comparison. A wrong relation accepted from the same bytes, a removed source used at any cut or a different dated answer on identical replay inputs would overturn this finding.

At `1261cac`, [CI run 51511999141](https://github.com/Berigny/pneuma/actions/runs/51511999141) passed. The `vectors` report confirms all eight fact support cases. These checks exercise the test grammar and the capture history. They do not authorise serving prompts or derived facts.
