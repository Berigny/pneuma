# E59-T05 · Turn a question into ranges with plain code

## Record

```record
trace = "ticket-walk/0"
subject = "task:question-to-place"
context = "epic-59"
goal = "Fourth audit's proposal, its limit on a wrong place and E52-T06's bridge. Place a question on the axes without a model, and never lose a fact to a wrong place."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-05"
says = "Plain code turns a question into ranges on one or more axes from the closed predicate list's own wordings, the subjects the facts already name and the dates written in the question, with no model and no similarity score. A question it cannot place gets no range and is answered by recall as it is. A place widens what is read and is never the only filter, so a wrong place loses no fact that recall alone returns."
artifacts = [
  { path = "spikes/lasting-facts/src/lib.rs" },
  { path = "spikes/lasting-facts/src/axes.rs" },
  { path = "spikes/lasting-facts/src/derived.rs" },
  { path = "spikes/lasting-facts/src/valid_time.rs" },
  { path = "spikes/lasting-facts/src/place_question.rs" },
  { path = "spikes/assistant-eval/tests/place_question.rs" },
  { path = "spikes/lasting-facts/tests/place_question.rs" },
  { path = "spikes/lasting-facts/README.md" },
  { path = ".github/workflows/ci.yml" }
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
  { path = "spikes/assistant-eval/src/axes.rs" },
  { path = "spikes/assistant-eval/tests/place_question.rs" },
  { path = "spikes/lasting-facts/src/place_question.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/03-axes-probes.md" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/05-question-to-place.md" }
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

- [ ] RULE-59-05. Plain code turns a question into ranges on one or more axes from the closed predicate list's own wordings, the subjects the facts already name and the dates written in the question, with no model and no similarity score. A question it cannot place gets no range and is answered by recall as it is. A place widens what is read and is never the only filter, so a wrong place loses no fact that recall alone returns.
- [ ] RULE-59-05-COUNTS. On the eval's probes the ticket reports how many questions are placed, placed wrongly and not placed, by kind of probe and by wording, with the smallest case of each.

## Verification

```sh
hence query explain ready-question-to-place development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test place_question
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Hence explained readiness after E59-T04 at `7d50446` with that ticket's evidence in the plan. [Finding 05](../findings/05-question-to-place.md) records the local checks. Six focused cases passed. The four expanded scripts gave 540 correct, 24 wrong and 1,974 unplaced questions. The wrong cases each needed an ineligible source. Every ordinary candidate survived, including all 35,252 turn occurrences from the separate local check against the four E59-T03 runs. That comparison requires those files and is outside the regular seed test. No answer-quality, speed or production conclusion follows. Reopen for a lost ordinary candidate, failed scope or source check, a wrong day or any unexplained change in the measured outcomes.
