# Epic 14 · Capture in full and verified use

**Status** In progress. [E14-T01](tickets/E14-T01-turn-close.md) (F8.1a) and [E14-T02](tickets/E14-T02-adaptation-events.md) (F8.1b) are done, on the epic-07 handoff that [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) records, [E14-T03](tickets/E14-T03-taint-sources.md) (F8.1c) and [E14-T06](tickets/E14-T06-session-lineage.md) and [E14-T07](tickets/E14-T07-capture-gaps.md) are done. F8.2 also needs [E13-T99](../epic-13-quotes/tickets/E13-T99-finalise.md).

Widen capture to full turn close, adaptation events and taint sources, session lineage and recorded gaps, then add verified use and model-written records. F8.1a needs the spine, not gate C.

**Exit check** Capture in full and verified use pass their vectors and scenarios, delivering MVP (p), (l), (q), (s) and (j) and the write sides of (b) and (w).

**Entry** Accept [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) and assert `epic-07-handoff-accepted` in this plan. E14-T01 (F8.1a) is the root task inside it. Accept [E13-T99](../epic-13-quotes/tickets/E13-T99-finalise.md) and assert `epic-13-handoff-accepted` before E14-T04 (F8.2).

**Handoff** Provide `pneuma-capture` in full (turn close, adaptation events, taint sources, verified use and unused counts), recall's `ScopeCounter`, the write paths for model-written records, place claims, moves and retractions, the `pastes-and-siblings`, `outside-read`, `quoting-turns` and `supersede-chain` scenarios, the capture vectors, the `docs/decisions.md` entries for the readings F8 takes and the ticket Results at the checked revision to Epic 15. Continue with [Epic 15](../epic-15-recall-in-full/README.md) after review.

## Demo

Run quoting-turns: B reaches Durable at the full score, and an unused return changes no grade.

1. The `quoting-turns` scenario, `crates/pneuma-synth/scenarios/quoting-turns.json`, runs on MemLog and SqliteLog, with expected grades from the Python references.
2. A middle turn quotes three verified records. Each quote adds a link item and a constraint item to both records, and adaptation to the used record.
3. A record cited twice in one session counts once. A citation by id alone adds one link item to each record and nothing more.
4. A returned hit that the reply does not use adds one to its unused count and changes no grade.
5. B reaches Durable at the full score, and A reaches levels (3, 2, 3), 192.
6. In `outside-read`, a web read mid-session taints the later replies only, and their quotes add nothing.
7. In `supersede-chain`, a second session receives a tainted record and paraphrases it into a proposed supersession. The clean record stays in force.

## Reuse from earlier work

| Earlier work | What Epic 14 reuses |
|---|---|
| [E07-T05](../epic-07-vault-and-spine/tickets/E07-T05-thin-capture.md) | Thin capture: the hook events, `Capturer::on_event`, the pure `build_batch`, the screen on every stream and idempotency keys through the vault's lookup. |
| [E07-T06](../epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md) | Thin recall: `ExactIndex`, which F8.2 extends with `ScopeCounter`, and use facts with ids only. |
| [E07-T08](../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md) | The scenario format, the runner on both log kinds and the three-turns spine. |
| [E13-T01](../epic-13-quotes/tickets/E13-T01-quote-check.md) | Quotes in `pneuma-match`: spans, the `ScopeCounter` trait, the mirror rule, one use per pair and `QuoteCheck`. |
| [E05-T01](../epic-05-rule-sets/tickets/E05-T01-decide-reference-and-place-set.md) to [E05-T03](../epic-05-rule-sets/tickets/E05-T03-standing-set.md) | The place set and its P cases, the evidence set with `taint_sources` and its V cases, and the standing set with its W cases. |
| [E06-T03](../epic-06-decide-and-state/tickets/E06-T03-state-fold.md) | The `pneuma-state` fold that F8's writes feed. It reads a model's session from its agent id, `agent:<session key>`. |

## Planning artifacts

- [Contract](epic-14.contract.yaml)
- [Hence SPL plan](epic-14-capture-and-verified-use.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E14-T01 · F8.1a Turn close in full: siblings, display copies, idle timeout and lateness](tickets/E14-T01-turn-close.md) | engineer | [E07-T99](../epic-07-vault-and-spine/tickets/E07-T99-finalise.md) | Done |
| [E14-T02 · F8.1b Adaptation events: automated prompts, pastes, cards and acts](tickets/E14-T02-adaptation-events.md) | engineer | [E14-T01](tickets/E14-T01-turn-close.md) | Done |
| [E14-T03 · F8.1c Taint sources: ToolUsed, taint_sources and taint events](tickets/E14-T03-taint-sources.md) | engineer | [E14-T01](tickets/E14-T01-turn-close.md) | Done |
| [E14-T06 · Session lineage and reported facts](tickets/E14-T06-session-lineage.md) | engineer | [E14-T01](tickets/E14-T01-turn-close.md) | Done |
| [E14-T04 · F8.2 Verified use at turn close, unused counts and outside-read](tickets/E14-T04-verified-use.md) | engineer | [E14-T02](tickets/E14-T02-adaptation-events.md), [E14-T03](tickets/E14-T03-taint-sources.md), [E13-T99](../epic-13-quotes/tickets/E13-T99-finalise.md) and [E14-T06](tickets/E14-T06-session-lineage.md) | Planned |
| [E14-T05 · F8.3 Model-written records, place claims, moves, retractions, standing and taint](tickets/E14-T05-model-written-records.md) | engineer | [E14-T04](tickets/E14-T04-verified-use.md) | Planned |
| [E14-T07 · Capture settings and recorded gaps](tickets/E14-T07-capture-gaps.md) | engineer | [E14-T01](tickets/E14-T01-turn-close.md) | Done |
| [E14-T99 · Finalise and hand off](tickets/E14-T99-finalise.md) | reviewer | [E14-T05](tickets/E14-T05-model-written-records.md) and [E14-T07](tickets/E14-T07-capture-gaps.md) | Planned |

Handoffs are whole-epic. F8.1a needs only F4.7 ([E07-T08](../epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md)), the spine and not gate C. F8.2 needs F7.1 ([E13-T01](../epic-13-quotes/tickets/E13-T01-quote-check.md)). The plan waits for E07-T99 and E13-T99.
