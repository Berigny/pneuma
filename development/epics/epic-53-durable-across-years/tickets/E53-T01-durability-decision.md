# E53-T01 · Decide which durability spikes to run

## Record

```record
trace = "ticket-walk/0"
subject = "task:durability-decision"
context = "epic-53"
goal = "E38, E39 and second audit section 6. Decide which durability spikes to run."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-53-01"
says = "The owner's decision says which external timestamp services to try, whether sync may come before accounts, and exactly what may leave the machine."
artifacts = [
  { path = "docs/decisions.md", section = "Try sealed folder exchange and defer timestamps", sha256 = "0d4cf421e802560609a4a4ac57f83186a062267f415f7a6dd29a4bdb955bf416" },
  { path = "development/epics/epic-53-durable-across-years/epic-53.contract.yaml", sha256 = "43299d42c5073ba39da75ca62a42a1ab24018caea0c779a60ec310aea5b988b2" }
]
captured = [
  { run = "51685523077", job = "scan" },
  { run = "51685523077", job = "vectors", test = "pneuma-rules::plans::every_plan_and_record_holds_the_same_in_rust", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** E38, E39 and second audit section 6. Read the [contract](../epic-53.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the options and what each sends off the machine to the owner. Show the existing offline export for sharing checkable evidence. For the folder option, identify the need for shared live recall and specify which segment contents may be exchanged.
2. Record the decision and assert `durability-spikes-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-53-01. The owner's decision says which external timestamp services to try, whether sync may come before accounts, and exactly what may leave the machine.

## Verification

```sh
hence query explain ready-durability-decision development/epics/epic-53-durable-across-years/epic-53-durable-across-years.spl
hence task assert '(given durability-spikes-approved)' development/epics/epic-53-durable-across-years/epic-53-durable-across-years.spl --agent reviewer --task durability-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

On 2026-12-25 the owner approved the [recommendations](../../../../docs/decisions.md#try-sealed-folder-exchange-and-defer-timestamps). The decision covers the stated scope only. Reopen if the permitted sources, scope or evidence requirements change. Implementation and measurements have their own tickets.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The scan and plan replay checked the recorded decision. The downstream experiments have their own checks.
