# E63-T01 · Identify a subject and ask for missing scope

## Record

```record
trace = "ticket-walk/0"
subject = "task:question-scope"
context = "epic-63"
goal = "Owner follow-up to E60 and E59-T10. Identify a subject and ask for missing scope."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-63-01"
says = "Compare the original wording with independently phrased questions and explicit clarifications in both frames. Count correct, unresolved and wrong identities, false responses, losses and context. No supplied task identity or answer key may guide selection."
artifacts = [
  { path = "spikes/assistant-eval/tests/subject_scope.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-63-long-lived-retrieval/findings/01-question-scope.md" }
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

- [ ] RULE-63-01. Compare the original wording with independently phrased questions and explicit clarifications in both frames. Count correct, unresolved and wrong identities, false responses, losses and context. No supplied task identity or answer key may guide selection.

## Verification

```sh
hence query explain ready-question-scope development/epics/epic-63-long-lived-retrieval/epic-63-long-lived-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test subject_scope
```

## Result

The [question trial](../findings/01-question-scope.md) recovered 14 of 16 answers after one clarification. Two phrasings remained outside its grammar. Counting inspected role notes brings context savings below target.
