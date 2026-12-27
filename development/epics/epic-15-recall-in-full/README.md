# Epic 15 · Recall in full

**Status** Planned. Starts after acceptance of [E14-T99](../epic-14-capture-and-verified-use/tickets/E14-T99-finalise.md); F9.1a also needs [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md). Milestone F9 has not started.

Widen recall to the full exact half, add the similarity half with the test model, then get, the brief, why and the views. Recall is re-timed inside gate C.

**Experiment input** The [extended chat comparison](../epic-70-selective-chat/findings/07-objections.md) measured more supported answers with full source access and a smaller checked context. Complete history reads still cost time. Compare selection before fetching bodies against exhaustive checks on fresh, independently worded prompts. Include objections outside the citation list and preserve the five earlier rare misses.

**Exit check** Recall in full delivers MVP (a), (d), (i), (m), (n), (o), (r) with the test model and (v), and the recall measure stays within gate C's limit.

**Entry** Accept [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md), [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) and [E14-T99](../epic-14-capture-and-verified-use/tickets/E14-T99-finalise.md), and assert each handoff in this plan. E15-T01 (F9.1a) is the root task inside it and needs all three.

**Handoff** Provide `pneuma-recall` in full (the exact half, the similarity half, `get`, the brief, `why` and the views), the recall vectors, the known-and-unknown harness, the `two-clients` scenario, gate C's recall re-check, the `docs/decisions.md` entries for questions 16 and 27 and the ticket Results at the checked revision to Epics 16 and 17. Continue with [Epic 16](../epic-16-idle-pass-and-verifier/README.md) and [Epic 17](../epic-17-freeze-and-hardening/README.md) after review.

## Demo

Run two-clients: a decision captured by one synthetic client is recalled verified by the other.

1. The `two-clients` scenario, `crates/pneuma-synth/scenarios/two-clients.json`, writes a decision under one synthetic client.
2. A second synthetic client recalls it with a widened scope. The hit is verified through the vault, and the use fact names ids only.
3. A tainted hit taints the turn that receives it and stays out of `inferred[]` and the brief.
4. The known-and-unknown harness reports exact counts for the present, absent and borderline classes.
5. The `scale` job re-times recall with the full exact half against gate C's limit of 50 ms at p95.

## Reuse from earlier work

| Earlier work | What Epic 15 reuses |
|---|---|
| [E07-T06](../epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md) | Thin recall: the text view, `terms()`, `TermId`, `ExactIndex`, the filters, abstain through `pneuma-decide` and use facts with ids only. |
| [E07-T03](../epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md) | The vault's reads and `verify_hit`, through which every hit is verified. |
| [E14-T04](../epic-14-capture-and-verified-use/tickets/E14-T04-verified-use.md) and [E14-T05](../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md) | Unused counts for the order key, `ScopeCounter`, the taint events and the `supersede-chain` scenario that `lineage` shows. |
| [E09-T01](../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md) | `pneuma-similar` with the integer test model: hundredths, ties by id, and an empty list with a notice on failure. |
| [E09-T03](../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) | The `scale` job and gate C's record at F6.3, against which recall is re-timed. |
| [E05-T04](../epic-05-rule-sets/tickets/E05-T04-recall-set.md) | The recall set: skip and abstain reasons and the abstain order. |

## Planning artifacts

- [Contract](epic-15.contract.yaml)
- [Hence SPL plan](epic-15-recall-in-full.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E15-T01 · F9.1a Recall's exact half in full](tickets/E15-T01-exact-half.md) | engineer | [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md), [E14-T99](../epic-14-capture-and-verified-use/tickets/E14-T99-finalise.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) | Planned |
| [E15-T02 · F9.1b Recall's similarity half: inferred[], labels, notice and taint kept out](tickets/E15-T02-similarity-half.md) | engineer | [E15-T01](tickets/E15-T01-exact-half.md) and [E09-T99](../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) | Planned |
| [E15-T03 · F9.2 get, brief, why, the known-and-unknown harness and two clients](tickets/E15-T03-get-brief-and-two-clients.md) | engineer | [E15-T02](tickets/E15-T02-similarity-half.md) | Planned |
| [E15-T04 · F9.3 Views: lineage, history, places and session](tickets/E15-T04-views.md) | engineer | [E15-T01](tickets/E15-T01-exact-half.md) and [E14-T99](../epic-14-capture-and-verified-use/tickets/E14-T99-finalise.md) | Planned |
| [E15-T99 · Finalise and hand off](tickets/E15-T99-finalise.md) | reviewer | [E15-T03](tickets/E15-T03-get-brief-and-two-clients.md) and [E15-T04](tickets/E15-T04-views.md) | Planned |

Handoffs are whole-epic. F9.1a needs F4.5 ([E07-T06](../epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md)), F8.3 ([E14-T05](../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md)) and F6.3 ([E09-T03](../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)). F9.1b needs F6.1 ([E09-T01](../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)). The plan waits for E07-T99, E09-T99 and E14-T99.
