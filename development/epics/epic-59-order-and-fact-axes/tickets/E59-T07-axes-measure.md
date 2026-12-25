# E59-T07 · Measure the index against plain columns and one tree

## Record

```record
trace = "ticket-walk/0"
subject = "task:axes-measure"
context = "epic-59"
goal = "Fourth audit's lines for failure, E52-T07's rerun and E47-T03's first run. Say with figures whether the index earns its place."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-07"
says = "The eval runs with the index, the question step and the ranged working set each on and off, on Epic 47's seeds and on E59-T03's probes, beside the same facts in plain sorted columns and in one tree. The report gives every measure for each with bounds, including any loss, and each layout's size, build time and time to answer."
artifacts = [
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/README.md" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/07-axes-measure.md" }
]

[[claim]]
id = "rule-59-07-lines"
says = "The report sets the results beside the fourth audit's lines and says plainly which are met: paraphrased recall above 35%, false answers on abstain probes under 5%, and plain columns not doing the same work with less. Every figure the audit projected is marked as measured here or not measured, and the result is put to the owner."
artifacts = [
  { path = "development/epics/epic-59-order-and-fact-axes/findings/07-axes-measure.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T02](E59-T02-order-on-eval.md), [E59-T03](E59-T03-axes-probes.md), [E59-T04](E59-T04-fact-axes.md), [E59-T05](E59-T05-question-to-place.md), [E59-T06](E59-T06-ranges-working-set.md), E52-T07 closed.

**Origin** Fourth audit's lines for failure, E52-T07's rerun and E47-T03's first run. **Feeds** Its report is an option with figures for [E47-T05](../../epic-47-assistant-eval/tickets/E47-T05-eval-findings.md), and the last evidence E59-T99 needs. If plain columns do the same work, the index is withdrawn and that is the result. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Start from [E52-T07](../../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s runs, so that what the index adds is read against the Epic 52 prototypes already on, not against the first run alone.
2. Run each of the three layouts over the same facts. Their answers are equal by E59-T04's tests; report what differs: size, build time, time to answer and lines of code.
3. Run with E59-T02's order on and off, and with prompts as sources off and, labelled as a candidate, on.
4. Mark each of the audit's projected figures as measured or not measured. A similarity model beyond the repository's test model is not measured here.
5. Put the report to the owner with the keep-or-drop line of E59-T01.

## Notes

The comparison of layouts is over an almost empty set unless the facts exist. [E60-T10](../../epic-60-retention-and-abstention/findings/10-stated-facts.md) measured checked facts under `lasting-facts-predicates/1` with a closed question list and no index at all: 817 of 1,046, read by a scan of 843 records at each probe. That is the figure plain columns and each layout have to match, and the one the keep-or-drop line should be read against. Tasks and criteria are unchanged.

## Acceptance criteria

- [ ] RULE-59-07. The eval runs with the index, the question step and the ranged working set each on and off, on Epic 47's seeds and on E59-T03's probes, beside the same facts in plain sorted columns and in one tree. The report gives every measure for each with bounds, including any loss, and each layout's size, build time and time to answer.
- [ ] RULE-59-07-LINES. The report sets the results beside the fourth audit's lines and says plainly which are met: paraphrased recall above 35%, false answers on abstain probes under 5%, and plain columns not doing the same work with less. Every figure the audit projected is marked as measured here or not measured, and the result is put to the owner.

## Verification

```sh
hence query explain ready-axes-measure development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
