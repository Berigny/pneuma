# Epic 05 · The six final rule sets

**Status** Done on 2026-12-12: closed in Hence after the F3 review's fixes reached main with CI green (CI run 48942257594 at `006cf90`, 10 of 10 jobs). Before that: F3.3a to F3.3f and their review's fixes reached main on 2026-12-08 in the merge `7af4f68`, and GitHub Actions CI run 48001745889 passed 10 of 10 jobs there. The F3 milestone review is recorded in [finding 04](findings/04-milestone-review.md): two "should" findings and five nits, all fixed in commits on main that are not yet pushed. One fix refuses a tainted or pasted reply's own citation, so the evidence set has a new hash. E05-T99 waits for the fixes to be pushed with CI green, for E04-T99 and for the owner's Mac step.

Write the Python decide reference and its shared fact builders, then finalise the place, evidence, standing, recall and links sets and the decay parameters against their named cases. Gate A held, so no set moves to plain code.

**Exit check** The six final rule sets decide every named case (P1-P9, V1-V9, W1-W8, L1-L8, N1-N7) the same in Python and Rust, removal and shuffle pass on each set, and every part of every set changes some case.

**Entry** Accept [E02-T99](../epic-02-rule-engine/tickets/E02-T99-finalise.md), [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) and [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md), then assert their handoffs.

**Handoff** Provide the six final rule sets under `rules/`, `tools/ref/decide.py` and its shared fact builders, the decide vectors, sections 1 to 8 of the decide crate contract, the `docs/decisions.md` entries for questions 15 and 17 and the ticket Results at the checked revision to Epic 06. Continue with [Epic 06](../epic-06-decide-and-state/README.md) after review.

## Demo

Run the decide vectors in Python and through pneuma-rules, then drop one rule of a set and watch a named case fail.

1. `python3 -B tools/make_decide_vectors.py --check` rebuilds the P, V, W, L and N cases from the Python reference and its fact builders.
2. `cargo test --locked -p pneuma-rules --test decide` runs every case through `pneuma-rules` and compares the run, its trace and the why-not answers.
3. `cargo test --locked -p pneuma-rules --test shipped` removes each part of each set, and some named case changes every time.

## Reuse from earlier work

| Earlier work | What Epic 05 reuses |
|---|---|
| [E02-T06](../epic-02-rule-engine/tickets/E02-T06-draft-rule-sets-and-gate-a.md) | The six draft sets and their hand-written cases, rebuilt here from batches through the fact builders before the hand-written files were removed. |
| [E02-T03](../epic-02-rule-engine/tickets/E02-T03-rules-loader-and-checker.md) to [E02-T05](../epic-02-rule-engine/tickets/E02-T05-random-cross-check.md) | `pneuma-rules`: the checker, the hash, removal, runs and why-not. |
| [E03-T04](../epic-03-profile-and-grades/tickets/E03-T04-grades-contract.md) | The grades contract and reference, for the standing set and the decay windows. |
| [E04-T01](../epic-04-place-and-match/tickets/E04-T01-place-crate.md) and [E04-T03](../epic-04-place-and-match/tickets/E04-T03-match-part-one.md) | The place reference's type list and default place, and the match normalisations that the evidence set names as parameters. |

## Planning artifacts

- [Contract](epic-05.contract.yaml)
- [Hence SPL plan](epic-05-rule-sets.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E05-T01 · F3.3a Python decide reference, shared fact builders and the place set](tickets/E05-T01-decide-reference-and-place-set.md) | engineer | [E02-T99](../epic-02-rule-engine/tickets/E02-T99-finalise.md), [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) and [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) | Done |
| [E05-T02 · F3.3b The evidence set with taint sources](tickets/E05-T02-evidence-set.md) | engineer | [E05-T01](tickets/E05-T01-decide-reference-and-place-set.md) | Done |
| [E05-T03 · F3.3c The standing set](tickets/E05-T03-standing-set.md) | engineer | [E05-T01](tickets/E05-T01-decide-reference-and-place-set.md) and [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) | Done |
| [E05-T04 · F3.3d The recall set with the abstain order](tickets/E05-T04-recall-set.md) | engineer | [E05-T01](tickets/E05-T01-decide-reference-and-place-set.md) | Done |
| [E05-T05 · F3.3e The links set](tickets/E05-T05-links-set.md) | engineer | [E05-T01](tickets/E05-T01-decide-reference-and-place-set.md) | Done |
| [E05-T06 · F3.3f The decay parameters and the six sets together](tickets/E05-T06-decay-and-six-sets.md) | engineer | [E05-T02](tickets/E05-T02-evidence-set.md), [E05-T03](tickets/E05-T03-standing-set.md), [E05-T04](tickets/E05-T04-recall-set.md) and [E05-T05](tickets/E05-T05-links-set.md) | Done |
| [E05-T99 · Finalise and hand off](tickets/E05-T99-finalise.md) | reviewer | [E05-T06](tickets/E05-T06-decay-and-six-sets.md) | Done |

Handoffs are whole-epic. F3.3a needs only F3.1 of Epic 04 (E04-T01), and F3.3c needs F2.4 of Epic 03 (E03-T04), but the plan waits for E04-T99 and E03-T99. The work was built ahead of E04-T99 locally; Hence records it once all three handoffs are accepted.
