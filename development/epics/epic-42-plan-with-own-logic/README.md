# Epic 42 · Plan pneuma with its own logic

**Status** In progress. Done:

- E42-T01: every plan runs on pneuma's engine and agrees with Hence.
- E42-T02: tickets carry record blocks whose status the engine derives.
- E42-T07: records pin a commit and a section.
- E42-T03: CI runs are confirmed through GitHub's record.
- E42-T09: every ticket opens with its record.
- E42-T08: Epics 01 to 03 have baselines, with 23 claims strictly established from CI run 47816222469.
- E42-T04: plans and records run on the Rust engine in CI, first passing in run 48930349112.
- E42-T12: each ticket is graded toward the full score, first passing in run 48941186720.
- E42-T11: each claim says what would change it, closed on run 48991871242.

E42-T10 is done: a record may cite a test from a CI job's report. E42-T13 is done: a record may cite the mutants workflow, closed on run 49750877874. E42-T06 (records for the remaining completed tickets) is merged and waits for its CI run. E42-T05 waits for Epic 34. [Finding 01](findings/01-self-application.md) gives the case and what it found; [finding 02](findings/02-forward-plan.md) the plan from here and for past code.

The project should be planned with the logic it ships. The epics are planned in Hence SPL. Epic 42 reads the same plans with pneuma's own rule engine and walks each ticket as a subject through the eight nodes. O passes hold the constraints: the plan's dependencies and the checked artifacts. X passes hold the adaptations: the defaults that work is done, which a changed artifact, a dispute or an upstream block overturns. Hence stays the plan's authority, and a disagreement between the two engines is a failure.

**Exit check** Every plan runs on pneuma's Rust engine in CI and agrees with Hence. Every completed ticket has a pinned record. A ticket's check results captured by CI make its claims strictly established, and a changed artifact turns a closed ticket to revisit.

**Entry** E42-T01 and E42-T02 need no entry fact. E42-T05 needs `epic-34-handoff-accepted`, recorded after accepting [E34-T99](../epic-34-kinds/tickets/E34-T99-finalise.md), which includes E34-T01's kinds.

**Handoff** Provide `plan_walk`, the [ticket records contract](../../ticket-records.md), the CI job, the ticket kind profile and records for every completed ticket.

## Reuse from earlier work

| Earlier work | What Epic 42 reuses |
|---|---|
| [Rule engine](../../../docs/contracts/reason.md) | Fixed and default rules, overturn conditions, the checker and the trace's fates. |
| [Subject walk contract](../../../docs/contracts/subject-walk.md) | The eight nodes, O and X passes, and the five statuses. |
| [E41-T01](../epic-41-external-ontologies/tickets/E41-T01-admit-tool-reports.md) | Captured runs only: a check a model ran or typed supports nothing. |
| [spl_lint](../../tools/spl_lint.py) | The SPL reader. |

## Planning artifacts

- [Contract](epic-42.contract.yaml)
- [Hence SPL plan](epic-42-plan-with-own-logic.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E42-T01 · Run every plan on pneuma's engine](tickets/E42-T01-plans-on-engine.md) | engineer | None | Done |
| [E42-T02 · Walk tickets as subjects with record blocks](tickets/E42-T02-ticket-records.md) | engineer | [E42-T01](tickets/E42-T01-plans-on-engine.md) | Done |
| [E42-T07 · Pin records to a commit and a section](tickets/E42-T07-commit-section-pins.md) | engineer | [E42-T02](tickets/E42-T02-ticket-records.md) | Done |
| [E42-T03 · Admit check results captured by CI](tickets/E42-T03-ci-capture.md) | engineer | [E42-T07](tickets/E42-T07-commit-section-pins.md) | Done |
| [E42-T09 · Start a ticket's record when it opens](tickets/E42-T09-records-at-open.md) | reviewer | [E42-T02](tickets/E42-T02-ticket-records.md) | Done |
| [E42-T04 · Run plans on the Rust engine in CI](tickets/E42-T04-rust-and-ci.md) | engineer | [E42-T01](tickets/E42-T01-plans-on-engine.md) | Done |
| [E42-T05 · Open a ticket kind through the kind process](tickets/E42-T05-ticket-kind.md) | engineer | [E42-T02](tickets/E42-T02-ticket-records.md) and Epic 34's kinds | Waiting on E34-T01 |
| [E42-T08 · Baseline built code from past CI runs](tickets/E42-T08-baseline-built-code.md) | engineer | [E42-T03](tickets/E42-T03-ci-capture.md) and [E42-T07](tickets/E42-T07-commit-section-pins.md) | Done |
| [E42-T06 · Record every completed ticket](tickets/E42-T06-backfill-records.md) | engineer | [E42-T08](tickets/E42-T08-baseline-built-code.md) | Planned |
| [E42-T10 · Cite a test, not only a job](tickets/E42-T10-ci-test-reports.md) | engineer | [E42-T03](tickets/E42-T03-ci-capture.md) and [E42-T04](tickets/E42-T04-rust-and-ci.md) | Done |
| [E42-T11 · Say what would change each claim](tickets/E42-T11-stated-overturns.md) | engineer | [E42-T03](tickets/E42-T03-ci-capture.md) | Done |
| [E42-T12 · Grade each ticket toward the full score](tickets/E42-T12-ticket-grades.md) | engineer | [E42-T03](tickets/E42-T03-ci-capture.md) | Done |
| [E42-T13 · Cite the mutants workflow](tickets/E42-T13-mutants-capture.md) | engineer | [E42-T10](tickets/E42-T10-ci-test-reports.md) | Done |
| [E42-T99 · Finalise and hand off](tickets/E42-T99-finalise.md) | reviewer | E42-T03 to E42-T13 | Outline |
