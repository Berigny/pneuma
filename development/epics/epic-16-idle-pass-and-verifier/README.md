# Epic 16 · Idle pass, relinking and the full verifier

**Status** Planned. Starts after acceptance of [E15-T99](../epic-15-recall-in-full/tickets/E15-T99-finalise.md); F10.1 and F10.3 also needed [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md), whose handoff it took on 2026-12-17. Milestone F10 has not started.

Build the idle pass with resume and one checkpoint per run, links and relinking end to end with a new rule version, and the verifier in full.

**Experiment input** The [selective checks](../epic-70-selective-chat/findings/07-objections.md) use one immutable cut. Test that a binding, objection or unavailable source invalidates affected conclusions before reuse. Compare cited sources and required silence with a fresh exhaustive check. The measurement grants no permission for lasting caches or changes to the store.

**Exit check** An idle-pass re-run writes nothing new, every regrade and relink is an event, and the full verifier finds every planted edit, delivering MVP (t), (b), (u), (g) and (x).

**Entry** Accept [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md) and [E15-T99](../epic-15-recall-in-full/tickets/E15-T99-finalise.md), and assert both handoffs in this plan. E16-T01 (F10.1) is the root task inside it.

**Handoff** Provide `pneuma-idle` with resume and one checkpoint per finished run, links and relinking end to end, the `idle-rerun` scenario, `pneuma-verify` in full with every finding, the idle and verify vectors, the `docs/decisions.md` entries for the readings F10 takes and the ticket Results at the checked revision to Epics 17 and 20. Continue with [Epic 17](../epic-17-freeze-and-hardening/README.md) and [Epic 20](../epic-20-mac-timings-and-idle/README.md) after review.

## Demo

Run idle-rerun twice: the second run appends nothing, and the verifier finds each planted edit.

1. The `idle-rerun` scenario, `crates/pneuma-synth/scenarios/idle-rerun.json`, runs an idle pass on MemLog and SqliteLog, then a re-run that writes nothing.
2. A place correction relinks and recounts both records in one batch. A resume after a budget stop gives the same events as one run.
3. A new rule version is re-run. Old events still verify under the old version, and new ones name the new one.
4. Each finished run writes one checkpoint.
5. `pneuma-verify` gives zero findings on every synthetic vault and exactly one finding per planted edit. Removing any check leaves an edit unfound.

## Reuse from earlier work

| Earlier work | What Epic 16 reuses |
|---|---|
| [E15-T01](../epic-15-recall-in-full/tickets/E15-T01-exact-half.md) and [E15-T02](../epic-15-recall-in-full/tickets/E15-T02-similarity-half.md) | The exact index the pass updates, siblings joined at query time until a fold, and the similarity half the pass rebuilds. |
| [E08-T04](../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md) and [E08-T05](../epic-08-erasure-and-recovery/tickets/E08-T05-erase-one-and-gate-b.md) | `checkpoint` through a `Signer`, the anchor file and `anchor-mismatch`, and gate B's replay with erased records listed as erased. |
| [E06-T04](../epic-06-decide-and-state/tickets/E06-T04-state-replay.md) | `pneuma-state`'s replay and `verify_written`, through which the verifier replays every rule run. |
| [E05-T05](../epic-05-rule-sets/tickets/E05-T05-links-set.md) and [E05-T06](../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md) | The links set and its N cases, the decay set and the six sets together. |
| [E07-T07](../epic-07-vault-and-spine/tickets/E07-T07-thin-verify.md) | The thin verifier and `pneuma-verify-export`. |
| [E09-T01](../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md) | A similarity index built beside the old one and swapped in one rename. |

## Planning artifacts

- [Contract](epic-16.contract.yaml)
- [Hence SPL plan](epic-16-idle-pass-and-verifier.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E16-T01 · F10.1 pneuma-idle pass](tickets/E16-T01-idle-pass.md) | engineer | [E15-T99](../epic-15-recall-in-full/tickets/E15-T99-finalise.md) and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md) | Planned |
| [E16-T02 · F10.2 Links end to end, relinking, a new rule version and idle-rerun](tickets/E16-T02-links-and-relinking.md) | engineer | [E16-T01](tickets/E16-T01-idle-pass.md) | Planned |
| [E16-T03 · F10.3 pneuma-verify in full](tickets/E16-T03-full-verifier.md) | engineer | [E16-T02](tickets/E16-T02-links-and-relinking.md) and [E08-T99](../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md) | Planned |
| [E16-T99 · Finalise and hand off](tickets/E16-T99-finalise.md) | reviewer | [E16-T03](tickets/E16-T03-full-verifier.md) | Planned |

Handoffs are whole-epic. F10.1 needs F9.1b ([E15-T02](../epic-15-recall-in-full/tickets/E15-T02-similarity-half.md)) and F5.3 ([E08-T04](../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md)). F10.3 needs F5.4 ([E08-T05](../epic-08-erasure-and-recovery/tickets/E08-T05-erase-one-and-gate-b.md)). The plan waits for E08-T99 and E15-T99.
