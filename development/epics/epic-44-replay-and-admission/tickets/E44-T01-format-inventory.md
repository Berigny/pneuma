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
  { path = "docs/design.md", section = "6. Capture, writing and shown" },
  { path = "docs/design.md", section = "How a decision is recorded and replayed" },
  { path = "docs/design.md", section = "Versioned readers and bounds" },
  { path = "docs/contracts/reason.md", section = "1. Loading" },
  { path = "docs/contracts/vault.md", section = "Cases" },
  { path = "docs/contracts/similar.md", section = "1. The model" },
  { path = "docs/contracts/screen.md", section = "2. Placeholders, hashes and citations" },
  { path = "tools/ref/tests/test_profile_inventory.py" },
  { path = "tools/ref/vault.py" },
  { path = "tools/make_vault_vectors.py" },
  { path = "spikes/vectors/vault/anchor-file.json" },
  { path = "crates/pneuma-vault/tests/vectors.rs" },
  { path = "development/epics/epic-44-replay-and-admission/findings/04-formats.md" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --no-hence --strict --offline development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_profile_inventory.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-vault -p pneuma-similar -p pneuma-screen --test vectors", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test e44_anchor_probe (temporary test described in the findings)", by = "local" },
  { command = "python3 -B tools/make_vault_vectors.py --check", by = "local" },
  { command = "python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_anchor_file.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-vault --test vectors --test anchor_file", by = "local" },
  { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }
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
python3 -B -m unittest discover -s tools/ref/tests -t tools -p test_profile_inventory.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

[Format inventory findings](../findings/04-formats.md) map the checked versions to readers, writers, fixtures and existing CI reports.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
