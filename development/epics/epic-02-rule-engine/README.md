# Epic 02 · Rule engine and gate A

**Status** Done. Milestone F1 was built and reviewed on 2026-12-06, gate A was recorded that day and rechecked after five audits through 2026-12-07, and the work is pushed. Hence has not recorded it yet: [backfill.md](../../backfill.md) holds the commands.

Build pneuma-rules and pneuma-reason/0 from the reason contract and its Python reference, then draft the six rule sets. Record gate A before any final set is written.

**Exit check** The rule engine passes X1-X22, the 2,000 random cases and its properties in Rust and Python, and gate A is recorded in docs/decisions.md.

**Entry** Accept [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md), then assert `epic-01-handoff-accepted`.

**Handoff** Provide `pneuma-rules`, `tools/ref/reason.py`, the reason vectors, the six draft rule sets under `rules/`, the reason crate contract, the `docs/decisions.md` entries of 2026-12-06 and 2026-12-07 with gate A, and the ticket Results at the checked revision to Epic 05. Continue with [Epic 05](../epic-05-rule-sets/README.md) after review.

## Demo

Run X1-X22 and the random cases in Rust and Python, shuffle a shipped set, and read gate A in `docs/decisions.md`.

1. `python3 -B tools/make_reason_vectors.py --check` rebuilds the reason vectors from the Python reference and matches them.
2. `cargo test --locked --release -p pneuma-rules --test runs --test random` runs X1-X22 under every order and the 2,000 random cases, byte for byte against `random.json`.
3. `cargo test --locked -p pneuma-rules --test shipped` takes the six sets under `rules/` through the checker, the removal of each part and every order.
4. Read [gate A](../../../docs/decisions.md#gate-a) and its five rechecks.

## Reuse from earlier work

| Earlier work | What Epic 02 reuses |
|---|---|
| [E01-T02](../epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md) | `tools/ref`'s canonical writer, envelope checker and case-id coverage, and the manifest line for `spikes/vectors/reason/`. |
| [E01-T04](../epic-01-guards-and-plumbing/tickets/E01-T04-scan-guards.md) | `pneuma-scan deps`, which shows no `evidence-*` crate under `pneuma-rules`, and the purity check. |
| [E01-T05](../epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md) | The hand-mutant runner, which F1.4 extends with `after`, and the mutants workflow. |

## Planning artifacts

- [Contract](epic-02.contract.yaml)
- [Hence SPL plan](epic-02-rule-engine.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E02-T01 · F1.1a Reason contract, Python reference engine, conformance and lint vectors](tickets/E02-T01-reason-contract.md) | engineer | [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E02-T02 · F1.1b Random and hash vectors for the rule engine](tickets/E02-T02-random-and-hash-vectors.md) | engineer | [E02-T01](tickets/E02-T01-reason-contract.md) | Done |
| [E02-T03 · F1.2 pneuma-rules: loader, checker, canonical hash and removal seam](tickets/E02-T03-rules-loader-and-checker.md) | engineer | [E02-T02](tickets/E02-T02-random-and-hash-vectors.md) and [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E02-T04 · F1.3 pneuma-rules: stages, run, trace, why, why-not and limits](tickets/E02-T04-stages-and-trace.md) | engineer | [E02-T03](tickets/E02-T03-rules-loader-and-checker.md) and [E02-T01](tickets/E02-T01-reason-contract.md) | Done |
| [E02-T05 · F1.4 pneuma-rules: random cross-check, properties and mutants](tickets/E02-T05-random-cross-check.md) | engineer | [E02-T04](tickets/E02-T04-stages-and-trace.md) and [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E02-T06 · F1.5 Draft six rule sets and gate A](tickets/E02-T06-draft-rule-sets-and-gate-a.md) | engineer | [E02-T05](tickets/E02-T05-random-cross-check.md) | Done |
| [E02-T99 · Finalise and hand off](tickets/E02-T99-finalise.md) | reviewer | [E02-T06](tickets/E02-T06-draft-rule-sets-and-gate-a.md) | Done |
