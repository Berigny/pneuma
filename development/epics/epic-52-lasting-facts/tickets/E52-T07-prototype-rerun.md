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

[[claim]]
id = "rule-52-07-misses"
says = "For each prototype the rerun reports how many facts it derives from the eval's turns and how each cause of a miss in the first run moves: the reply lacks the term, neither turn holds it, a Collapsed paste, faded, rolled off, and cut by the limit. It sets the totals beside two lines taken from the fourth audit, total recall against the recent window's and paraphrased recall above 35% with false answers on abstain probes under 5%, and says plainly where a line is not met."
artifacts = [
  { path = "development/epics/epic-52-lasting-facts/findings/02-rerun.md" },
  { path = "spikes/assistant-eval/src/harness.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T03](E52-T03-valid-time.md), [E52-T04](E52-T04-lasting-class.md), [E52-T05](E52-T05-working-set.md), [E52-T06](E52-T06-paraphrase-bridge.md), [E52-T08](E52-T08-prompt-pairs.md).

**Origin** Epic 47's harness. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Run each prototype alone and all together on Epic 47's seeds. Run E52-T08's twice, with prompts ungraded and graded ([decision](../../../../docs/decisions.md#prompts-are-graded-as-replies-are)); state which sessions give a transcript copy.
2. Count, for each prototype, the facts it derives from the eval's turns at all. The harness does not yet use the lasting-facts spike, so wire each prototype in behind its own switch; with every switch off the first run's figures are byte-equal.
3. Report how each of the first run's six causes of a miss moves under each prototype, summed over the same four runs: 190 where the reply lacks the term, 27 where neither turn holds it, 192 Collapsed pastes, 141 faded, 52 rolled off and 93 cut by the limit.
4. Set the totals beside the fourth audit's lines ([synthesis](../../epic-59-order-and-fact-axes/findings/SYNTHESIS.md)): total recall against the recent window's 59%, and paraphrased recall above 35% with false answers on abstain probes under 5%. These runs are one and three years; the five-year lines are [E47-T04](../../epic-47-assistant-eval/tickets/E47-T04-full-run.md)'s. A line not met is reported as not met.
5. Report gains and losses per measure, and put the result to the owner. With E52-T08's result, ask whether the shipped recall should serve prompts ([decision](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead), item 3).

## Acceptance criteria

- [ ] RULE-52-07. The Epic 47 eval runs with each prototype on and off, and each one's effect on every measure is reported, including any loss.
- [ ] RULE-52-07-MISSES. For each prototype the rerun reports how many facts it derives from the eval's turns and how each cause of a miss in the first run moves: the reply lacks the term, neither turn holds it, a Collapsed paste, faded, rolled off, and cut by the limit. It sets the totals beside two lines taken from the fourth audit, total recall against the recent window's and paraphrased recall above 35% with false answers on abstain probes under 5%, and says plainly where a line is not met.

## Verification

```sh
hence query explain ready-prototype-rerun development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Scope change

Widened on 2026-12-25, before any work on it, from the [fourth audit's disposition](../../../roadmap.md#0d-work-from-the-fourth-audit): the count of derived facts, the six causes of a miss and the two lines (tasks 2 to 4, RULE-52-07-MISSES). Closing this ticket leaves [E52-T99](E52-T99-finalise.md) as the last of Epic 52, gives [E47-T05](../../epic-47-assistant-eval/tickets/E47-T05-eval-findings.md) its options with figures, and lets the reviewer record `prototype-rerun-approved` in [Epic 59](../../epic-59-order-and-fact-axes/README.md)'s plan, which opens E59-T07 and E59-T08.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
