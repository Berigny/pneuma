# Archived epic index

At `4357604`, Hence 0.7.0 derived `epic-NN-closure-ready` for these ten plans. Each finalisation ticket contains a Result and a pinned record. This is an index of historical handoffs. A historical pin does not certify the current tree.

The directories stay in `development/epics`. CI discovers plans there, the walker reads ticket paths at earlier commits and successors cite the original Results. Keep them in strict checks. Record fresh findings under the responsible active epic. If a finding defeats current reliance, surface it in E45 and repeat the affected review before handoff.

| Epic | Finalisation | Record pin | Plan |
|---|---|---|---|
| [01 · Guards and plumbing](../epics/epic-01-guards-and-plumbing/README.md) | [E01-T99](../epics/epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md#result) | `7da99aa1` | [SPL](../epics/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl) |
| [02 · Rule engine and gate A](../epics/epic-02-rule-engine/README.md) | [E02-T99](../epics/epic-02-rule-engine/tickets/E02-T99-finalise.md#result) | `7da99aa1` | [SPL](../epics/epic-02-rule-engine/epic-02-rule-engine.spl) |
| [03 · Profile and grades](../epics/epic-03-profile-and-grades/README.md) | [E03-T99](../epics/epic-03-profile-and-grades/tickets/E03-T99-finalise.md#result) | `7da99aa1` | [SPL](../epics/epic-03-profile-and-grades/epic-03-profile-and-grades.spl) |
| [04 · Placement and text matching](../epics/epic-04-place-and-match/README.md) | [E04-T99](../epics/epic-04-place-and-match/tickets/E04-T99-finalise.md#result) | `006cf903` | [SPL](../epics/epic-04-place-and-match/epic-04-place-and-match.spl) |
| [05 · The six final rule sets](../epics/epic-05-rule-sets/README.md) | [E05-T99](../epics/epic-05-rule-sets/tickets/E05-T99-finalise.md#result) | `006cf903` | [SPL](../epics/epic-05-rule-sets/epic-05-rule-sets.spl) |
| [06 · Decisions, the state fold and replay](../epics/epic-06-decide-and-state/README.md) | [E06-T99](../epics/epic-06-decide-and-state/tickets/E06-T99-finalise.md#result) | `006cf903` | [SPL](../epics/epic-06-decide-and-state/epic-06-decide-and-state.spl) |
| [07 · Vault and spine](../epics/epic-07-vault-and-spine/README.md) | [E07-T99](../epics/epic-07-vault-and-spine/tickets/E07-T99-finalise.md#result) | `e86bbd6d` | [SPL](../epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl) |
| [08 · Erasure, recovery and the anchor file](../epics/epic-08-erasure-and-recovery/README.md) | [E08-T99](../epics/epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md#result) | `57715cff` | [SPL](../epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl) |
| [18 · Mac workspace and Hence](../epics/epic-18-mac-workspace/README.md) | [E18-T99](../epics/epic-18-mac-workspace/tickets/E18-T99-finalise.md#result) | `a626d84d` | [SPL](../epics/epic-18-mac-workspace/epic-18-mac-workspace.spl) |
| [43 · The app's own evidence store](../epics/epic-43-own-evidence-store/README.md) | [E43-T99](../epics/epic-43-own-evidence-store/tickets/E43-T99-finalise.md#result) | `2f28048e` | [SPL](../epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl) |

## Superseded instructions

- [Original phase plan](https://github.com/Berigny/pneuma/blob/4357604/development/phases.md) preserves the early estimates and gate history. Use the [current sequence](../roadmap.md) for scheduling.
- [Earlier build note](https://github.com/Berigny/pneuma/blob/4357604/development/status.md) predates the layered fold and the Mac probe results. The owner already chose the fold, accepted the Apple dependency for testing and confirmed old token revocation. See [decisions](../../docs/decisions.md#2026-12-18).
- The one-time Mac setup and [backfill](../backfill.md) belong to Epic 18. Do not replay completion commands on the current plans.
- The component pilot remains with the component project. [The boundary](../../docs/reuse-for-a-design-system.md) leaves shared vocabulary and missing-entry checks in Epic 40.

## Repeat the classification

Run `hence query explain epic-08-closure-ready development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl` from the root, substituting the epic and plan. Require a positive derivation and inspect the finalisation record at its pin. A zero exit code alone cannot establish the conclusion. Review downstream use separately.

[Active and later epics](../epics/README.md)
