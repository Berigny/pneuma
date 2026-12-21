# E44-T01 · Reconcile the design and versioned readers

## Record

```record
trace = "ticket-walk/0"
subject = "task:format-inventory"
context = "epic-44"
goal = "Audit §§1.1–1.2, 7.3 and design §§6, 7, 9, 12. Reconcile the design and versioned readers."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-01"
says = "The published inventory agrees with readers and writers, including legacy vectors, unknown versions, similarity bounds and redaction exceptions. No format bytes or frozen identifiers change."
artifacts = [
  { path = "docs/design.md" },
  { path = "docs/contracts/reason.md" },
  { path = "docs/contracts/vault.md" },
  { path = "docs/contracts/similar.md" },
  { path = "docs/contracts/screen.md" },
  { path = "tools/tests/test_profile_inventory.py" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** an independent comparison on the current synthetic baseline.

**Origin** Audit §§1.1–1.2, 7.3 and design §§6, 7, 9, 12. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Compare the design, decisions, contracts, constants and vectors. List reason/0 and /1, keys/0 and /1, anchor/0 through /2, the similarity word bound and bucket order, and the screen classes and exclusions.
2. For each identify reader, writer, compatibility and refusal cases. Resolve documentation drift against the design. Escalate semantic disagreement. Add a CI comparison that fails on a changed identifier or bound.

## Acceptance criteria

- [ ] RULE-44-01. The published inventory agrees with readers and writers, including legacy vectors, unknown versions, similarity bounds and redaction exceptions. No format bytes or frozen identifiers change.

## Verification

```sh
hence query explain ready-format-inventory development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_profile_inventory.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
