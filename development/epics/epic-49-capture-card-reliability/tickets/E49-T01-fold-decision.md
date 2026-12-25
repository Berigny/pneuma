# E49-T01 · Decide what the 95% measures when repeats fold

## Record

```record
trace = "ticket-walk/0"
subject = "task:fold-decision"
context = "epic-49"
goal = "E19-T04's eval and design section 10, capture cards. Decide what the 95% measures when repeats fold."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-49-01"
says = "The owner's decision in `docs/decisions.md` says how same-text and different-text repeats within a turn are handled and which comparison and count the 95% target uses."
artifacts = [
  { path = "docs/decisions.md", section = "Count completed replies for capture reliability", sha256 = "343d08a4192f072b5e5a875a983c68d2c26661393a5511729b5852caff7b4ad3" }
]
captured = [
  { run = "51685523077", job = "scan" },
  { run = "51685523077", job = "vectors", test = "pneuma-rules::plans::every_plan_and_record_holds_the_same_in_rust", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** E19-T04's eval and design section 10, capture cards. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put E19-T04's eight misses and the folded counts to the owner. Show the original pre-call comparison and the proposed completed-reply measure in E49-T04 when asking which rate carries the 95% target.
2. Record the decision, and assert `capture-fold-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-49-01. The owner's decision in `docs/decisions.md` says how same-text and different-text repeats within a turn are handled and which comparison and count the 95% target uses.

## Verification

```sh
hence query explain ready-fold-decision development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
hence task assert '(given capture-fold-approved)' development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl --agent reviewer --task fold-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

On 2026-12-25 the owner approved the [recommendations](../../../../docs/decisions.md#count-completed-replies-for-capture-reliability). The decision covers the stated scope only. Reopen if the permitted sources, scope or evidence requirements change. Implementation and measurements have their own tickets.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The scan and plan replay checked the recorded decision. The downstream experiments have their own checks.
