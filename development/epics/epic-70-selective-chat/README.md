# Epic 70 · Selective recall in extended chat

Measure recursive exclusion, competing readings and the support, silence and cost of real local chat requests on synthetic histories.

**Entry** The [owner decision](../../../docs/decisions.md#selective-chat) covers synthetic tests only. Engineering tickets can start independently against the [published interfaces](../../../spikes/blind-recall/selective-chat.md). Compare integrated results only once the participating implementations are present.

**Exit** Independent review of the pinned cases and measured losses. Leave adoption and release to their own decisions.

| Ticket | Role | Depends on |
|---|---|---|
| [E70-T01 · Check relevance at each subject boundary](tickets/E70-T01-exclude.md) | engineer | None |
| [E70-T02 · Compete on checked interpretations](tickets/E70-T02-interpret.md) | engineer | None |
| [E70-T03 · Author extended histories without reader access](tickets/E70-T03-histories.md) | engineer | None |
| [E70-T04 · Measure a disposable candidate directory](tickets/E70-T04-partition.md) | engineer | None |
| [E70-T05 · Compare complete and selective checks](tickets/E70-T05-decide.md) | engineer | None |
| [E70-T06 · Exercise the real chat server and vault](tickets/E70-T06-chat.md) | engineer | None |
| [E70-T07 · Recheck objections across fields](tickets/E70-T07-objections.md) | engineer | E70-T05, E70-T06 |
| [E70-T99 · Review the selective chat measurements](tickets/E70-T99-finalise.md) | reviewer | E70-T01, E70-T02, E70-T03, E70-T04, E70-T05, E70-T06, E70-T07 |

## Measurements

Read the [objection recheck](findings/07-objections.md) for the revised results. The first comparison remains at its original pin.

[Exclusion](findings/01-exclude.md) · [Competing interpretations](findings/02-interpret.md) · [Sessions](findings/03-histories.md) · [Field directory](findings/04-partition.md) · [Component comparison](findings/05-decide.md) · [Pneumeral chat results](findings/06-chat.md) · [Independent objections and rerun](findings/07-objections.md)

[Contract](epic-70.contract.yaml) · [Claim register](claim-register.yaml) · [Findings](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
