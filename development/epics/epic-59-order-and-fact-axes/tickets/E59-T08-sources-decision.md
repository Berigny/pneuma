# E59-T08 · Decide what may be the source of a fact

## Record

```record
trace = "ticket-walk/0"
subject = "task:sources-decision"
context = "epic-59"
goal = "Fourth audit's split of the misses, E47-T03's first run and the decision of 2026-12-23 on lasting facts. Decide whether prompts and pastes may support facts, and what makes two mentions one subject."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-59-08"
says = "The owner's decision says whether a person's prompt may be the source of a derived fact and at what grade, what second copy lets a pasted text support a fact, and what makes two mentions the same subject, each with the figures of E52-T07 beside it and the rule, version and epic a yes would need."
artifacts = [
  { path = "docs/decisions.md", section = "Which sources can support a lasting fact", sha256 = "f6eb89664494549b603d7284be749672c4c8322a52ea20e05b5211afd4747404" }
]
captured = [
  { run = "51685523077", job = "scan" },
  { run = "51685523077", job = "vectors", test = "pneuma-rules::plans::every_plan_and_record_holds_the_same_in_rust", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
```

## Summary

**Role** reviewer. **Depends on** E52-T07 closed.

**Origin** Fourth audit's split of the misses, E47-T03's first run and the decision of 2026-12-23 on lasting facts. **Feeds** It answers the paste half of the question [E50-T01](../../epic-50-browser-capture/tickets/E50-T01-extension-decision.md) asks, and gives [E52-T99](../../epic-52-lasting-facts/tickets/E52-T99-finalise.md) the decisions its review needs. Whether shipped recall serves prompts stays [E52-T07](../../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s question. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the three questions to the owner with [E52-T07](../../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s figures. In the first run 190 of 695 misses had the word in the prompt alone, and 192 were pastes that stayed Collapsed.
2. For prompts, set out what is already decided: prompts are graded as replies are, with the transcript copy as their witness, and a prompt relayed by a model is not minted as the person's.
3. For pastes, set out what is already decided: a Collapsed paste stays out of recall until a second copy can check it. Ask what that copy may be for a fact, and whether Epic 50's extension is the only source of one.
4. For subjects, the prototypes match exact keyed ids. Ask whether anything else may join two mentions, and say that similarity may propose a join and never make one.
5. Record the decision and assert `fact-sources-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-59-08. The owner's decision says whether a person's prompt may be the source of a derived fact and at what grade, what second copy lets a pasted text support a fact, and what makes two mentions the same subject, each with the figures of E52-T07 beside it and the rule, version and epic a yes would need.

## Verification

```sh
hence query explain ready-sources-decision development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
hence task assert '(given fact-sources-approved)' development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl --agent reviewer --task sources-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

On 2026-12-25 the owner approved the [recommendations](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact). The decision covers the stated scope only. Reopen if the permitted sources, scope or evidence requirements change. Implementation and measurements have their own tickets.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The scan and plan replay checked the recorded decision. The downstream experiments have their own checks.
