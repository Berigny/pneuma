# Epic 06 · Decisions, the state fold and replay

**Status** Done on 2026-12-12: closed in Hence after the F3 review's fixes reached main with CI green (CI run 48942257594 at `006cf90`, 10 of 10 jobs). Before that: F3.4 to F3.6 reached main on 2026-12-08 in the merge `7af4f68`, with the first eleven fixes from the review of F3.5a to F3.6 (`024c855` to `c98010e`), and GitHub Actions CI run 48001745889 passed 10 of 10 jobs there. The review's fixes came in three rounds that day, `024c855` to `6c87ed4`, each rechecked, and the last recheck found nothing; round 1 (`024c855` to `0e0f2bc`) includes those eleven. The later ones, `8272ec4` to `6c87ed4`, reached main at `64bdc67`, where CI run 48066842546 passed 10 of 10 jobs. The F3 milestone review, the first of F3.4, is recorded in [finding 04](findings/04-milestone-review.md): three "should" findings and six nits, all fixed in commits on main that are not yet pushed. E06-T99 waits for the fixes to be pushed with CI green, for E05-T99 and for the owner's Mac step.

Build pneuma-decide over the six shipped sets, then the pneuma-state fold and its replay from the state contract and its Python reference. Risk 2 retires here.

**Exit check** pneuma-decide loads only shipped sets whose hashes equal CER's canon::digest, and the state fold replays: incremental equals scratch at every seq and a re-run writes nothing new.

**Entry** Accept [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) and [E05-T99](../epic-05-rule-sets/tickets/E05-T99-finalise.md), then assert their handoffs.

**Handoff** Provide `pneuma-decide` with the six shipped sets and their hashes, `pneuma-state` with its fold, replay and `verify_written`, the state reference and vectors, section 9 of the decide crate contract, the state crate contract, the `docs/decisions.md` entries for question 4's fold part and for question 28's default (2026-12-08) and the ticket Results at the checked revision to Epic 07. Continue with [Epic 07](../epic-07-vault-and-spine/README.md) after review.

## Demo

Replay a vector log from scratch and incrementally: grades agree at every seq and a second `due_events` is empty.

1. `python3 -B tools/make_state_vectors.py --check` rebuilds the 53 scripted sessions and 10 random logs from the Python fold, asserting every seq's values before it writes.
2. `cargo test --locked -p pneuma-state --test vectors` folds every vector log and compares each seq's counts, grades, places, standing and due events with Python's.
3. `cargo test --locked -p pneuma-state` also folds each log one item at a time and checks it against a scratch fold at every seq, and checks that events once written are not due again.

## Reuse from earlier work

| Earlier work | What Epic 06 reuses |
|---|---|
| [E05-T01](../epic-05-rule-sets/tickets/E05-T01-decide-reference-and-place-set.md) to [E05-T06](../epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md) | The six final sets, the decide vectors and `tools/ref/decide.py`, which `pneuma-decide` implements a second time. |
| [E02-T03](../epic-02-rule-engine/tickets/E02-T03-rules-loader-and-checker.md) and [E02-T04](../epic-02-rule-engine/tickets/E02-T04-stages-and-trace.md) | `pneuma-rules`: loading, the checker, a set's hash and its runs, which each decision reads. |
| [E03-T02](../epic-03-profile-and-grades/tickets/E03-T02-profile-crate.md) and [E03-T05](../epic-03-profile-and-grades/tickets/E03-T05-grade-crate.md) | `pneuma-profile` for the records the fold reads and writes, and `pneuma-grade` for grades and decay. |
| [E01-T05](../epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md) | The hand-mutant runner: the `decide: ...` and `state: ...` entries. |

## Planning artifacts

- [Contract](epic-06.contract.yaml)
- [Hence SPL plan](epic-06-decide-and-state.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E06-T01 · F3.4 pneuma-decide crate: fact inputs, Decision API and shipped sets](tickets/E06-T01-decide-crate.md) | engineer | [E05-T99](../epic-05-rule-sets/tickets/E05-T99-finalise.md) and [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) | Done |
| [E06-T02 · F3.5a State reference fold and vectors](tickets/E06-T02-state-reference-fold.md) | engineer | [E05-T99](../epic-05-rule-sets/tickets/E05-T99-finalise.md) and [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) | Done |
| [E06-T03 · F3.5b pneuma-state fold](tickets/E06-T03-state-fold.md) | engineer | [E06-T02](tickets/E06-T02-state-reference-fold.md) and [E06-T01](tickets/E06-T01-decide-crate.md) | Done |
| [E06-T04 · F3.6 pneuma-state replay and properties](tickets/E06-T04-state-replay.md) | engineer | [E06-T03](tickets/E06-T03-state-fold.md) | Done |
| [E06-T99 · Finalise and hand off](tickets/E06-T99-finalise.md) | reviewer | [E06-T04](tickets/E06-T04-state-replay.md) | Done |

Handoffs are whole-epic. F3.4 needs only F3.3f, F2.2 and F2.5, and F3.5a only F3.3f and F2.1, but the plan waits for E03-T99 and E05-T99. F3.6, the work of E06-T04, was committed past `665f331` and has been in main since `7af4f68`; Hence records it with the rest, in [backfill.md](../../backfill.md)'s last block, now that the F3 milestone review is recorded, once its fixes are pushed with CI green.
