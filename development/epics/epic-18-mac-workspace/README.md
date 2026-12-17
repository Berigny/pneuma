# Epic 18 · Mac workspace and Hence

**Status** Done. E18-T01 to [E18-T99](tickets/E18-T99-finalise.md) ran on the owner's Mac on 2026-12-11, and `epic-18-closure-ready` derives. Epics 19 to 23 took the handoff on 2026-12-16.

Set up the owner's Mac to build and check pneuma, install Hence, validate every plan and backfill the work already done. Every Mac-bound epic starts from it.

**Exit check** The workspace's checks pass on the owner's Mac, every plan passes hence plan validate --strict on the Mac, and the backfill reproduces the recorded state of the work already done.

**Entry** Start when the owner's Mac is ready ([INITIATION.md, Set up a Mac](../../INITIATION.md#set-up-a-mac)). No handoff comes in. When this epic ran, the build fetched the evidence store from CER's private repository, so the Mac had read access to it; since [Epic 43](../epic-43-own-evidence-store/README.md) the store is the app's own, copied from CER at `015d60cd`, and a Mac needs no access to CER. The tickets' Results record the set-up as it was. E18-T01 is the root task inside this plan.

**Handoff** Provide a Mac clone whose local checks pass at a recorded revision, Hence installed at a recorded version, every plan validated with `--strict`, the backfilled plans of Epics 01 to 07 and the ticket Results to Epics 19 to 23. Continue with [Epic 19](../epic-19-client-tests/README.md), [Epic 20](../epic-20-mac-timings-and-idle/README.md), [Epic 21](../epic-21-model-and-quote-limits/README.md), [Epic 22](../epic-22-security-and-platform/README.md) and [Epic 23](../epic-23-app-and-ingester/README.md) after review.

## Demo

On the Mac, run the leak scan, then `hence query explain epic-01-closure-ready` on Epic 01's backfilled plan.

1. `rustc -V && python3 -B tools/toolchain.py check` reports 1.100.1 and Unicode 18.0.0.
2. `cargo run --locked -p pneuma-scan -- leak` passes.
3. `hence plan validate <plan> --strict` exits 0 on every plan under `development/epics/`, and its warnings are recorded.
4. After the backfill, `hence query explain epic-01-closure-ready` on Epic 01's plan shows the closure and the facts it rests on.

## Reuse from earlier work

| Earlier work | What Epic 18 reuses |
|---|---|
| [INITIATION.md](../../INITIATION.md#set-up-a-mac) | The Mac set-up, the tool versions CI uses and the local checks. |
| [backfill.md](../../backfill.md) | The commands that record F0 to F2 and the handoffs of Epics 01 to 03. |
| [E01-T06](../epic-01-guards-and-plumbing/tickets/E01-T06-toolchain-pin.md) | The toolchain pin and `tools/toolchain.py check`. |
| [E01-T03](../epic-01-guards-and-plumbing/tickets/E01-T03-leak-scan.md) | The leak scan, run before any commit from the Mac. |
| [The structural lint](../../tools/spl_lint.py) | The offline pre-check every plan passes before Hence sees it. |

## Planning artifacts

- [Contract](epic-18.contract.yaml)
- [Hence SPL plan](epic-18-mac-workspace.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E18-T01 · Set up the Mac checkout and run the local checks](tickets/E18-T01-mac-checkout.md) | engineer | None | Done |
| [E18-T02 · Install Hence and validate every plan](tickets/E18-T02-hence-validation.md) | engineer | [E18-T01](tickets/E18-T01-mac-checkout.md) | Done |
| [E18-T03 · Backfill the work already done](tickets/E18-T03-backfill-done-work.md) | reviewer | [E18-T02](tickets/E18-T02-hence-validation.md) | Done |
| [E18-T99 · Finalise and hand off](tickets/E18-T99-finalise.md) | reviewer | [E18-T03](tickets/E18-T03-backfill-done-work.md) | Done |

Handoffs are whole-epic. Epics 19 to 22 hold the phase 0 work that needs this Mac, real clients or a person. Epic 23 starts the first slice once Epic 17 is accepted too.
