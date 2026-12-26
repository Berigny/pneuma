# E63-T01 · Identify a subject and ask for missing scope

## Record

```record
trace = "ticket-walk/0"
subject = "task:question-scope"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Identify a subject and ask for missing scope."
commit = "ee518f72dc918c475fc725963bf388a679682ee0"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-01"
says = "Compare the original wording with independently phrased questions and explicit clarifications in both frames. Count correct, unresolved and wrong identities, false responses, losses and context. No supplied task identity or answer key may guide selection."
artifacts = [
  { path = "spikes/assistant-eval/tests/subject_scope.rs", sha256 = "10908f985a9065fcdf925b1a3950159c883dedab2e0e9e86af14042abb889ed2" },
  { path = ".github/workflows/ci.yml", sha256 = "0357888cde1456ca3f9aa678d2789fdd3939f43ef709f6d02df6fe653cf0bf20" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/01-question-scope.md", sha256 = "604174ec0d8a88d8a7dea5a500b20b058639a029848b8e96ae5208b4d67a358b" }
]
captured = [
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::subject_scope::original_and_scoped_questions_share_checked_histories_across_both_frames", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::subject_scope::clarification_adds_one_missing_cue_and_preserves_the_original_scope", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" },
  { run = "51921272287", job = "vectors", test = "pneuma-assistant-eval::subject_scope::the_requested_relation_can_withhold_an_answer_but_cannot_break_an_identity_tie", report = "d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test subject_scope", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-63.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Use fresh people, role collisions and time qualifiers. Identify the person before checking that an answer exists. Score any extra information supplied by a clarification separately.

## Acceptance criteria

- [x] RULE-63-01. Compare the original wording with independently phrased questions and explicit clarifications in both frames. Count correct, unresolved and wrong identities, false responses, losses and context. No supplied task identity or answer key may guide selection.

## Verification

```sh
hence query explain ready-question-scope development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test subject_scope
```

## Result

The [question trial](../findings/01-question-scope.md) recovered 14 of 16 answers after one clarification. Two phrasings remained outside its grammar. Counting inspected role notes brings context savings below target.

[CI run 51921272287](https://github.com/Berigny/pneuma/actions/runs/51921272287) passed on main at ee518f7. The named tests cover both frames, one clarification and the identity tie. Independent review found no answer-key input and noted that identically named people remain untested.
