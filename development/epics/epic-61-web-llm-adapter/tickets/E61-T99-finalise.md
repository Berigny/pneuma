# E61-T99 · Finalise and hand off the web-inference adapter spike

## Summary

**Role** reviewer. **Target** review the epic contract, claim register, pinned records and changed files; record the closure facts if the evidence supports them. **Depends on** [E61-T01](E61-T01-adapter-spike.md) and [E61-T02](E61-T02-browser-provider.md).

## Tasks

1. Verify that every rule in `epic-61.contract.yaml` is covered by a ticket claim.
2. Check that every artifact in the closing records has a pinned hash and a cited CI job.
3. Confirm the spike makes no network call in its default tests and writes nothing to the Pneuma ledger.
4. Confirm no token, secret or real conversation is stored.
5. Record `claim-61-01-reviewed`, `contract-rules-hold`, and `review-evidence-recorded`.

## Acceptance criteria

- [ ] RULE-61-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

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
context = "epic-61"
goal = "Review the web-inference adapter spike and record the closure facts when the evidence supports them."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-61-99-review"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [{ path = "development/epics/epic-61-web-llm-adapter/epic-61.contract.yaml" },
             { path = "development/epics/epic-61-web-llm-adapter/claim-register.yaml" },
             { path = "development/epics/epic-61-web-llm-adapter/findings/SYNTHESIS.md" }]
checks = [{ command = "python3 -I development/tools/plan_walk.py --strict development/epics/*/*.spl", by = "local" },
          { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []
```
