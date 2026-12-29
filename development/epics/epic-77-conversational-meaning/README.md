# Epic 77 · Conversational meaning

Interpret what a turn does and which claims it can affect before deciding what to cite.

Use the [protocol](../../../spikes/blind-recall/conversational-meaning.md). The four engineering tasks can start independently. Use their fixed interfaces for integration. No adoption follows from measurements. See the [background](findings/SYNTHESIS.md), [contract](epic-77.contract.yaml) and [claim register](claim-register.yaml).

| Ticket | Role | Depends on |
|---|---|---|
| [E77-T01 · Classify the act before checking support](tickets/E77-T01-speech.md) | engineer | None |
| [E77-T02 · Check affected claims](tickets/E77-T02-impact.md) | engineer | None |
| [E77-T03 · Verify model interpretations](tickets/E77-T03-propose.md) | engineer | None |
| [E77-T04 · Exercise unseen conversations](tickets/E77-T04-compare.md) | engineer | None |
| [E77-T99 · Review outputs and limits](tickets/E77-T99-finalise.md) | reviewer | T01 to T04 |

[Local results and limits](findings/01-measurements.md)
