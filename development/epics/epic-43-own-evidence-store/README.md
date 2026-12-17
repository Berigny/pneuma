# Epic 43 · The app's own evidence store

**Status** In progress. [E43-T01](tickets/E43-T01-copy-crates.md) and [E43-T02](tickets/E43-T02-retire-cer.md) are done: the four crates are the app's own, closed on CI run 49935615425 and mutants run 49927101990, and nothing in CI, the tools or the docs reads CER, closed on CI run 49955859371. E43-T99's review is [finding 02](findings/02-review.md): its one "must", that the plans of other epics still named CER as a live dependency, is fixed, and the owner took every recommendation on 2026-12-17 (`docs/decisions.md`). `pneuma-store`'s narrower `unsafe_code` (R04) is [E43-T03](tickets/E43-T03-store-unsafe.md), a ticket of its own since E43-T01's record pins its files: built, waiting for CI.

Take CER's evidence store into the app's workspace as its own crates, copied from CER at commit 015d60cd with their tests and vectors, so the app no longer depends on CER's repository, and retire every build, test, CI step and document that reads CER. The owner decided this on 2026-12-16 ([design section 1](../../../docs/design.md#1-what-this-is)).

**Exit check** The evidence store's four crates are the workspace's own, every record format keeps its id and its bytes, and nothing in the build, the tests, CI or the docs reads CER's repository.

**Entry** None to wait for: the owner's decision is the entry. E43-T01 is a root task, E43-T02 needs it, and E43-T03 needs E43-T02.

**Handoff** Provide the four crates with their tests and vectors, the `evidence/` folder and its `SHA256SUMS`, `NOTICE`, the scan's store rules and kept list, CI and docs that no longer read CER, the owner's decision on the secret, and the ticket Results at the checked revision. No epic waits for it.

## Demo

Build and test the whole workspace on a machine that has never fetched CER.

1. Clone the repository with no access to CER's repository and no `PAT11` secret.
2. `cargo test --workspace --locked` passes, every vector is unchanged, and `node tests/js/profile.mjs` agrees.
3. `grep -rn "CER_CENTR\|evidence-core\|evidence_core" --include=*.toml --include=*.rs --include=*.lock` finds only provenance notes.
4. The profile's record ids and the store's vectors are the bytes they were with CER's crates.

## Reuse from earlier work

| Earlier work | What Epic 43 reuses |
|---|---|
| CER at commit `015d60cd` | The crates `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store`, their tests, their vectors and the JavaScript reference, under CER's Apache 2.0 licence and notice. |
| [E01](../epic-01-guards-and-plumbing/README.md)'s scans | The leak, prime, delete, dependency and purity checks the copied crates must pass. |
| [E03](../epic-03-profile-and-grades/README.md)'s Node cross-check | `tests/js/profile.mjs`, which now runs the kept reference. |

## Planning artifacts

- [Contract](epic-43.contract.yaml)
- [Hence SPL plan](epic-43-own-evidence-store.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)
- [The review](findings/02-review.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E43-T01 · Copy CER's evidence store into the workspace](tickets/E43-T01-copy-crates.md) | engineer | None | Done |
| [E43-T02 · Retire CER from CI, tools and docs](tickets/E43-T02-retire-cer.md) | engineer | [E43-T01](tickets/E43-T01-copy-crates.md) | Done |
| [E43-T03 · Allow unsafe code in pneuma-store only on its five libc blocks](tickets/E43-T03-store-unsafe.md) | engineer | [E43-T02](tickets/E43-T02-retire-cer.md) | In progress |
| [E43-T99 · Finalise and hand off](tickets/E43-T99-finalise.md) | reviewer | [E43-T01](tickets/E43-T01-copy-crates.md), [E43-T02](tickets/E43-T02-retire-cer.md) and [E43-T03](tickets/E43-T03-store-unsafe.md) | In progress |

The Node cross-check, its test and the `node` job's fetch of CER moved from E43-T02 into E43-T01: once Cargo no longer fetches CER, the test that found CER through Cargo's checkout fails, so the copy and the switch could not land without them. E43-T02 keeps the rest.
