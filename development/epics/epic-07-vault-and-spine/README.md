# Epic 07 · Vault and spine

**Status** In progress. [E07-T04](tickets/E07-T04-secret-screen.md) (F4.3) and [E07-T01](tickets/E07-T01-vault-core.md) (F4.1) are done. [E07-T02](tickets/E07-T02-vault-writes.md) (F4.2a) and [E07-T03](tickets/E07-T03-vault-reads.md) (F4.2b) are done too. [E07-T05](tickets/E07-T05-thin-capture.md), [E07-T06](tickets/E07-T06-thin-recall.md) and [E07-T07](tickets/E07-T07-thin-verify.md) (F4.4 to F4.6) are done. [E07-T08](tickets/E07-T08-three-turns-spine.md) (F4.7) is done: the three-turns spine passes its twelve checks on both logs, meeting the spine criteria those three left open. The F4 milestone review is recorded in [finding 04](findings/04-milestone-review.md): two "must" findings, K01 and K10, and four "should" findings wait for the owner's decisions, and fifteen findings are fixed on the E07-T99 branch, not yet pushed. [E07-T99](tickets/E07-T99-finalise.md) waits for those decisions, for the fixes to be pushed with CI green and for the owner's Mac step.

Build the vault over CER store/0, the secret screen, and thin capture, recall and verify, joined by the three-turns spine. F4.1 and F4.3 can start before F3 is accepted; the rest waits for it.

**Exit check** The three-turns spine passes checks 1-12 on MemLog and SqliteLog.

**Entry** Accept [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) and [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) for F4.1, and E01-T99 for F4.3. F4.2a needs [E06-T99](../epic-06-decide-and-state/tickets/E06-T99-finalise.md), and F4.4 and F4.5 also need [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md). Assert each handoff in this plan as it is accepted.

**Handoff** Provide `pneuma-vault` (formats, writes and reads), `pneuma-screen`, thin `pneuma-capture`, `pneuma-recall` and `pneuma-verify`, `pneuma-synth`'s scenario format and the three-turns spine, the vault and screen crate contracts, the vault, screen, capture and recall vectors, the `docs/decisions.md` entries for questions 10, 14, 18, 24 and 25 and the ticket Results at the checked revision to Epics 08, 09, 14, 15 and 20. Continue with [Epic 08](../epic-08-erasure-and-recovery/README.md), [Epic 09](../epic-09-scale-and-gate-c/README.md), [Epic 14](../epic-14-capture-and-verified-use/README.md), [Epic 15](../epic-15-recall-in-full/README.md) and [Epic 20](../epic-20-mac-timings-and-idle/README.md) after review.

## Demo

Run three-turns on SqliteLog: A Thin, B Established, C Thin, and one changed byte of B's blob fails B only.

1. `cargo test --locked -p pneuma-synth --test spine` runs the spine on MemLog and on SqliteLog. Turns A, B and C come out Thin 60, Established 120 and Thin 48, all with place code `"18340530"`, and each capture returns its record id and grade (spine checks 1 to 6).
2. A word only in B returns B. An unknown word abstains `unknown-terms` and leaves the index byte-identical, and `cites: "17"` is refused (check 7). With the clock in period 5199, A's and C's words roll off and B's does not (check 8).
3. One changed byte of B's blob makes B's word abstain `none-verified`, and the verifier reports `blob-altered` for B and nothing else (check 9). A hand-edited object row gives `log-invalid` for B only (check 11).
4. `pneuma-verify-export` checks the export in a fresh process with no keys, and a canary search of it finds no prompt or reply text (check 10). B's planted tool tokens are redacted with zero leftovers (check 12).

## Reuse from earlier work

