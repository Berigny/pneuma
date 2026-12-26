# E64-T04 · Separate a supported correction from a disagreement

## Record

```record
trace = "ticket-walk/0"
subject = "task:correction-scope"
context = "epic-64"
goal = "Owner follow-up to E63 and E59-T07. Separate a supported correction from a disagreement."
commit = "4d5f2e6b3371f1f05e5b488d651d453c55fea5d6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-64-04"
says = "Compare withholding every disagreement against accepting only a verified replacement of a specific current assertion. Preserve earlier cuts and report recovered answers, stale and wrong values, unresolved cases and false responses on new controls."
artifacts = [
  { path = "spikes/assistant-eval/tests/correction_scope.rs", sha256 = "f8a323578945a9ad95739503885060698a3189e047072fc4b14c7a7c6d39eb0f" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "development/epics/epic-64-checked-retrieval/findings/04-correction-scope.md", sha256 = "9b60a857e1ffb85b7f30670ee01474ee96c9b397cc7bf33b5460faf1b4fad0ec" }
]
captured = [
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::correction_scope::erased_identity_leaves_a_stale_cross_session_counterexample", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::correction_scope::supported_correction_chain_preserves_earlier_cuts", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::correction_scope::vague_disagreements_keep_the_six_analogous_losses", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::correction_scope::targets_require_a_unique_checked_current_assertion_from_the_same_session", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" },
  { run = "52020635047", job = "vectors", test = "pneuma-assistant-eval::correction_scope::closing_either_side_cannot_restore_the_stale_candidate", report = "c4bd7a065578a2b8ce3e389aed21a3b1658bf4bc7100725a5590f8430520c5c1" }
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

- [x] RULE-64-04. Compare withholding every disagreement against accepting only a verified replacement of a specific current assertion. Preserve earlier cuts and report recovered answers, stale and wrong values, unresolved cases and false responses on new controls.

## Verification

```sh
hence query explain ready-correction-scope development/epics/epic-64-checked-retrieval/epic-64-checked-retrieval.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope
```

## Result

See [replacement versus dispute](../findings/04-correction-scope.md). With a shared invalid-chain veto, targeting recovered 11 more of the 36 eligible probes and left 25 unresolved. A live recapture after full erasure still caused a stale answer in both arms.

[CI run 52020635047](https://github.com/Berigny/pneuma/actions/runs/52020635047) passed on main at 4d5f2e6. The five cases check supported chains, disputes, source closures, identity and the stale recapture after full erasure.
