# E94-T01 · Walk and path invariants

## Record

```record
trace = "ticket-walk/0"
subject = "task:walk-invariants"
context = "epic-94"
goal = "Check lawful prefixes, terminal states, route openings, path counts and ordered step identity against independent finite controls without changing R6."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-94-01"
says = "Check lawful prefixes, terminal states, route openings, path counts and ordered step identity against independent finite controls without changing R6."
artifacts = [
  { path = "crates/pneuma-walks/src/check.rs" },
  { path = "crates/pneuma-lattice/src/routes.rs" },
  { path = "crates/pneuma-depth/src/lib.rs" },
  { path = "tools/make_codes_walks_vectors.py" },
  { path = "crates/pneuma-walks/tests/foundation_audit.rs" },
  { path = "development/tools/foundation_audit.py" },
  { path = "development/epics/epic-94-foundation-hardening/epic-94.contract.yaml" },
  { path = "development/epics/epic-94-foundation-hardening/findings/SYNTHESIS.md" },
  { path = "docs/walk-and-foundations-audit.md" },
  { path = "docs/audit.md" },
  { path = "docs/audit_2.md" },
  { path = "docs/recall-audits.md" },
  { path = "development/roadmap.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/01-integration.md" },
  { path = "development/epics/epic-94-foundation-hardening/findings/INDEPENDENT.md" }
]
checks = [{ command = "python -I -B tools/make_codes_walks_vectors.py --check", by = "local" },
          { command = "node tests/js/roundtrip.mjs", by = "local" },
          { command = "node tests/js/profile.mjs", by = "local" },
          { command = "python -I -B development/tools/foundation_audit.py", by = "local" },
          { command = "cargo test --release --locked --offline -p pneuma-walks --test foundation_audit", by = "local" }]
captured = []
```

## Summary

**Role** engineer. Verification and walks. Origin in the [owner request and audit review](../findings/SYNTHESIS.md). Independent start.

## Tasks

Run all four earned-half combinations and precedence checks. Distinguish legal endings from missing halves and failed continuations. Compare every reachable in-category state against Rust, include closed and reopened children and reset on entry. Exercise collisions, stopped codes, citation saturation, T1–T18 and an independent vector reader. Add a named regression for any mismatch before proposing a change.

## Acceptance criteria

- [ ] RULE-94-01. Check lawful prefixes, terminal states, route openings, path counts and ordered step identity against independent finite controls without changing R6.

## Verification

Use the [controls and stop conditions](../findings/SYNTHESIS.md). Add the implementation and named cases to the record as they are produced. Preserve the baseline and each failed control. Cite only independently confirmed jobs at the exact revision.

## Result

The eight finite walk tests and independent vector comparisons ran locally. The checks preserve R6 and distinguish equal products from ordered traces. See the [local measurements and outstanding checks](../findings/01-integration.md). Awaiting independently confirmed CI evidence.
