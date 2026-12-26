# E64-T04 · Separate a supported correction from a disagreement

## Record

```record
trace = "ticket-walk/0"
subject = "task:correction-scope"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Separate a supported correction from a disagreement."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-04"
says = "Compare withholding every disagreement against accepting only a verified replacement of a specific current assertion. Preserve earlier cuts and report recovered answers, stale and wrong values, unresolved cases and false responses on new controls."
artifacts = [
  { path = "spikes/assistant-eval/tests/correction_scope.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-64-checked-retrieval/findings/04-correction-scope.md" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-64.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Require the same disambiguated subject, relation, scope and eligible origin. Check both sides of a pair. Distinguish the assertion date from import order. Include a second correction, a wrong target, same-name collisions, a withdrawn or erased side and conflicting sources. Do not infer replacement from recency or similarity alone.

## Acceptance criteria

- [ ] RULE-64-04. Compare withholding every disagreement against accepting only a verified replacement of a specific current assertion. Preserve earlier cuts and report recovered answers, stale and wrong values, unresolved cases and false responses on new controls.

## Verification

```sh
hence query explain ready-correction-scope development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope
```

## Result

See [replacement versus dispute](../findings/04-correction-scope.md). With a shared invalid-chain veto, targeting recovered 11 more of the 36 eligible probes and left 25 unresolved. A live recapture after full erasure still caused a stale answer in both arms.
