# Where to start

Planning baseline `4357604` · [Roadmap](roadmap.md) · [Working index](epics/README.md) · [Archive](archive/README.md) · [Desktop trial](desktop-handoff.md)

Use each plan to check readiness, and the ticket at its pin for evidence. This note assigns no completion facts.

## Onboarding and setup

[Epic 82](epics/epic-82-onboarding-setup/README.md) drafts the local Mac and Windows first-run experience, requested by the owner on 2026-12-29. In the spike: [E82-T02](epics/epic-82-onboarding-setup/tickets/E82-T02-vault-first-run.md) vault and recovery ceremony, [E82-T03](epics/epic-82-onboarding-setup/tickets/E82-T03-client-connection.md) client connection with a health check, [E82-T04](epics/epic-82-onboarding-setup/tickets/E82-T04-provider-key-storage.md) provider key custody on the Mac, and [E82-T05](epics/epic-82-onboarding-setup/tickets/E82-T05-guided-first-record.md) the guided first record. Production packaging, updates, Windows custody and the fresh-machine acceptance drill stay planned.

## The model-agnostic assistant runtime

Start with the [handover](handover.md) for the direction, remaining work and non-colliding parallel batches, and [docs/pneumeral-roadmap.md](../docs/pneumeral-roadmap.md) for the strategic phases and exit gates.

Owner direction of 2026-12-30: identity and state live in the Pneuma suite, inference is a pluggable component. [E85-T01](epics/epic-85-continuity-validation/tickets/E85-T01-model-swap-continuity.md)'s mid-session model-swap proof is in the spike. Start the [signed identity prototype](epics/epic-83-identity-core/README.md) and [provider registry](epics/epic-84-model-orchestration/README.md) together. Rehydrate sessions after the registry and the signed identity handoff. See the [handover](handover.md) for the independent checks.

[Epic 87](epics/epic-87-controlled-memory/README.md) tests the local prototypes together on synthetic vaults. The selector proposes workers. The assistant checks admission and limits each disclosure.

## Earlier selection and inference

The [E71 comparison](epics/epic-71-early-selection/findings/07-measurements.md) recovered four answers and preserved all 13 required holds on new synthetic histories. Early selection saved 5.2% of body opens. The local model reproduced only four of 17 cleared answers. Keep the experiment separate from product behaviour.

## Selective chat

