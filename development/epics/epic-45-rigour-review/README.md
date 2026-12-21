# Epic 45 · Independent review before the app

Prove that the frozen foundation and the selected client and platform behaviours are supported at the revision handed to the app.

**Entry** Review calibration after E21, and platforms after E19, E20 and E22. The combined review waits for both results and the E17 handoff. Record each handoff separately.

**Exit check** Check findings 02 to 04 against the exact revisions. Separate limitations assigned to later platforms from failures on the selected Mac paths. Require an independently reproducible evidence table before recommending the app start.

**Handoff** Give E23-T01 the reviewed findings and exact revision. Recheck on any new evidence of the failure below.

## Tickets

| Ticket | Role | Depends on |
|---|---|---|
| [E45-T01 · Check quote and similarity evidence](tickets/E45-T01-calibration-review.md) | reviewer | E21-T99 accepted |
| [E45-T02 · Separate tested capture paths from platform assumptions](tickets/E45-T02-platform-review.md) | reviewer | E19-T99 accepted, E20-T99 accepted, E22-T99 accepted |
| [E45-T03 · Recheck the freeze against the current revision](tickets/E45-T03-evidence-review.md) | reviewer | E17-T99 accepted, E45-T01, E45-T02 |
| [E45-T99 · Finalise and hand off](tickets/E45-T99-finalise.md) | reviewer | E45-T01, E45-T02, E45-T03 |

## Review

A claim relies on stale evidence, a missing measure, an untested client or an assumption about hardware or trust. If demonstrated, assert `unsupported-app-claim`. Clear the finding only after a verified repair. Follow [initiation](../../INITIATION.md) for evidence and completion.

[Contract](epic-45.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-45-rigour-review.spl) · [Synthesis](findings/SYNTHESIS.md) · [Roadmap](../../roadmap.md)
