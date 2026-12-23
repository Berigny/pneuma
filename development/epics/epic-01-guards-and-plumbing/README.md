# Epic 01 · Guards and plumbing

**Status** Done. Milestone F0 was built, reviewed and pushed on 2026-12-06, and CI ran its ten jobs green on GitHub Actions at `09fab93`, again at `7da99aa`, at `7af4f68` (run 48001745889) and at `64bdc67` (run 48066842546). The licence, Apache-2.0, has been in main since 2026-12-07 (`493f83c`), and the merge `7af4f68` brought it into the F3 work. Hence has not recorded the work yet: [backfill.md](../../backfill.md) holds the commands.

Build the workspace guards, CI jobs and vector layout on top of the codes-and-walks spike. Add no library code; prove every guard on a planted fixture.

**Exit check** Every F0 guard fails its planted fixture while the repository passes, and CI runs its ten jobs green at the pinned toolchain.

**Entry** Start from the codes-and-walks spike, `334d092` to `8882a2d` ([finding 01](findings/01-spike-baseline.md)). E01-T01 is the root task.

**Handoff** Provide the workspace and its lint floor, the guards and CI jobs, `tools/ref` and the vector manifest, the CI contract and the scan crate contract, the `docs/decisions.md` entries of 2026-12-06 and the ticket Results at the checked revision to Epics 02, 03, 04 and 07. Continue with [Epic 02](../epic-02-rule-engine/README.md), [Epic 03](../epic-03-profile-and-grades/README.md), [Epic 04](../epic-04-place-and-match/README.md) and [Epic 07](../epic-07-vault-and-spine/README.md) after review.

## Demo

Plant a lexicon term, a HashMap in a pure crate or a moved canary step, and watch the matching check fail.

1. On a clean checkout, `cargo run --locked -p pneuma-scan -- leak`, then `primes`, `deletes`, `deps` and `purity`, find nothing.
2. `cargo test --locked -p pneuma-scan` plants a fixture for each lexicon term (S6), each dependency and purity fault in a fixture workspace (S33 to S46) and an unmarked removal (S52). Each fails with its finding.
3. `python3 -B -m unittest discover -s tools/tests -t tools` removes the `canary` step, then moves it after the tests (J9, J10). The workflow test fails both times.
4. `python3 -B tools/check_vectors.py` passes. It fails once a folder under `spikes/vectors/` has no generator in `tools/vectors.toml`.

## Reuse from earlier work

| Earlier work | What Epic 01 reuses |
|---|---|
| The codes-and-walks spike, `334d092` to `8882a2d` ([note](../../../docs/spikes/codes-and-walks.md)) | Four crates, 55 release tests, 11 vector files and `tools/make_codes_walks_vectors.py`, whose `--check` F0.2 narrows to its own files. |
| CER at the pinned commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` | `crates/evidence-coordinate/clippy.toml`, copied into each spike crate's `clippy.toml` with `HashMap` and `HashSet` added. CER itself is not changed. |
| [Foundation 4.4](../../../docs/foundation.md#44-supply-chain-denytoml) | `deny.toml` as written there, for the `deny` job. |

## Planning artifacts

- [Contract](epic-01.contract.yaml)
- [Hence SPL plan](epic-01-guards-and-plumbing.spl)
- [Claim register](claim-register.yaml)
- [Findings synthesis](findings/SYNTHESIS.md)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E01-T01 · F0.1 Workspace manifest, lint floor, supply chain and mutants baseline](tickets/E01-T01-workspace-manifest.md) | engineer | The spike | Done |
| [E01-T02 · F0.2 Vector layout, Python reference base, case-id coverage and contract template](tickets/E01-T02-vector-layout.md) | engineer | [E01-T01](tickets/E01-T01-workspace-manifest.md) | Done |
| [E01-T03 · F0.3 pneuma-scan: leak scan with ordinary words, model-name scan and commit scan](tickets/E01-T03-leak-scan.md) | engineer | [E01-T01](tickets/E01-T01-workspace-manifest.md) | Done |
| [E01-T04 · F0.4 pneuma-scan: dependency, purity, word-to-prime and delete guards](tickets/E01-T04-scan-guards.md) | engineer | [E01-T03](tickets/E01-T03-leak-scan.md) | Done |
| [E01-T05 · F0.5 No-network job with its canary step, mutants job and hand-mutant runner](tickets/E01-T05-no-network-and-mutants.md) | engineer | [E01-T01](tickets/E01-T01-workspace-manifest.md) | Done |
| [E01-T06 · F0.6 Toolchain pin, stable early-warning job and macos job](tickets/E01-T06-toolchain-pin.md) | engineer | [E01-T01](tickets/E01-T01-workspace-manifest.md) | Done |
| [E01-T99 · Finalise and hand off](tickets/E01-T99-finalise.md) | reviewer | [E01-T02](tickets/E01-T02-vector-layout.md), [E01-T04](tickets/E01-T04-scan-guards.md), [E01-T05](tickets/E01-T05-no-network-and-mutants.md) and [E01-T06](tickets/E01-T06-toolchain-pin.md) | Done |
| [E01-T07 · The macOS job cannot fail a CI run](tickets/E01-T07-mac-job-soft.md) | engineer | [E01-T06](tickets/E01-T06-toolchain-pin.md) | [record](tickets/E01-T07-mac-job-soft.md) |