| Earlier work | What Epic 07 reuses |
|---|---|
| [E06-T01](../epic-06-decide-and-state/tickets/E06-T01-decide-crate.md) | `pneuma-decide`'s shipped sets and their hashes, which F4.2a writes as rule-set records, and the abstain decision thin recall calls. |
| [E06-T03](../epic-06-decide-and-state/tickets/E06-T03-state-fold.md) and [E06-T04](../epic-06-decide-and-state/tickets/E06-T04-state-replay.md) | `pneuma-state`'s fold and replay, which give the spine's grades as of each seq. |
| [E04-T01](../epic-04-place-and-match/tickets/E04-T01-place-crate.md) and [E04-T03](../epic-04-place-and-match/tickets/E04-T03-match-part-one.md) | The default place that capture writes, and `pneuma-match` part 1: the normalisations, words and text view that the witness compare and term ids read. |
| [E03-T02](../epic-03-profile-and-grades/tickets/E03-T02-profile-crate.md) | `pneuma-profile`'s record ids, idempotency keys and profile checker, behind spine checks 4 and 5. |
| [E01-T04](../epic-01-guards-and-plumbing/tickets/E01-T04-scan-guards.md) | `pneuma-scan deletes`, which allows removals only in tests, the vault's erasure module and its orphan sweep, and `deps`, which allows `rusqlite` only as `pneuma-synth`'s dev-dependency. |
| CER at the pinned commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` | `commit`, `append_if_heads`, the lease, `prove::inclusion`, `export`, `verify_store`, `MemLog`, `SqliteLog`, `ScriptClock` and `SeedSigner`, used unchanged. |

## Planning artifacts

- [Contract](epic-07.contract.yaml)
- [Hence SPL plan](epic-07-vault-and-spine.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E07-T01 · F4.1 pneuma-vault core: formats, seams and custody](tickets/E07-T01-vault-core.md) | engineer | [E03-T99](../epic-03-profile-and-grades/tickets/E03-T99-finalise.md) and [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E07-T02 · F4.2a pneuma-vault writes: init, rule-set records, batches and durable commits](tickets/E07-T02-vault-writes.md) | engineer | [E07-T01](tickets/E07-T01-vault-core.md) and [E06-T99](../epic-06-decide-and-state/tickets/E06-T99-finalise.md) | Done |
| [E07-T03 · F4.2b pneuma-vault reads: idempotency map, fact log, blob state, hit verification and export](tickets/E07-T03-vault-reads.md) | engineer | [E07-T02](tickets/E07-T02-vault-writes.md) | Done |
| [E07-T04 · F4.3 pneuma-screen with contract and vectors](tickets/E07-T04-secret-screen.md) | engineer | [E01-T99](../epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md) | Done |
| [E07-T05 · F4.4 pneuma-capture thin: hook events to one batch](tickets/E07-T05-thin-capture.md) | engineer | [E07-T03](tickets/E07-T03-vault-reads.md), [E07-T04](tickets/E07-T04-secret-screen.md), [E06-T99](../epic-06-decide-and-state/tickets/E06-T99-finalise.md) and [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) | Done |
| [E07-T06 · F4.5 pneuma-recall thin: text view, exact index, filters, order, abstain, hit verification and use facts](tickets/E07-T06-thin-recall.md) | engineer | [E07-T03](tickets/E07-T03-vault-reads.md), [E06-T99](../epic-06-decide-and-state/tickets/E06-T99-finalise.md) and [E04-T99](../epic-04-place-and-match/tickets/E04-T99-finalise.md) | Done |
| [E07-T07 · F4.6 pneuma-verify thin and the export checker binary](tickets/E07-T07-thin-verify.md) | engineer | [E07-T03](tickets/E07-T03-vault-reads.md) and [E06-T99](../epic-06-decide-and-state/tickets/E06-T99-finalise.md) | Done |
| [E07-T08 · F4.7 pneuma-synth scenario format and the three-turns spine](tickets/E07-T08-three-turns-spine.md) | engineer | [E07-T05](tickets/E07-T05-thin-capture.md), [E07-T06](tickets/E07-T06-thin-recall.md) and [E07-T07](tickets/E07-T07-thin-verify.md) | Done |
| [E07-T99 · Finalise and hand off](tickets/E07-T99-finalise.md) | reviewer | [E07-T08](tickets/E07-T08-three-turns-spine.md) | In progress |

Handoffs are whole-epic. F4.1 needs only F2.2 and F0.5, and F4.3 only F0.4 and F0.2, all done. F4.2a needs F3.4. F4.4 and F4.5 need F3.2 and F3.6, and F4.6 needs F3.6. For those steps the plan waits for E04-T99 and E06-T99 ([finding 01](findings/01-startable-steps.md)).
