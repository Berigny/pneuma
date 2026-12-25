# Epic 59 · Recall's order and a fact index on four axes

Measure recall's fuller order on the eval, and prototype an index that gives each derived fact a position on four axes, a step that turns a question into ranges on those axes, and a working set read from those ranges, each in a spike that changes no shipped order, rule, tool result or stored byte.

**Priority** From the [fourth audit's disposition](../../roadmap.md#0d-work-from-the-fourth-audit), planned 2026-12-25. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E59-T02 and E59-T03 can start now: each works in the eval spike and changes no result. The index, the question step and the ranged working set wait for the owner's decision in E59-T01. E59-T07 and E59-T08 also wait for the figures of [E52-T07](../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md), which the reviewer records here as `prototype-rerun-approved` once that ticket closes.

**Exit check** The owner has the measured effect of the fuller order, and of the index beside the same facts held in plain sorted columns and in one tree, on the eval's first probes and its new ones, with a recorded decision on each source of facts. With every switch off, each figure of the eval is byte-equal.

**Handoff** Give E15-T01 the order's figures, E47-T05 the index as an option with its measured effect, E52-T99 the owner's decisions on the sources of facts, and E50-T01 the answer on pastes.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E59-T01 · Decide whether to try a fact index on four axes](tickets/E59-T01-axes-decision.md) | reviewer | none |
| [E59-T02 · Measure recall's word order on the eval](tickets/E59-T02-order-on-eval.md) | engineer | none |
| [E59-T03 · Add probes across subjects, about the past and about what changed](tickets/E59-T03-axes-probes.md) | engineer | none |
| [E59-T04 · Index derived facts on four axes](tickets/E59-T04-fact-axes.md) | engineer | E59-T01 |
| [E59-T05 · Turn a question into ranges with plain code](tickets/E59-T05-question-to-place.md) | engineer | E59-T04 |
| [E59-T06 · Assemble the working set from a union of ranges](tickets/E59-T06-ranges-working-set.md) | engineer | E59-T04, E59-T05 |
| [E59-T07 · Measure the index against plain columns and one tree](tickets/E59-T07-axes-measure.md) | engineer | E59-T02, E59-T03, E59-T04, E59-T05, E59-T06, E52-T07 closed |
| [E59-T08 · Decide what may be the source of a fact](tickets/E59-T08-sources-decision.md) | reviewer | E52-T07 closed |
| [E59-T09 · Read what a witnessed reply confirms, under a predicate revision](tickets/E59-T09-stated-facts.md) | engineer | E59-T05, E59-T08 |
| [E59-T10 · Pair a checked fact with the person's own words and the reply](tickets/E59-T10-paired-sources.md) | engineer | E59-T09, E59-T08 |
| [E59-T99 · Finalise and hand off](tickets/E59-T99-finalise.md) | reviewer | E59-T01, E59-T02, E59-T03, E59-T04, E59-T05, E59-T06, E59-T07, E59-T08, E59-T09, E59-T10 |

## Earlier tickets this work closes or feeds

A ticket closes only on its own claims at a passing run. This table says which earlier open tickets the work here finishes, unblocks or supplies.

| Work | Earlier ticket | What happens to it |
|---|---|---|
| [E52-T07](../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md), widened on 2026-12-25 | E52-T07 itself, then [E52-T99](../epic-52-lasting-facts/tickets/E52-T99-finalise.md) | Closes on its own run. E52-T99 is then the last ticket of Epic 52. |
| E52-T07 and E59-T07 | [E47-T05](../epic-47-assistant-eval/tickets/E47-T05-eval-findings.md) | Supplied with its options and their measured effect. It still waits on E47-T04's five-year run. |
| E59-T02 | [E15-T01](../epic-15-recall-in-full/tickets/E15-T01-exact-half.md), task 1, and the ORDER claim of [E55-T05](../epic-55-place-paths/tickets/E55-T05-filter-and-order.md) | Supplied with figures for the two word keys. Neither closes: the order is built in `pneuma-recall` by E15-T01, after its three handoffs. |
| E59-T03 | [E47-T04](../epic-47-assistant-eval/tickets/E47-T04-full-run.md) | Gains three kinds of probe to report over five years. |
| E59-T08 | Item 4 of the [decision on lasting facts](../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead), and [E50-T01](../epic-50-browser-capture/tickets/E50-T01-extension-decision.md) | Answers what second copy lets a paste support a fact. E50-T01 keeps its own decision on the extension. |
| E59-T08 | [E52-T99](../epic-52-lasting-facts/tickets/E52-T99-finalise.md) | Gives its review the owner's decisions on which sources of facts move to the product. |
| E59-T07, if the index is kept | The FILTER claim of [E55-T05](../epic-55-place-paths/tickets/E55-T05-filter-and-order.md) | Not closed. That claim filters records by place; this index is over facts. E59-T07 says whether one list can serve both. |

Nothing here closes a ticket of Epic 49, 50, 51 or 53, or the finalise tickets of Epics 54 to 57.

## Review

With a switch off an eval figure changes, a range returns a fact the plain filter does not or misses one it returns, a question's place is the only filter, similarity or a place admits a fact, a tainted, withdrawn or erased record supports a fact, a word, subject or predicate is given a prime or a lattice place, one number stands for a set of facts, or a projected figure is reported as measured. If demonstrated, assert `axes-change-an-answer`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-59.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-59-order-and-fact-axes.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
