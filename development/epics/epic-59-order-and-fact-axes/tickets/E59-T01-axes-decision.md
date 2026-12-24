# E59-T01 · Decide whether to try a fact index on four axes

## Record

```record
trace = "ticket-walk/0"
subject = "task:axes-decision"
context = "epic-59"
goal = "Fourth audit's proposal and the decision of 2026-12-23 on lasting facts. Decide whether the fact index is tried, and on what terms."
commit = "e0c792f7b54863a4ae176c5f4794edb46b5cd69a"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-59-01"
says = "The owner's decision says whether the fact index, the question step and the ranged working set may be tried as a spike under the limits of Epic 52's prototypes, that a range of one path over records as a retrieval layer of its own and one number standing for a set of facts stay rejected, and that the index is kept only if it beats plain sorted columns on the new probes or does the same work more simply."
artifacts = [
  { path = "docs/decisions.md", section = "Try a fact index on four axes in the two spikes", sha256 = "360eacf99441582f40c4ede4d5cbe8f421ee7fc0b02084da6a09f6374a9756ac" }
]
captured = [
  { run = "51658924351", job = "scan" },
  { run = "51658924351", job = "vectors", test = "pneuma-rules::plans::every_plan_and_record_holds_the_same_in_rust", report = "7ac7ac2a1d58013d5d9dc5ceff1701ad33cb2e82eb41033085be58752a0beff2" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** Fourth audit's proposal and the decision of 2026-12-23 on lasting facts. **Feeds** It opens E59-T04 to E59-T06. A no withdraws them and E59-T07. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the proposal to the owner with what it would touch: a new module in the lasting-facts spike and switches in the eval spike, and no shipped crate, rule version, tool result or stored byte.
2. Restate the limits of the [decision on lasting facts](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead), item 1: no stored byte changes; similarity never admits a fact; a tainted, withdrawn or erased record supports nothing; integers only; every result can be replayed from the log.
3. Put the two rejections and the keep-or-drop line beside it, so the decision records them.
4. Record the decision and assert `fact-axes-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-59-01. The owner's decision says whether the fact index, the question step and the ranged working set may be tried as a spike under the limits of Epic 52's prototypes, that a range of one path over records as a retrieval layer of its own and one number standing for a set of facts stay rejected, and that the index is kept only if it beats plain sorted columns on the new probes or does the same work more simply.

## Verification

```sh
hence query explain ready-axes-decision development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
hence task assert '(given fact-axes-approved)' development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl --agent reviewer --task axes-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

On 2026-12-25, Hence 0.7.0 on Linux concluded `ready-axes-decision` at `e0b3347`. The owner approved the [limited trial](../../../../docs/decisions.md#try-a-fact-index-on-four-axes-in-the-two-spikes) in the two spikes. The [comparison](E59-T07-axes-measure.md) still has to measure whether the index earns its place. No performance or product claim follows from the decision. Reopen if the terms, the comparison or the scope changes.

[CI run 51658924351](https://github.com/Berigny/pneuma/actions/runs/51658924351) passed on `main` at `e0c792f`. The `scan` and `vectors` jobs passed, including Rust replay of the plans and records. The pinned decision records the owner’s approval. The run makes no claim about the performance of the proposed index.
