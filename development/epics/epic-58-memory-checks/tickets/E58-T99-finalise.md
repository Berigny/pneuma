# E58-T99 · Review the evidence and hand off the cases

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-58"
goal = "Epic 58 contract and claim register. Review the evidence and hand off the cases."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-58-99"
says = "Independent review checks each pin, named case, consumer and exclusion at the candidate revision and records what would reverse the result."
artifacts = [
  { path = "development/epics/epic-58-memory-checks/findings/99-review.md" },
  { path = "development/epics/epic-58-memory-checks/claim-register.yaml" },
  { path = "development/epics/epic-58-memory-checks/epic-58.contract.yaml" }
]
checks = [
  { command = "python3 -I development/tools/plan_walk.py --strict --no-hence development/epics/epic-58-*/*.spl development/epics/epic-44-*/*.spl", by = "local" },
  { command = "python3 -I development/tools/plan_walk.py --strict --offline --emit target/plan-sets development/epics/*/*.spl", by = "local" },
  { command = "cargo test -p pneuma-rules --locked --test plans -- --ignored", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** E58-T01, E58-T02, E58-T03, E58-T04. **Origin** The audit review of 2026-12-24, Epic 58 contract and claim register. See the [contract](../epic-58.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Compare the four engineering Results and reports against their pins. Read the separate E44-T06 disposition and flag any drift before relying on it.
2. Record exclusions and each receiving reviewer. Review the release conditions in the synthesis before asserting the closure facts.

## Acceptance criteria

- [ ] RULE-58-99. Independent review checks each pin, named case, consumer and exclusion at the candidate revision and records what would reverse the result.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-58-memory-checks/epic-58-memory-checks.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-58-memory-checks/*.spl
```

Follow [initiation](../../../INITIATION.md). Record local runs under `checks`. At closure pin the candidate and cite confirmed reports from the applicable named jobs for all four tickets.

## Result

On 2026-12-24, Hence 0.7.0 on Linux concluded `ready-finalise` from the four engineering completions. The [independent review](../findings/99-review.md) compared the five engineering records against `1261cac` and the named reports in [run 51511999141](https://github.com/Berigny/pneuma/actions/runs/51511999141). The merge at `4032746` preserved that tree. The online walk on Windows verified all five records. The offline walk agreed with Hence on all 55 plans, and the Rust comparison agreed on the emitted results.

The handoff covers the scripted cases and their limits. Reopen for drift in a pin, a missing test, a retry that adds a duplicate, a lost repeat or a consumer relying on an unsupported claim. The review itself needs a passing run at a revision that includes it.
