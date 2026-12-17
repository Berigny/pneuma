# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The copy, and where CER's code meets the app's rules](01-copy-and-rules.md) | Open: two choices for the owner | E43-T01 copies the crates and keeps every byte; E43-T02 retires what is left of CER. |
| [02 · The review of Epic 43](02-review.md) | Recorded at `48d4dfc`; R11 and R12 fixed on the E43-T99 branch | 12 findings: one "must", three "should" and eight nits. The copy, `evidence/` and every vector check out against CER at `015d60cd`, the 42 equivalent exclusions hold, and nothing in the build, the tests or CI reads CER; no claim's overturn condition is shown. R01, the "must": the plans of sixteen other epics, and Epics 20, 23, 29 and 39's rules and tickets, still name CER as a live dependency, against RULE-43-05. R02 to R04 are the owner's: RULE-43-06's wider wording, the three secrets set for CER's token, and `unsafe_code` across `pneuma-store`. |

## Resolution order

1. Copy the four crates, their tests and vectors, and switch the workspace to them. [E43-T01](../tickets/E43-T01-copy-crates.md)
2. Retire CER from CI, tools and docs, and remove the secret. [E43-T02](../tickets/E43-T02-retire-cer.md)
3. Review the claims and hand off. [E43-T99](../tickets/E43-T99-finalise.md); the review is [finding 02](02-review.md).

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Whether the copied crates stay off the pure list with the lints they leave out named in their manifests, or a later ticket brings them up to the app's rules | The owner | An entry in `docs/decisions.md` that cites finding 01 |
| Whether `scan/kept.toml` is how the scan passes CER's vectors that are not UTF-8, not JSON or named for `epoch` | The owner | An entry in `docs/decisions.md`, or a change to the scan contract's reading 52 |
| Whether the `PAT11` secret is deleted once CI passes without it, and with it `PAT1`, which the workflows read before `PAT11`, and `CER_PAT`, which no commit names (finding 02, R03) | The owner | E43-T99's Result, with no value of a secret |
| Whether RULE-43-06's wording, wider than the decision of 2026-12-17 (root-run mutants, and changes to copied code that let a test reach a mutant), stands (finding 02, R02) | The owner | An entry in `docs/decisions.md` beside the decision of 2026-12-17 |
| How the plans of other epics that still name CER as a live dependency are reworded, E20-T01's criterion, Verification and Notes among them (finding 02, R01) | The owner | The plans' text, changed in this epic or a ticket of its own before it closes |
