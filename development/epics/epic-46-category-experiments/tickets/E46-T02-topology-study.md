# E46-T02 · Measure mixed-mode ranking without changing addresses

## Record

```record
trace = "ticket-walk/0"
subject = "task:topology-study"
context = "epic-46"
goal = "Audit §§3.2 and 4.1–4.3, case D-T1 and design §§3, 7, 8. Measure mixed-mode ranking without changing addresses."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-46-02"
says = "The experiment records both benefits and regressions with stable ordering. It preserves exact filters, all old slot meanings, decimal codes and replay. Mode overlap cannot create a link or admit evidence."
artifacts = [
  { path = "development/epics/epic-46-category-experiments/findings/03-topology.md" },
  { path = "tools/tests/test_mode_order.py" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** E45-T99 accepted.

**Origin** Audit §§3.2 and 4.1–4.3, case D-T1 and design §§3, 7, 8. Read the [contract](../epic-46.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Enumerate six modes, the 15 possible pairs and 20 triples. Identify the 3 and 12 unavailable combinations and compare the current layout with a scoped alternative on synthetic examples. Preserve every existing address, dictionary and code.
2. Recompute overlap for all 325 top-level pairs. Compare plain depth with depth followed by shared mode count and fewer unmatched modes, then a stable tie break. Exercise the Text and Actions example. Keep the exact prefix relation separate from ranking.
3. Measure retrieval changes, worst regressions, ties and reorder stability. Repeat after permuting input. Keep a losing proposal out of production. Route any accepted change to the owning versioned placement or recall ticket.

## Acceptance criteria

- [ ] RULE-46-02. The experiment records both benefits and regressions with stable ordering. It preserves exact filters, all old slot meanings, decimal codes and replay. Mode overlap cannot create a link or admit evidence.

## Verification

```sh
hence query explain ready-topology-study development/epics/epic-46-category-experiments/epic-46-category-experiments.spl
python3 -B -m unittest discover -s tools/tests -t tools -p test_mode_order.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
