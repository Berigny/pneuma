# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The app binary, ingester and scheduling wait for the macOS app](01-deferred-app.md) | Checked against the plan | E23-T01 to E23-T04 assemble what foundation 11 defers to the app. |

## Resolution order

1. Accept E17-T99 and E18-T99, and assert both handoffs.
2. Build the app binary and its ingester. [E23-T01](../tickets/E23-T01-app-binary.md)
3. Add the hook spool. [E23-T02](../tickets/E23-T02-hook-spool.md)
4. Once Epic 20 is accepted, schedule the idle pass. [E23-T03](../tickets/E23-T03-idle-scheduling.md)
5. Ship the licence notices. [E23-T04](../tickets/E23-T04-licence-notices.md)
6. Review the claims and hand off. [E23-T99](../tickets/E23-T99-finalise.md)

## Decisions outstanding

None. The idle-pass settings are decided in Epic 20, and the licence on 2026-12-07.
