# E51-T05 · Decide a lighter process for code outside the trust core

## Record

```record
trace = "ticket-walk/0"
subject = "task:process-tiers"
context = "epic-51"
goal = "Second audit section 3.3 and `AGENTS.md`. Decide a lighter process for code outside the trust core."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-51-05"
says = "The owner's decision says whether code outside the evidence store, vault, rule engine, grades, verifier and scan may close tickets on batched records at a milestone, and which CI path rules enforce the split. The trust core keeps every current check."
artifacts = [
  { path = "docs/decisions.md", section = "Record batches outside the trust core" },
  { path = "AGENTS.md", section = "Tickets" },
  { path = "development/INITIATION.md", section = "Milestone batches" },
  { path = "tools/process_tiers.py" },
  { path = "development/tools/test_process_tiers.py" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "python3 -I tools/process_tiers.py", by = "local" },
  { command = "python3 -I -m unittest discover -s development/tools -p test_process_tiers.py -v", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** Second audit section 3.3 and `AGENTS.md`. Read the [contract](../epic-51.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the proposal and the list of trust-core paths to the owner.
2. If approved, change `AGENTS.md` and `development/INITIATION.md` in one commit, with a CI test that the trust core's paths still need full records.
3. Assert `process-tiers-approved` once the decision is in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-51-05. The owner's decision says whether code outside the evidence store, vault, rule engine, grades, verifier and scan may close tickets on batched records at a milestone, and which CI path rules enforce the split. The trust core keeps every current check.

## Verification

```sh
hence query explain ready-process-tiers development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
hence task assert '(given process-tiers-approved)' development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl --agent reviewer --task process-tiers
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

At `540a312` Hence 0.7.0 concluded `ready-process-tiers`. The owner approved [milestone batching](../../../../docs/decisions.md#record-batches-outside-the-trust-core). The [procedure](../../../INITIATION.md#milestone-batches) groups implementation checks and record closure for listed paths. Separate claims, artifact pins and CI captures remain mandatory. Reopen if a core path can enter a batch, a mixed change passes or any required job is skipped because of the split.
