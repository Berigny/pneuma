# Epic 68 · Assertion understanding

Measure whether repeating the subject walk on the parts of a proposed interpretation improves checked answers on a fixed history. Separate the contribution of the index.

**Entry** The [owner decision](../../../docs/decisions.md#subject-interpretation-and-selective-continuity) covers synthetic tests only. Initial engineering tickets can start independently against the [published interfaces](../../../spikes/blind-recall/subject-trials.md). Compare integrated results only once the participating implementations are present.

**Exit** Independent review of the pinned cases and measured losses. Leave adoption and release to their own decisions.

| Ticket | Role | Depends on |
|---|---|---|
| [E68-T01 · Run constraint and adaptation on nested subjects](tickets/E68-T01-passes.md) | engineer | None |
| [E68-T02 · Propose scoped assertions from ordinary wording](tickets/E68-T02-interpret.md) | engineer | None |
| [E68-T03 · Compare direct visits with a scoped index](tickets/E68-T03-directory.md) | engineer | None |
| [E68-T04 · Author an independent interpretation panel](tickets/E68-T04-panel.md) | engineer | None |
| [E68-T05 · Compare matched answers and refusals](tickets/E68-T05-measure.md) | engineer | None |
| [E68-T06 · Check objections with incomplete scope](tickets/E68-T06-scope.md) | engineer | E68-T05 |
| [E68-T99 · Review assertion evidence and index parity](tickets/E68-T99-finalise.md) | reviewer | E68-T01, E68-T02, E68-T03, E68-T04, E68-T05, E68-T06 |

[Contract](epic-68.contract.yaml) · [Claim register](claim-register.yaml) · [Findings](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)

## Local controls

[01 passes](findings/01-passes.md) · [02 interpret](findings/02-interpret.md) · [03 directory](findings/03-directory.md) · [04 panel](findings/04-panel.md) · [05 measure](findings/05-measure.md) · [06 scope](findings/06-scope.md)
