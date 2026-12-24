# E58-T04 · Reconcile the later examples and name the pair conflict

## Record

```record
trace = "ticket-walk/0"
subject = "task:audit-and-conflict"
context = "epic-58"
goal = "E55, E56 and E57-T04. Reconcile the later examples and name the pair conflict."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-04"
says = "All 17 later examples have a unique disposition with a reproducible check or a stated limit. A named pair conflict tests simultaneous held and undecided outcomes and checked admission in both rule versions."
artifacts = [
  { path = "tools/tests/test_audit_cases.py" },
  { path = "crates/pneuma-rules/tests/pair_admission.rs" },
  { path = "development/epics/epic-58-memory-checks/findings/04-audit.md" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** no other ticket. **Origin** The audit review of 2026-12-24, E55, E56 and E57-T04. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Keep the third report's 17 examples separate from E44-T06. Check path, distance, level, ordering, fingerprint and grade examples against their own inputs. Record each point of disagreement.
2. Give the pair conflict a minimal named case, controls and guarded use. Exercise the reference and Rust versions with known outcomes. The wider solver experiment stays a separate decision.

## Acceptance criteria

- [ ] RULE-58-04. All 17 later examples have a unique disposition with a reproducible check or a stated limit. A named pair conflict tests simultaneous held and undecided outcomes and checked admission in both rule versions.

## Verification

```sh
hence query explain ready-audit-and-conflict development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py -v
cargo test --locked -p pneuma-rules --test pair_admission
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from vectors and rust.

## Result

Record the revision, observed outcomes, limitations and conditions that would reverse the conclusion.
