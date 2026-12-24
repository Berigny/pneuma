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
  { path = "crates/pneuma-rules/tests/fixtures/pair-admission.toml" },
  { path = "spikes/vectors/shared-depth.json" },
  { path = "development/epics/epic-58-memory-checks/findings/04-audit.md" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "python3 -B -m unittest discover -s tools/tests -t tools -p test_audit_cases.py -v", by = "local" },
  { command = "cargo test --locked -p pneuma-rules --test pair_admission", by = "local" }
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

On 2026-12-24, on Windows over `8d2e896`, Hence 0.7.0 concluded `ready-audit-and-conflict`. The eight later-table checks and Rust's `one_pair_key_holds_a_winner_and_an_undecided_sibling` passed locally with Python 3.13 and Rust 1.100.1. The [finding](../findings/04-audit.md) names what was measurable for each case. The missing word sets and refinement maps prevent full reproduction of two examples. The weighted counts use the displayed denominators as group sizes.

Each version admitted exactly the requested winner. A tied sibling gaining use, the record disappearing, a changed numeric result or a duplicate or missing id would reverse this finding. This check exercises a synthetic rule set. E57-T04 retains the separate decision on the hand-run solver. Named CI reports are still required.
