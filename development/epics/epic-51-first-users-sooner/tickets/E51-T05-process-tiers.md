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
  { path = "docs/decisions.md" }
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

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
