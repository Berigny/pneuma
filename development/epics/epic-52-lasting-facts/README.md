# Epic 52 · Lasting facts for a long-lived assistant

Prototype what a long-lived assistant needs, outside the shipped rules: prompts returned with their replies, derived facts that cite exact spans, facts with valid time, lasting facts that do not fade, a working set within a budget and a paraphrase bridge, each measured by the Epic 47 eval.

**Priority** From the [second audit's disposition](../../roadmap.md#0-priority-work-from-the-second-audit), planned 2026-12-21. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E52-T01 needs E47-T03's first run and puts a proposal to the owner. The prototypes stay in a spike, outside the shipped crates and engine versions, until each moves to its owning epic by its own ticket.

**Exit check** Each prototype has its tests and its measured effect on the Epic 47 measures, and the owner has a recorded decision on which move to the product, with the epic and version change each needs.

**Handoff** Give E14, E15, E33 and E44 the accepted prototypes, their measures and the version change each needs.

**Scope change, 2026-12-25** E52-T07 also reports the facts each prototype derives, how each cause of a miss in the first run moves, and the results beside two lines from the [fourth audit](../../roadmap.md#0d-work-from-the-fourth-audit) (RULE-52-07-MISSES). [Epic 59](../epic-59-order-and-fact-axes/README.md) waits on its figures.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E52-T01 · Propose the lasting-facts prototypes from the first run](tickets/E52-T01-facts-proposal.md) | reviewer | E47-T03 accepted |
| [E52-T02 · Derive facts that cite exact spans](tickets/E52-T02-derived-facts.md) | engineer | E52-T01 |
| [E52-T03 · Resolve facts by valid time and record time](tickets/E52-T03-valid-time.md) | engineer | E52-T02 |
| [E52-T04 · Keep lasting facts from fading](tickets/E52-T04-lasting-class.md) | engineer | E52-T02 |
| [E52-T05 · Assemble brief within a token budget](tickets/E52-T05-working-set.md) | engineer | E52-T02 |
| [E52-T06 · Bridge paraphrase over derived facts](tickets/E52-T06-paraphrase-bridge.md) | engineer | E52-T02 |
| [E52-T07 · Rerun the Epic 47 eval with each prototype](tickets/E52-T07-prototype-rerun.md) | engineer | E52-T03, E52-T04, E52-T05, E52-T06, E52-T08 |
| [E52-T08 · Return a prompt with its reply](tickets/E52-T08-prompt-pairs.md) | engineer | E52-T01 |
| [E52-T99 · Finalise and hand off](tickets/E52-T99-finalise.md) | reviewer | E52-T01, E52-T02, E52-T03, E52-T04, E52-T05, E52-T06, E52-T07, E52-T08 |

## Review

A prototype changes stored bytes, lets similarity admit a fact, lets a tainted, withdrawn or erased record support a fact, or gives a result that cannot be replayed from the log. If demonstrated, assert `prototype-breaks-evidence`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-52.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-52-lasting-facts.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
