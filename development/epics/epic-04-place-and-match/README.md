# Epic 04 · Placement and text matching

**Status** Done on 2026-12-12: closed in Hence after the F3 review's fixes reached main with CI green (CI run 48942257594 at `006cf90`, 10 of 10 jobs). Before that: F3.1, F3.7, F3.2 and their review's fixes reached main on 2026-12-08 in the merge `7af4f68`, and GitHub Actions CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](findings/04-milestone-review.md): five nits, all fixed in commits on main that are not yet pushed. E04-T99 waits for those fixes to be pushed with CI green, and for the owner's Mac step.

Build pneuma-place with its overlap bands, and part 1 of pneuma-match, from their contracts and Python references. These three steps need only F0, so they were built and reviewed first in F3.

**Exit check** pneuma-place gives every type a default place and its overlap bands pass in Python and Rust whatever the sibling order, and pneuma-match part 1 passes every WordBreakTest case at the pinned Unicode version.

**Entry** Accept [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md), then assert `epic-01-handoff-accepted`. [Foundation 7.1](../../../docs/foundation.md#71-milestones-and-steps) gives these steps no other prerequisite.

**Handoff** Provide `pneuma-place` with its overlap bands, part 1 of `pneuma-match`, the place and match references and vectors, `WordBreakTest.txt` at 17.0.0, the place and match crate contracts, the `docs/decisions.md` entry for question 21 and the ticket Results at the checked revision to Epics 05, 07, 09 and 13. Continue with [Epic 05](../epic-05-rule-sets/README.md), [Epic 07](../epic-07-vault-and-spine/README.md), [Epic 09](../epic-09-scale-and-gate-c/README.md) and [Epic 13](../epic-13-quotes/README.md) after review.

## Demo

Shuffle the siblings of a band vector and get the same band, the 'same as' pair included, then run the WordBreakTest cases at the pinned Unicode version.

1. `cargo test --locked -p pneuma-place --test vectors` reads every band case, and recounts the 'same as' pair from design 10's Bills and Invoices record sets.
2. `cargo test --locked -p pneuma-place --test props` checks that sibling order never changes a band.
3. `cargo test --locked -p pneuma-match --test vectors` runs every line of Unicode's `WordBreakTest.txt` for 17.0.0, and `--test contract` checks that the crate's Unicode version is the segmenter's.

## Reuse from earlier work

| Earlier work | What Epic 04 reuses |
|---|---|
| [E01-T02](../epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md) | `tools/ref`, case-id coverage and the manifest lines for `place` and `match`. |
| [E01-T04](../epic-01-guards-and-plumbing/tickets/E01-T04-scan-guards.md) | The purity check, and clippy lists that refuse named std items in pure crates. |
| [E01-T05](../epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md) | The hand-mutant runner: the `placement: ...` and `matching: ...` entries. |
| The codes-and-walks spike ([note](../../../docs/spikes/codes-and-walks.md)) | `Open::none()` in `crates/pneuma-walks/src/check.rs`, which every shipped call passes, and the lattice's modes and blocks. |

## Planning artifacts

- [Contract](epic-04.contract.yaml)
- [Hence SPL plan](epic-04-place-and-match.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E04-T01 · F3.1 pneuma-place with contract and vectors](tickets/E04-T01-place-crate.md) | engineer | [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E04-T02 · F3.7 pneuma-place overlap bands](tickets/E04-T02-overlap-bands.md) | engineer | [E04-T01](tickets/E04-T01-place-crate.md) | Done |
| [E04-T03 · F3.2 pneuma-match part 1: normalisation, witness, citations, words and text view](tickets/E04-T03-match-part-one.md) | engineer | [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E04-T99 · Finalise and hand off](tickets/E04-T99-finalise.md) | reviewer | [E04-T02](tickets/E04-T02-overlap-bands.md) and [E04-T03](tickets/E04-T03-match-part-one.md) | Done |
