# Epic 67 · Independent recall and continuity

Compare independent synthetic histories, source checks, safe continuity and turn costs. Keep the shipped reader, log and grades unchanged.

**Entry** The [owner decision](../../../docs/decisions.md#independent-recall-and-continuity) authorises seven independent builds. Use the frozen [reader interface and evaluation rules](../../../spikes/blind-recall/README.md). Keep the E09 timing recheck separate.

**Exit check** Named CI cases and independent review support the comparison. Failing a product target is reported. No score automatically permits deployment.

| Ticket | Role | Depends on |
|---|---|---|
| [E67-T01 · Compare the recent window with searchable session notes](tickets/E67-T01-baselines.md) | engineer | None |
| [E67-T02 · Measure verification across overlapping and disjoint questions](tickets/E67-T02-turns.md) | engineer | None |
| [E67-T03 · Keep a lost correction from restoring an earlier answer](tickets/E67-T03-authority.md) | engineer | None |
| [E67-T04 · Find supporting turns from ordinary questions](tickets/E67-T04-proposals.md) | engineer | None |
| [E67-T05 · Check short answers against the complete assertion](tickets/E67-T05-support.md) | engineer | None |
| [E67-T06 · Score support and silence after retrieval](tickets/E67-T06-score.md) | engineer | None |
| [E67-T07 · Freeze and replay independent histories](tickets/E67-T07-replay.md) | engineer | None |
| [E67-T08 · Compare frozen readers at the independent milestone](tickets/E67-T08-comparison.md) | engineer | E67-T01, E67-T02, E67-T03, E67-T04, E67-T05, E67-T06, E67-T07 |
| [E67-T99 · Review the blind comparison and continuity evidence](tickets/E67-T99-finalise.md) | reviewer | E67-T01, E67-T02, E67-T03, E67-T04, E67-T05, E67-T06, E67-T07, E67-T08 |

[Contract](epic-67.contract.yaml) · [Claim register](claim-register.yaml) · [Findings](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)

## Measurements

See the [independent comparison](findings/08-comparison.md), [development replay](findings/07-replay.md), [window and notes](findings/01-baselines.md), [verification at one cut](findings/02-turns.md), [loss of a correction](findings/03-authority.md), [natural questions](findings/04-proposals.md), [short answers](findings/05-support.md) and [scoring rules](findings/06-score.md).
