# E62-T99 · Finalise and hand off the chat bridge

## Summary

**Role** reviewer. **Target** review the epic contract, claim register, pinned records and changed files; record the closure facts if the evidence supports them. **Depends on** [E62-T01](E62-T01-capture-bridge.md), [E62-T02](E62-T02-playwright-providers.md), [E62-T03](E62-T03-chat-server.md) and [E62-T04](E62-T04-chat-ui.md).

## Tasks

1. Verify that every rule in `epic-62.contract.yaml` is covered by a ticket claim.
2. Check that every artifact in the closing records has a pinned hash and a cited CI job.
3. Confirm no vault was written inside the repository and no real conversation was committed.
4. Confirm tests use synthetic data only.
5. Record `claim-62-01-reviewed`, `contract-rules-hold`, and `review-evidence-recorded`.

## Acceptance criteria

- [ ] RULE-62-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl
cargo run --locked -p pneuma-scan -- leak
```

Use [the ticket procedure](../../../INITIATION.md). Complete the task through Hence on the owner's Mac.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-62"
goal = "Review the online inference chat bridge and record the closure facts when the evidence supports them."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-62-99-review"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [{ path = "development/epics/epic-62-chat-bridge/epic-62.contract.yaml" },
             { path = "development/epics/epic-62-chat-bridge/claim-register.yaml" },
             { path = "development/epics/epic-62-chat-bridge/findings/SYNTHESIS.md" }]
checks = [{ command = "python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl", by = "local" },
          { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []
```
