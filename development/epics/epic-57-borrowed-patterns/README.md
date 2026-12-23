# Epic 57 · Patterns from a comparable tool

By the owner's decision, try three patterns seen in a comparable open-source tool, each written afresh from its public description: a small fingerprint of a record's term ids as a similarity fallback, what a record still needs for its next grade, and a formal second check of the rule engine.

**Priority** From the [third audit's disposition](../../roadmap.md#0b-work-from-the-third-audit), planned 2026-12-23. Its decision tickets need the owner. A declined decision withdraws the tickets that wait on it, by its entry in `docs/decisions.md`.

**Entry** E57-T01 is the owner's decision. The spikes use synthetic records and stay outside the shipped rules and tool results.

**Exit check** The owner has a recorded decision on each pattern, and each approved spike has figures from the eval's records or the rule engine's vectors, with no code or dependency taken from the other tool.

**Handoff** Give E21 the fingerprint's figures as a candidate beside the models, E24 and E27 the explanation if the owner approves it for a tool result or the viewer, and E44 the formal check's findings.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E57-T01 · Decide which borrowed patterns to try](tickets/E57-T01-patterns-decision.md) | reviewer | none |
| [E57-T02 · Spike a fingerprint of term ids as a similarity fallback](tickets/E57-T02-term-fingerprint.md) | engineer | E57-T01 |
| [E57-T03 · Say what a record still needs for its next grade](tickets/E57-T03-grade-needs.md) | engineer | E57-T01 |
| [E57-T04 · Spike a formal second check of the rule engine](tickets/E57-T04-formal-check.md) | engineer | E57-T01 |
| [E57-T99 · Finalise and hand off](tickets/E57-T99-finalise.md) | reviewer | E57-T01, E57-T02, E57-T03, E57-T04 |

## Review

Code or a dependency comes from the other tool, a fingerprint admits a hit, reaches a rule or groups records into a tree, an explanation changes a grade, or the rule engine drops an unresolved conflict. If demonstrated, assert `borrowed-code-or-evidence`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-57.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-57-borrowed-patterns.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
