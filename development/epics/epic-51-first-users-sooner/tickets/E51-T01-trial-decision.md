# E51-T01 · Decide whether a thin build goes to a few people early

## Record

```record
trace = "ticket-walk/0"
subject = "task:trial-decision"
context = "epic-51"
goal = "Roadmap recommendation and second audit section 3.3. Decide whether a thin build goes to a few people early."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-51-01"
says = "The owner's decision says whether a thin build goes to a few people before E45, who they are, what it includes and excludes, that their data stays on their machines, and that only their answers to agreed questions come back."
artifacts = [
  { path = "docs/decisions.md", section = "Prepare a limited local trial", sha256 = "57798de8ce1a5f5479c6644d3f26e9bdeb3b61e6cefb366565348740ea7e4849" }
]
captured = [
  { run = "51685523077", job = "scan" },
  { run = "51685523077", job = "vectors", test = "pneuma-rules::plans::every_plan_and_record_holds_the_same_in_rust", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** Roadmap recommendation and second audit section 3.3. Read the [contract](../epic-51.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the proposal, the risks and the roadmap's reasons for waiting to the owner.
2. Record the decision and assert `early-trial-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-51-01. The owner's decision says whether a thin build goes to a few people before E45, who they are, what it includes and excludes, that their data stays on their machines, and that only their answers to agreed questions come back.

## Verification

```sh
hence query explain ready-trial-decision development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
hence task assert '(given early-trial-approved)' development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl --agent reviewer --task trial-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

On 2026-12-25 the owner approved the [recommendations](../../../../docs/decisions.md#prepare-a-limited-local-trial). The decision covers the stated scope only. Reopen if the permitted sources, scope or evidence requirements change. Implementation and measurements have their own tickets.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The scan and plan replay checked the recorded decision. The downstream experiments have their own checks.
