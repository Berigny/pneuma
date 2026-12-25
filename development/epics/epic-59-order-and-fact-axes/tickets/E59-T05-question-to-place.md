# E59-T05 · Turn a question into ranges with plain code

## Record

```record
trace = "ticket-walk/0"
subject = "task:question-to-place"
context = "epic-59"
goal = "Fourth audit's proposal, its limit on a wrong place and E52-T06's bridge. Place a question on the axes without a model, and never lose a fact to a wrong place."
commit = "b3e821648e1bfea512a7bb3fb98c8bfd7a999c38"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-05"
says = "Plain code turns a question into ranges on one or more axes from the closed predicate list's own wordings, the subjects the facts already name and the dates written in the question, with no model and no similarity score. A question it cannot place gets no range and is answered by recall as it is. A place widens what is read and is never the only filter, so a wrong place loses no fact that recall alone returns."
artifacts = [
  { path = "spikes/lasting-facts/src/lib.rs", sha256 = "7316f8bc54a328ea791022be1c90cdf2252c81624b9f683ff8c6f2ef9f84f822" },
  { path = "spikes/lasting-facts/src/axes.rs", sha256 = "b9736c84496267d1b3943824dce3523fedcd990e3a606f761acecb1450b59bdb" },
  { path = "spikes/lasting-facts/src/derived.rs", sha256 = "8195fe8e1f56c6c17c46ae3dcb66a4797c5dfbadd6a3649ddb55899cca6520c3" },
  { path = "spikes/lasting-facts/src/valid_time.rs", sha256 = "24a7684a2c01ab3c0066e459e2c8c1f318af2487ac95811ef3aca298a3904bb0" },
  { path = "spikes/lasting-facts/src/place_question.rs", sha256 = "33ff08f6b7691ac03bdd719a0378bc3f17b3855d1e8db398061d7f7f550519f5" },
  { path = "spikes/assistant-eval/tests/place_question.rs", sha256 = "c13913b90bd2accd90a6408d84f5de3a095401c8c76ee97fab0e2acc08b3bf7b" },
  { path = "spikes/lasting-facts/tests/place_question.rs", sha256 = "c1bd91a1ab3ebe6ccbd61fffb90e47e4f77ddc9e0543d3df9405273114ffc3bb" },
  { path = "spikes/lasting-facts/README.md", sha256 = "abf4374a55c5f260f6fa63dd72eb76ca7920d5313d628944f31f4fb9212a6786" },
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" }
]
captured = [
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::place_question::even_a_wrong_range_can_only_append_new_candidates", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::place_question::only_in_scope_verified_evidence_can_supply_a_subject_or_replace_a_value", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::place_question::missing_subject_or_unsupported_text_keeps_ordinary_recall_unchanged", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::place_question::every_closed_predicate_has_a_question_and_matches_its_exact_subject_only", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::place_question::on_a_day_resolves_what_held_then_even_when_it_started_earlier_or_is_undated", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-lasting-facts::place_question::rebuilding_after_taint_withdrawal_or_erasure_removes_even_historical_matches", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::place_question::every_seeded_probe_preserves_ordinary_hits_and_counts_misplaced_ranges", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" }
]
checks = [
  { command = "cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test place_question", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question -- --ignored --nocapture", by = "local" }
]

[[claim]]
id = "rule-59-05-counts"
says = "On the eval's probes the ticket reports how many questions are placed, placed wrongly and not placed, by kind of probe and by wording, with the smallest case of each."
artifacts = [
  { path = "spikes/assistant-eval/src/axes.rs", sha256 = "1c4dce3722787664103633086e303a9a35179e83f8490a1d3022032c71cad06a" },
  { path = "spikes/assistant-eval/tests/place_question.rs", sha256 = "c13913b90bd2accd90a6408d84f5de3a095401c8c76ee97fab0e2acc08b3bf7b" },
  { path = "spikes/lasting-facts/src/place_question.rs", sha256 = "33ff08f6b7691ac03bdd719a0378bc3f17b3855d1e8db398061d7f7f550519f5" },
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/03-axes-probes.md", sha256 = "f37bda4774b6697e0b7f8a864e48a8907891d7cf446763bbe6f851ed0c216413" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/05-question-to-place.md", sha256 = "5f965eb50524b490e02fc0fe2a5ef3648887ad8f43d31744c7f5fd9e5ec1be3c" }
]
captured = [
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::place_question::every_seeded_probe_preserves_ordinary_hits_and_counts_misplaced_ranges", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::place_question::fresh_people_compare_dated_candidates_with_the_same_window_budget", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question", by = "local" },
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question -- --ignored --nocapture", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T04](E59-T04-fact-axes.md).

**Origin** Fourth audit's proposal, its limit on a wrong place and E52-T06's bridge. **Feeds** E59-T06 and E59-T07 use it. It closes no earlier ticket. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Give each predicate of the closed list its wordings as data in the spike, versioned with the list. They are words for predicates, in the spike's own file, and name no prime.
2. Match subjects by exact keyed id only. What else may make two mentions one subject is E59-T08's question.
3. Read a date or a period from the question's own text, in whole days. A question with none gets no range on that axis.
4. Test that for every probe the facts read with the step on include every fact recall alone returns.
5. Where E52-T06's bridge proposes a record, it stays a proposal: the facts' own checks confirm.

## Acceptance criteria

- [x] RULE-59-05. Plain code turns a question into ranges on one or more axes from the closed predicate list's own wordings, the subjects the facts already name and the dates written in the question, with no model and no similarity score. A question it cannot place gets no range and is answered by recall as it is. A place widens what is read and is never the only filter, so a wrong place loses no fact that recall alone returns.
- [x] RULE-59-05-COUNTS. On the eval's probes the ticket reports how many questions are placed, placed wrongly and not placed, by kind of probe and by wording, with the smallest case of each.

## Verification

```sh
hence query explain ready-question-to-place development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test place_question
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Hence explained readiness after E59-T04 at `7d50446` with that ticket's evidence in the plan. [Finding 05](../findings/05-question-to-place.md) records the local checks. Six focused cases passed. The four expanded scripts gave 540 correct, 24 wrong and 1,974 unplaced questions. The wrong cases each needed an ineligible source. Every ordinary candidate survived, including all 35,252 turn occurrences from the separate local check against the four E59-T03 runs. That comparison requires those files and is outside the regular seed test. No answer-quality, speed or production conclusion follows. Reopen for a lost ordinary candidate, failed scope or source check, a wrong day or any unexplained change in the measured outcomes.

[CI run 51693363985](https://github.com/Berigny/pneuma/actions/runs/51693363985) passed on main at b3e8216. The named cases preserved the baseline and exercised both sets of histories. On the second pair the range candidates covered 548 of 564 residence questions, the window 24. Sixteen wrong versions limit any claim about answering.