Read the [E70 component comparison](epics/epic-70-selective-chat/findings/05-decide.md), [local sessions](epics/epic-70-selective-chat/findings/06-chat.md) and [first Linux replay](epics/epic-70-selective-chat/tickets/E70-T06-chat.md#result), then the [objection recheck](epics/epic-70-selective-chat/findings/07-objections.md). Selective and exhaustive checking agreed on 41 probes. Test the five older rare misses and independently worded objections before considering adoption.

## Independent recall

Use the [E67 results](epics/epic-67-blind-recall/findings/08-comparison.md) to start [E68](epics/epic-68-assertion-walk/README.md) and [E69](epics/epic-69-selective-continuity/README.md) in parallel. Read the [interfaces](../spikes/blind-recall/subject-trials.md) before taking a ticket. Keep the [Gate C recheck](epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) separate.

## Priority work

For the [audit follow-up](epics/epic-58-memory-checks/README.md), start with the [review and exclusions](epics/epic-58-memory-checks/findings/99-review.md). The [earlier case table](epics/epic-44-replay-and-admission/findings/03-cases.md) belongs to E44. For a later host trial, use [the scripted procedure](epics/epic-58-memory-checks/findings/01-capture.md) with new throwaway projects. Update the hook, readers and sync helpers together.

From the [second audit](roadmap.md#0-priority-work-from-the-second-audit), planned on 2026-12-21:

1. Take [E48-T01](epics/epic-48-compact-index/tickets/E48-T01-record-handles.md) for index memory, which E09-T03 now waits for, and [E47-T01](epics/epic-47-assistant-eval/tickets/E47-T01-synthetic-person.md) for the eval, on separate branches.
2. Those five decision tickets closed on 2026-12-25. Their downstream work is [E49-T02 to T04](epics/epic-49-capture-card-reliability/README.md), the [E50 extension spike](epics/epic-50-browser-capture/README.md), [E51-T03](epics/epic-51-first-users-sooner/tickets/E51-T03-trial-build.md) after E09, and the [E53 sealed-folder spike](epics/epic-53-durable-across-years/README.md).

From the [third audit](roadmap.md#0b-work-from-the-third-audit), planned on 2026-12-23, after the items above:

1. Take [E54-T01](epics/epic-54-snapshot-in-pieces/tickets/E54-T01-snapshot-parts.md) to measure the snapshot, and [E55-T01](epics/epic-55-place-paths/tickets/E55-T01-path-order.md), [E55-T02](epics/epic-55-place-paths/tickets/E55-T02-steps-between.md) and [E55-T03](epics/epic-55-place-paths/tickets/E55-T03-arithmetic-limits.md) in `pneuma-depth` and the codes spike. The three tickets of [Epic 56](epics/epic-56-term-order-and-saturation/README.md) are reference code for E46-T03.
2. Those three decision tickets closed on 2026-12-24. [E54-T04](epics/epic-54-snapshot-in-pieces/tickets/E54-T04-sealed-pieces.md) builds the sealed pieces the owner asked for, [E55-T05 and T06](epics/epic-55-place-paths/README.md) wait for E15's handoff, and [Epic 57](epics/epic-57-borrowed-patterns/README.md)'s three pattern spikes follow.

From the [fourth audit](roadmap.md#0d-work-from-the-fourth-audit), planned on 2026-12-25, with a [handover](fourth-audit-handoff.md) for whoever takes it:

1. Take [E52-T07](epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) first: its plan concludes it ready, and [Epic 59](epics/epic-59-order-and-fact-axes/README.md)'s measuring and its decision on sources wait for its figures.
2. In parallel take [E59-T02](epics/epic-59-order-and-fact-axes/tickets/E59-T02-order-on-eval.md) and [E59-T03](epics/epic-59-order-and-fact-axes/tickets/E59-T03-axes-probes.md). Both edit the eval spike's harness, as E52-T07 does, so agree who lands first.
3. [E59-T01](epics/epic-59-order-and-fact-axes/tickets/E59-T01-axes-decision.md) and [E59-T08](epics/epic-59-order-and-fact-axes/tickets/E59-T08-sources-decision.md) closed on 2026-12-25. [E59-T04 to T07](epics/epic-59-order-and-fact-axes/README.md) implement and measure the fact index on those terms, with [E52-T07](epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s rerun supplying the figures.

## Next work

1. Use separate branches for [E09-T07](epics/epic-09-scale-and-gate-c/tickets/E09-T07-indexed-verification.md) verification, [E09-T08](epics/epic-09-scale-and-gate-c/tickets/E09-T08-capture-contention.md) contention and [E09-T09](epics/epic-09-scale-and-gate-c/tickets/E09-T09-snapshot-load.md) thin snapshot load. Combine the changes for [E09-T03](epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) and compare with the [post-fold measurements](epics/epic-09-scale-and-gate-c/findings/04-after-the-fold.md). Keep reporting missing measures as missing.
2. In parallel take one of [E44-T01](epics/epic-44-replay-and-admission/tickets/E44-T01-format-inventory.md), [E44-T02](epics/epic-44-replay-and-admission/tickets/E44-T02-recovery-cuts.md), [E44-T03](epics/epic-44-replay-and-admission/tickets/E44-T03-fold-equivalence.md) or [E44-T04](epics/epic-44-replay-and-admission/tickets/E44-T04-admission-cases.md). Coordinate the vault contract edits between the inventory and recovery tickets. Check the integrated revision after changes to replay.
3. Arrange the remaining Mac observations in [E19-T02](epics/epic-19-client-tests/tickets/E19-T02-desktop-sessions-and-files.md), [E19-T03](epics/epic-19-client-tests/tickets/E19-T03-copy-and-export-match.md) and [E19-T04](epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md). The hook probe [E19-T01](epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md) records its passed run. The headless card test recorded 52 single writes from 60, below 95%, and no rendered view. Recheck the shared-session fix and test the desktop host separately. Keep unsupported paths on fallback.
4. [E22-T02](epics/epic-22-security-and-platform/tickets/E22-T02-signing-check.md) needs the Mac signing observation. The owner's permission to test is recorded. A test certificate cannot establish distribution trust. [E21-T01](epics/epic-21-model-and-quote-limits/tickets/E21-T01-model-comparison.md) and [E21-T02](epics/epic-21-model-and-quote-limits/tickets/E21-T02-quote-labelling.md) still need their respective handoffs and approved test text.

## Decisions to prepare

- Before Gate D, bring the counting and decay comparison, defaults, labelled quote limits and any differences from the design to [E44-T99](epics/epic-44-replay-and-admission/tickets/E44-T99-finalise.md). Keep a proposed change out of shipped rules until the decision and new version exist.
- For [E45-T99](epics/epic-45-rigour-review/tickets/E45-T99-finalise.md), identify the exact candidate and supported host paths. Retain the final reviewer evidence with the handoff. Keep a failed scale measurement distinct from an approved amendment.
- After the review, start [Epic 23](epics/epic-23-app-and-ingester/README.md) and the synthetic studies in [Epic 46](epics/epic-46-category-experiments/README.md) on separate tracks. Production signing, broader platforms and growth still have their own acceptance checks.

[Recorded owner decisions](../docs/decisions.md#2026-12-18) cover the fold, Apple test dependency, test identity and token revocation. [The archive](archive/README.md) explains which earlier instructions have been retired.
