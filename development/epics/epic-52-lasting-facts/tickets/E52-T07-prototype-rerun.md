# E52-T07 · Rerun the Epic 47 eval with each prototype

## Record

```record
trace = "ticket-walk/0"
subject = "task:prototype-rerun"
context = "epic-52"
goal = "Epic 47's harness. Rerun the Epic 47 eval with each prototype."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-07"
says = "The Epic 47 eval runs with each prototype on and off, and each one's effect on every measure is reported, including any loss."
artifacts = [
  { path = "development/epics/epic-52-lasting-facts/findings/02-rerun.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T03](E52-T03-valid-time.md), [E52-T04](E52-T04-lasting-class.md), [E52-T05](E52-T05-working-set.md), [E52-T06](E52-T06-paraphrase-bridge.md), [E52-T08](E52-T08-prompt-pairs.md).

**Origin** Epic 47's harness. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Run each prototype alone and all together on Epic 47's seeds. Run E52-T08's twice, with prompts ungraded and graded ([decision](../../../../docs/decisions.md#prompts-are-graded-as-replies-are)); state which sessions give a transcript copy.
2. Report gains and losses per measure, and put the result to the owner. With E52-T08's result, ask whether the shipped recall should serve prompts ([decision](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead), item 3).

## Acceptance criteria

- [ ] RULE-52-07. The Epic 47 eval runs with each prototype on and off, and each one's effect on every measure is reported, including any loss.

## Verification

```sh
hence query explain ready-prototype-rerun development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
