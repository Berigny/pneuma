# Epic 23 · App binary and ingester

The [roadmap](../../roadmap.md) also requires [E45-T99](../epic-45-rigour-review/tickets/E45-T99-finalise.md). Accept the reviewed Result and record `epic-45-handoff-accepted` before the first task.

Build the macOS app binary with its ingester process over the foundation's crates, spool hook deliveries, schedule the idle pass and ship licence notices. No account and no network.

**Exit check** One macOS binary runs the ingester as the vault's only writer, spools hook deliveries, schedules the idle pass and ships every licence notice, with no network connection.

**Entry** In addition to [E45-T99](../epic-45-rigour-review/tickets/E45-T99-finalise.md), accept [E17-T99](../epic-17-freeze-and-hardening/tickets/E17-T99-finalise.md) and [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md), and assert all handoffs in this plan. E23-T03 also needs [E20-T99](../epic-20-mac-timings-and-idle/tickets/E20-T99-finalise.md), asserted as `epic-20-handoff-accepted`. E23-T01 is the root task inside it.

**Handoff** Provide the macOS app binary with its ingester as the vault's only writer, the hook spool, idle scheduling by OS idle time with the daily fallback, licence notices shipped with every binary, and the ticket Results at the checked revision to Epics 24 to 29. Continue with [Epic 24](../epic-24-mcp-server/README.md), [Epic 25](../epic-25-keys-and-signing/README.md), [Epic 26](../epic-26-capture-paths/README.md), [Epic 27](../epic-27-viewer/README.md), [Epic 28](../epic-28-similarity-runtime/README.md) and [Epic 29](../epic-29-first-slice-acceptance/README.md) after review.

## Demo

Stop the ingester, deliver a hook event, restart it: the capture is written once.

1. The app starts its ingester, which holds the store lease as the vault's only writer.
2. With the ingester stopped, a synthetic hook delivery goes to the spool.
3. On restart the ingester writes it once and returns its receipt. A re-delivery returns the same receipt.
4. A network monitor on the Mac sees no connection from the app or its ingester during the run.

## Reuse from earlier work

| Earlier work | What Epic 23 reuses |
|---|---|
| [E07-T02](../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md) and [E07-T03](../epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md) | `pneuma-vault`'s init and open, batches, `sync_durable`, receipts, and the idempotency map that returns the original receipt on a re-delivery. |
| [E14-T01](../epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md) | Turn close, late and out-of-order deliveries written as their own capture, and the idle timeout as a setting. |
| [E16-T01](../epic-16-idle-pass-and-verifier/tickets/E16-T01-idle-pass.md) | `pneuma-idle` with resume, and budgets as settings that decide where a run stops. |
| [E20-T04](../epic-20-mac-timings-and-idle/tickets/E20-T04-idle-settings.md) | The owner's idle-pass settings, measured on a Mac. |
| [E17-T04](../epic-17-freeze-and-hardening/tickets/E17-T04-mvp-suite.md) | The MVP suite, whose app-side half of (f) the binary must pass. |

## Planning artifacts

- [Contract](epic-23.contract.yaml)
- [Hence SPL plan](epic-23-app-and-ingester.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E23-T01 · Build the app binary and its ingester](tickets/E23-T01-app-binary.md) | engineer | [E17-T99](../epic-17-freeze-and-hardening/tickets/E17-T99-finalise.md) and [E18-T99](../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E45-T99](../epic-45-rigour-review/tickets/E45-T99-finalise.md) | Planned |
| [E23-T02 · Spool hook deliveries while the ingester is down](tickets/E23-T02-hook-spool.md) | engineer | [E23-T01](tickets/E23-T01-app-binary.md) | Planned |
| [E23-T03 · Schedule the idle pass by OS idle time](tickets/E23-T03-idle-scheduling.md) | engineer | [E23-T01](tickets/E23-T01-app-binary.md) and [E20-T99](../epic-20-mac-timings-and-idle/tickets/E20-T99-finalise.md) | Planned |
| [E23-T04 · Ship licence notices with the binary](tickets/E23-T04-licence-notices.md) | engineer | [E23-T01](tickets/E23-T01-app-binary.md) | Planned |
| [E23-T99 · Finalise and hand off](tickets/E23-T99-finalise.md) | reviewer | [E23-T02](tickets/E23-T02-hook-spool.md), [E23-T03](tickets/E23-T03-idle-scheduling.md) and [E23-T04](tickets/E23-T04-licence-notices.md) | Planned |

Handoffs are whole-epic. The app binary comes first; the spool, idle scheduling and licence notices build on it side by side.
