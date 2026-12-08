# Epic 03 · Profile and grades

**Status** Done. Milestone F2 was built on 2026-12-07, beside Epic 02, reviewed and pushed. Its review is recorded only in the git log. Hence has not recorded the work yet: [backfill.md](../../backfill.md) holds the commands.

Build the pneuma/0 profile and the grade in plain code from their contracts and Python references, beside Epic 02. The profile stays a draft until gate D.

**Exit check** Profile ids and event times agree in Python, Rust and Node, and pneuma-grade passes T1-T22 with readings 1 to 8 recorded.

**Entry** Accept [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md), then assert `epic-01-handoff-accepted`. This epic runs beside Epic 02.

**Handoff** Provide `pneuma-profile` and `pneuma-grade`, the 22 schema files, the profile and grades references and vectors, the Node cross-check, the profile and grades crate contracts, the `docs/decisions.md` entries of 2026-12-07 and the ticket Results at the checked revision to Epics 05, 06 and 07. Continue with [Epic 05](../epic-05-rule-sets/README.md), [Epic 06](../epic-06-decide-and-state/README.md) and [Epic 07](../epic-07-vault-and-spine/README.md) after review.

## Demo

Run the node job: one id and event time agree in Python, Rust and Node at the CER pin.

1. Check CER out read-only at `015d60cd31265d56bf155ece4e653e0afcad8ed5`, the commit `node tests/js/profile.mjs --pin` prints.
2. `node tests/js/profile.mjs --cer "$CER"` checks every profile vector through CER's own JavaScript.
3. `cargo test --locked -p pneuma-profile --test node` checks the crate's ids and event times against the same vectors.
4. `cargo test --locked -p pneuma-grade` runs T1-T22 and the claims, with no float in the crate.

## Reuse from earlier work

| Earlier work | What Epic 03 reuses |
|---|---|
| [E01-T02](../epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md) | `tools/ref`'s canonical writer and envelope checker, case-id coverage, and the manifest lines for `profile` and `grades`. |
| [E01-T04](../epic-01-guards-and-plumbing/tickets/E01-T04-scan-guards.md) | The purity check and the float lint, which keep `pneuma-grade` in integers. |
| [E02-T06](../epic-02-rule-engine/tickets/E02-T06-draft-rule-sets-and-gate-a.md) | The draft standing set's `demoted` and `disputed`, which `Standing` applies without deciding again (gate A's seam for F2.5), and `rules/decay.toml`'s windows. |
| CER at the pinned commit | `compute_id`, and `tools/reference/evidence.mjs` and `log.mjs`, read from a read-only checkout. CER itself is not changed. |

## Planning artifacts

- [Contract](epic-03.contract.yaml)
- [Hence SPL plan](epic-03-profile-and-grades.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E03-T01 · F2.1 Profile contract, schemas, Python reference and vectors](tickets/E03-T01-profile-contract.md) | engineer | [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E03-T02 · F2.2 pneuma-profile crate](tickets/E03-T02-profile-crate.md) | engineer | [E03-T01](tickets/E03-T01-profile-contract.md) and [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E03-T03 · F2.3 Node cross-check of profile ids and event times](tickets/E03-T03-node-cross-check.md) | engineer | [E03-T02](tickets/E03-T02-profile-crate.md) | Done |
| [E03-T04 · F2.4 Grades contract, Python reference and vectors](tickets/E03-T04-grades-contract.md) | engineer | [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E03-T05 · F2.5 pneuma-grade crate](tickets/E03-T05-grade-crate.md) | engineer | [E03-T04](tickets/E03-T04-grades-contract.md) and [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E03-T99 · Finalise and hand off](tickets/E03-T99-finalise.md) | reviewer | [E03-T03](tickets/E03-T03-node-cross-check.md) and [E03-T05](tickets/E03-T05-grade-crate.md) | Done |

E03-T05 reads the draft standing and decay sets that E02-T06 wrote, so it uses work of Epic 02; [foundation-steps.json](../../../docs/foundation-steps.json) gives F2.5 only F2.4 and F0.4, so the plan names no dependency on Epic 02 either.
