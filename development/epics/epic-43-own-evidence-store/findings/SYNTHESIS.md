# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The copy, and where CER's code meets the app's rules](01-copy-and-rules.md) | The owner's two choices made on 2026-12-17 (`docs/decisions.md`) | E43-T01 copies the crates and keeps every byte; E43-T02 retires what is left of CER. |
| [02 · The review of Epic 43](02-review.md) | Recorded at `48d4dfc`; R11 and R12 fixed on the E43-T99 branch; the owner took every recommendation on 2026-12-17, and R01 is fixed on the E43-T99 fixes branch | 12 findings: one "must", three "should" and eight nits. The copy, `evidence/` and every vector check out against CER at `015d60cd`, the 42 equivalent exclusions hold, and nothing in the build, the tests or CI reads CER; no claim's overturn condition is shown. R01, the "must": the plans of sixteen other epics, and Epics 20, 23, 29 and 39's rules and tickets, still name CER as a live dependency, against RULE-43-05. R02 to R04 are the owner's: RULE-43-06's wider wording, the three secrets set for CER's token, and `unsafe_code` across `pneuma-store`. |

## Resolution order

1. Copy the four crates, their tests and vectors, and switch the workspace to them. [E43-T01](../tickets/E43-T01-copy-crates.md)
2. Retire CER from CI, tools and docs, and remove the secret. [E43-T02](../tickets/E43-T02-retire-cer.md)
3. Review the claims and hand off. [E43-T99](../tickets/E43-T99-finalise.md); the review is [finding 02](02-review.md).

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Finding 01's two choices, and R02 to R04, R06 and R08 of finding 02 | The owner | Decided on 2026-12-17: `docs/decisions.md`, "Owner's decisions on the review of Epic 43" |
| R04's change to `pneuma-store`: `unsafe_code` denied in its manifest and allowed on the five blocks, in files E43-T01's record pins | The owner | A ticket that makes the change and pins its own record at a passing CI run |
| Revoking the tokens behind the deleted secrets `PAT11`, `PAT1` and `CER_PAT` | The owner | On GitHub; nothing in the repository |
